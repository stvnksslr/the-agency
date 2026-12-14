//! Bracken House cast. Keep the discoloured forelock, brow and silver pin
//! consistent in Vale's interview, the old painting and the contact sheet.
use crate::{
    art::{frame, stamp},
    combat::Phase,
    decor::moth,
    game::Game,
};
use agency_camera_study::ink::*;
use std::f32::consts::TAU;

const PALE: Ink = 0xdfc2a1;
const SILVER: Ink = 0xf4ead7;
const VELVET: Ink = 0x722236;
const HAIR: Ink = 0x191421;
const WINE: Ink = 0xb43539;
const UMBER: Ink = 0x7c3e31;

fn ground(c: Ink) -> Plate {
    let mut p = Plate::new(80, 87, c);
    for y in 0..87 {
        for x in 0..80 {
            let d = (((x - 37) * (x - 37) + (y - 40) * (y - 40)) as f32 / 3500.).min(1.);
            let v = mix(c, VOID, d);
            let pat = if ((x + y * 2) % 27).min((x - y * 2 + 270) % 27) == 0 {
                6
            } else {
                0
            };
            p.dot(x, y, shade(v, hash(x / 3, y / 5) % 6 + pat));
        }
    }
    p
}
pub fn vale_portrait(painted: bool) -> Plate {
    likeness(painted, false)
}

pub fn adrian(clear: bool, blink: bool) -> Plate {
    let mut p = likeness(false, clear);
    if blink {
        for x in [29, 48] {
            p.rect(x - 5, 34, 11, 4, 0x85514b);
            p.line(x - 5, 36, x + 4, 37, 0x3c2330);
            p.line(x - 3, 38, x + 2, 38, 0xac7464);
        }
    }
    p
}
pub fn likeness(painted: bool, clear: bool) -> Plate {
    let mut p = if clear {
        Plate::new(80, 87, 0)
    } else {
        ground(0x743333)
    };
    if !clear {
        p.oval(40, 40, 32, 40, 0xb97342);
        p.oval(40, 40, 31, 39, 0x382935);
        p.oval(40, 40, 29, 37, 0x604041);
    }
    // High collar, red silk and the heirloom brooch.
    p.poly(
        VOID,
        &[
            (0, 87),
            (5, 71),
            (21, 65),
            (13, 49),
            (37, 55),
            (69, 44),
            (61, 65),
            (78, 72),
            (80, 87),
        ],
    );
    p.poly(
        0x292636,
        &[
            (1, 87),
            (7, 72),
            (29, 63),
            (41, 67),
            (57, 62),
            (76, 73),
            (79, 87),
        ],
    );
    p.poly(
        VELVET,
        &[(16, 52), (40, 59), (66, 47), (58, 67), (43, 83), (27, 72)],
    );
    p.line(17, 53, 31, 70, WINE);
    p.line(49, 58, 65, 48, 0xd05944);
    p.poly(
        0x5b3d44,
        &[(27, 43), (53, 42), (55, 63), (43, 70), (28, 63)],
    );
    p.poly(
        0xf0dec4,
        &[(26, 58), (41, 66), (55, 58), (48, 78), (44, 87), (37, 87)],
    );
    p.poly(0x8b786e, &[(41, 66), (53, 60), (47, 77), (46, 69)]);
    p.poly(
        0x741d30,
        &[(35, 67), (47, 67), (44, 76), (49, 87), (35, 87), (39, 76)],
    );
    p.line(40, 69, 42, 80, 0xbf413c);
    for d in [-1, 1] {
        let a = 40 + d * 15;
        p.poly(
            0x473846,
            &[
                (a, 61),
                (40 + d * 12, 70),
                (40 + d * 6, 87),
                (40 + d * 24, 71),
                (40 + d * 17, 71),
                (40 + d * 23, 61),
            ],
        );
        p.line(a, 62, 40 + d * 6, 86, 0x82615b);
    }
    moth(&mut p, 61, 75, 0x0b1220);
    moth(&mut p, 61, 74, 0xc6c5b9);
    p.line(55, 71, 60, 74, SILVER);
    p.rect(60, 72, 2, 5, SILVER);
    // Cheekbones in lamp light, and ears against the lining.
    p.oval(20, 37, 4, 8, 0x6f4441);
    p.oval(58, 36, 5, 8, 0x643e3a);
    p.poly(
        0x271d2a,
        &[
            (16, 14),
            (39, 6),
            (60, 14),
            (58, 42),
            (51, 54),
            (43, 63),
            (34, 62),
            (24, 51),
            (19, 38),
        ],
    );
    p.poly(
        0x987267,
        &[
            (18, 21),
            (39, 12),
            (57, 21),
            (56, 42),
            (49, 54),
            (41, 61),
            (35, 60),
            (25, 49),
            (21, 38),
        ],
    );
    p.poly(
        PALE,
        &[
            (20, 16),
            (49, 18),
            (49, 27),
            (44, 33),
            (43, 42),
            (48, 45),
            (43, 58),
            (35, 59),
            (27, 48),
            (22, 38),
        ],
    );
    p.poly(0xedd8ad, &[(21, 21), (36, 26), (32, 32), (24, 30)]);
    p.poly(
        0xffdea6,
        &[(22, 38), (29, 41), (35, 39), (30, 45), (25, 43)],
    );
    p.poly(
        0x754e4d,
        &[(42, 38), (55, 34), (54, 40), (49, 47), (48, 42)],
    );
    p.poly(
        0x9b6a54,
        &[(37, 31), (40, 35), (42, 46), (34, 46), (38, 43)],
    );
    p.line(37, 35, 34, 44, 0xffe2b4);
    p.line(34, 45, 38, 46, 0x644044);
    for x in [29, 48] {
        p.poly(
            0x734643,
            &[(x - 7, 32), (x + 6, 32), (x + 3, 39), (x - 2, 39)],
        );
        p.oval(x, 35, 5, 2, 0x321b29);
        p.line(x - 4, 35, x + 4, 35, 0xc6aa90);
        p.rect(x - 2, 34, 3, 3, HAIR);
        p.dot(x - 1, 34, SILVER);
    }
    p.poly(HAIR, &[(22, 29), (28, 29), (36, 34), (29, 32), (23, 32)]);
    p.poly(HAIR, &[(40, 34), (48, 29), (55, 29), (53, 31), (45, 33)]);
    p.line(51, 26, 48, 34, 0xe2ae8d);
    p.line(51, 25, 53, 24, 0x8b6054);
    p.line(31, 50, 37, 49, 0x693540);
    p.line(37, 49, 43, 50, 0x401b2c);
    p.line(43, 50, 47, 48, 0x401b2c);
    p.line(34, 52, 40, 52, 0xa46659);
    p.line(35, 56, 39, 57, 0xffdeb4);
    // Swept hair, the silver at the temple splits a dark silhouette.
    p.poly(
        HAIR,
        &[
            (17, 35),
            (13, 20),
            (16, 14),
            (12, 12),
            (26, 9),
            (22, 5),
            (44, 6),
            (59, 12),
            (65, 22),
            (59, 36),
            (54, 24),
            (45, 18),
            (35, 26),
            (28, 19),
            (21, 25),
            (21, 37),
        ],
    );
    p.poly(
        0x45404a,
        &[
            (15, 17),
            (24, 11),
            (19, 10),
            (33, 8),
            (45, 9),
            (49, 13),
            (36, 20),
            (28, 15),
            (23, 20),
        ],
    );
    p.poly(
        0x77706a,
        &[(43, 16), (49, 11), (57, 15), (48, 15), (36, 23)],
    );
    p.line(20, 15, 32, 12, 0x9c8372);
    p.line(23, 12, 30, 10, 0xdca575);
    p.line(37, 21, 48, 13, 0xe5ceb3);
    p.line(48, 13, 55, 15, 0xb1a59a);
    p.line(54, 20, 59, 27, 0x605966);
    p.line(17, 23, 19, 31, 0x696067);
    if painted {
        for y in 0..87 {
            for x in 0..80 {
                let grain = hash(x, y) % 9 - 5;
                let film = mix(p.get(x, y), 0xae6b32, 0.18);
                p.dot(x, y, shade(film, grain));
            }
        }
        frame(&mut p, 1, 1, 78, 85, BRASS);
    }
    p
}

