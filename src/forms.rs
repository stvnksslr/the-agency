//! Case forms and elevator panel. Coordinates match the keyboard and mouse
//! regions in Game. All exhibits can be revisited through the field file.
use crate::{
    building::*,
    case::{FINDINGS, Fact, Theory},
    evidence,
    game::{DETAIL_Y, DETAILS, FILE_Y, FRAMES_X, FRAMES_Y, Game, LIFT_Y, PHOTO_X, PHOTO_Y, Panel},
    print::*,
};
use agency_camera_study::ink::Plate;

const INK: u32 = 0x172c35;
const RULE: u32 = 0xb8af97;
const FADED: u32 = 0x546363;
const RED: u32 = 0x963928;

/// Filing stock with a warm deckle, staple, and the thin reverse of a
/// second sheet. Keep the texture deterministic while the file is open.
fn paper(s: &mut Sheet, x: i32, y: i32, w: i32, h: i32) {
    use agency_camera_study::ink::{hash, shade};
    s.rect(x + 12, y + 12, w, h, DEEP);
    s.rect(x - 7, y + 6, w + 4, h + 1, 0xac9f87);
    s.rect(x - 4, y + 3, w + 7, h, 0xd3c6ac);
    s.rect(x, y, w, h, PAPER);
    for row in 0..h {
        let d = row.min(h - 1 - row);
        let c = shade(PAPER, hash(row / 6, 83) % 5 - 2);
        if d < 12 || row % 4 == 1 {
            s.rect(x, y + row, w, 1, shade(c, -(12 - d).max(0)));
        }
        for i in 0..47 {
            let n = hash(i + 23, row);
            let u = x + 3 + n % (w - 12);
            s.rect(u, y + row, 2 + n % 5, 1, shade(c, n % 13 - 7));
        }
    }
    s.rect(x, y, w, 5, RED);
    s.rect(x + 21, y + 21, 1, h - 42, RULE);
    s.rect(x + w - 22, y + 21, 1, h - 42, RULE);
    s.rect(x + 8, y + 35, 43, 6, 0xac9f86);
    s.rect(x + 8, y + 34, 43, 4, FADED);
    s.rect(x + 10, y + 34, 38, 2, 0xd2d3c3);
}

fn mount(s: &mut Sheet, x: i32, y: i32, w: i32, h: i32) {
    s.rect(x + 3, y + 6, w, h, 0xc8bca2);
    s.rect(x, y, w, h, 0xd9ceb5);
    s.border(x, y, w, h, 0xcbbd9f);
    for i in 1..7 {
        s.rect(x + 2, y + i * h / 7, w - 4, 1, 0xd2c6ac);
    }
    for i in 1..8 {
        s.rect(x + i * w / 8, y + 2, 1, h - 4, 0xd2c6ac);
    }
    for i in [0, 1] {
        for j in [0, 1] {
            for k in 0..24 {
                let u = x + (w - 24 + k) * i;
                let v = if j == 0 { y + k } else { y + h - 1 - k };
                s.rect(u, v, 24 - k, 1, if k == 23 { 0x85735b } else { 0xac987b });
            }
        }
    }
}

