//! Bracken House. Rooms use local ground coordinates for walking and a shared
//! building origin for rendering. Each landing sits one storey above the last.
use bevy::prelude::{Vec2, Vec3, vec2, vec3};

pub const PARKED: Vec2 = vec2(-1.65, 5.1);
pub const EXIT: Vec2 = vec2(-0.83, 6.63);
pub const DOOR: Vec2 = vec2(1.95, 0.48);
pub const ENTRY: Vec2 = vec2(0., 5.82);
pub const NELL: Vec2 = vec2(-3.38, 1.92);
pub const LUZ: Vec2 = vec2(-3.32, 1.98);
pub const VALE: Vec2 = vec2(-0.28, 1.75);
pub const MIRROR_Z: f32 = 0.07;
pub fn reflected(at: Vec2) -> Vec2 {
    vec2(at.x, 2. * MIRROR_Z - at.y)
}
pub const LAMP: Vec2 = vec2(1.55, 1.88);
pub const STOREY: f32 = 4.2;
pub const LIFT: Vec2 = vec2(0., 0.32);
pub const A: Vec2 = vec2(-3.36, 0.31);
pub const B: Vec2 = vec2(3.36, 0.31);
pub const GATE: Vec2 = vec2(0., 7.34);
pub const BODY: Vec2 = vec2(-2.81, 2.52);
pub const CAMERA: Vec2 = vec2(2.47, 1.93);
pub const CRIME_LAMP: Vec2 = vec2(0.94, 1.01);
pub const BOX: Vec2 = vec2(3.03, 1.22);
pub const LEDGER: Vec2 = vec2(3.76, 1.09);
pub const MAIL: Vec2 = vec2(3.32, 0.48);
pub const LETTER: Vec2 = vec2(-3.48, 1.28);
pub const CLOCK: Vec2 = vec2(3.46, 1.18);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Scene {
    Arrival,
    Court,
    Lobby,
    Second,
    Third,
    Fourth,
    Basement,
    Crime,
    Vacant,
    Studio,
    Porter,
    Suite,
    Report,
}

pub const FLOORS: [Scene; 5] = [
    Scene::Fourth,
    Scene::Third,
    Scene::Second,
    Scene::Lobby,
    Scene::Basement,
];
pub const INTERIORS: [Scene; 10] = [
    Scene::Lobby,
    Scene::Second,
    Scene::Third,
    Scene::Fourth,
    Scene::Basement,
    Scene::Crime,
    Scene::Vacant,
    Scene::Studio,
    Scene::Porter,
    Scene::Suite,
];
#[cfg(test)]
pub const PLAYABLE: [Scene; 11] = [
    Scene::Court,
    Scene::Lobby,
    Scene::Second,
    Scene::Third,
    Scene::Fourth,
    Scene::Basement,
    Scene::Crime,
    Scene::Vacant,
    Scene::Studio,
    Scene::Porter,
    Scene::Suite,
];
impl Scene {
    pub fn outside(self) -> bool {
        matches!(self, Self::Arrival | Self::Court)
    }
    pub fn level(self) -> u8 {
        use crate::building::Scene::*;
        match self {
            Basement => 0,
            Arrival | Court | Lobby => 1,
            Second | Crime | Vacant => 2,
            Third | Studio | Porter => 3,
            Fourth | Suite | Report => 4,
        }
    }
    pub fn landing(self) -> Self {
        FLOORS[4 - self.level() as usize]
    }
    pub fn origin(self) -> Vec3 {
        use crate::building::Scene::*;
        let x = match self {
            Arrival | Court => crate::shot::LOT,
            Crime | Studio | Suite | Report => -14.,
            Vacant | Porter => 14.,
            _ => 0.,
        };
        vec3(x, STOREY * (self.level() as f32 - 1.), 0.)
    }
    pub fn location(self) -> &'static str {
        use crate::building::Scene::*;
        match self {
            Arrival | Court => "BRACKEN HOUSE   /   00:38",
            Lobby => "1F   /   LOBBY",
            Second => "2F   /   EAST LANDING",
            Third => "3F   /   EAST LANDING",
            Fourth => "4F   /   PRIVATE FLOOR",
            Basement => "B   /   LAUNDRY",
            Crime => "2A   /   MARA REED",
            Vacant => "2B   /   THE KELLS",
            Studio => "3A   /   DARKROOM",
            Porter => "3B   /   PORTER’S FLAT",
            Suite | Report => "4A   /   THE VALE SUITE",
        }
    }
    pub fn destination(self, spot: Spot) -> Option<Self> {
        use crate::building::Scene::*;
        match (self, spot) {
            (Court, Spot::Door) => Some(Lobby),
            (Lobby, Spot::Exit) => Some(Court),
            (Second, Spot::RoomA) => Some(Crime),
            (Second, Spot::RoomB) => Some(Vacant),
            (Third, Spot::RoomA) => Some(Studio),
            (Third, Spot::RoomB) => Some(Porter),
            (Fourth, Spot::RoomA) => Some(Suite),
            (Crime | Vacant | Studio | Porter | Suite, Spot::Exit) => Some(self.landing()),
            _ => None,
        }
    }
    pub fn spots(self) -> &'static [Spot] {
        use crate::building::Scene::*;
        use Spot::*;
        match self {
            Arrival | Report => &[],
            Court => &[Door, Car],
            Lobby => &[Lift, Superintendent, Directory, Exit],
            Second => &[Lift, RoomA, RoomB, Ammo(Cache::Landing)],
            Third => &[Lift, RoomA, RoomB],
            Fourth => &[Lift, RoomA, Portrait],
            Crime => &[Exam, Camera, Exit],
            Vacant => &[Letter, Exit, Ammo(Cache::Kells)],
            Studio => &[Witness, Lightbox, Exit],
            Porter => &[Timecard, Exit, Ammo(Cache::Porter)],
            Suite => &[Vale, Exit, Ammo(Cache::Suite)],
            Basement => &[Lift, Ledger],
        }
    }
    pub fn zombie(self) -> Option<(usize, Vec2)> {
        match self {
            Self::Vacant => Some((0, vec2(1.7, 2.16))),
            Self::Basement => Some((1, vec2(-1.77, 3.50))),
            _ => None,
        }
    }
    pub fn lighting(self) -> [Vec2; 3] {
        use crate::building::Scene::*;
        match self {
            Arrival | Court => [DOOR, vec2(-6.8, 8.), vec2(6.6, 8.)],
            Lobby => [NELL, MAIL, vec2(0., 7.2)],
            Basement => [vec2(-4., 1.), vec2(4.1, 5.), LIFT],
            Crime => [vec2(-4., 1.4), CAMERA, vec2(-4., 6.2)],
            Vacant => [LETTER, vec2(4., 1.), vec2(3.74, 6.)],
            Studio => [LUZ, BOX, vec2(4., 6.)],
            Porter => [CLOCK, vec2(-4., 2.), vec2(-4.1, 6.)],
            Suite | Report => [LAMP, vec2(-4.1, 2.), vec2(4., 6.4)],
            _ => [A, B, LIFT],
        }
    }
}