pub fn portrait(luz: bool, clear: bool, blink: bool) -> Plate {
    let mut p = if clear {
        Plate::new(80, 87, 0)
    } else {
        ground(if luz { 0x90342e } else { 0x2d5159 })
    };
    let skin = if luz { 0xc07445 } else { 0xaa5533 };
    let shadow = if luz { 0x683039 } else { 0x79372c };
    let cloth = if luz { 0x672937 } else { 0x1c3447 };
    p.poly(
        VOID,
        &[(0, 87), (4, 72), (31, 61), (50, 58), (77, 71), (80, 87)],
    );
    p.poly(
        cloth,
        &[(2, 87), (6, 73), (30, 62), (49, 61), (75, 72), (78, 87)],
    );
    p.poly(
        shadow,
        &[
            (27, 44),
            (54, 46),
            (51, 63),
            (60, 70),
            (35, 80),
            (21, 67),
            (31, 62),
        ],
    );
    if luz {
        p.poly(
            0x932f30,
            &[(5, 75), (21, 66), (31, 82), (13, 79), (9, 87), (2, 87)],
        );
        p.poly(
            0x481f2b,
            &[
                (16, 65),
                (29, 61),
                (34, 69),
                (44, 71),
                (57, 64),
                (64, 68),
                (56, 71),
                (41, 74),
                (23, 70),
            ],
        );
        p.line(26, 69, 38, 74, 0xe56f40);
        p.line(40, 74, 54, 70, 0xb8423c);
        p.line(5, 74, 18, 68, 0xf18a43);
        p.line(64, 67, 73, 72, 0xc66241);
        p.poly(0xb87e5e, &[(13, 70), (20, 66), (26, 87), (19, 87)]);
        p.poly(0xb87e5e, &[(58, 65), (66, 69), (59, 87), (51, 87)]);
        p.line(14, 71, 20, 85, 0xe3ab69);
        p.line(59, 69, 55, 79, 0xe09a60);
        p.rect(22, 80, 34, 7, 0x3a4349);
        p.rect(23, 80, 32, 1, 0x899387);
        for x in [21, 55] {
            p.oval(x, 82, 2, 2, BRASS);
        }
    } else {
        p.oval(20, 62, 10, 15, 0x1b2535);
        p.poly(
            0x994426,
            &[
                (16, 61),
                (34, 69),
                (58, 58),
                (66, 63),
                (53, 78),
                (54, 87),
                (36, 87),
                (28, 80),
            ],
        );
        p.poly(
            0xf5a437,
            &[
                (17, 61),
                (37, 68),
                (60, 58),
                (66, 61),
                (56, 69),
                (34, 76),
                (21, 70),
            ],
        );
        p.line(17, 61, 34, 68, BONE);
        p.line(37, 69, 60, 58, 0xffd36b);
        // Folds in the saffron scarf, turned collar and rain on the seam.
        p.poly(
            0xcd6422,
            &[(60, 61), (52, 75), (50, 87), (39, 87), (33, 78), (39, 79)],
        );
        p.line(21, 70, 35, 76, 0x6b3026);
        p.line(37, 75, 54, 69, 0xfbd472);
        p.line(39, 83, 51, 76, 0xea8a28);
        p.poly(
            0x274a5b,
            &[(3, 87), (6, 73), (20, 65), (27, 78), (15, 78), (10, 87)],
        );
        p.poly(
            0x324e5d,
            &[(11, 72), (19, 61), (40, 87), (25, 87), (16, 78), (23, 76)],
        );
        p.poly(0x487382, &[(13, 70), (19, 63), (28, 77), (21, 72)]);
        p.poly(
            0x182435,
            &[(65, 61), (72, 71), (65, 77), (70, 80), (60, 87), (50, 87)],
        );
        p.line(68, 64, 51, 86, 0x457382);
        p.line(14, 71, 22, 76, 0x1a2939);
        p.line(18, 63, 36, 85, 0x7b9991);
        p.line(6, 73, 15, 68, 0x7c9f9f);
        p.oval(26, 80, 2, 2, 0x3f2f32);
        p.rect(25, 79, 3, 2, GOLD);
        p.dot(25, 79, BONE);
        for (x, y) in [(10, 75), (15, 73), (8, 80), (66, 71), (70, 74)] {
            p.line(x, y, x - 1, y + 2, 0x628c97);
            p.dot(x - 1, y + 3, 0xa5ced1);
        }
    }
    p.oval(37, 32, 24, 26, HAIR);
    if luz {
        for i in 0..26 {
            let a = i as f32 * TAU / 26.;
            let x = 38 + ((25. + (hash(i, 16) % 6) as f32) * a.cos()) as i32;
            let y = 32 + ((20. + (hash(i, 12) % 5) as f32) * a.sin()) as i32;
            p.oval(x, y, 9, 10, HAIR);
            p.oval(
                x - 2,
                y - 3,
                6,
                7,
                if i % 2 == 0 { 0x42202c } else { 0x321e29 },
            );
            p.line(x - 4, y - 8, x, y - 9, 0x945347);
            if i % 3 == 0 || x < 22 {
                p.line(x - 7, y - 4, x - 4, y - 7, 0x9f4a39);
                p.line(x - 7, y - 2, x - 5, y + 2, 0x74343a);
                p.oval(x - 1, y - 2, 4, 4, 0x271929);
                p.line(x - 4, y - 4, x - 1, y - 6, 0xba5943);
            }
        }
    } else {
        p.oval(16, 26, 15, 14, HAIR);
        p.oval(15, 26, 12, 12, 0x252132);
        p.oval(15, 27, 10, 9, 0x141523);
        p.line(2, 26, 6, 18, 0x865749);
        p.line(6, 18, 13, 14, 0xffbe66);
        p.line(5, 24, 11, 19, 0x524053);
        p.line(6, 26, 9, 33, 0x302b41);
        p.line(10, 34, 15, 35, 0x484155);
        p.line(10, 17, 17, 13, 0xf3a647);
        p.line(11, 18, 18, 14, 0x9f5537);
        p.line(13, 16, 15, 15, BONE);
    }
    p.oval(21, 40, 5, 7, shadow);
    p.oval(58, 39, 4, 7, shadow);
    p.poly(
        0x3e2130,
        &[
            (19, 18),
            (48, 10),
            (59, 23),
            (58, 47),
            (51, 58),
            (41, 64),
            (31, 60),
            (21, 48),
        ],
    );
    p.poly(
        skin,
        &[
            (21, 25),
            (47, 14),
            (57, 25),
            (56, 47),
            (50, 56),
            (42, 62),
            (34, 60),
            (23, 47),
        ],
    );
    p.poly(
        shadow,
        &[
            (22, 31),
            (29, 38),
            (27, 46),
            (35, 58),
            (42, 61),
            (33, 60),
            (23, 49),
        ],
    );
    p.poly(
        0xe18853,
        &[(39, 28), (51, 23), (55, 28), (50, 30), (47, 34)],
    );
    p.poly(
        0xcc764b,
        &[(48, 42), (56, 40), (54, 47), (48, 49), (45, 46)],
    );
    if luz {
        // Luz has a rounder jaw, a fuller lower lip and a scattering of freckles.
        p.poly(
            0xd88955,
            &[
                (30, 45),
                (35, 50),
                (42, 51),
                (52, 48),
                (54, 52),
                (49, 58),
                (43, 61),
                (35, 57),
            ],
        );
        p.oval(43, 45, 6, 3, 0xdc8b57);
        p.line(39, 46, 44, 47, 0x9e513d);
        p.line(45, 47, 48, 46, 0x683039);
        p.line(46, 41, 48, 44, 0xffbc76);
        for (x, y) in [
            (31, 46),
            (35, 47),
            (34, 45),
            (38, 46),
            (50, 45),
            (52, 46),
            (49, 47),
        ] {
            p.dot(x, y, 0x833832);
        }
        p.poly(
            0x8c3540,
            &[
                (36, 52),
                (40, 50),
                (43, 51),
                (45, 50),
                (49, 52),
                (44, 56),
                (40, 55),
            ],
        );
        p.line(36, 52, 48, 52, 0x541e32);
        p.line(40, 54, 45, 54, 0xea8563);
    } else {
        p.poly(
            0x753228,
            &[(43, 33), (45, 42), (48, 45), (41, 46), (43, 42)],
        );
        p.line(45, 36, 48, 44, 0xf4a567);
        p.line(41, 45, 46, 46, 0x5e2530);
        p.line(34, 41, 39, 41, 0x843d33);
        p.poly(0xca7042, &[(29, 43), (40, 43), (33, 48), (31, 47)]);
        p.line(29, 42, 34, 43, 0xf09351);
        p.line(50, 42, 55, 41, 0xffad61);
        p.line(53, 40, 56, 37, 0x6a2827);
        p.poly(
            0x7c2932,
            &[
                (36, 52),
                (41, 50),
                (42, 51),
                (45, 50),
                (49, 52),
                (44, 55),
                (40, 54),
            ],
        );
        p.line(37, 52, 48, 52, 0x3d1929);
        p.line(40, 54, 45, 54, 0xde765c);
    }
    for x in [34, 51] {
        let d = if x == 34 { 1 } else { -1 };
        let brow = if luz { 30 } else { 33 };
        p.line(x - 6 * d, 32, x - 3 * d, 30, HAIR);
        p.line(x - 3 * d, 30, x + 5 * d, brow, HAIR);
        p.line(x - 3 * d, 31, x + 5 * d, brow + 1, HAIR);
        if blink {
            p.line(x - 4, 38, x, 39, HAIR);
            p.line(x, 39, x + 4, 38, HAIR);
        } else {
            p.poly(
                0x451e29,
                &[
                    (x - 6 * d, 35),
                    (x + 2 * d, 35),
                    (x + 5 * d, 38),
                    (x + 3 * d, 40),
                    (x - 3 * d, 40),
                ],
            );
            p.rect(x - 4, 37, 8, 3, 0xf3c592);
            p.rect(x, 36, 3, 4, HAIR);
            p.line(x - 5 * d, 36, x + 2 * d, 36, HAIR);
            p.line(x - 5 * d, 37, x - 7 * d, 35, 0x462132);
            p.dot(x, 37, 0xfff7d1);
        }
        if luz {
            frame(&mut p, x - 7, 34, 15, 11, 0x261b2b);
            p.line(x - 6, 35, x + 5, 35, 0xd19064);
            p.line(x - 6, 40, x - 4, 37, BONE);
        }
    }
    if luz {
        p.rect(40, 36, 6, 2, 0x2c1a27);
    }

    p.line(39, 58, 44, 59, 0xed9e61);
    if luz {
        p.oval(20, 45, 2, 2, 0xa75636);
        p.oval(20, 44, 1, 1, 0xffdeb5);
    } else {
        p.oval(20, 46, 3, 5, GOLD);
        p.oval(20, 46, 2, 4, UMBER);
        p.line(18, 43, 19, 42, SILVER);
    }
    p.poly(
        HAIR,
        &[
            (16, 19),
            (29, 8),
            (48, 9),
            (58, 16),
            (62, 27),
            (51, 22),
            (46, 18),
            (31, 28),
            (24, 29),
            (24, 40),
            (17, 33),
        ],
    );
    p.poly(
        0x392837,
        &[(15, 19), (29, 11), (47, 12), (37, 18), (24, 22), (19, 31)],
    );
    p.line(24, 22, 40, 13, 0x7f4744);
    p.line(33, 15, 42, 11, 0xbe7250);
    if luz {
        p.poly(
            0xb12b2c,
            &[
                (12, 24),
                (21, 10),
                (42, 6),
                (57, 10),
                (65, 22),
                (49, 14),
                (24, 17),
            ],
        );
        p.line(13, 22, 24, 11, 0xe88747);
        p.line(24, 11, 42, 7, 0xffb16c);
        for x in [22, 33, 44, 55] {
            p.rect(x, 12, 2, 2, BONE);
        }
        p.line(16, 30, 18, 25, 0x954037);
        p.line(17, 24, 21, 21, 0xea8251);
        p.line(60, 32, 62, 40, 0x81332e);
    } else {
        p.poly(
            0x181727,
            &[
                (13, 15),
                (23, 8),
                (30, 5),
                (40, 5),
                (52, 9),
                (42, 10),
                (27, 16),
                (18, 28),
            ],
        );
        p.poly(
            0x343041,
            &[
                (14, 16),
                (27, 8),
                (39, 6),
                (28, 13),
                (25, 16),
                (32, 12),
                (21, 23),
            ],
        );
        p.line(16, 15, 26, 8, 0x855649);
        p.line(26, 8, 40, 5, 0xcf8053);
        p.line(28, 12, 34, 9, 0x6e5760);
        p.line(20, 26, 23, 20, 0x966755);
        p.line(34, 23, 45, 15, 0x714340);
        p.line(43, 14, 48, 12, 0xa76b54);
        p.line(48, 13, 57, 21, 0x71505a);
        p.line(49, 18, 57, 28, 0x281925);
        p.line(55, 26, 56, 31, 0x462535);
        p.line(53, 56, 56, 51, 0xe99758);
    }
    p
}

