//! Surface painting for Bracken House. One world unit is fifty texels. Wood,
//! reflected light and stains stay in place through every change of lens.
use crate::building::Scene;
use crate::{art::*, building::*};
use agency_camera_study::ink::*;
use bevy::prelude::*;

pub const WOOD: Ink = 0x4a2926;
pub const LACQUER: Ink = 0x291a20;
pub const EDGE: Ink = 0x90543a;
pub const IVORY: Ink = 0xffdda0;
pub const BRONZE: Ink = 0x986036;

#[derive(Clone, Copy)]
pub struct Palette {
    pub paper: Ink,
    pub wood: Ink,
    pub rug: Ink,
    pub gilt: Ink,
    pub light: Ink,
}
pub fn palette(scene: Scene) -> Palette {
    use crate::building::Scene::*;
    let (paper, wood, rug, gilt, light) = match scene {
        Lobby => (0x44605e, 0x482828, 0x883c33, 0xeca556, 0xffb14e),
        Second => (0x826551, 0x422b2e, 0x6b2f34, 0xd69758, 0xffbc61),
        Third => (0x425968, 0x292438, 0x204655, 0xc29765, 0xe69655),
        Fourth | Suite => (0x613140, 0x281d29, 0x8f2431, 0xf4b259, 0xffad54),
        Crime => (0x77644e, 0x22414a, 0x345355, 0xc58c4b, 0xffb35f),
        Vacant => (0x3c504b, 0x2b3431, 0x563331, 0xa38259, 0xaece8e),
        Studio => (0x4a3037, 0x241925, 0x363040, 0xbe6953, 0xff381e),
        Porter => (0x676b53, 0x44342c, 0x5d4831, 0xc28c56, 0xeab85d),
        _ => (0x39424c, 0x1f323c, 0x30444e, 0xbb7a46, 0xa7e6d6),
    };
    Palette {
        paper,
        wood,
        rug,
        gilt,
        light,
    }
}

fn tile(x: i32, y: i32, scene: Scene) -> Ink {
    let i = x / 28;
    let j = y / 28;
    let a = (x % 28).min(27 - x % 28);
    let b = (y % 28).min(27 - y % 28);
    let m = if scene == Scene::Basement {
        0x2e4149
    } else if (i + j) % 2 == 0 {
        0x646259
    } else {
        0x203539
    };
    let mut c = shade(m, hash(i, j) % 11 - 6);
    if a == 0 || b == 0 {
        c = 0x101c25;
    } else if x % 28 == 1 || y % 28 == 1 {
        c = shade(c, 15);
    }
    if scene != Scene::Basement && a + b < 4 {
        c = if a + b == 3 { 0xa17b4d } else { 0x20232a };
    }
    if hash(x / 4 + y / 3, y / 6) % 9 == 1 {
        c = shade(c, -6);
    }
    c
}
fn planks(x: i32, y: i32, scene: Scene) -> Ink {
    let row = y / 13;
    let beam = x + hash(33, row) % 85;
    let fx = beam % 87;
    let fy = y % 13;
    let grain = hash(beam / 17, y);
    let mut c = match scene {
        Scene::Studio => 0x452931,
        Scene::Vacant => 0x4c4238,
        Scene::Suite | Scene::Fourth => 0x653735,
        Scene::Crime => 0x73503d,
        _ => 0x5e453b,
    };
    c = shade(c, hash(row, beam / 87) % 19 - 11 + grain % 9 - 4);
    if fy == 0 || fx == 0 {
        c = mix(c, VOID, 0.72);
    } else if fy == 1 || fx == 1 {
        c = shade(c, 14);
    }
    if fx == 3 && (fy == 3 || fy == 10) {
        c = 0x372023;
    }
    if grain % 13 == 2 {
        c = shade(c, -15);
    }
    c
}

