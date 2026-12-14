//! Original pixel art for the investigator's plain, dark service sidearm.
//! The bag, survey silhouettes and shoulder drawing share the same steel ramp.
use agency_camera_study::ink::*;

const BLACK: Ink = 0x080e18;
const DARK: Ink = 0x151c28;
const BLUE: Ink = 0x283342;
const SLATE: Ink = 0x435263;
const EDGE: Ink = 0x788897;
const LIGHT: Ink = 0xbac6c7;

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

// Origin and endpoint in the near drawing, relative to the shoulder.
// The entire arm turns around the shoulder together with its highlight.
pub const TIP: (i32, i32) = (136, 28);
pub fn hand() -> Plate {
    let mut p = Plate::new(148, 176, 0);
    // Folded sleeve. Continue the crop under the frame on a high aim.
    p.poly(
        VOID,
        &[
            (0, 172),
            (5, 121),
            (28, 103),
            (38, 91),
            (49, 69),
            (68, 66),
            (97, 85),
            (89, 109),
            (80, 117),
            (72, 138),
            (55, 156),
            (51, 176),
            (0, 176),
        ],
    );
    p.poly(
        0x102132,
        &[
            (1, 170),
            (9, 125),
            (29, 105),
            (46, 80),
            (75, 79),
            (91, 96),
            (84, 110),
            (75, 118),
            (67, 137),
            (40, 169),
        ],
    );
    p.poly(
        0x203e50,
        &[
            (7, 130),
            (16, 118),
            (36, 104),
            (48, 84),
            (73, 99),
            (56, 117),
            (45, 131),
            (53, 127),
            (34, 147),
            (2, 165),
        ],
    );
    p.poly(
        0x315a6b,
        &[
            (12, 127),
            (32, 106),
            (46, 88),
            (52, 91),
            (41, 110),
            (37, 109),
            (23, 123),
            (32, 120),
            (17, 134),
        ],
    );
    p.poly(
        0x193448,
        &[
            (27, 152),
            (51, 127),
            (58, 114),
            (65, 109),
            (61, 120),
            (70, 115),
            (60, 130),
            (54, 132),
            (45, 146),
        ],
    );
    p.line(17, 119, 30, 109, 0x72929a);
    p.line(33, 107, 45, 91, 0x96afb1);
    p.line(24, 127, 39, 113, 0x497183);
    p.line(49, 134, 58, 125, 0x385669);
    p.line(63, 131, 75, 109, 0x294153);
    p.poly(
        0x091624,
        &[
            (41, 90),
            (48, 70),
            (60, 63),
            (84, 71),
            (97, 91),
            (84, 111),
            (70, 104),
            (51, 95),
        ],
    );
    p.poly(
        0x2e5365,
        &[
            (43, 89),
            (50, 71),
            (62, 68),
            (89, 85),
            (93, 93),
            (82, 106),
            (55, 94),
        ],
    );
    p.poly(
        0x162e41,
        &[
            (49, 88),
            (55, 74),
            (67, 74),
            (89, 86),
            (90, 94),
            (82, 104),
            (59, 94),
        ],
    );
    p.line(44, 87, 51, 71, 0x83a3a6);
    p.line(45, 90, 63, 98, 0x4b7181);
    for n in 0..7 {
        p.dot(60 + n * 4, 95 + n * 2, 0x536d73);
    }
    p.oval(55, 85, 5, 5, VOID);
    p.oval(55, 84, 4, 4, 0x7e482c);
    p.oval(54, 83, 3, 3, BRASS);
    p.line(52, 82, 55, 80, BONE);
    p.rect(54, 83, 2, 2, 0x643d27);
    p.line(59, 70, 75, 78, 0xdebf8c);
    p.line(60, 71, 75, 79, 0xb48554);

    const SHADE: Ink = 0x42212a;
    const DEEP: Ink = 0x75392b;
    const SKIN: Ink = 0xb86640;
    const LIT: Ink = 0xde8d55;
    const HOT: Ink = 0xffbd79;
    p.poly(
        SHADE,
        &[
            (54, 71),
            (57, 54),
            (64, 42),
            (79, 39),
            (102, 46),
            (109, 57),
            (101, 75),
            (91, 82),
            (86, 92),
            (79, 93),
            (64, 81),
        ],
    );
    p.poly(
        DEEP,
        &[
            (56, 71),
            (60, 55),
            (72, 46),
            (91, 46),
            (106, 55),
            (98, 74),
            (89, 79),
            (84, 90),
            (71, 84),
        ],
    );
    p.poly(
        SKIN,
        &[
            (56, 70),
            (63, 51),
            (72, 48),
            (84, 60),
            (76, 71),
            (72, 80),
            (63, 78),
        ],
    );
    p.poly(
        LIT,
        &[
            (57, 68),
            (61, 56),
            (67, 50),
            (72, 51),
            (64, 65),
            (66, 70),
            (61, 74),
        ],
    );
    p.line(57, 67, 61, 56, HOT);
    p.line(64, 79, 72, 84, 0xc46b3c);
    p.line(78, 80, 84, 87, 0x5a2e27);

    // Compact silhouette in three-quarter perspective. Cool reflected
    // window light along the top and a narrow warm return underneath.
    p.poly(
        BLACK,
        &[
            (62, 32),
            (69, 27),
            (71, 22),
            (88, 22),
            (90, 24),
            (126, 15),
            (128, 12),
            (134, 12),
            (134, 15),
            (140, 18),
            (139, 34),
            (116, 47),
            (111, 55),
            (105, 59),
            (99, 79),
            (87, 82),
            (73, 73),
            (74, 54),
            (62, 50),
        ],
    );
    p.poly(
        SLATE,
        &[
            (64, 32),
            (76, 27),
            (126, 16),
            (133, 16),
            (138, 20),
            (91, 36),
        ],
    );
    p.poly(BLUE, &[(74, 32), (81, 27), (130, 17), (135, 20), (93, 34)]);
    p.poly(DARK, &[(87, 30), (116, 22), (125, 22), (119, 25), (95, 32)]);
    p.line(77, 27, 125, 16, EDGE);
    p.line(95, 23, 112, 19, LIGHT);
    p.line(90, 34, 137, 20, EDGE);
    p.line(125, 23, 136, 20, LIGHT);
    p.poly(BLUE, &[(92, 36), (138, 21), (137, 32), (94, 51)]);
    p.poly(DARK, &[(96, 42), (137, 25), (137, 32), (94, 51)]);
    p.line(96, 48, 136, 31, SLATE);
    p.line(97, 51, 124, 39, 0x11101c);
    p.line(98, 52, 118, 43, 0x665052);
    p.line(130, 16, 133, 16, BONE);
    p.rect(128, 14, 6, 2, BLUE);
    p.rect(130, 14, 2, 2, 0xe2c088);
    for n in 0..5 {
        let x = 96 + n * 3;
        p.line(x, 36 - n, x - 1, 47 - n, BLACK);
        p.line(x + 1, 36 - n, x, 45 - n, SLATE);
    }
    p.poly(
        BLACK,
        &[
            (63, 32),
            (77, 27),
            (88, 29),
            (94, 35),
            (94, 50),
            (86, 55),
            (66, 53),
        ],
    );
    p.poly(
        BLUE,
        &[
            (64, 33),
            (69, 30),
            (86, 31),
            (91, 35),
            (90, 48),
            (85, 52),
            (66, 50),
        ],
    );
    p.rect(68, 34, 19, 14, DARK);
    p.rect(70, 36, 15, 9, BLACK);
    p.rect(71, 36, 13, 5, 0x1f2a37);
    p.line(69, 47, 84, 48, SLATE);
    p.poly(
        BLACK,
        &[(65, 32), (67, 25), (70, 23), (88, 24), (89, 31), (85, 33)],
    );
    p.rect(69, 25, 18, 5, SLATE);
    p.rect(70, 26, 16, 4, BLUE);
    p.rect(76, 24, 5, 4, BLACK);
    p.rect(70, 26, 3, 2, LIGHT);
    p.rect(83, 26, 3, 2, LIGHT);
    p.line(64, 33, 64, 46, 0x9a7762);
    p.line(87, 50, 90, 48, EDGE);
    p.line(91, 36, 91, 43, SLATE);
    p.poly(
        DARK,
        &[(78, 54), (97, 53), (99, 65), (94, 77), (85, 80), (78, 70)],
    );
    for n in 0..3 {
        let x = 92 - n * 3;
        let y = 55 + n * 7;
        p.poly(
            SHADE,
            &[
                (x - 6, y + 2),
                (x + 8, y - 4),
                (x + 13, y - 2),
                (x + 13, y + 3),
                (x + 5, y + 7),
                (x - 5, y + 9),
                (x - 8, y + 6),
            ],
        );
        p.poly(
            SKIN,
            &[
                (x - 5, y + 3),
                (x + 8, y - 2),
                (x + 11, y),
                (x + 10, y + 3),
                (x + 3, y + 6),
                (x - 5, y + 7),
            ],
        );
        p.line(x - 5, y + 3, x + 6, y - 1, LIT);
        p.line(x + 5, y - 1, x + 9, y - 1, HOT);
        p.line(x + 4, y + 4, x + 9, y + 2, DEEP);
    }
    p.poly(
        SHADE,
        &[
            (61, 54),
            (64, 47),
            (70, 46),
            (80, 54),
            (89, 56),
            (97, 53),
            (102, 54),
            (102, 59),
            (94, 64),
            (80, 66),
            (74, 62),
            (71, 68),
        ],
    );
    p.poly(
        SKIN,
        &[
            (62, 55),
            (65, 48),
            (70, 48),
            (80, 56),
            (89, 58),
            (98, 54),
            (101, 56),
            (96, 61),
            (87, 64),
            (80, 63),
            (73, 59),
            (68, 66),
            (63, 65),
        ],
    );
    p.poly(
        LIT,
        &[
            (63, 56),
            (66, 49),
            (70, 49),
            (81, 57),
            (92, 58),
            (88, 60),
            (79, 60),
            (73, 56),
            (66, 56),
        ],
    );
    p.line(64, 53, 67, 49, HOT);
    p.line(70, 49, 76, 54, HOT);
    p.line(93, 57, 99, 55, HOT);
    p.line(74, 64, 70, 70, DEEP);
    p.line(81, 73, 85, 78, DEEP);
    p
}