/// The shoulders rise a pixel as the character breathes. Never scale the
/// legs or move the world-space anchor to animate a standing interview.
pub fn bust(p: &mut Plate, drawing: &Plate, rise: i32) {
    for y in 0..70 {
        for x in 0..64 {
            let c = drawing.get(x * 5 / 4, y * 5 / 4);
            if c != 0 {
                p.dot(x + 18, y + rise, c);
            }
        }
    }
}

pub fn luz(blink: bool, breath: i32) -> Plate {
    let mut p = Plate::new(100, 164, 0);
    // Cuffed denim and low oxblood shoes.
    for d in [-1, 1] {
        let x = 49 + 13 * d;
        p.poly(
            VOID,
            &[
                (x - 10, 104),
                (x + 11, 103),
                (x + 9, 133),
                (x + 6, 154),
                (x - 6, 155),
                (x - 10, 135),
            ],
        );
        p.poly(
            0x273345,
            &[
                (x - 8, 111),
                (x + 6, 112),
                (x + 4, 130),
                (x + 1, 149),
                (x - 5, 151),
            ],
        );
        p.line(x - 7, 125, x - 5, 142, 0x45616a);
        p.line(x - 3, 141, x + 5, 138, 0x303d50);
        p.rect(x - 7, 143, 14, 5, 0x354d5e);
        p.line(x - 5, 144, x + 2, 144, 0x739093);
        p.poly(
            VOID,
            &[
                (x - 7 * d, 149),
                (x + 6 * d, 149),
                (x + 13 * d, 154),
                (x + 13 * d, 161),
                (x - 8 * d, 162),
            ],
        );
        p.poly(
            0x5e3940,
            &[
                (x - 6 * d, 151),
                (x + 4 * d, 151),
                (x + 11 * d, 156),
                (x + 11 * d, 158),
                (x - 6 * d, 158),
            ],
        );
        p.line(x + 2 * d, 152, x + 9 * d, 155, 0xbd7756);
        p.line(x - 3, 153, x + 3, 153, 0xdfb48e);
        p.line(x - 5 * d, 159, x + 10 * d, 159, 0xab805f);
    }
    p.poly(
        VOID,
        &[
            (13, 73),
            (18, 57),
            (33, 50),
            (66, 48),
            (81, 56),
            (89, 82),
            (85, 98),
            (79, 110),
            (72, 108),
            (71, 91),
            (77, 128),
            (24, 130),
            (29, 92),
            (24, 108),
            (14, 104),
            (10, 88),
        ],
    );
    p.poly(
        0x572532,
        &[
            (15, 75),
            (20, 58),
            (74, 56),
            (79, 59),
            (87, 81),
            (83, 94),
            (75, 99),
            (68, 83),
            (72, 115),
            (29, 116),
            (27, 88),
            (19, 103),
            (13, 90),
        ],
    );
    p.poly(
        0x913336,
        &[(14, 84), (20, 62), (31, 56), (26, 84), (24, 94), (16, 93)],
    );
    p.line(18, 69, 15, 80, 0xea7050);
    p.line(19, 77, 25, 80, 0x5e1f30);
    p.line(73, 71, 80, 80, 0x3f2031);
    p.line(78, 61, 84, 80, 0xa33d35);
    p.line(75, 81, 81, 76, 0x913238);
    bust(&mut p, &portrait(true, true, blink), breath);
    // Sub-pixel details like a spectacle rim should survive minification.
    for x in [45, 59] {
        let y = 31 + breath;
        p.rect(x - 6, y - 4, 13, 10, 0x261726);
        p.rect(x - 5, y - 2, 11, 7, 0xc67545);
        p.line(x - 5, y - 3, x + 5, y - 3, 0x9d5944);
        p.line(x - 5, y + 2, x - 3, y - 1, 0xffdc9a);
        if !blink {
            p.rect(x - 3, y - 1, 8, 3, 0xffd194);
            p.rect(x, y - 1, 3, 3, HAIR);
            p.line(x - 3, y - 2, x + 3, y - 2, HAIR);
            p.dot(x, y - 1, SILVER);
        } else {
            p.line(x - 3, y, x + 3, y + 1, HAIR);
        }
    }
    p.rect(51, 29 + breath, 3, 2, HAIR);
    // Indigo apron with leather fastenings and the pencil and test
    // strips that she uses at the enlarger.
    let top = 64 + breath;
    p.poly(
        VOID,
        &[
            (32, top),
            (65, top),
            (71, 89),
            (78, 127),
            (68, 130),
            (24, 130),
            (30, 90),
        ],
    );
    p.poly(
        0x2b3643,
        &[
            (34, top + 2),
            (63, top + 1),
            (69, 89),
            (76, 125),
            (66, 128),
            (26, 128),
            (32, 90),
        ],
    );
    p.poly(
        0x425762,
        &[
            (35, top + 2),
            (58, top + 2),
            (61, 84),
            (67, 124),
            (51, 126),
            (44, 114),
            (39, 125),
            (28, 124),
            (34, 93),
        ],
    );
    p.poly(0x243441, &[(37, 76), (39, 105), (30, 123), (34, 98)]);
    p.line(34, top + 2, 63, top + 2, 0x809894);
    p.line(34, top + 3, 30, 111, 0x60727a);
    p.line(65, 95, 73, 123, 0x455563);
    p.line(29, 123, 66, 125, 0xa78360);
    for x in [35, 62] {
        p.rect(x - 2, top - 1, 5, 7, 0x855745);
        p.oval(x, top + 4, 2, 2, 0x845133);
        p.rect(x - 1, top + 3, 3, 2, GOLD);
        p.dot(x - 1, top + 2, BONE);
    }
    p.poly(
        0x171d2c,
        &[(34, 88), (62, 88), (62, 105), (41, 109), (35, 106)],
    );
    p.poly(
        0x32414f,
        &[(35, 89), (61, 89), (60, 104), (42, 107), (36, 105)],
    );
    p.rect(35, 89, 26, 2, 0xbb7950);
    p.line(37, 104, 42, 106, 0x98634c);
    p.line(42, 106, 59, 103, 0x9e734c);
    p.rect(53, 82, 2, 8, 0xefa543);
    p.line(53, 82, 54, 80, BONE);
    p.poly(0xf0d6ad, &[(38, 81), (47, 79), (49, 89), (40, 89)]);
    p.poly(0x283541, &[(40, 82), (46, 81), (47, 86), (41, 87)]);
    p.dot(44, 83, 0xdbc59e);
    p.line(41, 86, 44, 84, 0xb89978);
    for (x, y) in [
        (33, 114),
        (37, 110),
        (40, 118),
        (63, 112),
        (54, 99),
        (56, 95),
        (52, 77),
    ] {
        p.oval(x, y, 1, 1, 0x757474);
        p.dot(x + 2, y - 2, 0xad9685);
    }
    // Rolled sleeves and rosy light from the two safelights.
    for (x, d) in [(19, -1), (80, 1)] {
        p.poly(
            0x421e2a,
            &[
                (x - 8 * d, 86),
                (x + 8 * d, 88),
                (x + 7 * d, 106),
                (x + 2 * d, 111),
                (x - 6 * d, 110),
                (x - 10 * d, 100),
            ],
        );
        p.poly(
            0x874035,
            &[
                (x - 6 * d, 90),
                (x + 5 * d, 90),
                (x + 6 * d, 103),
                (x + 3 * d, 109),
                (x - 4 * d, 107),
                (x - 8 * d, 101),
            ],
        );
        p.poly(
            0xc46d49,
            &[
                (x - 4, 91),
                (x + 1, 91),
                (x + 3, 105),
                (x, 108),
                (x - 5, 104),
            ],
        );
        for off in [-2, 1, 4] {
            p.line(x + off, 101, x + off - 1, 108 - off / 2, 0x763335);
        }
        p.line(x - 6 * d, 96, x - 8 * d, 103, 0xff9f65);
        p.rect(x - 8, 84, 16, 9, 0x582635);
        p.rect(x - 8, 85, 15, 6, 0xa13f3d);
        p.line(x - 6, 86, x + 6, 87, 0xe96b45);
        p.line(x - 5, 88, x + 4, 89, 0x792835);
        p.line(x - 6, 93, x + 4, 93, 0xec8852);
    }
    p
}

