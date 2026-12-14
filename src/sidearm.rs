//! Original pixel art for the investigator's plain, dark service sidearm.
//! The bag, survey silhouettes and shoulder drawing share the same steel ramp.
use agency_camera_study::ink::*;

pub(super) const BLACK: Ink = 0x080e18;
pub(super) const DARK: Ink = 0x151c28;
pub(super) const BLUE: Ink = 0x283342;
pub(super) const SLATE: Ink = 0x435263;
pub(super) const EDGE: Ink = 0x788897;
pub(super) const LIGHT: Ink = 0xbac6c7;

pub fn icon() -> Plate {
    let mut p = Plate::new(66, 44, 0);
    p.poly(
        BLACK,
        &[
            (4, 7),
            (8, 5),
            (8, 3),
            (14, 3),
            (15, 5),
            (54, 5),
            (55, 3),
            (59, 3),
            (59, 5),
            (62, 7),
            (62, 18),
            (43, 18),
            (40, 26),
            (29, 28),
            (25, 41),
            (5, 41),
            (4, 38),
            (10, 20),
            (4, 17),
        ],
    );
    p.rect(6, 7, 54, 9, BLUE);
    p.rect(6, 7, 54, 2, SLATE);
    p.line(8, 6, 58, 6, EDGE);
    p.line(9, 6, 22, 6, LIGHT);
    p.rect(8, 4, 5, 1, SLATE);
    p.rect(56, 4, 2, 1, 0xffdfa2);
    p.rect(59, 8, 1, 7, EDGE);
    p.rect(7, 13, 52, 2, DARK);
    p.rect(7, 16, 50, 2, BLUE);
    p.rect(25, 9, 12, 2, DARK);
    p.rect(31, 9, 6, 1, SLATE);
    p.line(45, 15, 56, 15, SLATE);
    for x in (10..=20).step_by(2) {
        p.line(x, 8, x - 1, 13, BLACK);
        p.dot(x, 8, EDGE);
    }
    p.poly(
        DARK,
        &[(10, 17), (31, 16), (27, 23), (23, 39), (7, 39), (12, 22)],
    );
    p.poly(
        BLUE,
        &[
            (11, 18),
            (24, 18),
            (21, 21),
            (17, 23),
            (12, 37),
            (8, 37),
            (13, 20),
        ],
    );
    p.line(12, 22, 8, 36, SLATE);
    p.poly(0, &[(29, 19), (40, 19), (38, 24), (35, 25), (29, 25)]);
    p.line(32, 19, 32, 22, DARK);
    p.line(32, 22, 34, 23, DARK);
    p.line(29, 26, 37, 25, EDGE);
    p.line(40, 23, 42, 17, SLATE);
    for y in 0..11 {
        for x in 0..9 {
            if (x + y) % 3 == 0 {
                p.dot(16 + x - y / 3, 25 + y, SLATE);
            }
        }
    }
    p.rect(5, 38, 20, 2, BLUE);
    p.rect(6, 38, 16, 1, SLATE);
    p.dot(20, 18, LIGHT);
    p
}

// A small version for the full figure. The highlight distinguishes the
// gun from the blue sleeve and the ochre skin even when seen end-on.
pub fn small(p: &mut Plate, x: i32, y: i32, dx: i32, dy: i32) -> (i32, i32) {
    let tip = (x + dx, y - 2 + dy);
    let steps = dx.abs().max(dy.abs()).max(1);
    for i in 0..=steps {
        let u = x + i * dx / steps;
        let v = y - 2 + i * dy / steps;
        p.rect(u - 1, v - 2, 3, 5, BLACK);
    }
    p.line(x, y - 2, tip.0, tip.1, BLUE);
    p.line(x, y - 3, tip.0, tip.1 - 1, EDGE);
    if dx == 0 {
        let back = y - 3 + dy.max(0);
        p.rect(x - 1, back, 3, 3, SLATE);
        p.rect(x - 1, back + 1, 3, 2, BLACK);
        p.dot(x - 1, back, LIGHT);
        p.dot(x + 1, back, LIGHT);
    } else {
        p.dot(x + dx.signum(), y - 3, LIGHT);
        p.rect(x - 1, y - 1, 2, 3, DARK);
    }
    tip
}
