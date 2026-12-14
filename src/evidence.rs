//! The player's exhibits. The little film photographs use exactly the same
//! negative in the enlarged view, the thumbnail, and a later review.
use crate::{art::*, case::Fact, cast, decor::moth};
use agency_camera_study::ink::*;

pub const TIMES: [&str; 4] = ["23:09", "23:11", "23:13", "23:15"];
const DARK: Ink = 0x211f27;
const LIGHT: Ink = 0xffe2ab;
const TAUPE: Ink = 0xab7951;
const PALE: Ink = 0xe5ca9a;

pub fn camera() -> Plate {
    let mut p = Plate::new(59, 41, 0);
    p.rect(3, 6, 54, 32, VOID);
    p.rect(4, 7, 51, 28, 0x373846);
    p.rect(4, 7, 51, 6, 0xa29c91);
    p.rect(5, 7, 29, 2, 0xf7dfb2);
    p.rect(10, 3, 7, 4, 0x64677a);
    p.rect(10, 3, 7, 1, 0xd8c9ae);
    p.rect(43, 5, 9, 3, BRASS);
    p.poly(0x282531, &[(20, 10), (25, 1), (39, 1), (43, 10)]);
    p.rect(26, 3, 12, 3, 0xa09a8c);
    p.rect(28, 4, 8, 2, 0x444756);
    p.rect(5, 14, 11, 19, 0x1d1d29);
    for x in [7, 10, 13] {
        p.rect(x, 15, 1, 17, 0x474553);
    }
    for (r, c) in [
        (17, VOID),
        (15, 0x968979),
        (14, 0x363843),
        (12, 0xbeb29f),
        (10, VOID),
        (8, 0x1d394f),
        (6, 0x101420),
    ] {
        p.oval(32, 23, r, r, c);
    }
    p.rect(26, 17, 5, 3, 0x82d8cf);
    p.rect(26, 17, 3, 1, 0xfbffdd);
    p.line(35, 30, 38, 27, 0x4a99a9);
    p.dot(32, 25, 0x70d1dd);
    p.rect(49, 16, 4, 4, 0xd14131);
    p
}