pub fn lift(s: &mut Sheet, g: &Game) {
    use crate::{game::LIFT_STEP, shot};
    let travel = g.panel == Panel::Lift;
    let lead = g.lead().0;
    s.seal(70, 79, PEACH);
    s.text(
        BOLD,
        19,
        119,
        35,
        PEACH,
        "BRACKEN HOUSE     /     EAST WING",
    );
    s.text(
        SERIF,
        52,
        118,
        60,
        WHITE,
        if travel {
            "Choose a floor"
        } else {
            "Tenant directory"
        },
    );
    s.right(
        BOLD,
        19,
        1128,
        73,
        CYAN,
        if travel { "ELEVATOR" } else { "LOOK UP A LEAD" },
    );
    s.right(MONO, 19, 1380, 73, FAINT, "ESC    Close");
    s.rect(39, 119, 1361, 2, LINE);

    for scene in INTERIORS {
        let p = shot::map_center(scene).round().as_ivec2();
        let active = scene.level() as usize + g.option == 4;
        if !active {
            s.dim(p.x - 144, p.y - 52, 288, 105, DEEP, 126);
        } else {
            s.border(p.x - 144, p.y - 52, 288, 105, PEACH);
            s.corners(p.x - 144, p.y - 52, 288, 105, WHITE);
        }
        // Link each apartment to the landing on its own floor.
        if scene != scene.landing() {
            let x = if p.x < 507 { p.x + 144 } else { p.x - 64 - 144 };
            let color = if active { PEACH } else { LINE };
            s.rect(x, p.y, 64, 2, color);
            let code = match scene {
                Scene::Suite => "4A",
                Scene::Studio => "3A",
                Scene::Crime => "2A",
                Scene::Porter => "3B",
                _ => "2B",
            };
            s.rect(x + 11, p.y - 15, 42, 31, NIGHT);
            s.center(
                BOLD,
                20,
                x + 32,
                p.y - 10,
                if active { WHITE } else { FAINT },
                code,
            );
        }
        if scene == lead || scene == g.scene {
            let color = if scene == g.scene { CYAN } else { PEACH };
            s.diamond(p.x, p.y, 16, NIGHT);
            s.diamond(p.x, p.y, 11, color);
            s.diamond(p.x, p.y, 6, DEEP);
        }
    }
    for (n, scene) in FLOORS.into_iter().enumerate() {
        let active = g.option == n;
        let y = LIFT_Y + LIFT_STEP * n as i32 + 3;
        let (bg, fg, tag) = if active {
            (PAPER, INK, RED)
        } else {
            (CARD, WHITE, PEACH)
        };
        let (a, b) = [
            ("4A   Adrian Vale", "Hall   Founder’s portrait"),
            ("3A   Luz Ortega", "3B   Owen Price"),
            ("2A   Mara Reed", "2B   Kit Kells"),
            ("Lobby", "Nell Ward, superintendent"),
            ("Laundry", "Boilers and washroom"),
        ][n];
        s.rect(1013, y, 387, 98, bg);
        if active {
            s.rect(1013, y, 6, 98, PEACH);
        }
        s.center(BOLD, 31, 1049, y + 32, tag, ["4", "3", "2", "1", "B"][n]);
        s.rect(1081, y + 15, 1, 69, if active { RULE } else { LINE });
        s.text(BOLD, 21, 1107, y + 21, fg, a);
        s.text(MONO, 20, 1107, y + 55, fg, b);
        let label = if scene == g.scene {
            "HERE"
        } else if lead.level() == scene.level() {
            "LEAD"
        } else if scene == Scene::Basement && g.undead_hp[1] == 0 {
            "CLEAR"
        } else {
            ""
        };
        s.right(
            BOLD,
            17,
            1380,
            y + 23,
            if scene == g.scene && !active {
                CYAN
            } else {
                tag
            },
            label,
        );
    }
    s.rect(39, 703, 1361, 2, LINE);
    for (x, color, label) in [(56, CYAN, "You are here"), (255, PEACH, "Case lead")] {
        s.diamond(x, 748, 9, color);
        s.diamond(x, 748, 4, DEEP);
        s.text(BOLD, 19, x + 22, 738, color, label);
    }
    s.right(
        MONO,
        20,
        1397,
        737,
        PAPER,
        if travel {
            "1–4   Floors      0   Basement      Click or use arrows + E to travel"
        } else {
            "Click a room or choose a floor with arrows + E to open the case file"
        },
    );
}

fn pending(f: Fact) -> (&'static str, &'static str) {
    use Fact::*;
    match f {
        Key => (
            "Interview Nell",
            "Ask the superintendent who could enter apartment 2A.",
        ),
        Death => (
            "Examine the scene",
            "Check the examiner’s notes and establish when Mara died.",
        ),
        Roll => (
            "Inspect the camera",
            "Look for anything Mara may have recorded in 2A.",
        ),
        Bath => (
            "Visit the darkroom",
            "Luz Ortega had been helping Mara document visits to the building.",
        ),
        Prints => (
            "Compare the film",
            "Combine film and tank in your field bag. On the lightbox, pin both frames that show visitors.",
        ),
        Founder => (
            "Check the portrait",
            "Look for identifying details in the painting beside the fourth-floor elevator.",
        ),
        Alibi => (
            "Verify the alibi",
            "Look for a record of the porter’s shift in 3B.",
        ),
        Mirror => (
            "Test the glass",
            "Stand on the central rug in 4A. Aim toward the mirror with Q or hold right mouse. Keep the owner and lamp in frame and press E.",
        ),
        Letter => (
            "Search 2B",
            "The Kells have stopped answering their door. Be ready for trouble.",
        ),
        Ledger => (
            "Search the laundry",
            "Check the laundry desk for a record of recent deaths in the building.",
        ),
    }
}

