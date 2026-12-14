//! Bracken House fixtures seen at arm's length from the shoulder lens.
use super::*;
use crate::craft::{leather, timber};

pub(super) fn keys(s: &mut Set, x: f32) {
    let tenants = x < -3.;
    s.trim([x, 1.79, 0.09], [0.77, 1.26, 0.11], WOOD, BRASS);
    let mut p = timber(82, 133, 0x472728, if tenants { 9 } else { 7 });
    frame(&mut p, 2, 2, 78, 129, 0xb27a44);
    frame(&mut p, 4, 4, 74, 125, 0x1c1521);
    for (i, tag) in if tenants {
        ["2A", "2B", "3A", "3B", "4A", "B"]
    } else {
        ["01", "02", "03", "04", "05", "06"]
    }
    .into_iter()
    .enumerate()
    {
        let u = 23 + (i % 2) as i32 * 36;
        let v = 10 + (i / 2) as i32 * 39;
        let c = if tenants && i == 0 {
            0xa33f2b
        } else {
            0xbd8b4b
        };
        p.rect(u - 12, v, 24, 13, VOID);
        p.rect(u - 11, v + 1, 22, 10, c);
        p.rect(u - 10, v + 1, 20, 1, IVORY);
        letters(
            &mut p,
            tag,
            u - if tag == "B" { 3 } else { 5 },
            v + 3,
            1,
            if tenants && i == 0 { BONE } else { VOID },
        );
        p.oval(u + 1, v + 16, 3, 3, VOID);
        p.oval(u, v + 15, 2, 2, BRASS);
        p.dot(u, v + 14, IVORY);
        // Nell lent out this key. A mark remains on the backboard.
        if tenants && i == 0 {
            p.oval(u, v + 19, 5, 4, 0x5d3530);
            p.rect(u - 1, v + 22, 3, 9, 0x5d3530);
            continue;
        }
        let tint = if i % 2 == 0 { 0xc48d4a } else { 0xc5bba7 };
        let lean = hash(i as i32, 32) % 5 - 2;
        for (dx, dy, ink) in [(2, 2, VOID), (0, 0, tint)] {
            let (a, b) = (u + dx, v + dy + 19);
            p.oval(a, b, 5, 5, ink);
            p.oval(a, b, 3, 3, 0x372024);
            for k in -1..=1 {
                p.line(a + k, b + 5, a + k + lean, b + 15, ink);
            }
            p.rect(a + lean, b + 10, 5, 2, ink);
            p.rect(a + lean, b + 13, 6, 3, ink);
        }
        p.line(u - 4, v + 18, u - 2, v + 15, IVORY);
        p.line(u - 1, v + 24, u - 1 + lean, v + 32, IVORY);
    }
    s.panel(p, [x, 1.79, 0.154], [0.753, 1.231], FRONT);
    for y in [1.163, 2.415] {
        s.trim([x, y, 0.127], [0.82, 0.055, 0.159], LACQUER, BRONZE);
    }
    for a in [-0.166, 0.166] {
        for b in [1.345, 1.707, 2.066] {
            s.trim(
                [x + a, b + 0.201, 0.176],
                [0.025, 0.027, 0.068],
                BRONZE,
                GOLD,
            );
        }
    }
}