pub fn film() -> Plate {
    let mut p = Plate::new(35, 33, 0);
    p.rect(15, 9, 19, 19, VOID);
    p.rect(16, 11, 18, 15, 0x874635);
    for x in (18..33).step_by(4) {
        for y in [10, 24] {
            p.rect(x, y, 2, 2, 0xf5c674);
        }
    }
    p.rect(3, 4, 20, 27, VOID);
    p.rect(4, 7, 18, 21, 0xb26820);
    p.rect(7, 7, 12, 20, 0xf6ad32);
    p.rect(9, 7, 3, 20, 0xffd35b);
    p.oval(13, 5, 10, 3, 0x201e22);
    p.rect(9, 1, 8, 5, 0x151c28);
    p.rect(11, 1, 3, 4, 0x736257);
    p.rect(3, 12, 20, 11, 0xd34528);
    letters(&mut p, "400", 5, 14, 1, 0xffe6ae);
    p.rect(3, 28, 18, 1, 0x654335);
    p
}
pub fn tank() -> Plate {
    let mut p = Plate::new(35, 34, 0);
    p.rect(5, 8, 25, 24, VOID);
    p.rect(7, 10, 21, 20, 0x373946);
    p.rect(9, 10, 3, 20, 0x646374);
    p.rect(24, 9, 3, 20, 0x252737);
    p.oval(17, 8, 15, 5, VOID);
    p.oval(17, 7, 14, 4, 0xdd3924);
    p.oval(17, 5, 10, 3, 0xff7450);
    p.oval(17, 5, 7, 2, 0x452734);
    p.rect(7, 12, 20, 2, 0xa52d24);
    p.rect(11, 18, 13, 9, 0xeccea0);
    letters(&mut p, "D", 15, 19, 1, 0x222637);
    for y in [16, 20, 24, 28] {
        p.rect(7, y, 3, 1, 0xd9dfce);
    }
    p
}
pub fn strip() -> Plate {
    let mut p = Plate::new(62, 26, VOID);
    for y in [2, 22] {
        for x in (3..61).step_by(4) {
            p.rect(x, y, 2, 2, 0xffcf84);
        }
    }
    for i in 0..4 {
        let img = exposure(i as usize);
        for y in 0..14 {
            for x in 0..13 {
                let c = img.get(x * 13, y * 6);
                p.dot(
                    2 + i * 15 + x,
                    6 + y,
                    mix(0x974120, 0xffd28b, (255 - (c >> 16)) as f32 / 255.),
                );
            }
        }
    }
    p
}
fn little_lamp(p: &mut Plate, x: i32, y: i32, s: i32) {
    p.rect(x - 4 * s, y + 6 * s, 9 * s, 7 * s, 0x463337);
    p.rect(x - 5 * s, y + 6 * s, 11 * s, s, 0xc79965);
    p.rect(x - s, y, 2 * s, 6 * s, TAUPE);
    p.rect(x - 3 * s, y + 4 * s, 6 * s, s, PALE);
    p.poly(
        LIGHT,
        &[
            (x - 5 * s, y),
            (x - 3 * s, y - 7 * s),
            (x + 3 * s, y - 7 * s),
            (x + 5 * s, y),
        ],
    );
    p.rect(x - 5 * s, y, 11 * s, s, TAUPE);
    p.rect(x - s, y - 8 * s, 2 * s, s, LIGHT);
    for j in [-2, -1, 0, 1, 2] {
        p.line(
            x + j * s,
            y - 6 * s,
            x + j * 2 * s,
            y - 1,
            if j == -1 { 0xfffae9 } else { 0xe5ac5f },
        );
    }
    p.rect(x - 3 * s, y - 7 * s, 7 * s, s, BRASS);
    p.rect(x + 3 * s, y + s, 1, 3 * s, PALE);
    p.rect(x + 3 * s, y + 4 * s, s, s, LIGHT);
    p.line(x, y + 1, x, y + 4 * s, 0xffcc73);
    p.rect(x - 3 * s, y + 8 * s, s, 4 * s, 0x6a4336);
}
fn porter() -> Plate {
    let mut p = Plate::new(65, 92, 0);
    p.poly(
        0x181b26,
        &[
            (0, 92),
            (5, 52),
            (18, 45),
            (21, 20),
            (53, 22),
            (47, 44),
            (58, 51),
            (65, 92),
        ],
    );
    p.poly(
        0x775d46,
        &[
            (2, 92),
            (6, 55),
            (20, 45),
            (34, 52),
            (47, 45),
            (58, 55),
            (64, 92),
        ],
    );
    p.poly(0x4b4037, &[(5, 68), (20, 58), (24, 92), (3, 92)]);
    p.poly(
        0x34333a,
        &[
            (13, 46),
            (19, 45),
            (28, 60),
            (44, 61),
            (47, 46),
            (52, 48),
            (50, 63),
            (58, 92),
            (20, 92),
            (21, 62),
        ],
    );
    p.rect(26, 66, 21, 15, 0x554d43);
    p.rect(28, 67, 17, 3, PALE);
    p.rect(31, 69, 9, 1, DARK);
    p.rect(32, 76, 12, 2, TAUPE);
    p.poly(
        0xb88757,
        &[(23, 27), (50, 22), (49, 36), (40, 46), (31, 46), (25, 40)],
    );
    p.poly(
        PALE,
        &[(23, 27), (32, 23), (39, 28), (34, 33), (32, 40), (26, 38)],
    );
    p.poly(
        0x342933,
        &[
            (23, 33),
            (32, 37),
            (41, 33),
            (47, 32),
            (44, 43),
            (38, 49),
            (25, 45),
        ],
    );
    p.line(27, 39, 34, 40, PALE);
    p.rect(25, 27, 8, 3, DARK);
    p.rect(37, 26, 7, 3, DARK);
    p.poly(
        0x181a25,
        &[
            (12, 23),
            (20, 10),
            (39, 7),
            (51, 13),
            (53, 24),
            (39, 27),
            (10, 26),
        ],
    );
    p.poly(0x615348, &[(18, 18), (22, 11), (38, 9), (48, 13), (49, 19)]);
    p.line(20, 21, 51, 21, BRASS);
    p.line(10, 26, 34, 24, PALE);
    p.rect(32, 12, 5, 7, 0xddb65d);
    p.rect(31, 13, 7, 4, 0xf3d386);
    // Keep his uniform legible in the much smaller reflected image.
    p.rect(27, 28, 3, 2, PALE);
    p.rect(38, 27, 3, 2, PALE);
    p.line(35, 28, 33, 33, 0xffd287);
    p.line(33, 33, 36, 33, 0x804631);
    p.line(19, 13, 29, 9, 0xd7b371);
    p.line(34, 12, 38, 13, 0xffdf95);
    p.line(30, 27, 32, 27, TAUPE);
    p.line(19, 45, 30, 51, 0xbb8e5b);
    p.line(30, 51, 43, 47, 0x64412f);
    p.line(28, 52, 32, 56, 0x997148);
    p.line(34, 56, 42, 50, 0x997148);
    p.line(21, 63, 26, 79, 0x75604e);
    p.line(52, 57, 56, 82, 0x91745c);
    p.line(5, 60, 13, 52, 0xe1ac6d);
    for i in 0..8 {
        p.line(18 + i, 62 + i, 21 + i, 60 + i, 0x95734a);
    }
    for x in [22, 47] {
        p.oval(x, 60, 2, 2, BRASS);
        p.dot(x, 59, LIGHT);
    }
    p
}

