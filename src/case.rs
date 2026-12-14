//! The investigation can be assembled in any order. The first six findings
//! establish a case, the last four let the player test or refine it.
use crate::{bag::Item, building::*, game::Game};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Fact {
    Key,
    Death,
    Roll,
    Bath,
    Prints,
    Founder,
    Alibi,
    Mirror,
    Letter,
    Ledger,
}
pub const FINDINGS: [Fact; 10] = [
    Fact::Key,
    Fact::Death,
    Fact::Roll,
    Fact::Bath,
    Fact::Prints,
    Fact::Founder,
    Fact::Alibi,
    Fact::Mirror,
    Fact::Letter,
    Fact::Ledger,
];

#[derive(Clone, Copy, Default, Debug, Eq, PartialEq)]
pub enum Theory {
    #[default]
    Open,
    Human,
    Supernatural,
}
#[derive(Default, Clone)]
pub struct File {
    seen: u16,
    pub theory: Theory,
    pub tracking: Option<Fact>,
    pub heard_denial: bool,
    pub challenged: bool,
    pub heard_knock: bool,
    pub asked_luz: bool,
}
impl File {
    pub fn has(&self, fact: Fact) -> bool {
        self.seen & (1 << fact as usize) != 0
    }
    pub fn add(&mut self, fact: Fact) -> bool {
        let new = !self.has(fact);
        if self.tracking == Some(fact) {
            self.tracking = None;
        }
        self.seen |= 1 << fact as usize;
        new
    }
    pub fn count(&self) -> u32 {
        self.seen.count_ones()
    }
    pub fn ready(&self) -> bool {
        FINDINGS[..6].iter().all(|f| self.has(*f))
    }
    pub fn ward(&self) -> bool {
        self.theory == Theory::Supernatural && self.has(Fact::Mirror)
    }
}

