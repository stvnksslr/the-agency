//! Two drawings share the head position. The survey drawing also registers
//! at the soles. A screen-space ordered mask picks exactly one at each pixel.
use crate::{ink::*, lens::*};
use bevy::prelude::*;

#[derive(Resource)]
pub struct AgentArt {
    pub survey: Plate,
    pub close: Plate,
}

impl Default for AgentArt {
    fn default() -> Self {
        Self {
            survey: survey(),
            close: close(),
        }
    }
}
const NAVY: Ink = 0x0e1d2d;
const COAT: Ink = 0x1b3544;
const EDGE: Ink = 0x416070;
const SAFFRON: Ink = 0xda802a;
const UMBER: Ink = 0x7a3d28;
const SKIN: Ink = 0xba7042;
const HAIR: Ink = 0x100f1b;
const LIGHT: Ink = 0x373240;

fn survey() -> Plate {
    let mut p = Plate::new(40, 72, 0);
    // Boots and the break in the hem.
    for (x, y) in [(14, 70), (24, 68)] {
        p.rect(x - 3, 50, 6, y - 50, VOID);
        p.rect(x - 2, 57, 3, 7, 0x30303a);
        p.rect(x - 3, y - 5, 6, 4, 0x392331);
        p.rect(x - 1, y - 4, 6, 3, 0x4e3127);
        p.rect(x - 2, y - 1, 7, 1, COAL);
        p.rect(x - 3, y - 5, 3, 1, BRASS);
    }
    p.poly(
        VOID,
        &[
            (12, 18),
            (20, 14),
            (28, 17),
            (33, 22),
            (33, 34),
            (30, 38),
            (32, 56),
            (23, 59),
            (18, 57),
            (13, 59),
            (6, 57),
            (10, 38),
            (6, 35),
            (7, 25),
        ],
    );
    p.poly(
        COAT,
        &[
            (9, 23),
            (12, 19),
            (27, 18),
            (30, 24),
            (26, 34),
            (30, 55),
            (21, 56),
            (15, 55),
            (9, 57),
            (14, 33),
        ],
    );
    p.poly(
        NAVY,
        &[
            (13, 31),
            (25, 27),
            (27, 38),
            (30, 55),
            (25, 56),
            (21, 40),
            (20, 55),
            (15, 56),
            (18, 38),
        ],
    );
    p.poly(0x234658, &[(13, 38), (17, 39), (14, 55), (10, 55)]);
    p.poly(0x122836, &[(8, 25), (13, 20), (13, 30), (11, 35), (7, 33)]);
    p.rect(12, 32, 15, 3, VOID);
    p.rect(13, 32, 8, 1, HARBOR);
    p.rect(26, 23, 5, 12, NAVY);
    p.rect(29, 23, 2, 8, 0x284353);
    p.rect(30, 34, 2, 3, UMBER);
    p.rect(29, 37, 2, 2, SKIN);
    p.line(10, 23, 14, 19, GOLD);
    p.line(8, 26, 8, 31, BRASS);
    p.line(28, 20, 31, 24, EDGE);
    p.poly(
        HAIR,
        &[(15, 15), (23, 11), (29, 16), (25, 20), (17, 21), (13, 19)],
    );
    p.poly(SAFFRON, &[(14, 15), (26, 14), (29, 17), (22, 18), (16, 19)]);
    p.line(17, 17, 24, 15, GOLD);
    p.poly(
        VOID,
        &[(11, 19), (16, 18), (24, 19), (27, 18), (22, 23), (14, 22)],
    );
    p.line(13, 18, 23, 21, EDGE);
    p.line(27, 19, 13, 40, 0x51392c);
    p.line(26, 19, 12, 40, 0xc68e50);
    p.line(25, 19, 11, 40, 0xf2cc84);
    p.rect(20, 26, 3, 3, BRASS);
    p.dot(21, 27, BONE);
    p.poly(COAL, &[(5, 36), (14, 37), (15, 48), (11, 51), (4, 49)]);
    p.poly(0xb37541, &[(6, 38), (13, 39), (13, 48), (5, 48)]);
    p.poly(0xe3b476, &[(6, 37), (13, 38), (13, 42), (6, 41)]);
    p.rect(9, 40, 2, 4, UMBER);
    p.dot(9, 42, BONE);
    p.line(5, 39, 5, 45, BONE);
    p.rect(18, 9, 8, 6, UMBER);
    p.rect(23, 8, 4, 4, SKIN);
    p.oval(21, 8, 7, 7, HAIR);
    p.oval(21, 7, 6, 5, 0x1f1e2b);
    p.oval(21, 8, 6, 4, HAIR);
    p.line(17, 3, 21, 2, LIGHT);
    p.oval(15, 12, 4, 4, HAIR);
    p.line(11, 11, 13, 9, BRASS);
    p.rect(14, 9, 5, 2, BRASS);
    p.rect(15, 9, 3, 1, BONE);
    p.rect(26, 9, 2, 4, UMBER);
    p.dot(26, 13, GOLD);
    p.dot(28, 9, SKIN);
    p.line(14, 6, 17, 3, GOLD);
    p.line(18, 2, 21, 2, 0xffd07b);
    p
}