// A woven border and small repeating diamonds. The 4A central runner is
// also a visible reference for the place from which to test the mirror.
fn textile(c: Palette, coord: IVec2, ext: IVec2) -> Ink {
    let a = coord.x.abs();
    let b = coord.y.abs();
    let u = ext.x - a;
    let v = ext.y - b;
    let d = u.min(v);
    let little = (u % 18 - 9).abs() + (v % 18 - 9).abs();
    let mut col = match d {
        0..=1 => VOID,
        2 | 5 | 13 | 15 => c.gilt,
        6..=12 => {
            if (u + v) % 9 < 3 {
                mix(c.gilt, c.rug, 0.47)
            } else {
                mix(c.rug, VOID, 0.65)
            }
        }
        _ => {
            if little == 6 || little == 4 {
                shade(c.rug, 18)
            } else {
                c.rug
            }
        }
    };
    if d > 18 {
        let radius = a * 3 / 2 + b;
        if matches!(radius, 30 | 34..=36 | 47 | 52) {
            col = mix(c.gilt, c.rug, 0.29);
        }
        if radius < 13 || (a <= 3 && b < 31) || (b <= 3 && a < 20) {
            col = mix(c.gilt, c.rug, 0.33);
        }
        if radius < 7 {
            col = VOID;
        }
    }
    shade(col, hash(a / 2, b) % 9 - 4 - if b % 2 == 0 { 5 } else { 0 })
}
pub(crate) fn rug(scene: Scene) -> Option<(IVec2, IVec2)> {
    use crate::building::Scene::*;
    match scene {
        Basement | Vacant | Studio => None,
        Lobby => Some((ivec2(0, 215), ivec2(65, 148))),
        Crime => Some((ivec2(-115, 132), ivec2(116, 65))),
        Suite => Some((ivec2(0, 236), ivec2(96, 103))),
        Porter => Some((ivec2(-58, 208), ivec2(131, 54))),
        _ => Some((ivec2(0, 134), ivec2(222, 65))),
    }
}
fn stains(p: &mut Plate, scene: Scene) {
    use crate::building::Scene::*;
    if scene == Vacant || scene == Basement {
        for k in 0..165 {
            let x = hash(34, k) % p.w;
            let y = hash(21, k) % p.h;
            let c = mix(p.get(x, y), VOID, 0.49);
            p.oval(x, y, hash(11, k) % 15 + 1, hash(17, k) % 6 + 1, c);
            p.line(x - 5, y - 1, x, y - 1, shade(c, 9));
        }
        for i in 0..27 {
            let x = hash(i, 6) % p.w;
            let y = hash(i, 22) % p.h;
            for j in 0..4 {
                let n = x + hash(i, j) % 9;
                p.line(n, y, n - 1, y + hash(i, j + 1) % 24, 0x191f24);
            }
        }
    }
    if scene == Basement {
        for y in [119, 293] {
            p.rect(225, y, 80, 12, 0x0d1b24);
            for x in (227..305).step_by(5) {
                p.rect(x, y, 2, 11, 0x465452);
            }
            p.rect(225, y, 80, 1, 0x6f7769);
        }
        for x in [73, 454] {
            for y in 44..313 {
                if y % 15 <= 7 {
                    p.rect(x, y, 3, 1, 0x9b643a);
                }
            }
        }
    }
    if scene == Second {
        // Alternating damp heel and tread impressions towards the vacant flat.
        // Stain the nap of the rug so the pattern still shows through.
        for n in 0..6 {
            let side = if n % 2 == 0 { 1. } else { -1. };
            let center =
                vec2(377. + 12.3 * n as f32, 130. - 12.9 * n as f32) + vec2(3.6, 3.2) * side;
            let axis = Vec2::from_angle(-0.76 - side * 0.12 + n as f32 * 0.048);
            for i in -9..=9 {
                for j in -9..=9 {
                    let offset = ivec2(i, j);
                    let local = axis.rotate(offset.as_vec2());
                    let f =
                        (local.x + 0.46 * side).powi(2) * 0.42 + (local.y + 3.45).powi(2) * 0.16;
                    let heel = local.x.powi(2) * 0.51 + (local.y - 4.85).powi(2) * 0.67;
                    let hit = (f < 3.6 || heel < 3.5) && hash(i + 50 * n, j) % 15 != 2;
                    if !hit {
                        continue;
                    }
                    let pt = center.round().as_ivec2() + offset;
                    let grain = (local.y + local.x.abs() * 0.42 + 10.).floor() as i32;
                    let ink = if grain % 3 == 1 { 0x362332 } else { 0x0c111c };
                    let c = mix(p.get(pt.x, pt.y), ink, 0.92 - n as f32 * 0.037);
                    p.dot(pt.x, pt.y, c);
                    if (f > 2.12 || heel > 2.12) && j < 0 && i < 0 && hash(i, j) % 7 == 1 {
                        p.dot(pt.x, pt.y, 0x90776c);
                    }
                }
            }
        }
    }
    // Wear at the threshold.
    if scene.spots().contains(&Spot::Exit) {
        for (y, w, c) in [(348, 99, WOOD), (352, 102, 0x9a6b40), (354, 97, LACQUER)] {
            p.rect(265 - w / 2, y, w, 6, c);
        }
        for n in 0..2 {
            let y = 328 + 6 * n;
            p.line(255, y, 265, y + 6, IVORY);
            p.line(265, y + 6, 275, y, IVORY);
        }
    }
}
pub fn floor(scene: Scene) -> Plate {
    let mut p = Plate::new(530, 370, VOID);
    let c = palette(scene);
    let lights = scene.lighting();
    let carpet = rug(scene);
    for y in 0..p.h {
        for x in 0..p.w {
            let local = ivec2(x - 265, y);
            let at = local.as_vec2() / 50.;
            let mut base = if matches!(scene, Scene::Lobby | Scene::Basement) {
                tile(x, y, scene)
            } else {
                planks(x, y, scene)
            };
            let edging = x.min(p.w - 1 - x).min(y.min(p.h - 1 - y));
            if matches!(edging, 13 | 17) {
                base = c.gilt;
            }
            if let Some((pos, radii)) = carpet
                && (local - pos).abs().cmple(radii).all()
            {
                base = textile(c, local - pos, radii);
            }
            let v = (1. - (at.x.abs() - 3.85).max(0.) * 0.26) * (1. - (at.y - 5.45).max(0.) * 0.24);
            base = mix(VOID, base, v * 0.89);
            let cool = (1. - (at.x + 4.3).abs() / 5.3).max(0.);
            let pane = (y - (x * 3) / 8 + 1100) % 123;
            if !matches!(scene, Scene::Studio | Scene::Basement)
                && (11..88).contains(&pane)
                && (pane - 50).abs() > 2
                && (x % 61) > 3
            {
                base = mix(base, 0x75acbe, cool * 0.34);
            }
            let mut light = 0f32;
            for pos in lights {
                light = light.max((1. - at.distance(pos) / 2.63).max(0.));
            }
            let glint = (light * 8. + threshold(x, y)).floor() / 8.;
            base = mix(base, c.light, glint * glint * 0.43);
            let edge = (1. - edging as f32 / 26.).max(0.);
            let shade_area = scene == Scene::Studio && x > 326 && y < 133;
            if shade_area {
                base = mix(base, 0xff2b17, 0.09);
            }
            base = mix(base, VOID, edge * 0.77);
            p.dot(x, y, shade(base, hash(x / 2, y / 2) % 5 - 2));
        }
    }
    stains(&mut p, scene);
    p
}