pub struct Entry {
    pub room: Scene,
    pub spot: Spot,
    pub title: &'static str,
    pub text: &'static str,
}
impl Fact {
    pub fn entry(self) -> Entry {
        use Scene::*;
        let (room, spot, title, text) = match self {
            Self::Key => (
                Lobby,
                Spot::Superintendent,
                "The master key",
                "Nell lent the 2A key to Owen Price at 23:07. She found Mara at 23:20 with the door open. The porter had argued with Mara that evening.",
            ),
            Self::Death => (
                Crime,
                Spot::Exam,
                "A dry carpet",
                "Mara Reed, tenant organizer. The examiner found two small marks below her ear and almost no blood in her body. The carpet beneath her is dry. Her watch broke at 23:14.",
            ),
            Self::Roll => (
                Crime,
                Spot::Camera,
                "Mara’s camera",
                "A timer tripped the shutter every two minutes. The camera was aimed at Mara’s mirror. The last four exposures span the murder. Luz in 3A has a darkroom.",
            ),
            Self::Bath => (
                Studio,
                Spot::Witness,
                "A darkroom favor",
                "Luz gave me a developing tank. Combine it with Mara’s roll in the bag, then use the lightbox in 3A. Mara was documenting the owner’s midnight visits.",
            ),
            Self::Prints => (
                Studio,
                Spot::Lightbox,
                "The missing image",
                "The porter and his reflection leave at 23:09. At 23:13 a man wearing a silver moth enters. The lamp appears in the mirror behind him. The man doesn’t.",
            ),
            Self::Founder => (
                Fourth,
                Spot::Portrait,
                "The founder, 1931",
                "The plaque names Adrian Vale, owner of Bracken House. The silver moth and the split in his left brow match the man in the 23:13 exposure. He would be over ninety today.",
            ),
            Self::Alibi => (
                Porter,
                Spot::Timecard,
                "The porter’s alibi",
                "Owen’s punch card reads 23:11. His signed work order puts him at the laundry press with two tenants until 23:28. Mara’s camera can verify when he left 2A.",
            ),
            Self::Mirror => (
                Suite,
                Spot::Vale,
                "A second mirror",
                "In 4A I watched Vale stand beside a burning lamp. The lamp and I were clear in the glass. His place was empty, just as in the print. A camera fault can’t explain both.",
            ),
            Self::Letter => (
                Vacant,
                Spot::Letter,
                "A promise to the Kells",
                "A letter signed A. Vale. “I took your last breath. One drop of my blood gave it back. You and your brother will rise when I call.” The dead tenant still wears Vale’s moth.",
            ),
            Self::Ledger => (
                Basement,
                Spot::Ledger,
                "The laundry ledger",
                "Two names under Vale’s mark. Kit Kells, 2B. Lew Kells, laundry. Both listed as dead, fed the owner’s blood, then seen walking. Mara Reed is pencilled in next.",
            ),
        };
        Entry {
            room,
            spot,
            title,
            text,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Talk {
    Nell,
    Key,
    Knock,
    Luz,
    Tank,
    Visits,
    Vale,
    Denial,
    Suspect,
    Doubt,
    Cause,
    Confront,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Speaker {
    Nell,
    Luz,
    Vale,
    Agent,
}
pub struct Line {
    pub speaker: Speaker,
    pub words: &'static str,
    pub options: Option<[&'static str; 2]>,
    pub action: &'static str,
}
impl Game {
    pub fn dialogue(&self, t: Talk) -> Line {
        use Talk::*;
        let (speaker, words, options, action) = match t {
            Nell => (
                Speaker::Nell,
                "I can still hear that knock. Mara Reed, 2A. She was collecting signatures against the evictions. I found her on the rug.",
                Some(["Who had a key?", "Tell me about the knock."]),
                "",
            ),
            Key => (
                Speaker::Nell,
                "Owen Price, our porter. I lent him the key at 23:07. He and Mara had words tonight. Her door was open when I went up at 23:20. I was too late.",
                None,
                "Log Nell’s statement",
            ),
            Knock => (
                Speaker::Nell,
                "One knock at 23:14. It shook the pipes. I went up six minutes later. Owen had borrowed the 2A key at 23:07. He’d had a row with Mara.",
                None,
                "Log Nell’s statement",
            ),
            Luz => (
                Speaker::Luz,
                if self.file.has(Fact::Bath) {
                    "Please keep my name out of this. I’ve already told you more than I should. What else do you need?"
                } else if self.file.has(Fact::Roll) {
                    "That’s Mara’s roll. She left the camera running on a timer. We can see who was there. Please don’t let the owner know you came."
                } else {
                    "Mara left her camera on a timer. If you bring me the film from 2A, we can see who was there. Please don’t let the owner know you came."
                },
                Some([
                    if self.file.has(Fact::Bath) {
                        "Remind me about the film."
                    } else {
                        "Can we develop the roll?"
                    },
                    "Why fear the owner?",
                ]),
                "",
            ),
            Tank => (
                Speaker::Luz,
                if self.bag.has(Item::Strip) {
                    "Use the negatives on the lightbox to my right. Look at the mirror behind each person who came to see her."
                } else {
                    "Put Mara’s roll in my developing tank in your field bag. Then try the lightbox by the red lamp. Compare the visitors in the glass."
                },
                None,
                if self.file.has(Fact::Bath) {
                    "End the interview"
                } else {
                    "Take developing tank"
                },
            ),
            Visits => (
                Speaker::Luz,
                "Vale comes down every night. Two people have gone missing. Mara wanted proof. My tank is yours. The lightbox will show who came calling.",
                None,
                if self.file.has(Fact::Bath) {
                    "End the interview"
                } else {
                    "Take developing tank"
                },
            ),
            Vale => (
                Speaker::Vale,
                "Miss Reed wanted me out of my own house. A petition, a rent strike… I would have waited her out. The porter, though. He had a key.",
                Some(["Where were you at 23:14?", "End the interview."]),
                "",
            ),
            Denial => (
                Speaker::Vale,
                "I was here all night. I’ve never set foot in 2A. That portrait outside? My grandfather. They say I have his eyes. The porter had her key. Ask him.",
                None,
                if self.file.ready() {
                    "Weigh his account"
                } else {
                    "Leave him to his story"
                },
            ),
            Suspect => (
                Speaker::Agent,
                "The key and the photographs put two people at Mara’s door. Who was inside when her watch stopped?",
                Some(["Adrian Vale, owner", "Owen Price, porter"]),
                "",
            ),
            Doubt => (
                Speaker::Agent,
                "The porter left at 23:09. The second visitor arrived four minutes later. Compare the silver moth on his coat with the portrait outside 4A.",
                None,
                "Review the accusation",
            ),
            Cause => (
                Speaker::Agent,
                "Vale lied about entering 2A. Mara lost nearly all her blood. How do I explain the figure missing from the mirror?",
                Some(["A staged human murder", "A supernatural feeding"]),
                "",
            ),
            Confront => (
                Speaker::Agent,
                if self.file.theory == Theory::Supernatural {
                    if self.file.ward() {
                        "Two mirrors, the same absence. I can set a ward against the first blow. Confronting Vale will end the search and start a fight."
                    } else {
                        "I suspect a vampire. A test with the mirror here could earn a ward. Confronting Vale will end the search and start a fight."
                    }
                } else {
                    "I’ve filed this as a human murder. If the image was a trick, Vale staged it. Confronting him will end the search and start a fight."
                },
                Some(["Confront Adrian Vale", "Keep investigating"]),
                "",
            ),
        };
        Line {
            speaker,
            words,
            options,
            action,
        }
    }

    pub fn pair(&self) -> bool {
        self.bag.has(Item::Film) && self.bag.has(Item::Tank)
    }
    // The marker is advisory. Following the roll to the lightbox should
    // route through any missing materials, even on an out-of-order visit.
    pub fn lead(&self) -> (Scene, Spot, &'static str) {
        let pending = self
            .file
            .tracking
            .or_else(|| FINDINGS[..6].iter().copied().find(|f| !self.file.has(*f)));
        let Some(fact) = pending else {
            return (
                Scene::Suite,
                Spot::Vale,
                if self.file.has(Fact::Mirror) {
                    "Confront Vale • 4A"
                } else {
                    "Question Vale • 4A"
                },
            );
        };
        let fact = match fact {
            Fact::Prints if !self.file.has(Fact::Roll) => Fact::Roll,
            Fact::Prints if !self.file.has(Fact::Bath) => Fact::Bath,
            _ => fact,
        };
        let label = match fact {
            Fact::Key => "Interview Nell • 1F",
            Fact::Death => "Examine Mara • 2A",
            Fact::Roll => "Search for film • 2A",
            Fact::Bath => "Question Luz • 3A",
            Fact::Prints if self.pair() => "Develop film • Tab + C",
            Fact::Prints => "Compare prints • 3A",
            Fact::Founder => "Check the portrait • 4F",
            Fact::Alibi => "Verify the alibi • 3B",
            Fact::Mirror => "Test the glass • 4A",
            Fact::Letter => "Search the flat • 2B",
            Fact::Ledger => "Search the laundry • B",
        };
        let e = fact.entry();
        (e.room, e.spot, label)
    }
    pub fn goal(&self) -> Option<Spot> {
        use Scene::*;
        if self.boss.is_some() || !self.field() {
            return None;
        }
        let (target, spot, _) = self.lead();
        Some(if self.scene == Court {
            Spot::Door
        } else if self.scene == target {
            spot
        } else if self.scene != self.scene.landing() {
            Spot::Exit
        } else if self.scene == target.landing() {
            if self.scene.destination(Spot::RoomB) == Some(target) {
                Spot::RoomB
            } else {
                Spot::RoomA
            }
        } else {
            Spot::Lift
        })
    }
    pub fn objective(&self) -> &'static str {
        if self.boss.is_some() {
            "Defeat the lesser vampire"
        } else if self.scene == Scene::Court {
            "Enter Bracken House"
        } else {
            self.lead().2
        }
    }
    pub fn known(&self, spot: Spot) -> bool {
        FINDINGS
            .iter()
            .any(|f| *f != Fact::Mirror && self.file.has(*f) && f.entry().spot == spot)
    }
}