/// Paired woodcuts of the same quay in three house palettes.
fn woodcut(scene: Scene, left: bool) -> Plate {
    let mut p = Plate::new(70, 95, 0x221820);
    let (sky, cloud, moon, ink, spot) = match scene {
        Scene::Second => (0x244756, 0x73918b, 0xffcb72, 0x101f2c, 0xb0492c),
        Scene::Third => (0x232c43, 0x516b75, 0xebae66, 0x12182a, 0x9e4832),
        _ => (0x411c30, 0x945044, 0xe4ab61, 0x191523, 0xa2342b),
    };
    let seed = scene.level() as i32 * 12 + left as i32;
    let sun = if left { 44 } else { 26 };
    for y in 6..86 {
        for x in 5..65 {
            let k = hash(x / 9, y + seed) % 19 - 9;
            let line = if y < 61 {
                mix(sky, cloud, (y / 6) as f32 * 0.097)
            } else {
                mix(ink, cloud, if k > 4 { 0.42 } else { 0.17 })
            };
            p.dot(x, y, shade(line, k / 2));
        }
    }
    p.oval(sun, 32, 16, 16, moon);
    for y in [19, 22, 35, 40, 43, 46] {
        let x = (hash(seed, y) % 30) + 8;
        p.rect(x, y, 24, 1, mix(cloud, moon, 0.32));
    }
    for i in 0..14 {
        let y = 49 + hash(i, seed) % 10;
        p.rect(i * 5, y, 6, 62 - y, mix(ink, cloud, 0.34));
        if i % 3 == 0 {
            p.rect(i * 5 + 2, y + 3, 2, 2, moon);
        }
    }
    for i in 0..8 {
        p.rect(
            sun - 10 + hash(i, seed) % 12,
            63 + i * 3,
            hash(seed, i) % 12 + 3,
            1,
            mix(moon, ink, 0.34),
        );
    }
    match (scene, left) {
        (Scene::Second, true) | (Scene::Third, false) => {
            p.poly(ink, &[(0, 51), (31, 57), (48, 72), (0, 69)]);
            p.poly(ink, &[(19, 31), (27, 31), (33, 58), (13, 58)]);
            p.poly(moon, &[(20, 32), (24, 32), (24, 56), (16, 56)]);
            p.rect(14, 49, 14, 4, spot);
            p.rect(17, 39, 10, 4, spot);
            p.rect(16, 23, 14, 10, ink);
            p.rect(18, 24, 10, 6, moon);
            p.rect(20, 24, 1, 6, ink);
            p.poly(ink, &[(13, 23), (23, 15), (33, 23)]);
            p.line(23, 13, 23, 19, ink);
            p.rect(13, 32, 20, 2, ink);
            p.poly(
                mix(moon, cloud, 0.40),
                &[(28, 26), (63, 19), (63, 36), (28, 28)],
            );
        }
        (Scene::Second, false) => {
            p.poly(ink, &[(10, 54), (58, 54), (50, 65), (19, 65)]);
            p.rect(14, 56, 40, 3, spot);
            p.rect(19, 43, 30, 11, ink);
            p.rect(22, 40, 20, 4, moon);
            p.rect(26, 30, 7, 11, ink);
            p.rect(26, 34, 7, 3, spot);
            for u in (22..47).step_by(5) {
                p.rect(u, 46, 3, 4, moon);
            }
            p.rect(46, 25, 2, 22, ink);
            p.line(47, 28, 59, 53, ink);
            p.line(47, 28, 11, 53, ink);
            p.line(11, 66, 55, 66, moon);
        }
        (Scene::Third, true) => {
            p.rect(21, 27, 4, 38, ink);
            p.line(22, 34, 9, 66, ink);
            p.line(23, 34, 35, 66, ink);
            p.rect(17, 32, 12, 7, ink);
            p.rect(19, 33, 5, 3, moon);
            for i in 0..4 {
                p.line(6, 34 + i, 58, 21 + i, ink);
            }
            p.line(6, 34, 22, 18, ink);
            p.line(22, 18, 58, 21, ink);
            p.line(56, 25, 56, 48, ink);
            p.rect(51, 48, 10, 6, spot);
            p.rect(5, 63, 32, 8, ink);
        }
        (_, true) => {
            for (x, y, r) in [(32, 28, 13), (19, 37, 7), (45, 39, 8)] {
                p.rect(x - r, y, r * 2, 65 - y, ink);
                p.poly(ink, &[(x - r - 3, y), (x, y - 12), (x + r + 3, y)]);
                for b in (y + 4..60).step_by(7) {
                    for a in (x - r + 3..x + r - 1).step_by(6) {
                        if hash(a, b) % 4 == 0 {
                            p.rect(a, b, 3, 4, moon);
                        }
                    }
                }
            }
            p.poly(ink, &[(2, 58), (65, 57), (65, 67), (4, 72)]);
        }
        _ => {
            moth(&mut p, 26, 32, ink);
            for x in [13, 24, 47, 53] {
                let y = 45 + hash(x, seed) % 8;
                p.rect(x - 3, y, 7, 65 - y, ink);
                p.poly(ink, &[(x - 4, y), (x, y - 12), (x + 4, y)]);
                p.rect(x - 1, y + 1, 2, 6, spot);
            }
        }
    }
    for k in 0..6 {
        frame(
            &mut p,
            k,
            k,
            70 - 2 * k,
            95 - 2 * k,
            [VOID, BRONZE, WOOD, BRASS, ink, ink][k as usize],
        );
    }
    p
}
pub(super) fn hall_prints(s: &mut Set, scene: Scene) {
    for x in [-1.26, 1.26] {
        s.trim([x, 1.94, 0.084], [0.898, 1.224, 0.107], LACQUER, BRONZE);
        s.panel(woodcut(scene, x < 0.), [x, 1.94, 0.15], [0.86, 1.17], FRONT);
        s.trim([x, 1.38, 0.163], [0.32, 0.053, 0.037], BRONZE, IVORY);
    }
}