pub fn wall(scene: Scene, width: f32, front: bool) -> Plate {
    let w = (width * 50.) as i32;
    let c = palette(scene);
    let mut p = Plate::new(w, 190, VOID);
    let rough = matches!(scene, Scene::Vacant | Scene::Basement);
    for y in 0..190 {
        for x in 0..p.w {
            let u = x - w / 2;
            let section = (x + 13) % 42;
            let dx = ((u + 18 + (y / 33 % 2) * 18).rem_euclid(36) - 18).abs();
            let dy = (y % 33 - 16).abs();
            let mut color = c.paper;
            if scene == Scene::Basement {
                let seam = (x + ((y / 11 % 2) * 12)) % 25;
                color = if y % 11 == 0 || seam == 0 {
                    0x192430
                } else if y % 11 == 1 {
                    0x475663
                } else {
                    c.paper
                };
                if y > 112 {
                    color = mix(color, 0x103039, 0.59);
                }
            } else if y > 132 {
                color = match section {
                    1 | 40 | 4 => shade(c.wood, 14),
                    0 | 5 | 39 => mix(c.wood, VOID, 0.71),
                    _ => shade(c.wood, hash(x / 3, y / 21) % 7 - 4),
                };
                if (138..180).contains(&y) && section > 7 && section < 38 {
                    color = if section == 9 || y == 178 {
                        shade(color, 21)
                    } else {
                        shade(color, -7)
                    };
                }
            } else if !matches!(scene, Scene::Studio | Scene::Porter) {
                let petal = (dx - 4).abs() + (dy - 4).abs();
                if dx * 2 + dy == 21 || petal == 4 || (dx <= 1 && dy < 13) {
                    color = shade(color, 13);
                }
                if petal <= 2 || (dx == 9 && dy < 4) {
                    color = shade(color, -8);
                }
            } else if section <= 2 {
                color = shade(color, -7);
            }
            let age = hash(x / 13, y / 11);
            if rough && (age % 12 <= 2 || hash(x / 7, y / 33) % 6 == 0) {
                color = mix(color, VOID, 0.26);
            }
            let mut light = 0f32;
            if front {
                let position = vec2(u as f32 * 0.02, y as f32 * 0.02);
                let inset = if scene == Scene::Suite || scene == Scene::Crime {
                    2.62
                } else {
                    1.80
                };
                let lamp = vec2((position.x.abs() - inset) * 1.3, position.y - 1.61);
                light = (1. - lamp.length() / 1.82).max(0.);
            }
            let falloff = 1. - (1. - (x.min(w - x) as f32 / 56.)).max(0.) * 0.5;
            let depth = 1. - (1. - y.min(190 - y) as f32 / 61.).max(0.).powi(2) * 0.51;
            color = mix(
                VOID,
                color,
                falloff * depth * if front { 0.90 } else { 0.63 },
            );
            color = mix(color, c.light, (light * 9.).floor() / 9. * 0.51);
            let grit = hash(x / 3, y / 2) % 5 - 2 + age % 7 - 3;
            p.dot(x, y, shade(color, grit));
        }
    }
    if rough {
        for j in 0..43 {
            let x = hash(j, 19) % w;
            let y = hash(j, 20) % 100 + 20;
            for d in 0..4 {
                p.rect(x + d * 2, y, 1, hash(j, d) % 24, 0x19242b);
            }
            p.line(x, y, x - 7, y - 6, 0x263034);
        }
    }
    if front && matches!(scene, Scene::Suite | Scene::Crime) {
        let radius = if scene == Scene::Suite { 110 } else { 81 };
        p.rect(w / 2 - radius, 38, radius * 2, 128, 0);
    }
    p
}