fn close() -> Plate {
    let mut p = Plate::new(222, 487, 0);
    // Back, sleeve, high storm flap and bag strap.
    p.poly(
        VOID,
        &[
            (0, 207),
            (45, 162),
            (68, 143),
            (136, 146),
            (177, 196),
            (205, 219),
            (220, 252),
            (222, 487),
            (0, 487),
        ],
    );
    p.poly(
        COAT,
        &[
            (0, 219),
            (58, 163),
            (146, 166),
            (179, 202),
            (200, 220),
            (175, 269),
            (167, 487),
            (0, 487),
        ],
    );
    p.poly(
        0x142838,
        &[
            (0, 222),
            (54, 174),
            (135, 188),
            (178, 207),
            (116, 220),
            (66, 253),
            (0, 257),
        ],
    );
    p.poly(
        0x284d5c,
        &[
            (0, 216),
            (25, 191),
            (50, 181),
            (78, 189),
            (136, 193),
            (100, 201),
            (57, 203),
            (33, 210),
        ],
    );
    p.poly(
        0x152634,
        &[
            (0, 242),
            (53, 238),
            (93, 225),
            (64, 268),
            (26, 305),
            (0, 323),
        ],
    );
    p.poly(
        0x0c1a26,
        &[
            (7, 338),
            (82, 249),
            (62, 308),
            (49, 346),
            (64, 397),
            (0, 458),
        ],
    );
    p.poly(
        0x2b4653,
        &[
            (99, 266),
            (143, 230),
            (130, 268),
            (105, 339),
            (131, 416),
            (89, 383),
            (103, 340),
        ],
    );
    p.poly(
        NAVY,
        &[
            (188, 216),
            (204, 223),
            (219, 252),
            (222, 487),
            (169, 487),
            (155, 305),
            (153, 262),
        ],
    );
    p.poly(
        0x264554,
        &[
            (159, 278),
            (173, 236),
            (191, 220),
            (203, 228),
            (208, 242),
            (218, 254),
            (220, 300),
            (196, 270),
            (209, 315),
            (185, 296),
        ],
    );
    p.poly(
        0x122533,
        &[(222, 356), (176, 324), (213, 371), (171, 362), (219, 432)],
    );
    p.line(172, 239, 190, 221, EDGE);
    p.poly(
        VOID,
        &[
            (147, 195),
            (164, 194),
            (194, 211),
            (163, 227),
            (137, 264),
            (48, 455),
            (0, 476),
            (91, 281),
            (117, 225),
        ],
    );
    p.poly(
        0x846143,
        &[
            (148, 196),
            (171, 199),
            (187, 210),
            (158, 226),
            (131, 263),
            (43, 452),
            (1, 477),
            (99, 276),
            (120, 228),
        ],
    );
    p.poly(
        0xd4aa73,
        &[
            (143, 201),
            (166, 200),
            (179, 209),
            (150, 227),
            (126, 262),
            (36, 452),
            (9, 464),
            (101, 272),
            (125, 228),
        ],
    );
    p.line(169, 204, 145, 218, BONE);
    p.line(145, 218, 119, 247, 0xf5cb86);
    for i in 0..42 {
        p.line(132 - i, 234 + i * 2, 131 - i, 235 + i * 2, 0x815837);
    }
    p.poly(
        0x19121c,
        &[
            (3, 183),
            (29, 151),
            (102, 119),
            (146, 138),
            (162, 163),
            (170, 188),
            (119, 187),
            (65, 204),
            (16, 206),
        ],
    );
    p.poly(
        0x102635,
        &[
            (8, 181),
            (47, 148),
            (99, 145),
            (151, 157),
            (162, 184),
            (124, 178),
            (85, 191),
            (40, 199),
        ],
    );
    p.poly(
        0x234554,
        &[
            (11, 177),
            (47, 152),
            (105, 156),
            (142, 159),
            (158, 175),
            (104, 170),
            (62, 185),
            (34, 182),
        ],
    );
    p.poly(
        0x345564,
        &[(19, 171), (53, 151), (98, 154), (61, 162), (50, 171)],
    );
    p.line(12, 178, 34, 158, 0xf1b75e);
    p.line(11, 178, 9, 187, 0x724836);
    // Scarf knot, neck, skin and a single brass hoop.
    p.poly(
        0x6d3424,
        &[
            (31, 143),
            (52, 112),
            (122, 106),
            (147, 138),
            (153, 154),
            (140, 162),
            (119, 151),
            (72, 153),
            (56, 148),
        ],
    );
    p.poly(
        SAFFRON,
        &[
            (34, 143),
            (52, 119),
            (87, 124),
            (127, 131),
            (147, 146),
            (150, 154),
            (107, 143),
            (61, 148),
        ],
    );
    p.poly(
        0xffb740,
        &[
            (35, 143),
            (48, 127),
            (76, 133),
            (116, 135),
            (77, 139),
            (55, 137),
        ],
    );
    p.poly(
        0x904020,
        &[
            (58, 143),
            (83, 137),
            (124, 142),
            (136, 151),
            (107, 144),
            (89, 144),
        ],
    );
    p.line(38, 140, 48, 127, BONE);
    p.line(50, 127, 63, 131, GOLD);
    p.poly(
        0x381d22,
        &[
            (64, 63),
            (156, 46),
            (151, 82),
            (154, 93),
            (149, 96),
            (148, 107),
            (141, 118),
            (131, 120),
            (129, 134),
            (88, 129),
            (64, 122),
        ],
    );
    p.poly(
        UMBER,
        &[
            (81, 72),
            (154, 59),
            (148, 83),
            (152, 92),
            (147, 96),
            (146, 106),
            (139, 114),
            (128, 118),
            (116, 132),
            (90, 127),
        ],
    );
    p.poly(
        SKIN,
        &[
            (119, 84),
            (150, 69),
            (147, 87),
            (151, 92),
            (146, 94),
            (143, 104),
            (135, 111),
            (121, 110),
        ],
    );
    p.poly(
        0x4e2626,
        &[
            (70, 104),
            (122, 93),
            (105, 107),
            (104, 122),
            (124, 120),
            (116, 132),
            (86, 129),
            (69, 124),
        ],
    );
    p.oval(128, 84, 8, 13, 0x572828);
    p.oval(127, 82, 7, 11, SKIN);
    p.oval(128, 82, 4, 8, UMBER);
    p.oval(129, 86, 3, 3, SKIN);
    p.line(122, 78, 125, 74, 0xea9e58);
    p.oval(127, 95, 3, 4, 0x321e20);
    p.oval(127, 95, 2, 3, GOLD);
    p.oval(127, 94, 1, 2, UMBER);
    p.dot(126, 97, BONE);
    // Hair has a connected dark mass, two cool planes and a broken rim toward the counter.
    p.poly(
        HAIR,
        &[
            (43, 84),
            (39, 56),
            (45, 37),
            (61, 20),
            (77, 13),
            (107, 9),
            (130, 16),
            (149, 33),
            (158, 49),
            (155, 67),
            (142, 74),
            (136, 83),
            (132, 70),
            (121, 74),
            (116, 85),
            (94, 103),
            (72, 111),
        ],
    );
    p.poly(
        0x211e2e,
        &[
            (46, 61),
            (49, 39),
            (63, 24),
            (80, 16),
            (101, 12),
            (122, 15),
            (143, 32),
            (122, 24),
            (114, 28),
            (98, 22),
            (81, 25),
            (62, 40),
        ],
    );
    p.poly(
        0x2c2939,
        &[
            (47, 57),
            (51, 38),
            (66, 23),
            (88, 18),
            (75, 28),
            (60, 36),
            (51, 60),
        ],
    );
    p.poly(
        LIGHT,
        &[
            (60, 35),
            (64, 26),
            (86, 18),
            (74, 26),
            (85, 23),
            (74, 29),
            (64, 32),
        ],
    );
    p.poly(
        0x211f2e,
        &[
            (74, 67),
            (85, 38),
            (111, 23),
            (91, 43),
            (87, 57),
            (92, 52),
            (91, 64),
            (83, 79),
        ],
    );
    p.poly(
        0x282334,
        &[
            (106, 74),
            (120, 55),
            (131, 28),
            (134, 40),
            (147, 42),
            (148, 53),
            (136, 61),
            (141, 48),
            (131, 58),
            (119, 63),
        ],
    );
    p.poly(
        0x181a29,
        &[
            (85, 94),
            (107, 73),
            (134, 57),
            (143, 61),
            (129, 65),
            (121, 71),
            (107, 86),
        ],
    );
    p.line(153, 43, 162, 57, HAIR);
    p.line(162, 57, 162, 67, HAIR);
    p.line(162, 67, 155, 77, HAIR);
    p.line(64, 18, 83, 12, BRASS);
    p.line(47, 35, 61, 21, 0xe39645);
    p.line(42, 50, 47, 36, 0x925632);
    p.line(50, 33, 56, 27, 0xf7c774);
    p.line(77, 14, 85, 12, 0xe4ad6f);
    p.oval(56, 92, 33, 32, HAIR);
    p.oval(53, 93, 28, 27, 0x1e1d2c);
    p.oval(56, 97, 26, 23, HAIR);
    p.poly(
        0x282436,
        &[
            (30, 95),
            (30, 83),
            (42, 74),
            (59, 73),
            (44, 81),
            (36, 89),
            (40, 103),
        ],
    );
    p.poly(
        0x211d2e,
        &[
            (46, 111),
            (57, 106),
            (68, 90),
            (66, 105),
            (60, 111),
            (51, 113),
        ],
    );
    p.line(24, 84, 31, 72, BRASS);
    p.line(23, 87, 23, 99, GOLD);
    p.line(23, 99, 27, 107, BRASS);
    p.line(28, 110, 37, 118, UMBER);
    p.poly(
        0x513124,
        &[(40, 70), (50, 64), (73, 64), (83, 68), (81, 74), (48, 73)],
    );
    p.poly(
        BRASS,
        &[
            (42, 68),
            (52, 64),
            (73, 65),
            (80, 67),
            (78, 71),
            (57, 70),
            (45, 72),
        ],
    );
    p.line(44, 68, 56, 65, BONE);
    p.rect(55, 65, 14, 2, GOLD);
    p.line(71, 66, 78, 67, 0xf5bd62);
    p.rect(58, 68, 11, 2, 0xb67534);
    // Taper both sleeves inside the canvas even in the un-cropped bridge pose.
    for y in 173..p.h {
        let l = if y < 224 {
            6 + ((224 - y) as f32 * 0.59).round() as i32
        } else {
            4 + ((y - 270) / 22).abs()
        };
        let r = if y < 260 {
            214 - ((260 - y) as f32 * 0.42).round() as i32
        } else {
            214 - ((y - 260) / 22).abs()
        };
        p.rect(0, y, l, 1, 0);
        p.rect(r, y, p.w - r, 1, 0);
        if p.get(l + 1, y) != 0 {
            p.dot(l, y, if y < 220 { BRASS } else { NAVY });
            if y < 240 {
                p.dot(l + 1, y, if y % 19 > 6 { GOLD } else { UMBER });
            }
        }
        if p.get(r - 3, y) != 0 {
            p.dot(r - 1, y, VOID);
            p.dot(r - 2, y, 0x274150);
        }
    }
    for y in 0..p.h {
        for x in 0..p.w {
            let c = p.get(x, y);
            let k = hash(x / 2, y / 2);
            if c != 0 && ((y > 175 && k % 17 == 3) || (c == HAIR && k % 23 == 5)) {
                p.dot(x, y, shade(c, if k % 2 == 0 { 3 } else { -3 }));
            }
        }
    }
    p
}