fn header(s: &mut Sheet, title: &str, note: &str) {
    s.dim(0, 0, W, H, DEEP, 176);
    s.card(101, 70, 1238, 678);
    s.seal(167, 126, PEACH);
    s.text(SERIF, 53, 210, 97, WHITE, title);
    s.right(BOLD, 19, 1127, 118, PEACH, note);
    s.right(MONO, 18, 1291, 118, FAINT, "ESC   Close");
    s.rect(134, 173, 1171, 1, LINE);
}
fn show(s: &mut Sheet, img: &Plate, cx: i32, cy: i32, w: i32, h: i32) {
    let z = (w / img.w).min(h / img.h).max(1);
    s.plate(img, cx - img.w * z / 2, cy - img.h * z / 2, z, false);
}
fn testimony(g: &Game, f: Fact) -> &'static str {
    match f {
        Fact::Key if g.file.heard_knock => {
            "Nell felt one knock through the pipes at 23:14. She found Mara six minutes later. Owen Price, the porter, had argued with Mara and borrowed the master key at 23:07."
        }
        Fact::Bath if g.file.asked_luz => {
            "Luz said Vale comes down every night and two tenants have gone missing. Mara wanted proof. Luz gave me a developing tank to use with the film from 2A."
        }
        Fact::Founder if !g.file.has(Fact::Prints) => {
            "Adrian Vale, founder of Bracken House. The painting dates to 1931. He wears a silver moth and has a split in his left brow. The current owner looks remarkably like him."
        }
        Fact::Mirror if !g.file.has(Fact::Prints) => {
            "I saw Vale beside his lamp in 4A. Its light was clear in the mirror. Vale had no reflection. Can I rule out a trick of this particular glass?"
        }
        _ => f.entry().text,
    }
}
pub fn file(s: &mut Sheet, g: &Game) {
    header(
        s,
        "Negative Space",
        &format!("CASE 01    /    {} OF 10 FINDINGS", g.file.count()),
    );
    for (n, f) in FINDINGS.iter().copied().enumerate() {
        let y = FILE_Y as i32 + n as i32 * 47;
        let on = n == g.option;
        let have = g.file.has(f);
        let fg = if on {
            NIGHT
        } else if have {
            WHITE
        } else {
            FAINT
        };
        let bg = if on { PAPER } else { CARD };
        s.rect(133, y, 490, 43, bg);
        if on {
            s.rect(133, y, 5, 43, PEACH);
        }
        let tag = if have {
            if on { 0x206960 } else { CYAN }
        } else if on {
            RED
        } else {
            PEACH
        };
        let code = ["1F", "2A", "2A", "3A", "3A", "4F", "3B", "4A", "2B", " B"][n];
        s.text(BOLD, 19, 150, y + 12, tag, code);
        let title = if have { f.entry().title } else { pending(f).0 };
        s.text(BOLD, 21, 205, y + 11, fg, title);
        if have {
            s.diamond(600, y + 21, 6, tag);
        } else {
            s.right(
                MONO,
                16,
                608,
                y + 13,
                tag,
                if g.file.tracking == Some(f) {
                    "TRACKED"
                } else if n < 6 {
                    "CASE"
                } else {
                    "EXTRA"
                },
            );
        }
    }
    s.rect(652, 205, 1, 465, LINE);
    for (i, f) in FINDINGS.iter().enumerate() {
        let x = 133 + i as i32 * 49;
        s.rect(
            x,
            185,
            45,
            5,
            if g.file.has(*f) {
                CYAN
            } else if i == g.option {
                PEACH
            } else {
                LINE
            },
        );
    }
    let f = FINDINGS[g.option];
    let e = f.entry();
    let have = g.file.has(f);
    s.text(BOLD, 20, 689, 207, PEACH, e.room.location());
    s.text(
        SERIF,
        46,
        688,
        236,
        WHITE,
        if have { e.title } else { pending(f).0 },
    );
    if have {
        let bottom = s.wrap(MONO, 21, 690, 303, 585, 28, PAPER, testimony(g, f));
        debug_assert!(bottom <= 449, "Case text overlaps {f:?} exhibit");
        show(s, &evidence::exhibit(f), 958, 522, 311, 146);
        s.rect(684, 617, 526, 56, PAPER);
        s.center(BOLD, 21, 947, 634, NIGHT, "E    Review exhibit");
    } else {
        let bottom = s.wrap(MONO, 22, 690, 310, 574, 31, PAPER, pending(f).1);
        debug_assert!(bottom <= 492, "Lead overlaps {f:?} divider");
        s.rect(690, 492, 568, 1, LINE);
        s.text(
            BOLD,
            18,
            690,
            519,
            CYAN,
            if g.option < 6 {
                "REQUIRED FOR CONFRONTATION"
            } else {
                "OPTIONAL LEAD"
            },
        );
        let note = match f {
            Fact::Mirror => "An independent test could protect you in a confrontation.",
            Fact::Letter | Fact::Ledger => {
                "You can leave at any time. The residents reported something moving here."
            }
            _ if g.option >= 6 => "Resolve a loose end before you close the case.",
            _ => "Gather six case findings to confront a suspect. Investigate in any order.",
        };
        let bottom = s.wrap(MONO, 20, 690, 544, 569, 27, FAINT, note);
        debug_assert!(bottom <= 617, "Note overlaps {f:?} tracking button");
        if g.boss.is_none() {
            s.rect(684, 617, 526, 56, PEACH);
            s.center(
                BOLD,
                21,
                947,
                634,
                NIGHT,
                if g.file.tracking == Some(f) {
                    "E    Stop tracking"
                } else {
                    "E    Follow this lead"
                },
            );
        }
    }
    s.rect(135, 692, 1169, 1, LINE);
    s.text(BOLD, 20, 145, 708, FAINT, "ARROWS   Browse      J   Close");
    s.right(
        BOLD,
        18,
        1292,
        708,
        CYAN,
        if g.boss.is_some() {
            "CONFRONTATION IN PROGRESS"
        } else {
            g.lead().2
        },
    );
}