pub fn moth(p: &mut Plate, x: i32, y: i32, c: Ink) {
    for side in [-1, 1] {
        p.poly(
            c,
            &[
                (x, y),
                (x + side * 5, y - 4),
                (x + side * 10, y - 5),
                (x + side * 7, y + 1),
                (x + side * 3, y + 2),
            ],
        );
        p.poly(
            c,
            &[
                (x, y),
                (x + side * 6, y + 2),
                (x + side * 5, y + 6),
                (x + side * 2, y + 5),
            ],
        );
        p.line(x, y - 1, x + side * 3, y - 5, c);
        p.dot(x + side * 6, y - 2, VOID);
    }
    p.rect(x - 1, y - 3, 3, 10, c);
}

pub fn lift(level: u8) -> Plate {
    let mut p = Plate::new(123, 156, 0x1b1821);
    let gold = 0xd4954b;
    for x in 2..121 {
        let dx = (x - 61i32).abs();
        let sheen = match dx {
            0..=1 => VOID,
            3 | 5 | 45 | 47 | 56 => gold,
            11..=44 => mix(
                0x4b2d2b,
                0xba7135,
                (1. - (dx - 25).abs() as f32 / 20.) * 0.58,
            ),
            49..=54 => 0x583629,
            _ => 0x352326,
        };
        for y in 23..154 {
            let n = hash(x, y / 17) % 5 - 2;
            let c = if !(33..=148).contains(&y) {
                mix(sheen, VOID, 0.33)
            } else {
                sheen
            };
            p.dot(x, y, shade(c, n));
        }
    }
    for x in [20, 72] {
        frame(&mut p, x, 31, 31, 106, 0x4a2720);
        frame(&mut p, x + 1, 32, 30, 105, 0xc88b45);
        frame(&mut p, x + 4, 35, 24, 47, 0x3a2121);
        p.rect(x + 6, 37, 20, 43, 0x121721);
        for t in 0..6 {
            let y = 38 + t * 7;
            p.line(x + 6, y, x + 15, y + 5, 0xa16c3c);
            p.line(x + 15, y + 5, x + 25, y, 0xb9793b);
        }
        p.rect(x + 15, 37, 2, 43, 0xe8a954);
        for w in [7, 10] {
            p.line(x + 15, 89, x + w, 107, gold);
            p.line(x + w, 107, x + 15, 129, gold);
            p.line(x + 15, 89, x + 30 - w, 107, gold);
            p.line(x + 30 - w, 107, x + 15, 129, gold);
        }
    }
    for y in [4, 20, 22, 141, 146, 153] {
        p.rect(2, y, 119, 1, gold);
        p.rect(2, y + 1, 119, 1, 0x261a1d);
    }
    for side in [-1, 1] {
        for n in 0..3 {
            let x = 61 + side * (24 + n * 6);
            for v in [0, 1] {
                p.line(x, 6 + v, x + side * 6, 12 + v, BRASS);
                p.line(x + side * 6, 12 + v, x, 17 + v, BRASS);
            }
        }
    }
    p.rect(40, 0, 43, 37, 0x25161d);
    p.rect(43, 1, 37, 33, gold);
    p.rect(45, 2, 33, 30, 0x0d202c);
    p.rect(50, 34, 23, 2, 0xd28b44);
    letters(
        &mut p,
        ["B", "1", "2", "3", "4"][level as usize],
        51,
        3,
        4,
        0xffedb5,
    );
    p
}