impl AgentArt {
    /// A camera-facing plane through EAR. The body stays foot-registered in the
    /// wide shot. Close-up introduces new pixel clusters instead of scaling a face.
    pub fn card(&self, rig: &Rig, t: f32) -> (Plate, Transform) {
        self.card_at(rig, t, FOOT, &self.survey)
    }

    /// The playable case can move the registration points and supply a walk pose.
    pub fn card_at(&self, rig: &Rig, t: f32, feet: Vec3, pose: &Plate) -> (Plate, Transform) {
        let head = feet + (EAR - FOOT);
        let pixels = rig.density(head);
        let ear = rig.project(head);
        let sole = rig.project(feet);
        let coverage = figure_mix(t);
        let mut card = Plate::new(256, 400, 0);
        let f = (sole.y - ear.y) / 61.;
        let k = pixels / 504.;
        let top_left = ear.round() - Vec2::new(128., 80.);
        for y in 0..card.h {
            for x in 0..card.w {
                let dx = x as f32 - 128. + 0.5;
                let dy = y as f32 - 80. + 0.5;
                let screen = top_left + Vec2::new(x as f32, y as f32);
                let col = if threshold(screen.x as i32, screen.y as i32) < coverage {
                    self.close.get(
                        (102. + dx / k).floor() as i32,
                        ((72. + dy / k).floor() as i32).min(self.close.h - 1),
                    )
                } else {
                    let u = (dy / (sole.y - ear.y)).clamp(0., 1.);
                    let anchor_shift = (sole.x - ear.x) * u;
                    pose.get(
                        (21. + (dx - anchor_shift) / (pixels / 36.)).floor() as i32,
                        (9. + dy / f).floor() as i32,
                    )
                };
                if col != 0 {
                    card.dot(x, y, col);
                }
            }
        }
        let center = top_left + Vec2::new(128., 200.) - ear;
        let tr = Transform {
            translation: head
                + rig.transform.rotation * Vec3::new(center.x, -center.y, 0.) / pixels,
            rotation: rig.transform.rotation,
            scale: Vec3::new(card.w as f32 / pixels, card.h as f32 / pixels, 1.),
        };
        (card, tr)
    }
}