pub fn finding(s: &mut Sheet, g: &Game, f: Fact) {
    let e = f.entry();
    s.dim(0, 0, W, H, DEEP, 158);
    paper(s, 198, 122, 1040, 567);
    s.seal(261, 181, RED);
    s.text(BOLD, 22, 306, 169, INK, "THE AGENCY    /    CASE EVIDENCE");
    s.right(
        BOLD,
        21,
        1179,
        169,
        RED,
        &format!("01  /  {:02}", f as usize + 1),
    );
    s.rect(249, 221, 930, 2, INK);
    mount(s, 250, 260, 319, 295);
    show(s, &evidence::exhibit(f), 410, 398, 305, 264);
    s.text(BOLD, 19, 610, 263, RED, e.room.location());
    s.text(SERIF, 48, 607, 303, INK, e.title);
    let bottom = s.wrap(SERIF, 31, 610, 370, 575, 34, INK, testimony(g, f));
    debug_assert!(bottom <= 586, "Finding overlaps {f:?} footer");
    s.rect(250, 586, 931, 1, INK);
    s.border(250, 607, 266, 47, RED);
    s.center(
        BOLD,
        21,
        383,
        619,
        RED,
        if g.reading_file {
            "EXHIBIT ON FILE"
        } else {
            "LOGGED IN CASE FILE"
        },
    );
    s.right(BOLD, 20, 1174, 620, INK, "J   Case file      E   Continue");
}