// A closer view of the owner uses the face from the photographic plate,
// including the distinctive brow and streak of silver at his temple.
pub fn vale(blink: bool, rise: i32) -> Plate {
    let mut p = Plate::new(100, 164, 0);
    for d in [-1, 1] {
        let x = 50 + 12 * d;
        p.poly(
            VOID,
            &[
                (x - 11, 95),
                (x + 10, 96),
                (x + 8, 136),
                (x + 6, 155),
                (x - 8, 157),
            ],
        );
        p.poly(
            0x30283b,
            &[
                (x - 7, 106),
                (x + 4, 107),
                (x + 2, 126),
                (x - 3, 148),
                (x - 4, 123),
            ],
        );
        p.line(x - 6, 121, x + 5, 118, 0x584457);
        p.line(x - 4, 122, x, 143, 0x51445b);
        p.poly(
            VOID,
            &[
                (x - 7, 149),
                (x + 6, 150),
                (x + d * 14, 157),
                (x + d * 14, 162),
                (x - d * 8, 162),
                (x - d * 8, 155),
            ],
        );
        p.rect(x - 7 + d * 2, 155, 16, 4, 0x45343a);
        p.line(x + 3 * d, 153, x + 10 * d, 157, 0x966559);
        p.line(x - 4, 152, x + 4, 152, 0x705454);
    }
    p.poly(
        VOID,
        &[
            (18, 57),
            (50, 43),
            (82, 58),
            (84, 84),
            (76, 91),
            (86, 129),
            (55, 116),
            (50, 96),
            (44, 117),
            (16, 128),
            (23, 85),
        ],
    );
    p.poly(
        0x302334,
        &[
            (26, 62),
            (68, 62),
            (76, 115),
            (55, 106),
            (49, 93),
            (43, 109),
            (19, 123),
        ],
    );
    p.poly(
        0x1b192b,
        &[(51, 74), (72, 68), (66, 91), (77, 119), (52, 110)],
    );
    p.poly(0x482533, &[(30, 105), (42, 100), (40, 109), (24, 119)]);
    p.line(45, 71, 46, 99, 0x755054);
    p.line(49, 86, 57, 110, 0x704751);
    p.line(25, 117, 39, 112, 0xab6555);
    p.line(54, 111, 76, 118, 0x91534b);
    p.poly(
        0x584153,
        &[(32, 59), (50, 73), (67, 61), (53, 81), (41, 93)],
    );
    p.poly(VELVET, &[(42, 60), (56, 66), (50, 81)]);
    for y in [85, 93, 101] {
        p.oval(44, y, 2, 2, 0x694535);
        p.rect(43, y - 1, 2, 2, 0xf7bb64);
    }
    for d in [-1, 1] {
        let x = 50 + 30 * d;
        p.poly(
            VOID,
            &[
                (x, 55),
                (x + 6 * d, 59),
                (x + 13 * d, 86),
                (x + 9 * d, 112),
                (x - 7 * d, 107),
                (x - 5 * d, 89),
                (x - 9 * d, 61),
            ],
        );
        p.poly(
            0x302638,
            &[
                (x, 57),
                (x + 5 * d, 61),
                (x + 10 * d, 88),
                (x + 6 * d, 107),
                (x - 6 * d, 104),
                (x - 2 * d, 85),
                (x - 7 * d, 64),
            ],
        );
        p.line(x, 57, x + 5 * d, 62, 0xa26960);
        p.line(x + 5 * d, 62, x + 10 * d, 84, 0x66434a);
        p.line(x + 6 * d, 94, x - 3 * d, 92, 0x62515c);
        p.line(x - 3 * d, 85, x + 5 * d, 83, 0x4d3548);
        p.line(x + 6 * d, 105, x - 5 * d, 103, 0xc69f7c);
        p.line(x + 6 * d, 106, x - 5 * d, 104, 0xf4d4a7);
        p.oval(x + 2 * d, 113, 7, 9, VOID);
        p.oval(x + 2 * d, 113, 5, 7, 0x8e665d);
        p.oval(x, 112, 4, 5, PALE);
        for i in 0..3 {
            p.line(x + i * 3 - 2, 113, x + i * 3 - 3, 118 - i, 0x9d7162);
        }
        p.line(x + d * 4, 107, x + d * 6, 115, 0xf8c89d);
    }
    bust(&mut p, &adrian(true, blink), rise);
    if !blink {
        for x in [41, 57] {
            p.rect(x - 4, 28 + rise, 8, 2, 0xf7d8b0);
            p.rect(x - 2, 27 + rise, 3, 4, HAIR);
            p.line(x - 4, 27 + rise, x + 3, 27 + rise, 0x321b29);
            p.dot(x - 2, 28 + rise, SILVER);
        }
    }
    p.line(37, 63 + rise, 47, 82, 0x62424e);
    p
}

