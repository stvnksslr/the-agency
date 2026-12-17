//! Character poses. All sprites have a ground contact, with the near agent
//! registered to the same head point used by the walk animation.
use crate::{
    art,
    game::{Game, Scene},
};
use agency_camera_study::ink::*;

// Nell keeps the lobby ledger tucked under her arm. Before the interview
// she is clutching her collar. Once she lets you in she holds the book
// with both hands. Her glasses and badge use the interview drawing.
pub fn nell(distressed: bool, blink: bool, breath: i32) -> Plate {
    let mut p = Plate::new(100, 164, 0);
    for (x, d) in [(36, -1), (60, 1)] {
        p.rect(x - 6, 104, 13, 50, VOID);
        p.rect(x - 4, 128, 8, 23, 0x573337);
        p.line(x - 4, 133, x - 3, 148, 0x924844);
        p.poly(
            VOID,
            &[
                (x - 7 * d, 149),
                (x + 6 * d, 149),
                (x + 13 * d, 156),
                (x + 13 * d, 162),
                (x - 8 * d, 162),
            ],
        );
        p.rect(x - 5 + d * 2, 154, 13, 5, 0x573036);
        p.line(x + 2 * d, 153, x + 10 * d, 157, 0x985244);
        p.line(x - 4, 155, x + 3, 154, 0xc18557);
    }
    // Split, belted ochre overcoat with a petrol blue collar.
    p.poly(
        VOID,
        &[
            (15, 65),
            (28, 51),
            (73, 51),
            (83, 64),
            (89, 90),
            (80, 103),
            (74, 104),
            (84, 138),
            (65, 142),
            (27, 142),
            (15, 135),
            (24, 103),
            (13, 98),
            (10, 89),
        ],
    );
    p.poly(
        0x75402c,
        &[
            (19, 62),
            (39, 56),
            (73, 58),
            (80, 71),
            (86, 90),
            (75, 98),
            (70, 94),
            (80, 136),
            (65, 139),
            (27, 138),
            (19, 134),
            (29, 93),
            (14, 89),
        ],
    );
    p.poly(
        0xb5672b,
        &[
            (21, 60),
            (55, 60),
            (63, 87),
            (69, 134),
            (57, 136),
            (49, 105),
            (42, 135),
            (23, 133),
            (31, 98),
            (25, 78),
        ],
    );
    p.poly(
        0xde8c34,
        &[
            (23, 65),
            (36, 60),
            (39, 93),
            (31, 128),
            (25, 131),
            (32, 96),
            (17, 81),
        ],
    );
    p.poly(
        0x7c3b27,
        &[(39, 68), (61, 67), (56, 84), (61, 129), (54, 104), (46, 89)],
    );
    p.poly(0x132d3e, &[(34, 53), (64, 53), (64, 66), (54, 83)]);
    p.line(41, 63, 54, 83, 0x528080);
    p.line(48, 91, 58, 134, 0xffb844);
    p.line(31, 104, 26, 128, 0xf5aa47);
    p.line(66, 103, 74, 131, 0x994829);
    p.line(26, 131, 58, 135, 0x85442a);
    for y in [78, 98, 112, 126] {
        let x = 56 + (y - 77) / 8;
        p.oval(x, y, 2, 2, 0x62302b);
        p.rect(x - 1, y - 2, 3, 3, 0xf3b950);
        p.dot(x - 1, y - 2, BONE);
    }
    crate::cast::bust(
        &mut p,
        &portrait(distressed, true, blink),
        breath + if distressed { 3 } else { 0 },
    );
    p.poly(
        0x70352a,
        &[(18, 67), (26, 80), (35, 84), (36, 96), (19, 94), (13, 87)],
    );
    p.poly(
        0xd6802b,
        &[(18, 68), (23, 67), (22, 79), (29, 85), (24, 92), (14, 88)],
    );
    p.line(19, 62, 15, 80, 0xffc861);
    p.line(15, 84, 21, 83, 0x83402b);
    // Cloth-bound register with a cord bookmark, gilt spine and lined leaves.
    p.poly(VOID, &[(26, 74), (61, 69), (66, 96), (30, 99)]);
    p.poly(0x203749, &[(28, 76), (60, 72), (63, 94), (31, 97)]);
    for j in 0..4 {
        p.line(
            28,
            76 + j,
            59,
            72 + j,
            if j == 1 { 0x976341 } else { 0xe1c086 },
        );
    }
    p.line(30, 80, 32, 95, 0x395a62);
    p.line(32, 80, 34, 95, 0x715738);
    p.line(61, 75, 63, 93, 0x5b8081);
    p.line(36, 92, 61, 90, 0x697668);
    p.line(43, 79, 45, 86, 0xb1382e);
    p.line(44, 79, 46, 85, 0xf0593c);
    p.line(45, 85, 47, 87, 0xf0593c);
    // Sleeve and hand curling around the lower corner.
    p.poly(
        0x44202a,
        &[(15, 92), (26, 86), (34, 83), (44, 87), (42, 96), (23, 97)],
    );
    p.poly(
        0xcf8140,
        &[(16, 90), (24, 86), (29, 87), (29, 94), (23, 95)],
    );
    p.poly(
        0xe7985a,
        &[(27, 86), (36, 82), (42, 84), (43, 89), (37, 94), (29, 94)],
    );
    for i in 0..3 {
        p.line(35, 84 + i * 3, 42 - i, 85 + i * 3, 0xffcc8b);
        p.line(35, 85 + i * 3, 42 - i, 86 + i * 3, 0xb96745);
    }
    p.line(30, 87, 35, 82, BONE);
    if distressed {
        // Fingers resting at the neck, just below the lower lip.
        p.poly(
            0x3e2129,
            &[(66, 55), (76, 59), (87, 83), (81, 93), (73, 93), (59, 65)],
        );
        p.poly(
            0x99512d,
            &[(64, 61), (74, 58), (85, 83), (80, 90), (73, 89)],
        );
        p.poly(0xda8029, &[(64, 62), (69, 60), (77, 80), (75, 87)]);
        p.line(69, 73, 80, 68, 0x6d3329);
        p.line(67, 70, 77, 66, 0xf6b54d);
        let y = breath + 48;
        p.poly(
            0x763033,
            &[
                (56, y + 3),
                (60, y),
                (69, y + 4),
                (74, 64),
                (65, 68),
                (57, y + 10),
            ],
        );
        p.poly(
            0xf2a66e,
            &[
                (57, y + 3),
                (60, y + 1),
                (67, y + 4),
                (72, 63),
                (65, 65),
                (58, y + 9),
            ],
        );
        for i in 0..2 {
            p.line(59, y + 3 + 3 * i, 66, y + 6 + 3 * i, 0xad533c);
            p.line(59, y + 2 + 3 * i, 64, y + 4 + 3 * i, 0xffd096);
        }
        p.line(67, y + 5, 70, 60, BONE);
    } else {
        p.line(78, 78, 82, 87, 0xd7813b);
        p.line(76, 83, 82, 82, 0x5f2c22);
        p.oval(67, 87, 8, 7, 0x66302b);
        p.oval(66, 86, 7, 5, 0xe5985f);
        for i in 0..3 {
            p.line(58 + i, 83 + 3 * i, 66, 83 + 3 * i, 0xffc986);
            p.line(58 + i, 84 + 3 * i, 66, 84 + 3 * i, 0x9f513a);
        }
    }
    p
}