pub fn prints(s: &mut Sheet, g: &Game) {
    header(s, "The contact sheet", "PIN THE TWO VISITORS");
    let frames = [0, 1, 2, 3].map(evidence::exposure);
    if let Some(other) = g.pinned {
        for (n, frame) in [other, g.option].into_iter().enumerate() {
            let x = PHOTO_X[n];
            s.rect(x - 4, 189, 548, 296, if n == 0 { CYAN } else { PEACH });
            s.plate(&frames[frame], x, PHOTO_Y, 3, false);
            s.text(
                BOLD,
                19,
                x,
                499,
                if n == 0 { CYAN } else { PEACH },
                if n == 0 { "PINNED" } else { "PREVIEW" },
            );
            s.right(BOLD, 24, x + 539, 495, WHITE, evidence::TIMES[frame]);
        }
    } else {
        s.rect(158, 191, 548, 296, PEACH);
        s.plate(&frames[g.option], 162, 195, 3, false);
        s.text(BOLD, 19, 162, 499, PEACH, "PREVIEW");
        s.right(BOLD, 24, 702, 495, WHITE, evidence::TIMES[g.option]);
        s.text(BOLD, 20, 765, 218, PEACH, "MARA REED   /   LAST ROLL");
        s.text(SERIF, 46, 763, 251, WHITE, "Two minutes apart");
        let hint = if g.file.has(Fact::Death) {
            "Mara’s watch stopped at 23:14. Pin the two frames with people in them. Compare each visitor with the glass behind them."
        } else {
            "Mara’s camera was pointing at her mirror. Pin the two frames showing visitors, then compare them side by side."
        };
        let bottom = s.wrap(SERIF, 32, 766, 321, 492, 37, PAPER, hint);
        debug_assert!(bottom <= 490, "Lightbox hint overlaps controls");
        s.text(
            MONO,
            18,
            766,
            490,
            FAINT,
            "ARROWS   Preview     E   Pin frame",
        );
    }
    for (n, img) in frames.iter().enumerate() {
        let x = FRAMES_X as i32 + 284 * n as i32;
        let y = FRAMES_Y as i32;
        s.rect(x, y, 274, 122, CARD);
        let edge = if g.pinned == Some(n) {
            CYAN
        } else if g.option == n {
            PEACH
        } else {
            LINE
        };
        s.border(x, y, 274, 122, edge);
        for j in 0..13 {
            for v in [y + 5, y + 112] {
                s.rect(
                    x + 13 + 14 * j,
                    v,
                    8,
                    5,
                    if edge == LINE { 0x577078 } else { edge },
                );
            }
        }
        if edge != LINE {
            s.corners(x, y, 274, 122, edge);
        }
        s.plate(img, x + 11, y + 13, 1, false);
        s.text(
            BOLD,
            26,
            x + 208,
            y + 23,
            if edge == LINE { FAINT } else { edge },
            &format!("0{}", n + 1),
        );
        s.text(BOLD, 19, x + 203, y + 62, PAPER, evidence::TIMES[n]);
        if g.pinned == Some(n) {
            s.text(BOLD, 16, x + 207, y + 88, CYAN, "PIN");
        }
    }
    let label = if g.message_left > 0. {
        g.message
    } else {
        "1–4   Preview      E   Pin or unpin      Click   Pin frame"
    };
    s.text(
        BOLD,
        19,
        157,
        697,
        if g.message_left > 0. { ROSE } else { FAINT },
        label,
    );
    s.rect(939, 677, 331, 53, PEACH);
    s.center(
        BOLD,
        21,
        1104,
        693,
        DEEP,
        if g.pinned == Some(g.option) {
            "E   Unpin"
        } else if g.pinned.is_some() {
            "E   Compare pair"
        } else {
            "E   Pin this frame"
        },
    );
}

pub fn compare(s: &mut Sheet, g: &Game) {
    header(s, "The two visitors", "MARA REED    /    2A");
    let (dx, dy, w, h) = DETAILS[g.option];
    for (n, x) in PHOTO_X.into_iter().enumerate() {
        let color = if n == 0 { CYAN } else { PEACH };
        let frame = n * 2;
        s.rect(x - 4, 189, 548, 296, color);
        s.plate(&evidence::exposure(frame), x, PHOTO_Y, 3, false);
        s.text(
            BOLD,
            19,
            x,
            499,
            color,
            if n == 0 {
                "FIRST VISITOR"
            } else {
                "SECOND VISITOR"
            },
        );
        s.right(BOLD, 24, x + 539, 495, WHITE, evidence::TIMES[frame]);
        for (left, u) in [(x + dx, 0), (x + dx + w - 3, -17)] {
            for (top, v) in [(PHOTO_Y + dy, 0), (PHOTO_Y + dy + h - 3, -17)] {
                s.rect(left + u, top, 20, 3, color);
                s.rect(left, top + v, 3, 20, color);
            }
        }
    }
    s.center(
        SERIF,
        39,
        720,
        543,
        WHITE,
        "Which part of the second photograph looks impossible?",
    );
    for (n, label) in ["1    The visitor", "2    The mirror", "3    The lamp"]
        .into_iter()
        .enumerate()
    {
        let x = 157 + n as i32 * 380;
        let selected = n == g.option;
        s.rect(x, DETAIL_Y, 365, 58, if selected { PAPER } else { CARD });
        s.center(
            BOLD,
            23,
            x + 182,
            DETAIL_Y + 17,
            if selected { NIGHT } else { WHITE },
            label,
        );
    }
    let (color, text) = if g.message_left > 0. {
        (CYAN, g.message)
    } else {
        (
            FAINT,
            "Click a detail in either frame     /     1–3   Select     /     Arrows + E   Examine",
        )
    };
    s.center(BOLD, 19, 720, 695, color, text);
}