pub const WING: i32 = 240;
pub const HEIGHT: i32 = 192;
fn bat(p: &mut Plate, x: i32, y: i32, beat: i32, col: Ink) {
    p.oval(x, y, 2, 3, col);
    for d in [-1, 1] {
        p.poly(
            col,
            &[
                (x, y),
                (x + d * 5, y - 4 + beat),
                (x + d * 12, y - 5 + beat),
                (x + d * 8, y + 1 + beat),
                (x + d * 5, y + beat),
                (x + d * 3, y + 3),
            ],
        );
        p.dot(x + d, y - 1, 0xff7558);
    }
}
fn claw(p: &mut Plate, x: i32, y: i32, d: i32, reach: i32) {
    let elbow = x + d * 23;
    let hand = x + d * (16 + reach);
    let down = y + 22 - reach / 2;
    p.poly(
        0x151220,
        &[
            (x - d * 6, y - 12),
            (x + d * 5, y - 10),
            (elbow, y + 12),
            (hand + d * 7, down + 8),
            (hand - d * 7, down + 13),
            (x + d * 5, y + 9),
        ],
    );
    p.poly(
        0x452139,
        &[
            (x, y - 7),
            (x + d * 4, y - 7),
            (elbow - d * 3, y + 12),
            (hand, down + 6),
            (x + d * 9, y + 6),
        ],
    );
    p.line(x + d * 4, y - 7, elbow - d * 3, y + 12, 0xb43039);
    p.oval(hand, down + 12, 7, 8, 0x40202d);
    p.oval(hand, down + 11, 6, 6, 0xb49391);
    for i in 0..4 {
        let a = hand + d * (i * 4 - 6);
        let b = down + 16 + (i % 3) * 2;
        p.line(a, down + 10, a + d * 4, b, 0x723d48);
        p.line(a + 1, down + 10, a + d * 4 + 1, b, 0xf2cfb3);
        p.line(a + d * 4 + 1, b, a + d * 2, b + 7, 0xe09278);
        p.dot(a + d * 2, b + 7, SILVER);
    }
}
fn beast_head(p: &mut Plate, x: i32, y: i32, hungry: bool) {
    let mut face = Plate::new(64, 62, 0);
    for d in [-1, 1] {
        face.poly(
            HAIR,
            &[
                (32 + d * 11, 18),
                (32 + d * 31, 11),
                (32 + d * 25, 33),
                (32 + d * 13, 42),
            ],
        );
        face.poly(
            0x8a5252,
            &[(32 + d * 13, 21), (32 + d * 28, 15), (32 + d * 19, 34)],
        );
        face.line(32 + d * 16, 27, 32 + d * 26, 17, 0xc69986);
    }
    face.poly(
        HAIR,
        &[
            (11, 11),
            (35, 3),
            (53, 10),
            (51, 37),
            (39, 56),
            (26, 56),
            (14, 40),
        ],
    );
    face.poly(
        0x97696e,
        &[
            (14, 17),
            (33, 9),
            (50, 16),
            (49, 36),
            (38, 53),
            (27, 53),
            (17, 38),
        ],
    );
    face.poly(
        0xd5b5a0,
        &[
            (14, 17),
            (35, 15),
            (32, 28),
            (37, 36),
            (32, 51),
            (28, 51),
            (17, 37),
        ],
    );
    face.poly(PALE, &[(16, 16), (31, 21), (28, 28), (18, 27)]);
    face.poly(
        0x72414c,
        &[(35, 28), (44, 19), (47, 32), (40, 46), (37, 36)],
    );
    face.poly(0x432232, &[(33, 32), (29, 38), (36, 38)]);
    for a in [23, 41] {
        face.oval(a, 29, 8, 5, 0x40162b);
        face.oval(a, 29, 6, 3, 0xc72d32);
        face.rect(a - 5, 28, 10, 2, 0xff8a42);
        face.rect(a - 1, 27, 2, 5, 0xfff3b9);
        face.line(a - 3, 34, a - 1, 36, 0x9d4553);
    }
    face.poly(HAIR, &[(12, 20), (19, 20), (31, 26), (29, 28), (15, 24)]);
    face.poly(HAIR, &[(33, 26), (49, 19), (51, 22), (36, 28)]);
    face.line(44, 15, 40, 26, PALE);
    face.poly(
        0x3e101e,
        &[(21, 38), (32, 41), (44, 37), (39, 47), (31, 51), (26, 47)],
    );
    face.poly(0xad1720, &[(25, 45), (32, 44), (39, 45), (32, 50)]);
    for a in [24, 37] {
        face.poly(
            0xfff1ca,
            &[(a, 40), (a + 4, 40), (a + 2, if hungry { 51 } else { 48 })],
        );
    }
    for a in 0..3 {
        face.rect(28 + a * 3, 41, 2, 2, PALE);
    }
    face.poly(
        0x171221,
        &[
            (13, 28),
            (6, 11),
            (14, 16),
            (10, 3),
            (26, 8),
            (23, 2),
            (40, 5),
            (52, 13),
            (54, 8),
            (51, 22),
            (44, 16),
            (34, 14),
            (29, 21),
            (20, 13),
            (16, 20),
        ],
    );
    face.poly(
        0x524054,
        &[
            (12, 8),
            (23, 11),
            (31, 17),
            (28, 6),
            (43, 9),
            (36, 10),
            (29, 18),
            (19, 11),
        ],
    );
    face.line(30, 17, 39, 8, SILVER);
    face.line(39, 8, 48, 12, 0xbfb2a3);
    stamp(p, &face, x - 32, y);
}

