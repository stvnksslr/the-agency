//! Close drawings registered at the same ear as the playable investigator.
use agency_camera_study::ink::*;

const HAIR: Ink = 0x100f1b;
const LOCK: Ink = 0x252233;
const RIM: Ink = 0x534259;
const SKIN: Ink = 0xc57447;
const LIT: Ink = 0xea9e60;
const UMBER: Ink = 0x843d2a;
const SUN: Ink = 0xffc77d;
const DEEP: Ink = 0x451f23;

fn bun(p: &mut Plate, x: i32, y: i32) {
    p.oval(x, y, 7, 7, HAIR);
    p.oval(x - 1, y - 1, 5, 5, LOCK);
    p.oval(x - 2, y, 5, 4, HAIR);
    p.line(x - 3, y - 5, x + 1, y - 5, RIM);
    p.line(x + 1, y - 5, x + 4, y - 2, RIM);
    p.line(x + 3, y + 2, x + 1, y + 4, LOCK);
    p.dot(x + 5, y - 3, 0x906a5b);
    p.line(x - 1, y + 5, x + 2, y + 5, LOCK);
    p.line(x - 5, y - 3, x + 4, y - 2, 0x804122);
    p.line(x - 5, y - 4, x + 5, y - 3, GOLD);
    p.line(x - 3, y - 4, x, y - 4, BONE);
    p.rect(x + 4, y - 4, 3, 3, BRASS);
    p.rect(x + 5, y - 4, 2, 2, BONE);
    p.dot(x + 5, y - 2, GOLD);
}

fn crown(p: &mut Plate) {
    p.oval(20, 12, 11, 11, HAIR);
    p.oval(20, 10, 10, 8, LOCK);
    p.oval(19, 12, 9, 8, HAIR);
    p.poly(LOCK, &[(10, 9), (17, 3), (24, 3), (16, 7), (13, 12)]);
    p.line(10, 8, 14, 4, 0x82504a);
    p.line(12, 6, 16, 3, 0xd88244);
    p.line(16, 2, 23, 2, 0xe5a55d);
    p.line(16, 2, 19, 2, BONE);
    p.line(24, 3, 27, 5, 0x9e6b54);
    p.line(26, 4, 29, 8, 0x82788a);
    p.line(17, 5, 14, 8, RIM);
    p.line(20, 5, 17, 7, 0x47394a);
    p.line(24, 6, 28, 11, LOCK);
    p.line(30, 9, 30, 13, 0x566379);
    p.dot(30, 14, 0x283447);
}

fn face(p: &mut Plate, quarter: bool, blink: bool) {
    let x = if quarter { 22 } else { 19 };
    p.poly(
        0x48202a,
        &[
            (10, 10),
            (17, 8),
            (x + 1, 14),
            (x + 1, 21),
            (16, 26),
            (13, 25),
            (10, 21),
            (8, 19),
            (10, 16),
        ],
    );
    p.poly(
        UMBER,
        &[
            (11, 10),
            (16, 9),
            (x, 13),
            (x, 21),
            (16, 25),
            (13, 24),
            (11, 21),
            (9, 19),
            (10, 16),
        ],
    );
    p.poly(
        SKIN,
        &[
            (11, 11),
            (15, 9),
            (x, 14),
            (x - 1, 20),
            (16, 24),
            (13, 24),
            (11, 20),
            (9, 19),
            (10, 17),
        ],
    );
    p.poly(
        LIT,
        &[
            (11, 11),
            (15, 10),
            (x - 3, 13),
            (x - 4, 20),
            (14, 23),
            (13, 23),
            (11, 19),
            (9, 18),
        ],
    );
    p.line(10, 12, 11, 11, SUN);
    p.line(10, 15, 9, 18, SUN);
    p.line(11, 20, 12, 20, SUN);
    let near = if quarter { 16 } else { 14 };
    if quarter {
        p.line(9, 13, 11, 14, UMBER);
        p.line(9, 15, 11, 15, DEEP);
        p.dot(10, 16, if blink { SKIN } else { HAIR });
        p.line(12, 15, 11, 18, SUN);
        p.line(11, 19, 12, 19, UMBER);
    } else {
        p.line(8, 19, 10, 19, UMBER);
    }
    p.line(near - 2, 14, near + 1, 13, DEEP);
    p.line(near + 2, 13, near + 3, 14, UMBER);
    p.line(near - 2, 16, near + 2, 15, HAIR);
    if !blink {
        p.rect(near - 1, 16, 3, 1, 0xffe1a5);
        p.rect(near - 1, 16, 2, 2, HAIR);
        p.dot(near, 17, 0x6e4841);
    } else {
        p.line(near - 2, 16, near + 1, 16, HAIR);
    }
    p.line(near, 18, near + 2, 18, SUN);
    p.line(near + 1, 19, near + 3, 19, 0xd77d4e);
    p.line(11, 21, if quarter { 15 } else { 13 }, 21, 0x782329);
    p.line(12, 22, 13, 22, 0xd26d42);
    p.line(13, 23, 14, 23, SUN);
    p.dot(15, 23, LIT);
    p.line(x - 3, 10, x, 14, LOCK);
    p.line(x - 1, 11, x, 17, HAIR);
    p.line(x, 14, x - 1, 18, HAIR);
    p.oval(x + 2, 17, 2, 2, UMBER);
    p.oval(x + 2, 16, 1, 1, LIT);
    p.dot(x + 2, 17, UMBER);
    p.rect(x + 2, 19, 2, 2, GOLD);
    p.dot(x + 2, 19, BONE);
    p.line(x + 2, 21, x + 2, 22, BRASS);
    p.line(x + 5, 12, x + 7, 18, LOCK);
    p.line(x + 6, 15, x + 6, 19, HAIR);
    p.line(x + 8, 15, x + 7, 17, 0x474057);
    p.line(14, 7, 10, 12, 0x221c29);
    p.line(15, 7, 11, 11, 0x463647);
    p.dot(10, 9, GOLD);
    p.line(17, 8, x - 1, 12, HAIR);
}