/// The print has fewer than twenty pixels across a reflected window. Keep
/// the harbor lights in the lower panes and the arch clear of the mullions.
fn night_window(p: &mut Plate, x: i32, top: i32, r: i32, bottom: i32, shutter: i32) {
    let cy = top + r;
    p.oval(x, cy, r + 1, r + 1, 0x926c48);
    p.rect(x - r - 1, cy, r * 2 + 3, bottom - cy + 1, 0x442b2a);
    p.oval(x, cy, r, r, 0x161727);
    p.rect(x - r, cy, r * 2 + 1, bottom - cy, 0x1f1e28);
    let h = bottom - top;
    for dx in 2 - r..r - 1 {
        let skyline = h * 57 / 100 - hash((dx + r) / 5, x) % (h / 6);
        for y in top + 1..bottom - 1 {
            if y < cy && dx * dx + (cy - y) * (cy - y) > (r - 1) * (r - 1) {
                continue;
            }
            let a = y - top;
            let mut c = mix(0x263443, 0x85868a, a as f32 / h as f32);
            if a >= skyline {
                c = if a % 3 == 1 && (dx + r) % 3 == 1 && hash(dx + a, x + a) % 4 == 0 {
                    0xcfb48a
                } else {
                    0x192332
                };
                if a > h * 7 / 8 {
                    c = shade(0x364350, hash(dx / 5, y) % 26);
                }
            }
            let water = hash(dx * 5 + y + shutter * 3, (a + shutter) / 7);
            if water % 7 == 1 {
                c = mix(c, 0xe0dac8, 0.24 + (water % 17) as f32 / 46.);
            }
            if dx == 0 || a == r || a == (h + r) / 2 {
                c = 0x181821;
            }
            p.dot(x + dx, y, c);
        }
    }
    p.line(x - r, bottom, x + r, bottom, 0xb9946e);
}