pub fn vampire(g: &Game) -> Plate {
    use Phase::*;
    use agency_camera_study::lens::smooth;
    let b = g.boss.unwrap();
    let mut p = Plate::new(WING, HEIGHT, 0);
    let t = g.clock;
    let q = b.fraction();
    let pulse = (t * 6.7).sin();
    let attack = matches!(b.phase, Mark | Rush | Seal | Burst);
    let spread = match b.phase {
        Reveal => smooth((q - 0.36) / 0.49),
        Mark | Seal => 0.33 + q * 0.67,
        Rush | Burst => 1.,
        Recover => 0.16 + 0.11 * q,
        Ash => 1. - q,
        _ => 0.42 + pulse * 0.13,
    };
    let cx = WING / 2;
    let bob = (pulse * 2.4) as i32 + if b.phase == Recover { 6 } else { 0 };
    let cloth = if b.enraged { 0xb22836 } else { 0x782337 };
    let hot = if b.enraged { 0xff6249 } else { 0xc33939 };
    for d in [-1, 1] {
        // Jointed cape. Raise the outer knuckle and fan each trailing fold
        // independently while the shoulders stay attached to the torso.
        let x = cx + d * 24;
        let knuckle = cx + d * (42 + (spread * 59.) as i32);
        let tip = 69 + bob - (spread * 54.) as i32;
        p.poly(
            0x130e1e,
            &[
                (cx, 48 + bob),
                (x, 41 + bob),
                (knuckle, tip),
                (knuckle + d * 13, tip - 11),
                (knuckle, tip + 24),
                (knuckle + d * 11, tip + 66),
                (knuckle - d * 12, tip + 54),
                (knuckle - d * 3, 133),
                (x + d * 19, 117),
                (x + d * 26, 160),
                (x, 147),
                (cx + d * 15, 180),
                (cx, 164),
            ],
        );
        p.poly(
            0x371327,
            &[
                (cx, 68 + bob),
                (knuckle, tip + 5),
                (knuckle - d * 14, tip + 39),
                (knuckle - d * 3, 116),
                (x + d * 5, 114),
                (x + d * 12, 154),
                (cx, 147),
            ],
        );
        for (a, z) in [
            (knuckle + d * 5, tip + 55),
            (knuckle - d * 6, 124),
            (x + d * 12, 145),
        ] {
            p.poly(
                cloth,
                &[
                    (cx + d * 7, 58 + bob),
                    (knuckle - d * 4, tip + 7),
                    (a - d * 19, z - 11),
                    (a, z),
                ],
            );
            p.line(knuckle - d * 3, tip + 7, a, z, 0x231329);
        }
        p.line(cx + d * 27, 44 + bob, knuckle + d * 10, tip - 9, hot);
        p.line(x, 47 + bob, knuckle, tip + 4, 0xe15c4a);
        p.line(knuckle, tip + 2, knuckle + d * 11, tip - 10, SILVER);
        let foot = cx + d * 16;
        let y = 183 - (d as f32 * (g.foe.step * 3.).sin() * 7.).max(0.) as i32;
        p.poly(
            VOID,
            &[
                (cx, 100),
                (x, 106),
                (foot + d * 8, 144),
                (foot + d * 6, y - 10),
                (foot + d * 12, y),
                (foot - d * 5, y),
                (cx, 146),
            ],
        );
        p.line(foot, 131, foot + d * 4, y - 11, 0x50415a);
        p.line(foot + d * 4, y - 8, foot + d * 11, y - 3, 0xb0584e);
    }
    let y = 55 + bob;
    p.poly(
        0x141120,
        &[
            (cx - 38, y + 6),
            (cx - 18, y - 9),
            (cx + 22, y - 8),
            (cx + 40, y + 9),
            (cx + 21, y + 46),
            (cx + 36, y + 101),
            (cx + 4, y + 70),
            (cx, y + 56),
            (cx - 23, y + 100),
            (cx - 27, y + 53),
        ],
    );
    p.poly(
        0x34273d,
        &[
            (cx - 34, y + 9),
            (cx - 12, y + 6),
            (cx + 5, y + 46),
            (cx - 22, y + 65),
        ],
    );
    p.poly(0x731c2e, &[(cx - 10, y), (cx + 14, y - 2), (cx, y + 47)]);
    p.poly(0xddac99, &[(cx - 9, y + 6), (cx + 10, y + 6), (cx, y + 25)]);
    for d in [-1, 1] {
        p.line(cx + d * 26, y + 4, cx, y + 48, 0x91635e);
        for i in 0..3 {
            p.rect(cx + d * 10, y + 43 + i * 9, 3, 3, BRASS);
        }
        claw(&mut p, cx + d * 26, y + 21, d, if attack { 21 } else { 3 });
    }
    if b.phase != Ash || b.elapsed < crate::effects::RELEASE {
        moth(&mut p, cx + 19, y + 17, SILVER);
    }
    beast_head(&mut p, cx, y - 40, attack);
    let mist = match b.phase {
        Scatter => (1. - (q * 2. - 1.).abs()).sqrt(),
        Reveal => 1. - smooth((q - 0.30) / 0.55),
        _ => 0.,
    };
    for y in 0..HEIGHT {
        for x in 0..WING {
            let c = p.get(x, y);
            if c == 0 {
                continue;
            }
            let k = hash(x / 2, y / 2);
            let breakup = 0.57 * (hash(x / 4, y / 4) % 101) as f32 / 100.
                + 0.43 * (hash(x, y) % 101) as f32 / 100.;
            let color = if mist > 1. - breakup {
                0
            } else if mist > 0. && k % 5 == 0 {
                mix(c, hot, (mist * 3.).min(0.79))
            } else if k % 13 == 0 {
                shade(c, 13)
            } else {
                c
            };
            p.dot(x, y, color);
        }
    }
    // Keep the man planted at the same height and position as the interview
    // sprite. His feet dissolve first, then the face gives way to the bats.
    if b.phase == Reveal && q < 0.48 {
        let human = vale(false, 0);
        let fade = smooth((q - 0.09) / 0.39);
        for j in 0..136 {
            for i in 0..83 {
                let c = human.get(i * human.w / 83, j * human.h / 136);
                let ash = j as f32 / 136. * 0.59 + 0.41 * (hash(i / 2, j / 2) % 101) as f32 / 100.;
                if c != 0 && ash + fade < 1. {
                    p.dot(cx - 41 + i, HEIGHT - 136 + j, mix(c, hot, fade * 0.61));
                }
            }
        }
    }
    if matches!(b.phase, Reveal | Scatter) {
        let mist = if b.phase == Reveal {
            mist * smooth((q - 0.09) / 0.24)
        } else {
            mist
        };
        for i in 0..14 {
            let a = t * 3. + i as f32 * 2.41;
            let r = (i * 13 % 61 + 39) as f32 * mist;
            let x = cx + (a.sin() * r) as i32;
            let y = 91 + (a.cos() * r * 0.9) as i32;
            if mist > 0.13 {
                bat(&mut p, x, y, (6. * (a * 6.).sin()) as i32, 0x100c18);
            }
        }
    }
    crate::effects::impact(&mut p, g.foe.hit, 0xffd69b);
    if b.phase == Ash {
        crate::effects::ash(&mut p, q, false);
    }
    if b.enraged && b.phase == Seal {
        for i in 0..134 {
            let x = hash(i, 8) % 184 + 27;
            let y = (hash(4, i) % 162) - (q * 95.) as i32;
            let drift = (q * 5. + i as f32).sin() * 11.;
            p.rect(
                x + drift as i32,
                y,
                2,
                2,
                if i % 5 == 1 { GOLD } else { hot },
            );
        }
    }
    p
}