/// The near eye stays in place as the far eye comes into view. A back
/// drawing retains the hairpin and earring as the camera rises.
pub fn head(front: f32, side: f32, blink: bool) -> Plate {
    let mut p = Plate::new(42, 30, 0);
    if front > -0.51 {
        bun(&mut p, if front > 0.36 { 31 } else { 32 }, 15);
        crown(&mut p);
        face(&mut p, front > 0.36, blink);
    } else {
        crown(&mut p);
        p.line(10, 11, 12, 17, 0x302a39);
        p.line(13, 16, 21, 21, LOCK);
        p.line(28, 12, 19, 19, 0x383141);
        p.line(27, 16, 19, 21, LOCK);
        p.line(29, 10, 30, 16, 0x9c6549);
        if side.abs() > 0.33 {
            p.line(10, 13, 10, 18, UMBER);
            p.line(9, 15, 9, 17, LIT);
            p.line(12, 16, 12, 18, SKIN);
            p.rect(12, 19, 2, 2, GOLD);
            p.dot(12, 19, BONE);
        }
        bun(&mut p, 20 + (side.abs() * 9.).round() as i32, 16);
    }
    if side > 0. {
        for row in p.px.chunks_mut(p.w as usize) {
            row.reverse();
        }
    }
    p
}

pub fn bag() -> Plate {
    let mut p = Plate::new(23, 22, 0);
    p.poly(
        VOID,
        &[
            (1, 1),
            (19, 0),
            (23, 3),
            (23, 19),
            (19, 22),
            (1, 21),
            (0, 5),
        ],
    );
    p.rect(1, 2, 20, 18, 0x592a25);
    p.rect(2, 4, 16, 15, 0x864027);
    p.rect(3, 12, 14, 6, 0xad5b2e);
    p.line(3, 18, 16, 18, 0xdf8842);
    p.rect(19, 4, 2, 14, 0x7c3d27);
    p.line(20, 5, 20, 9, 0xc16d39);
    p.rect(1, 2, 17, 8, 0xf29d51);
    p.rect(2, 3, 16, 6, 0xcb7336);
    p.line(1, 2, 15, 2, 0xffc477);
    p.line(1, 3, 1, 17, 0xfab765);
    p.rect(15, 3, 2, 6, 0xb66031);
    p.rect(1, 10, 18, 2, 0x562823);
    for i in 0..8 {
        p.dot(2 + i * 2, 8, 0xf6ab57);
        p.dot(2 + i * 2, 17, 0x7c3f27);
    }
    p.rect(7, 5, 5, 10, 0x522823);
    p.rect(8, 5, 3, 8, 0x844025);
    p.rect(7, 9, 5, 4, GOLD);
    p.rect(8, 10, 3, 2, 0x622f21);
    p.rect(7, 9, 2, 2, BONE);
    p.dot(9, 10, GOLD);
    p.dot(9, 14, BRASS);
    p
}