// The bottom of each box rests on the furniture. Interaction, the marker
// and the model all use this same point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cache {
    Landing,
    Kells,
    Porter,
    Suite,
}
impl Cache {
    pub fn position(self) -> Vec3 {
        match self {
            Self::Landing => vec3(4.45, 0.84, 5.42),
            Self::Kells => vec3(-4.12, 0.64, 5.47),
            Self::Porter => vec3(2.35, 0.86, 1.08),
            Self::Suite => vec3(4.36, 0.64, 5.07),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    Door,
    Car,
    Lift,
    RoomA,
    RoomB,
    Exit,
    Superintendent,
    Directory,
    Exam,
    Camera,
    Letter,
    Witness,
    Lightbox,
    Timecard,
    Portrait,
    Vale,
    Ledger,
    Ammo(Cache),
}
impl Spot {
    pub fn at(self) -> Vec2 {
        use Spot::*;
        match self {
            Door => DOOR,
            Car => PARKED,
            Lift => LIFT,
            Exit => GATE,
            RoomA => A,
            RoomB | Portrait => B,
            Superintendent => NELL,
            Directory => MAIL,
            Exam => BODY,
            Camera => CAMERA,
            Letter => LETTER,
            Witness => LUZ,
            Lightbox => BOX,
            Timecard => CLOCK,
            Vale => VALE,
            Ledger => LEDGER,
            Ammo(cache) => {
                let p = cache.position();
                vec2(p.x, p.z)
            }
        }
    }
    pub fn height(self) -> f32 {
        use Spot::*;
        match self {
            Door | Lift => 2.12,
            RoomA | RoomB | Portrait => 2.94,
            Camera => 1.91,
            Superintendent | Witness | Vale => 2.18,
            Exit => 0.48,
            Exam => 0.83,
            Car => 1.7,
            Directory => 2.36,
            Ammo(cache) => cache.position().y + 0.66,
            _ => 1.49,
        }
    }
    pub fn reach(self) -> f32 {
        use Spot::*;
        match self {
            Door | Car => 2.13,
            Lift | RoomA | RoomB | Portrait | Directory => 2.07,
            Exit => 1.34,
            Vale => 2.58,
            Exam => 2.08,
            Ammo(_) => 1.52,
            _ => 1.9,
        }
    }
    pub fn label(self, scene: Scene) -> &'static str {
        use Spot::*;
        match self {
            Door => "Enter Bracken House",
            Car => "Check the radio",
            Lift => "Call elevator",
            RoomA => match scene {
                Scene::Second => "Enter 2A • Crime scene",
                Scene::Third => "Enter 3A • Darkroom",
                _ => "Enter 4A • Vale",
            },
            RoomB => {
                if scene == Scene::Second {
                    "Enter 2B • Kells"
                } else {
                    "Enter 3B • Porter"
                }
            }
            Exit => {
                if scene == Scene::Lobby {
                    "Return outside"
                } else {
                    "Return to landing"
                }
            }
            Superintendent => "Interview Nell Ward",
            Directory => "Read directory",
            Exam => "Examine the victim",
            Camera => "Inspect the camera",
            Letter => "Read the letter",
            Witness => "Speak to Luz",
            Lightbox => "Use the lightbox",
            Timecard => "Check the timecard",
            Portrait => "Study the portrait",
            Vale => "Question Vale",
            Ledger => "Read the ledger",
            Ammo(_) => "Take 5 rounds",
        }
    }
}