pub(super) fn parcel(s: &mut Set, at: Vec3, seed: i32, c: Ink) {
    let mut p = timber(74, 56, c, seed);
    p.rect(2, 4, 70, 1, shade(c, -26));
    p.rect(2, 50, 70, 1, shade(c, -24));
    p.rect(32, 0, 12, 13, 0xd09354);
    p.rect(32, 43, 12, 13, 0xd09354);
    p.rect(24, 12, 42, 30, 0x5b3229);
    p.rect(23, 11, 42, 29, 0xe8c88e);
    letters(&mut p, "3A", 27, 14, 1, VOID);
    p.rect(43, 14, 18, 7, 0xb45636);
    for j in 0..3 {
        p.rect(27, 25 + 4 * j, 18 + hash(seed, j) % 16, 2, 0x693b29);
    }
    for x in [8, 16] {
        p.rect(x - 1, 28, 3, 11, LACQUER);
        p.poly(LACQUER, &[(x - 4, 30), (x, 23), (x + 4, 30)]);
    }
    p.rect(5, 40, 16, 2, LACQUER);
    s.panel(
        p,
        (at + Vec3::X * 0.435).to_array(),
        [0.643, 0.504],
        Quat::from_rotation_y(FRAC_PI_2),
    );
}

pub(super) fn travel_case(s: &mut Set, x: f32, z: f32, h: f32, c: Ink) {
    let height = (h * 86.) as i32;
    for (yaw, w, dx, dz) in [
        (PI, 74, 0., -0.283),
        (-FRAC_PI_2, 47, -0.44, 0.),
        (0., 74, 0., 0.283),
    ] {
        let mut p = leather(c, w, height, false);
        let band = 0x352027;
        for y in [3, height - 10] {
            for a in [1, w - 9] {
                p.rect(a, y, 8, 7, band);
                p.rect(a + 1, y + 1, 6, 5, BRONZE);
                p.rect(a + 2, y + 2, 4, 2, 0xdeb271);
                p.rect(a + 3, y + 3, 2, 2, band);
            }
        }
        for y in (10..height - 10).step_by(4) {
            for u in [4, w - 5] {
                p.rect(u, y, 1, 2, shade(c, 43));
            }
        }
        p.rect(1, 13, w - 2, 4, band);
        if dx != 0. {
            p.rect(13, 20, 21, 11, band);
            p.rect(15, 22, 17, 7, 0xbfa778);
            p.rect(16, 24, 12, 2, 0x725041);
            p.rect(20, 26, 9, 1, 0x47221b);
            let b = height - 17;
            p.oval(28, b, 10, 8, 0xb48552);
            p.oval(28, b, 8, 7, 0x2b4747);
            p.poly(0xd4ae73, &[(22, b + 3), (27, b - 5), (34, b + 3)]);
            p.rect(23, b + 4, 10, 1, 0xcc7645);
        } else {
            p.rect(31, 12, 12, 10, BRONZE);
            p.rect(32, 13, 10, 2, IVORY);
            p.rect(35, 16, 4, 4, VOID);
            p.rect(36, 18, 2, 3, VOID);
        }
        s.panel(
            p,
            [x + dx, h * 0.5, z + dz],
            [w as f32 / 86., h - 0.016],
            Quat::from_rotation_y(yaw),
        );
    }
}