pub fn exposure(n: usize) -> Plate {
    const WOOD: Ink = 0x483032;
    let mut p = Plate::new(180, 96, 0x67514a);
    // One camera on a timer. Fixed features do not move between exposures.
    for x in 0..180 {
        let hi = hash(x / 6, 3) % 6;
        p.rect(x, 0, 1, 64, shade(0x856954, hi * 2 - 5));
        for y in (0..64).step_by(13) {
            if x % 12 == 3 {
                p.oval(x, y, 2, 4, 0x776050);
            }
        }
    }
    p.rect(0, 61, 180, 20, 0x513a36);
    p.rect(0, 62, 180, 2, TAUPE);
    p.rect(0, 78, 180, 18, 0x372937);
    for x in (0..180).step_by(12) {
        p.line(x, 79, x + (x - 90) / 2, 95, 0x756156);
    }
    for y in [81, 86, 93] {
        p.rect(0, y, 180, 1, DARK);
    }
    // Mara's room, looking toward the gold frame. Only the angle of the
    // rain streaks changes with the shutter release.
    night_window(&mut p, 21, 2, 18, 57, n as i32);
    p.rect(0, 60, 44, 3, 0xb08057);
    p.rect(1, 63, 43, 4, DARK);
    p.rect(4, 67, 3, 12, 0x37232a);
    p.rect(39, 67, 3, 12, 0x37232a);
    for (x, y, w, h, c) in [
        (49, 26, 7, 15, DARK),
        (50, 27, 5, 10, 0x964f32),
        (51, 28, 3, 8, LIGHT),
        (50, 38, 6, 1, BRASS),
        (152, 13, 28, 21, 0x462e24),
    ] {
        p.rect(x, y, w, h, c);
    }
    for (x, y) in [(154, 17), (161, 16), (169, 19)] {
        p.rect(x + 1, y + 1, 8, 11, DARK);
        p.rect(x, y, 8, 11, 0xb3906e);
        p.dot(x + 4, y + 1, DARK);
        for j in 0..3 {
            p.rect(x + 1, y + 3 + j * 2, 6, 1, 0x82614a);
        }
    }
    // A smaller reflected image of the south wall, all the way down to the
    // mirrored exit sign, both arched windows and the panelled entrance.
    p.rect(65, 4, 85, 68, DARK);
    frame(&mut p, 66, 5, 83, 66, TAUPE);
    frame(&mut p, 68, 7, 79, 62, PALE);
    p.rect(67, 68, 81, 1, 0x71412c);
    for x in [66, 146] {
        for y in [5, 67] {
            p.rect(x, y, 3, 3, BRASS);
            p.dot(x + 1, y + 1, LIGHT);
        }
    }
    p.rect(70, 9, 75, 58, 0x4f4847);
    p.rect(70, 39, 75, 15, 0x2d2a32);
    p.rect(70, 39, 75, 1, 0x94795e);
    for x in (70..143).step_by(7) {
        p.rect(x, 40, 1, 13, 0x413a3d);
    }
    p.rect(70, 54, 75, 13, 0x352c35);
    for y in [56, 60, 65] {
        p.rect(70, y, 75, 1, 0x221f29);
    }
    p.poly(0x4c413b, &[(96, 55), (117, 55), (126, 67), (86, 67)]);
    p.line(97, 56, 90, 66, 0x887259);
    p.line(116, 56, 123, 66, 0x887259);
    for x in [80, 134] {
        night_window(&mut p, x, 12, 8, 45, n as i32 + 57);
    }
    p.rect(96, 18, 23, 37, 0x221c26);
    frame(&mut p, 97, 19, 21, 36, 0x866853);
    for x in [99, 108] {
        frame(&mut p, x, 22, 8, 14, 0x4b4543);
        frame(&mut p, x, 41, 8, 11, 0x4b4543);
    }
    p.rect(101, 24, 13, 10, DARK);
    frame(&mut p, 101, 24, 13, 10, 0x957353);
    p.rect(103, 38, 10, 1, 0x886c53);
    p.rect(99, 36, 2, 2, 0xd9b77a);
    let mut digits = Plate::new(24, 7, 0);
    letters(&mut digits, "2A", 0, 0, 1, PALE);
    for y in 0..7 {
        for x in 0..11 {
            let ink = digits.get(x, y);
            if ink != 0 {
                p.dot(112 - x, 25 + y, ink);
            }
        }
    }
    // The mirrored EXIT lettering is only five pixels tall.
    p.rect(99, 10, 17, 7, 0x19242c);
    for (x, stroke) in [
        0b11111, 0b10101, 0b10001, 0, 0b11011, 0b00100, 0b11011, 0, 0b10001, 0b11111, 0b10001, 0,
        0b00001, 0b11111, 0b00001,
    ]
    .into_iter()
    .enumerate()
    {
        for y in 0..5 {
            if stroke & (1 << y) != 0 {
                p.dot(114 - x as i32, 11 + y, 0xd5ad74);
            }
        }
    }

    for x in [92, 123] {
        p.rect(x - 2, 23, 5, 10, DARK);
        p.rect(x - 1, 24, 3, 6, 0xaa7344);
        p.rect(x, 24, 1, 6, 0xffd892);
        p.rect(x - 2, 23, 5, 1, 0x9f7648);
    }

    little_lamp(&mut p, 134, 45, 1);
    if n == 0 {
        let coat = porter();
        for y in 0..48 {
            for x in 0..34 {
                let c = coat.get(64 - x * 2, y * 2);
                if c != 0 {
                    let u = 64 - x * 2;
                    let v = y * 2;
                    let lit = coat.get(u + 2, v - 2) == 0 || coat.get(u - 2, v) == 0;
                    let c = if lit {
                        mix(c, 0xffdd9c, 0.66)
                    } else {
                        shade(mix(c, 0x1f2836, 0.12), if v > 45 { 15 } else { 0 })
                    };
                    p.dot(81 + x, 19 + y, c);
                }
            }
        }
        stamp(&mut p, &coat, 4, 5);
    } else if n == 2 {
        let face = cast::likeness(false, true);
        stamp(&mut p, &face, -4, 9);
        moth(&mut p, 57, 83, 0xfffae5);
    } else if n == 3 {
        p.poly(WOOD, &[(15, 92), (57, 70), (69, 79), (34, 93)]);
        for i in [16, 28, 48, 58] {
            p.line(i, 91 - i / 4, i - 11, 81 - i / 4, 0xbd8854);
        }
        p.line(19, 90, 56, 72, TAUPE);
    }
    for x in [79, 86, 108, 139] {
        p.line(x, 10, (x - 25).max(71), 55, 0x726b62);
    }
    little_lamp(&mut p, 159, 59, 2);
    // Mild sepia print grain and falloff, identical on the walls each time.
    for y in 0..96 {
        for x in 0..180 {
            let c = p.get(x, y);
            let l = (((c >> 16) * 4 + ((c >> 8) & 255) * 5 + (c & 255)) as f32 / 2390.).min(1.);
            let grain = hash(x, y) % 14 - 7;
            let edge = x.min(179 - x).min(y.min(95 - y));
            let c = mix(
                0x121925,
                0xffe6ae,
                l * (0.78 + 0.22 * (edge as f32 / 12.).min(1.)),
            );
            p.dot(x, y, shade(c, grain));
        }
    }
    frame(&mut p, 0, 0, 180, 96, 0x140f19);
    p
}