pub fn zombie(g: &Game) -> Plate {
    let mut p = Plate::new(122, 166, 0);
    let stride = if g.foe.alert {
        (g.foe.step * 3.3).sin()
    } else {
        (g.clock * 1.6).sin() * 0.24
    };
    let reach = g.foe.windup > 0. || g.foe.swing > 0.;
    let sway = (stride * 4.) as i32;
    let l = if reach { 7 } else { 0 };
    let rind = 0x49776a;
    let light = 0x8da985;
    for (d, x) in [(-1, 49), (1, 76)] {
        let dx = (d as f32 * stride * 6.) as i32;
        let y = 161 - (d as f32 * stride * 11.).max(0.) as i32;
        p.poly(
            VOID,
            &[
                (x - 16, 86),
                (x + 12, 81),
                (x + 11, 116),
                (x + dx + 5, y - 3),
                (x + dx - 9, y - 3),
                (x - 10, 125),
            ],
        );
        p.poly(
            0x233343,
            &[
                (x - 12, 90),
                (x + 6, 90),
                (x + 6, 107),
                (x - 4, 122),
                (x + dx + 4, y - 10),
                (x + dx - 6, y - 10),
            ],
        );
        p.line(x - 12, 99, x - 7, 117, 0x547276);
        p.line(x - 7, 117, x + 4, 120, 0x486563);
        p.line(x + dx - 6, y - 24, x + dx - 6, y - 12, 0x5a7062);
        p.rect(x + dx - 10, y - 7, 21, 10, VOID);
        p.rect(x + dx - 9, y - 6, 17, 6, 0x37323b);
        p.line(x + dx - 8, y - 5, x + dx, y - 6, 0x90745f);
    }
    let mut coat = Plate::new(122, 157, 0);
    // A torn double-breasted coat with two rows of oxidised brass buttons.
    coat.poly(
        0x08131f,
        &[
            (30, 32),
            (50, 24),
            (75, 26),
            (96, 40),
            (91, 74),
            (102, 119),
            (84, 112),
            (79, 119),
            (65, 98),
            (53, 114),
            (46, 108),
            (35, 123),
            (15, 108),
            (28, 79),
            (22, 54),
        ],
    );
    coat.poly(
        0x193342,
        &[
            (31, 35),
            (57, 27),
            (77, 34),
            (91, 41),
            (83, 75),
            (96, 112),
            (76, 101),
            (70, 87),
            (51, 105),
            (42, 101),
            (32, 115),
            (21, 107),
            (35, 76),
        ],
    );
    coat.poly(
        0x28545a,
        &[
            (31, 37),
            (49, 30),
            (59, 47),
            (61, 73),
            (48, 92),
            (35, 107),
            (24, 109),
            (38, 73),
            (31, 63),
        ],
    );
    coat.poly(
        0x386263,
        &[
            (69, 38),
            (87, 40),
            (84, 64),
            (78, 64),
            (83, 86),
            (75, 78),
            (66, 92),
        ],
    );
    coat.poly(
        0x10202b,
        &[(39, 32), (48, 24), (66, 36), (76, 31), (71, 49), (60, 76)],
    );
    coat.poly(
        0x527366,
        &[(47, 25), (35, 43), (46, 43), (41, 49), (60, 71), (52, 44)],
    );
    coat.poly(
        0x264448,
        &[(73, 26), (82, 44), (73, 44), (76, 52), (61, 72)],
    );
    coat.line(33, 37, 45, 26, light);
    coat.line(41, 49, 58, 67, rind);
    coat.poly(0x761f2c, &[(55, 42), (70, 36), (61, 48), (61, 63)]);
    coat.rect(35, 79, 47, 5, 0x0f1b29);
    coat.rect(55, 78, 11, 7, 0xaa8151);
    coat.rect(57, 80, 7, 3, VOID);
    for x in [48, 70] {
        for y in [55, 65, 73, 91] {
            coat.oval(x, y, 2, 2, 0x68472d);
            coat.rect(x - 1, y - 1, 2, 2, 0xc49d5f);
        }
    }
    for (d, x) in [(-1, 30), (1, 89)] {
        let y = if reach {
            21 + d * 6
        } else {
            67 + d * (sway * 3 + 1)
        };
        let end = x + d * 15;
        coat.poly(
            VOID,
            &[
                (x - 11, 38),
                (x + 5, 35),
                (end + 12, 55),
                (end + 9, y + 16),
                (end - 9, y + 8),
                (end - 11, 50),
            ],
        );
        coat.poly(
            0x25424d,
            &[
                (x - 10, 40),
                (x + 5, 38),
                (end + 8, 53),
                (end + 8, y + 10),
                (end - 8, y + 8),
                (end - 8, 51),
            ],
        );
        coat.line(x - 10, 40, end - 8, 52, light);
        coat.line(end - 8, 52, end - 7, y + 8, rind);
        coat.line(end - 8, y + 5, end + 8, y + 7, 0xba854a);
        coat.line(end - 8, y + 8, end + 8, y + 10, 0x826143);
        coat.oval(end, y + 3, 7, 9, 0x10232c);
        coat.oval(end, y + 2, 6, 8, rind);
        coat.oval(end - 2, y, 4, 5, light);
        for f in 0..4 {
            let a = end - 6 + 4 * f;
            let b = y - if reach { 11 + f % 2 * 4 } else { 6 + f % 2 * 3 };
            coat.line(a, y - 1, a + d * 3, b, 0x15312d);
            coat.line(a + 1, y - 2, a + 1 + d * 3, b, 0x90afa0);
            coat.dot(a + 1 + d * 3, b, 0xc3dbaf);
        }
    }
    // Lew wears a stained oilskin from the boiler room.
    // A hood and two frayed reflective bands read in the shadows
    // even when the entire character is only fifty pixels high.
    if g.scene == Scene::Basement {
        for c in &mut coat.px {
            *c = match *c {
                0x193342 => 0x4c3731,
                0x28545a => 0x956034,
                0x386263 => 0x745334,
                0x10202b => 0x242333,
                0x527366 => 0xc08942,
                0x264448 => 0x62402c,
                0x25424d => 0x71482e,
                0x761f2c => 0x1d343d,
                _ => *c,
            };
        }
        coat.poly(
            0x473133,
            &[
                (33, 39),
                (39, 23),
                (48, 16),
                (77, 13),
                (89, 28),
                (93, 46),
                (74, 57),
                (52, 59),
            ],
        );
        coat.poly(
            0xbb7134,
            &[
                (33, 38),
                (40, 24),
                (52, 19),
                (71, 19),
                (48, 29),
                (44, 39),
                (49, 51),
            ],
        );
        coat.poly(
            0x835231,
            &[(72, 21), (83, 23), (90, 41), (76, 51), (78, 33)],
        );
        coat.line(34, 37, 41, 22, 0xffcb78);
        coat.line(87, 34, 90, 41, 0xda9954);
        for (x, y, dx, dy) in [
            (30, 56, 54, 62),
            (63, 62, 84, 57),
            (34, 86, 50, 90),
            (68, 89, 84, 86),
        ] {
            for n in 0..4 {
                coat.line(
                    x,
                    y + n,
                    dx,
                    dy + n,
                    [0x352833, 0xecbb65, 0x99b39b, 0x69442f][n as usize],
                );
            }
            coat.line(x + 4, y + 2, x + 8, y + 2, BONE);
        }
        coat.line(59, 52, 59, 82, VOID);
        coat.line(60, 54, 60, 79, 0xcf934e);
        coat.line(60, 82, 60, 99, 0x282631);
        for (x, y) in [(26, 47), (40, 55), (50, 70), (78, 63), (34, 99), (87, 92)] {
            coat.line(x, y, x - 1, y + 6, 0xdda856);
            coat.dot(x - 1, y + 7, 0xadd6ba);
        }
    }
    // Sunken face and clumps of matted hair.
    let head = sway / 2;
    let mut face = Plate::new(55, 56, 0);
    face.poly(
        0x09111f,
        &[
            (9, 14),
            (39, 10),
            (46, 21),
            (41, 39),
            (32, 51),
            (17, 46),
            (12, 32),
        ],
    );
    face.poly(
        rind,
        &[
            (13, 19),
            (37, 15),
            (41, 22),
            (39, 34),
            (33, 46),
            (21, 44),
            (15, 36),
        ],
    );
    face.poly(
        0x76927a,
        &[(14, 23), (21, 21), (28, 36), (19, 40), (15, 32)],
    );
    face.poly(
        0x244b4b,
        &[(37, 19), (43, 23), (38, 35), (30, 39), (28, 28)],
    );
    face.poly(
        0x112733,
        &[(23, 34), (28, 31), (37, 35), (34, 43), (30, 46), (22, 42)],
    );
    for n in 0..4 {
        face.rect(24 + n * 3, 36 + n % 2, 2, 2, 0xb2ae86);
        face.rect(26 + n * 2, 42, 1, 2, 0xb7a478);
    }
    face.line(28, 26, 25, 33, 0xa6c491);
    face.line(28, 30, 30, 33, 0x193031);
    for x in [20, 34] {
        face.oval(x, 26, 6, 5, 0x192532);
        if g.foe.alert || g.foe.hp == 0 {
            face.oval(x, 26, 4, 2, 0x33979d);
            face.rect(x - 1, 25, 4, 2, 0x78fff4);
            face.dot(x, 26, 0xffffff);
        } else if g.foe.noise >= 0.4 {
            face.rect(x - 2, 26, 5, 1, 0x74c9b2);
        }
    }
    face.line(14, 19, 22, 22, 0xacc297);
    face.rect(13, 32, 5, 1, 0x87b4a0);
    face.poly(
        VOID,
        &[
            (11, 28),
            (6, 16),
            (11, 4),
            (20, 7),
            (27, 1),
            (39, 9),
            (44, 6),
            (48, 23),
            (42, 28),
            (38, 17),
            (31, 22),
            (27, 15),
            (22, 21),
            (20, 17),
            (15, 18),
        ],
    );
    face.poly(
        0x34494c,
        &[
            (8, 16),
            (12, 7),
            (22, 9),
            (28, 4),
            (39, 12),
            (45, 9),
            (40, 18),
            (30, 12),
            (24, 16),
            (19, 12),
            (14, 22),
        ],
    );
    for i in 0..6 {
        face.line(15 + 5 * i, 10, 10 + 5 * i, 14 + i % 3 * 3, 0x69837d);
    }
    if g.scene == Scene::Basement {
        face.rect(0, 0, 55, 21, 0);
        face.poly(
            VOID,
            &[
                (6, 34),
                (4, 15),
                (11, 6),
                (25, 1),
                (41, 6),
                (51, 22),
                (48, 37),
                (42, 41),
                (39, 28),
                (34, 22),
                (20, 19),
                (13, 26),
                (14, 41),
            ],
        );
        face.poly(
            0x795039,
            &[
                (7, 32),
                (6, 15),
                (13, 6),
                (27, 3),
                (40, 7),
                (48, 19),
                (46, 34),
                (38, 19),
                (18, 15),
                (9, 26),
                (12, 36),
            ],
        );
        face.poly(
            0xca803c,
            &[
                (6, 25),
                (7, 15),
                (15, 7),
                (25, 4),
                (36, 6),
                (25, 9),
                (19, 14),
                (10, 19),
            ],
        );
        face.poly(0xb46f36, &[(32, 8), (40, 10), (46, 21), (40, 17)]);
        face.line(8, 14, 16, 7, 0xffcd71);
        face.line(17, 7, 26, 4, BONE);
        face.line(12, 21, 19, 16, 0xf5b558);
        face.line(21, 16, 36, 20, 0xbb7139);
        face.line(22, 20, 34, 22, 0x142831);
        face.line(42, 22, 45, 34, 0x57312a);
        face.dot(44, 34, 0xaed8c0);
        face.line(13, 31, 15, 43, 0x1d3742);
        face.line(14, 31, 16, 44, 0x75b0a4);
        face.line(15, 44, 16, 45, 0xbfefe4);
        face.line(29, 48, 32, 46, 0x779988);
        face.dot(30, 50, 0xb3f9ef);
    }
    crate::decor::moth(&mut coat, 78, 63, 0xc5d1b2);
    art::stamp(&mut coat, &face, 34 + head, l);
    art::stamp(&mut p, &coat, sway, (stride.abs() * 3.) as i32);
    for y in 0..p.h {
        for x in 0..p.w {
            let c = p.get(x, y);
            if c != 0 {
                let n = hash(x / 3, y / 3);
                if n % 11 == 0 {
                    p.dot(x, y, shade(c, 9));
                } else if n % 19 == 2 {
                    p.dot(x, y, shade(c, -14));
                }
            }
        }
    }
    crate::effects::impact(&mut p, g.foe.hit, 0x8bfff0);
    if g.foe.hp == 0 {
        crate::effects::ash(&mut p, 1. - g.foe.dissolve / crate::combat::FADE_TIME, true);
    }
    p
}