pub fn door(label: &str, paint: Ink, inside: bool) -> Plate {
    let mut p = Plate::new(80, 132, paint);
    for x in 1..79 {
        for y in 1..131 {
            let grain = hash(x / 2, y / 29) % 8 - 4 + hash(x, y / 5) % 5 - 2;
            let d = x.min(79 - x).min(y.min(131 - y));
            p.dot(
                x,
                y,
                shade(
                    mix(paint, VOID, (1. - d as f32 / 14.).max(0.) * 0.84),
                    grain,
                ),
            );
        }
    }
    for (x, w) in [(8, 29), (43, 29)] {
        for (y, h) in [(9, 55), (74, 45)] {
            frame(&mut p, x, y, w, h, 0x231719);
            frame(&mut p, x + 1, y + 1, w - 2, h - 2, shade(paint, 22));
            frame(&mut p, x + 4, y + 4, w - 8, h - 8, shade(paint, -15));
            p.rect(x + 5, y + 5, w - 10, 2, 0x321d20);
        }
    }
    p.rect(14, 19, 52, 34, VOID);
    p.rect(15, 20, 50, 31, BRASS);
    p.rect(17, 22, 46, 27, 0x0b1722);
    p.rect(18, 20, 44, 1, IVORY);
    letters(&mut p, label, 42 - label.len() as i32 * 9, 25, 3, 0xffe8b2);
    for x in [18, 60] {
        p.rect(x, 34, 2, 2, BRASS);
    }
    p.oval(39, 56, 3, 3, BRASS);
    p.oval(39, 56, 1, 1, 0x131019);
    p.rect(64, 65, 8, 15, 0x382125);
    frame(&mut p, 64, 65, 8, 15, 0x93562d);
    p.oval(67, 69, 5, 4, 0x261c23);
    p.oval(67, 68, 4, 4, BRASS);
    p.rect(65, 65, 4, 2, IVORY);
    p.rect(21, 91, 38, 7, BRONZE);
    p.rect(22, 92, 36, 3, VOID);
    p.rect(22, 96, 36, 1, IVORY);
    if inside {
        return p;
    }
    if label == "2A" {
        for i in 0..80 {
            for y in [57 + i * 3 / 10, 92 - i / 4] {
                p.rect(i, y, 1, 6, 0xf2b53f);
                if (i / 6) % 2 == 0 {
                    p.rect(i, y + 2, 1, 2, 0x312527);
                }
            }
        }
    } else if label == "2B" {
        for j in 0..4 {
            for t in 0..2 {
                p.line(11 + j * 7 + t, 52, 3 + j * 7, 81 - j * 3, 0x1c1319);
            }
        }
        moth(&mut p, 39, 78, 0xbdafa0);
    } else if label == "3A" {
        p.rect(17, 63, 42, 13, 0x2e1b24);
        letters(&mut p, "DARK", 27, 66, 1, 0xff593e);
        p.rect(3, 128, 74, 2, 0xff4222);
    } else if label == "4A" {
        moth(&mut p, 39, 69, IVORY);
        frame(&mut p, 3, 3, 74, 125, BRASS);
    }
    p
}

pub fn plant() -> Plate {
    let mut p = Plate::new(92, 114, 0);
    for i in 0..26 {
        let side = if i % 2 == 0 { -1 } else { 1 };
        let x = 46 + (6 + hash(1, i) % 37) * side;
        let y = 7 + hash(3, i) % 63;
        let peak = (x + 46) / 2;
        let c = [0x31544b, 0x496447, 0x1a3338, 0x223d38, 0x536741][i as usize % 5];
        p.line(46, 96, peak, y + 1, 0x9b8058);
        p.poly(
            c,
            &[(45, 89), (peak - 3, y + 4), (x, y + 9), (peak + 2, y + 15)],
        );
        p.line(x, y + 12, peak, y + 2, shade(c, 23));
        for j in 0..10 {
            let a = x + (peak - x) * j / 10;
            p.line(a, y + 10 - j, a - 3 * side, y + 15 - j / 2, shade(c, 6));
        }
    }
    p.poly(VOID, &[(22, 83), (70, 83), (62, 113), (28, 113)]);
    p.poly(0x7e4131, &[(24, 84), (68, 84), (60, 111), (30, 111)]);
    p.poly(0xb76c40, &[(27, 85), (42, 85), (43, 110), (33, 110)]);
    p.rect(22, 82, 48, 6, 0x442728);
    p.rect(22, 83, 46, 2, BRASS);
    p.rect(25, 83, 20, 1, IVORY);
    p.rect(30, 107, 30, 1, BRASS);
    p
}