fn clock() -> Plate {
    let mut p = Plate::new(56, 79, 0);
    p.rect(19, 0, 19, 78, 0x281d26);
    p.rect(22, 0, 12, 78, 0x854d34);
    for y in (1..78).step_by(5) {
        p.rect(24, y, 7, 2, 0x54352b);
    }
    p.rect(49, 35, 6, 9, BRASS);
    for (r, c) in [
        (24, VOID),
        (23, 0x815537),
        (21, GOLD),
        (20, VOID),
        (18, LIGHT),
    ] {
        p.oval(27, 39, r, r, c);
    }
    for k in 0..12 {
        let a = k as f32 * std::f32::consts::TAU / 12.;
        p.rect(
            26 + (a.sin() * 15.) as i32,
            38 + (a.cos() * 15.) as i32,
            2,
            2,
            DARK,
        );
    }
    p.line(27, 39, 21, 29, DARK);
    p.line(27, 39, 41, 38, DARK);
    p.line(27, 39, 24, 52, RED);
    p.oval(27, 39, 2, 2, RED);
    p.line(37, 23, 30, 32, TAUPE);
    p.line(30, 32, 34, 42, TAUPE);
    p.line(34, 42, 29, 57, TAUPE);
    p
}

pub fn exhibit(f: Fact) -> Plate {
    use Fact::*;
    match f {
        Death => clock(),
        Roll => camera(),
        Bath => tank(),
        Prints => exposure(2),
        Founder => cast::vale_portrait(true),
        Key => {
            let mut p = Plate::new(80, 67, 0);
            p.oval(38, 16, 12, 12, BRASS);
            p.oval(38, 16, 8, 8, 0);
            p.rect(34, 23, 7, 39, BRASS);
            p.rect(35, 26, 3, 35, LIGHT);
            for y in [48, 58] {
                p.rect(38, y, 15, 5, BRASS);
                p.rect(41, y, 12, 2, PALE);
            }
            p.line(29, 13, 13, 34, LIGHT);
            p.rect(1, 28, 30, 25, DARK);
            p.rect(2, 29, 28, 23, 0x8b322b);
            frame(&mut p, 3, 30, 26, 21, GOLD);
            letters(&mut p, "2A", 5, 34, 2, PALE);
            p
        }
        Alibi | Ledger | Letter => {
            let mut p = Plate::new(100, 70, 0);
            p.rect(4, 3, 91, 64, 0x4e2c26);
            p.rect(6, 5, 88, 60, PALE);
            frame(&mut p, 8, 7, 84, 56, TAUPE);
            if f == Letter {
                p.poly(0xffdf9c, &[(6, 5), (94, 5), (50, 44)]);
                p.line(6, 5, 50, 44, TAUPE);
                p.line(94, 5, 50, 44, TAUPE);
                p.oval(50, 37, 13, 13, 0x781927);
                p.oval(50, 35, 12, 12, 0xb73529);
                moth(&mut p, 50, 34, 0xf27b47);
            } else if f == Alibi {
                letters(&mut p, "O PRICE", 14, 11, 1, DARK);
                for i in 0..8 {
                    p.rect(14 + i * 10, 24, 5, 5, 0x673c29);
                }
                p.rect(12, 35, 73, 1, TAUPE);
                letters(&mut p, "23 11", 21, 42, 2, RED);
                p.rect(49, 45, 3, 3, RED);
                p.rect(49, 51, 3, 3, RED);
            } else {
                letters(&mut p, "KELLS", 12, 12, 1, DARK);
                for i in 0..6 {
                    let y = 25 + 6 * i;
                    p.rect(11, y, 73, 1, TAUPE);
                    p.rect(12, y + 2, hash(11, i) % 15 + 12, 2, DARK);
                    p.rect(41, y + 2, hash(13, i) % 16 + 9, 2, RED);
                }
                moth(&mut p, 72, 16, RED);
            }
            p
        }
        Mirror => {
            let mut p = Plate::new(111, 81, 0);
            p.rect(4, 3, 91, 68, 0x121d2c);
            frame(&mut p, 5, 4, 89, 66, GOLD);
            frame(&mut p, 7, 6, 85, 62, TAUPE);
            p.rect(16, 10, 28, 49, 0x273543);
            for x in [17, 30, 43] {
                p.rect(x, 10, 2, 49, VOID);
            }
            p.line(40, 7, 12, 55, 0x486475);
            p.line(56, 7, 25, 60, 0x304451);
            little_lamp(&mut p, 65, 44, 1);
            little_lamp(&mut p, 93, 55, 2);
            p
        }
    }
}