pub fn report(s: &mut Sheet, g: &Game) {
    let failed = g.panel == Panel::Down;
    s.dim(0, 0, W, H, DEEP, if failed { 145 } else { 195 });
    if failed {
        s.card(291, 244, 858, 325);
        s.rect(291, 244, 858, 4, ROSE);
        s.center(BOLD, 21, 720, 293, ROSE, g.scene.location());
        s.center(SERIF, 63, 720, 337, WHITE, "Agent down");
        s.center(
            MONO,
            21,
            720,
            426,
            PAPER,
            "Retry this encounter with full health. Your evidence is safe.",
        );
        s.rect(469, 487, 238, 53, PEACH);
        s.center(BOLD, 23, 588, 501, DEEP, "E   Retry");
        s.rect(733, 487, 238, 53, CARD);
        s.center(BOLD, 23, 852, 501, PAPER, "ESC   Menu");
        return;
    }
    paper(s, 262, 54, 916, 704);
    s.seal(340, 117, RED);
    s.text(BOLD, 22, 390, 105, INK, "THE AGENCY    /    FIELD REPORT");
    s.border(874, 93, 242, 48, RED);
    s.center(BOLD, 22, 995, 106, RED, "01-F   /   CLOSED");
    s.rect(320, 161, 799, 2, INK);
    s.text(SERIF, 62, 318, 181, INK, "Negative Space");
    s.right(BOLD, 19, 1115, 204, FADED, "BRACKEN HOUSE   /   2A");
    let finds = format!(
        "{} of 10 findings   /   {} of 2 zombies put to rest",
        g.file.count(),
        g.cleared()
    );
    for (n, (k, v)) in [
        ("VICTIM", "Mara Reed, tenant organizer"),
        ("CULPRIT", "Adrian Vale, owner of Bracken House"),
        ("CAUSE", "Fatal feeding by a lesser vampire"),
        (
            "ASSESSMENT",
            if g.file.theory == Theory::Supernatural {
                "Confirmed. The missing reflection was real."
            } else {
                "Revised. Vale revealed his true form in 4A."
            },
        ),
        (
            "PORTER",
            if g.file.challenged {
                "Cleared after review of Mara’s photographs."
            } else if g.file.has(Fact::Alibi) {
                "Cleared by film and the laundry work order."
            } else {
                "Owen Price left before the murder."
            },
        ),
        ("RECOVERY", finds.as_str()),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 273 + n as i32 * 53;
        s.rect(320, y - 12, 799, 1, RULE);
        s.text(BOLD, 20, 321, y + 5, FADED, k);
        let width = s.text(SERIF, 29, 494, y, INK, v);
        debug_assert!(width < 629, "Report line too long {v}");
    }
    s.rect(320, 583, 799, 1, INK);
    s.text(BOLD, 19, 322, 607, RED, "VALE DESTROYED   /   END OF DEMO");
    s.right(
        MONO,
        19,
        1115,
        607,
        INK,
        &format!("{} shots    /    {} retries", g.shots, g.retries),
    );
    s.rect(397, 651, 304, 52, INK);
    s.center(BOLD, 21, 549, 666, PAPER, "E   Play again");
    s.border(718, 651, 319, 52, INK);
    s.center(BOLD, 21, 877, 666, INK, "ESC   Menu");
}