/// 80-pixel illustrated personnel portrait, with separate expressions.
pub fn portrait(worried: bool, clear: bool, blink: bool) -> Plate {
    let mut p = Plate::new(80, 87, 0);
    if !clear {
        for y in 0..87_i32 {
            for x in 0..80_i32 {
                let v = ((x - 34).pow(2) + (y - 36).pow(2)) / 370;
                let c = shade(
                    if x < 19 { 0x263d49 } else { 0x31545a },
                    (5 - v) * 3 + hash(x / 4, y / 4) % 4,
                );
                p.dot(x, y, c);
            }
        }
        for x in [6, 11, 62, 70] {
            p.rect(x, 0, 2, 87, 0x233c45);
        }
        p.rect(0, 49, 80, 4, 0x112533);
    }
    let hair = 0x453745;
    let mid = 0x736369;
    let silver = 0xa99d8a;
    let gold = 0xf2cf96;
    let dark = 0x331f2d;
    let skin = 0xce7750;
    let lit = 0xf7b47a;
    let shade = 0x874334;
    p.oval(19, 27, 16, 16, dark);
    p.oval(19, 25, 14, 14, mid);
    p.oval(19, 24, 11, 12, hair);
    p.line(5, 24, 11, 14, silver);
    p.line(10, 13, 20, 11, gold);
    p.poly(
        dark,
        &[
            (3, 87),
            (5, 75),
            (12, 70),
            (25, 64),
            (28, 54),
            (60, 57),
            (65, 68),
            (78, 73),
            (80, 87),
        ],
    );
    p.poly(
        0x994d2b,
        &[
            (4, 87),
            (7, 75),
            (24, 66),
            (50, 67),
            (70, 72),
            (79, 77),
            (79, 87),
        ],
    );
    p.poly(0xe09232, &[(7, 87), (9, 76), (25, 67), (42, 79), (43, 87)]);
    p.poly(0xf7b54c, &[(9, 84), (10, 77), (21, 71), (28, 73), (23, 77)]);
    p.poly(
        0x123341,
        &[
            (19, 70),
            (25, 58),
            (58, 55),
            (71, 78),
            (55, 74),
            (58, 86),
            (39, 87),
        ],
    );
    p.poly(
        0x31515a,
        &[(23, 66), (26, 59), (51, 77), (45, 86), (34, 76)],
    );
    p.poly(0xe9c791, &[(30, 60), (55, 59), (58, 77), (49, 84)]);
    p.poly(0xb46640, &[(30, 41), (53, 39), (54, 70), (31, 63)]);
    p.poly(shade, &[(34, 51), (54, 54), (55, 68), (45, 67)]);
    p.oval(40, 30, 27, 26, hair);
    p.oval(42, 28, 25, 23, mid);
    p.poly(
        silver,
        &[
            (15, 30),
            (19, 15),
            (34, 6),
            (50, 5),
            (62, 12),
            (68, 25),
            (55, 20),
            (33, 25),
            (23, 37),
        ],
    );
    p.poly(
        dark,
        &[
            (29, 21),
            (56, 17),
            (66, 29),
            (64, 41),
            (67, 48),
            (62, 51),
            (59, 63),
            (55, 67),
            (43, 66),
            (30, 57),
            (22, 45),
        ],
    );
    p.poly(
        skin,
        &[
            (30, 26),
            (55, 18),
            (64, 29),
            (60, 41),
            (65, 48),
            (60, 50),
            (58, 61),
            (54, 65),
            (43, 64),
            (30, 54),
            (25, 41),
        ],
    );
    p.poly(
        lit,
        &[
            (35, 28),
            (52, 19),
            (61, 27),
            (59, 39),
            (64, 47),
            (56, 48),
            (55, 58),
            (48, 62),
            (40, 56),
            (33, 51),
        ],
    );
    p.poly(0xd78357, &[(32, 43), (49, 43), (45, 49), (36, 48)]);
    p.oval(25, 43, 5, 8, dark);
    p.oval(26, 43, 4, 6, skin);
    p.rect(24, 41, 3, 4, shade);
    p.oval(24, 50, 3, 4, 0x682e25);
    p.oval(24, 49, 2, 3, GOLD);
    p.dot(23, 48, BONE);
    p.poly(
        hair,
        &[
            (15, 31),
            (32, 13),
            (46, 14),
            (58, 18),
            (51, 20),
            (37, 26),
            (29, 40),
            (24, 34),
            (20, 38),
        ],
    );
    p.poly(
        mid,
        &[
            (14, 24),
            (22, 12),
            (43, 6),
            (61, 15),
            (45, 14),
            (36, 20),
            (25, 25),
            (21, 34),
        ],
    );
    p.poly(
        silver,
        &[
            (17, 23),
            (20, 15),
            (34, 8),
            (55, 9),
            (42, 11),
            (34, 18),
            (23, 21),
        ],
    );
    p.line(16, 20, 28, 9, gold);
    p.line(28, 9, 44, 5, gold);
    p.line(38, 11, 30, 17, 0xffe0a6);
    p.line(20, 30, 29, 24, 0xccb99a);
    p.line(28, 33, 35, 26, 0x999286);
    p.poly(mid, &[(50, 16), (62, 14), (68, 21), (65, 31), (61, 25)]);
    p.line(42, 26, 52, 24, skin);
    p.line(47, 28, 56, 26, skin);
    p.line(26, 37, 38, 39, 0x5b182a);
    for x in [41, 61] {
        let side = if x == 41 { 1 } else { -1 };
        p.oval(x, 39, if x == 41 { 10 } else { 7 }, 8, 0x48162c);
        p.oval(x, 39, if x == 41 { 8 } else { 5 }, 6, 0x9b553e);
        p.oval(x, 38, if x == 41 { 7 } else { 5 }, 5, 0xdd9765);
        if blink {
            p.line(x - 4, 38, x + 3, 39, 0x482336);
            p.line(x - 1, 40, x + 3, 40, 0xc07852);
        } else {
            p.rect(x - 3, 37, 8, 3, 0xffe2a2);
            p.rect(x + 1, 36, 3, 5, 0x252032);
            p.line(x - 4, 37, x + 3, 36, 0x462634);
            p.dot(x + 1, 37, BONE);
        }
        p.line(x - 5, 42, x - 1, 43, 0xb57153);
        p.line(x - 4, 34, x - 7, 38, 0xffe5aa);
        let a = if worried { -2 } else { 1 };
        p.line(x - side * 5, 29, x + side * 5, 29 + a, 0x523136);
        p.line(x - side * 5, 30, x + side * 5, 30 + a, 0x523136);
    }
    p.rect(50, 37, 6, 2, 0x71222c);
    p.line(50, 41, 56, 48, 0xe09358);
    p.line(55, 48, 60, 48, shade);
    p.line(46, 51, 42, 55, skin);
    p.line(49, 60, 54, 60, 0xd78357);
    let m = if worried { 2 } else { 0 };
    p.line(45, 55 + m, 51, 55, 0x682132);
    p.line(51, 55, 57, 55 + m, 0x682132);
    p.line(50, 56, 55, 56, 0xa13e36);
    p.rect(39, 57, 2, 1, shade);
    p.rect(37, 53, 2, 1, shade);
    p.line(27, 62, 36, 73, 0x527170);
    p.rect(15, 80, 17, 6, BONE);
    p.rect(17, 82, 12, 1, 0x805037);
    p
}
