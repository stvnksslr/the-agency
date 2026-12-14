//! Rain outside Bracken House. Floor lighting and road paint live in the texture so
//! that they stay registered to the pavement throughout the arrival.
use crate::{
    art::*,
    game::{DOOR, PARKED},
    sedan,
    shot::LOT,
};
use agency_camera_study::{hall::Set, ink::*};
use bevy::prelude::*;
use std::f32::consts::FRAC_PI_2;

pub const BRIDGE_END: f32 = 22.;
pub const BRIDGE_HALF: f32 = 2.;
pub const PORTAL: f32 = BRIDGE_END - 2.42;

fn road() -> Plate {
    // The wall sits at z = 0. The camera looks down from +Z.
    let mut p = Plate::new(1152, 624, VOID);
    for y in 0..p.h {
        for x in 0..p.w {
            let u = x as f32 / 48. - 12.;
            let z = y as f32 / 48.;
            let tile = hash(x / 7, y / 3);
            let rough = hash(x / 2, y);
            let line = x % 72 == 0 || y % 43 == 0;
            let mut c = shade(0x182936, tile % 5 + rough % 6 - 6);
            if z < 1.84 {
                c = if line {
                    0x172432
                } else {
                    shade(0x414856, hash(x / 72, y / 43) % 9 + tile % 5 - 6)
                };
            } else if z < 2.03 {
                c = if y < 91 { 0x64707a } else { 0x0e1825 };
                if (x % 73) < 2 {
                    c = 0x263344;
                }
            } else {
                let white = (y.abs_diff(169) < 2 || y.abs_diff(318) < 2 || y.abs_diff(463) < 2)
                    && (-7.2..1.31).contains(&u);
                let edges = (x.abs_diff(639) < 3 && (168..465).contains(&y))
                    || (x.abs_diff(240) < 2 && (153..470).contains(&y));
                if (white || edges) && rough % 11 != 5 {
                    c = 0x939484;
                }
                if (u - 5.5).abs() < 0.09 && (y / 31) % 2 == 0 && tile % 9 != 0 {
                    c = 0xc79148;
                }
                if y < 110 && (x % 20) < 14 && rough % 7 > 1 {
                    c = 0x101d29;
                }
                let seam = x / 2 + (y - 220) / 5 + (y / 34) % 3 * 2;
                if seam % 217 == 11 && (y / 15) % 8 < 5 && rough % 5 != 1 {
                    c = 0x091820;
                }
                if ((x / 6 + y / 4) % 47 < 3 && rough % 6 == 0) || hash(x / 8, y / 2) % 41 == 3 {
                    c = shade(c, 7);
                }
            }
            let window = (u + 8.0).rem_euclid(2.61);
            let shine = hash(x / 11, y) % 15;
            let r = (hash(x / 14, y / 3) % 15) as f32 * 0.018;
            let spot = ((u - DOOR.x).powi(2) * 0.68 + (z - 0.4).powi(2) * 0.33).sqrt();
            let gold = (1. - spot / 3.65).max(0.);
            let wet = hash(x / 10, y / 5) % 8 < 6;
            if window > 0.68 && window < 2.2 && z > 1. && wet && shine < 7 {
                c = mix(c, 0x62829a, 0.13 + (shine as f32) * 0.031)
            }
            if u < -3. || u > 4.9 {
                c = mix(c, 0x43809a, ((8. - z) * 0.043).max(0.));
            }
            if gold > 0. {
                c = mix(c, 0xe68434, ((gold * 7.).floor() * 0.104).max(0.));
            }
            let dx = (u - DOOR.x + 0.16 * z).abs();
            let mirror = ((1. - dx / 1.78) * (1. - z / 8.4)).max(0.);
            if dx < 1.8 && z < 8.4 && z > 0.9 && shine < 10 && wet {
                c = mix(
                    c,
                    if dx < 0.8 { 0xffcd71 } else { 0xf58b36 },
                    (mirror * 0.93 + r).min(0.92),
                );
            }
            if z > 2.13 && wet && hash(x / 15, y / 4) % 13 == 1 {
                c = mix(c, 0x0a1927, 0.5);
                if y % 4 == 0 && shine < 6 {
                    c = 0x517285;
                }
            }
            let vignette = ((u.abs() - 5.) / 5.).max(0.) + ((z - 6.2) / 4.).max(0.);
            c = mix(c, 0x070f18, (vignette * 0.86).min(1.));
            // The side and reverse views run all the way to the seawall.
            // Break up the dark edge with the same lamps as the 3D rail.
            if z > 6.7 || u.abs() > 6. {
                let rail = (u - 6.61 * (u / 6.61).round()).abs();
                let edge = (z - 3.84).abs().min((z - 10.05).abs());
                let aft = vec2(rail, (11.16 - z) * 0.59);
                let side = vec2((u.abs() - 9.66) * 0.70, edge);
                let d = if aft.length_squared() < side.length_squared() {
                    aft
                } else {
                    side
                };
                let glow = (1. - d.length() / 1.93).max(0.);
                let glint = if wet && shine < 7 { 0.34 + r } else { 0.06 };
                c = mix(c, 0xd39b62, (glow * 7.).floor() / 7. * glint);
                if z > 7.3 && rail < 0.46 && shine < 6 && wet {
                    c = mix(
                        c,
                        0xffc579,
                        (1. - rail / 0.46) * ((z - 7.3) / 5.).clamp(0., 0.72),
                    );
                }
            }
            if u > 7. && (z - PARKED.y).abs() < BRIDGE_HALF {
                c = approach(c, u, z, x, y);
            }
            p.dot(x, y, c);
        }
    }
    p
}

// Follow the tyre tracks across the joint between the quay and the bridge.
fn approach(base: Ink, u: f32, z: f32, x: i32, y: i32) -> Ink {
    let lane = (z - PARKED.y).abs();
    let shine = hash(x / 8, y) % 19;
    let wet = hash(x / 13, y / 3) % 9;
    let track = (lane - 0.86).abs() < 0.206;
    let mut road = shade(
        if track { 0x101d2b } else { 0x192a38 },
        hash(x / 2, y) % 9 - 4,
    );
    if (lane - 1.61).abs() < 0.05 && wet != 2 {
        road = 0xb5834c;
    }
    if x % 132 < 2 && u > 12. {
        road = 0x071023;
    }
    if shine < 7 && wet < 6 {
        let strength = if track { 0.24 } else { 0.35 };
        road = mix(road, 0x568397, strength);
    }
    let glow = (1. - (u - 9.66).abs() / 1.44).max(0.) * (1. - lane / 2.32);
    if wet > 2 && shine < 11 {
        road = mix(road, 0xffbf71, glow * 0.63);
    }
    if u > BRIDGE_END - 7. {
        let pool = (1. - (u - (BRIDGE_END - 2.8)).abs() / 4.2).max(0.);
        let reflect = (1. - (lane - 1.51).abs() / 0.625).max(0.);
        road = mix(
            road,
            0xff9947,
            pool * reflect * if wet > 5 && shine < 10 { 0.65 } else { 0.1 },
        );
        road = mix(road, VOID, ((u - BRIDGE_END + 2.46) / 2.52).max(0.));
    }
    mix(base, road, ((u - 7.) / 4.4).clamp(0., 1.))
}

// The road on the far bank passes through a brick viaduct. The cutout
// leaves room to see the recessed masonry and the lights inside the arch.
fn viaduct(set: &mut Set) {
    let end = LOT + BRIDGE_END;
    let lane = PARKED.y;
    let mut brick = Plate::new(220, 146, 0);
    for y in 0..brick.h {
        for x in 0..brick.w {
            let dx = (x as f32 - 109.5).abs();
            let r = vec2(dx, ((83 - y) as f32 * 1.54).max(0.)).length();
            if r < 60. {
                continue;
            }
            let row = y / 6;
            let u = x + (row % 2) * 7;
            let face = if r < 69. {
                if !(62.0..67.).contains(&r) {
                    0x516072
                } else {
                    0x344355
                }
            } else if y % 6 == 0 || u % 14 == 0 {
                0x111922
            } else {
                shade(0x242736, hash(u / 14, row) % 10 - 5)
            };
            let glow = 1. - vec2(dx - 76., y as f32 - 72.).length() / 36.;
            brick.dot(x, y, mix(face, 0xff8833, glow.max(0.) * 0.34));
        }
    }
    let angle = Quat::from_rotation_y(-FRAC_PI_2);
    set.panel(brick, [LOT + PORTAL, 1.64, lane], [7.04, 4.67], angle);
    set.trim(
        [end - 1.2, 3.822, lane],
        [2.61, 0.347, 7.33],
        0x131e29,
        0x475368,
    );
    set.block([end - 0.13, 1.74, lane], [0.23, 3.91, 6.9], 0x060c16);
    set.trim(
        [end - 0.67, 0.32, lane],
        [1.18, 1.923, 17.09],
        0x141e2b,
        0x354151,
    );
    let mut depth = Plate::new(104, 92, 0x060c16);
    for i in [41, 28, 18, 12, 8] {
        let fade = i as f32 / 41.;
        for side in [-1, 1] {
            let x = 52 + side * i;
            depth.rect(
                x,
                51 - i / 7,
                1 + i / 16,
                1 + i / 13,
                mix(0x553422, 0xe98643, fade),
            );
            depth.line(52, 53, x, 53 + i / 2, mix(0x0d1320, 0x3b3331, fade));
            depth.line(x, 53 + i / 2, x, 53 - i / 3, 0x18202a);
        }
        depth.rect(
            52 - i / 7,
            53 - i * 3 / 4,
            i / 3,
            1,
            mix(0x263341, 0x93765c, fade),
        );
    }
    set.panel(depth, [end - 1.271, 1.766, lane], [3.966, 3.54], angle);
    for side in [-1., 1.] {
        let z = lane + side * 2.438;
        set.block(
            [end - 1.204, 1.51, lane + side * 2.746],
            [2.39, 4.27, 1.539],
            0x101a2b,
        );
        set.trim(
            [end - 2.444, 0.046, z],
            [0.465, 1.447, 0.64],
            0x152331,
            0x4b505d,
        );
        set.block([end - 2.55, 1.684, z], [0.18, 0.443, 0.17], 0xffcc78);
        crate::light::halo(set, [end - 2.69, 1.685, z], 1.203, 0xff8638, 0.58, true);
        for n in 0..3 {
            set.block(
                [end - 2.138 + n as f32 * 0.77, 1.65, lane + side * 1.953],
                [0.176, 0.086, 0.039],
                0xa46644,
            );
        }
    }
}

fn bridge(set: &mut Set, flat: Quat) {
    viaduct(set);
    let len = BRIDGE_END - 12.;
    let mid = LOT + 12. + len * 0.5;
    let mut deck = Plate::new((len * 48.) as i32, (BRIDGE_HALF * 96.) as i32, VOID);
    for y in 0..deck.h {
        for x in 0..deck.w {
            let z = PARKED.y - BRIDGE_HALF + y as f32 / 48.;
            deck.dot(
                x,
                y,
                approach(0, 12. + x as f32 / 48., z, x + 1152, (z * 48.) as i32),
            );
        }
    }
    let (e, _) = set.panel(deck, [mid, 0., PARKED.y], [len, BRIDGE_HALF * 2.], flat);
    set.commands.entity(e).insert(crate::light::Exposure(0.84));
    set.block(
        [mid, -0.327, PARKED.y],
        [len, 0.65, BRIDGE_HALF * 2.],
        0x111a28,
    );

    // The wide shot looks down past the sea walls and under the landings.
    let mut sea = Plate::new(1104, 420, 0);
    for y in 0..sea.h {
        for x in 0..sea.w {
            let v = hash(x / 8, y);
            let mut c = shade(0x0c1927, hash(x / 13, y / 3) % 7 - 3 + v % 8 - 4);
            if v % 9 == 0 {
                let lamp = hash(x / 61 + 1, y / 54);
                c = mix(
                    c,
                    if lamp % 7 == 2 { 0xe58644 } else { 0x638295 },
                    (lamp % 12) as f32 / 42.,
                );
            }
            sea.dot(x, y, c);
        }
    }
    let (e, _) = set.panel(sea, [LOT, -0.64, 4.], [66., 22.], flat);
    set.commands.entity(e).insert(crate::light::Exposure(1.6));
}

fn brick() -> Plate {
    let mut p = Plate::new(1152, 720, VOID);
    for y in 0..p.h {
        for x in 0..p.w {
            let u = x as f32 / 48. - 12.;
            let v = (p.h - y) as f32 / 48.;
            let col = x + ((y / 10) % 2) * 13;
            let a = col % 26;
            let b = y % 10;
            let tile = hash(col / 26, y / 10);
            let center = (u - DOOR.x).abs();
            let lamp = (((center - 1.62) * 0.81).powi(2) + ((v - 2.04) * 0.69).powi(2)).sqrt();
            let line = a == 0 || b == 0;
            let mut c = if line {
                0x101a24
            } else if b == 1 && tile % 3 != 1 {
                0x4a4851
            } else if v < 0.8 {
                0x1d3439
            } else {
                0x383644
            };
            c = shade(c, tile % 15 - 8 + hash(x / 5, y / 2) % 5 - 2);
            if hash(x / 4, y / 29) % 19 == 1 && !line {
                c = shade(c, -8);
            }
            if lamp < 2.05 {
                c = mix(
                    c,
                    0xff943a,
                    (2.05 - lamp) * (if line { 0.18 } else { 0.37 }),
                );
            }
            if v > 4.15 || v < 0.26 {
                c = mix(c, VOID, if v > 4.35 { 0.25 } else { 0.3 });
            }
            if (u.abs() - 5.).max(0.) > 0. {
                c = mix(c, VOID, ((u.abs() - 5.) * 0.055).min(0.66));
            }
            p.dot(x, y, c);
        }
    }
    p
}
pub fn entrance() -> Plate {
    let mut p = Plate::new(152, 168, 0x201b25);
    for x in [4, 77] {
        p.rect(x, 4, 71, 162, 0x503334);
        frame(&mut p, x + 1, 5, 69, 159, 0xa4542b);
        for y in [8, 127] {
            frame(&mut p, x + 5, y, 61, 32, 0xbf783c);
        }
        for y in 10..122 {
            for a in 7..63 {
                let pane = hash(a / 12, y / 23);
                let high = (1. - ((a - 39) as f32 / 44.).abs()).max(0.);
                let mut c = mix(0x904021, 0xffd67e, high * 0.75 + pane as f32 % 5. * 0.03);
                if (a + 2 * y) % 53 < 9 {
                    c = mix(c, 0xffedaa, 0.32);
                }
                if y > 96 && (pane % 7) < 3 {
                    c = 0x9f542b;
                }
                if a % 18 == 6 || y % 28 == 9 {
                    c = 0x402830;
                }
                p.dot(x + a, y, c);
            }
        }
        frame(&mut p, x + 6, 8, 58, 115, BRASS);
        let h = x + if x == 4 { 54 } else { 12 };
        p.rect(h, 75, 6, 30, 0x391e1c);
        p.rect(h + 1, 76, 3, 27, GOLD);
        p.rect(h + 1, 76, 1, 24, BONE);
        p.rect(x + 7, 130, 57, 25, 0x252832);
        frame(&mut p, x + 9, 132, 53, 22, 0x99603a);
    }
    p
}
fn notice() -> Plate {
    let mut p = Plate::new(40, 61, 0x141823);
    frame(&mut p, 1, 1, 38, 59, 0x9a6e4e);
    letters(&mut p, "FLATS", 6, 5, 1, BONE);
    for i in 0..6 {
        let y = 15 + i * 7;
        p.rect(4, y, 32, 1, 0x37414b);
        for j in 0..8 {
            if hash(i, j) % 5 != 1 {
                p.rect(
                    5 + j * 4,
                    y + 2,
                    3,
                    2,
                    if j > 5 { 0xc98246 } else { 0x75878b },
                );
            }
        }
    }
    p
}
// Curtains, venetian blinds and a different number of occupied rooms on each
// storey. A few lit panes survive in the dark on either side of the entrance.
fn sash(seed: i32, warm: bool) -> Plate {
    let mut p = Plate::new(80, 112, VOID);
    let (light, dark, cloth) = if warm {
        (0xffc36b, 0x7e3829, 0x81362a)
    } else {
        (0x476480, 0x101829, 0x1c2a3c)
    };
    for y in 3..109 {
        for x in 3..77 {
            let side = x.min(79 - x);
            let a = ((x - 46) as f32 / 56.).powi(2) + ((y - 42) as f32 / 77.).powi(2);
            let curtain = 12 + ((y + seed * 5) as f32 / 40.).sin().mul_add(7., 0.) as i32;
            let fill = if side < curtain {
                shade(cloth, if side % 6 <= 2 { 8 } else { -9 })
            } else {
                mix(dark, light, 0.9 - a * 0.78)
            };
            let fill = if y < (seed % 6) * 11 && y % 6 < 3 {
                mix(fill, VOID, 0.56)
            } else {
                fill
            };
            p.dot(x, y, shade(fill, hash(x / 3, y / 8) % 6 - 3));
        }
    }
    if seed % 3 == 0 {
        p.rect(26, 71, 2, 35, VOID);
        p.poly(0x1d1521, &[(15, 76), (21, 60), (31, 60), (39, 76)]);
        p.rect(49, 84, 12, 22, VOID);
    }
    for i in [1, 39, 76] {
        p.rect(i, 1, 3, 110, 0x171921);
    }
    for i in [1, 31, 56, 108] {
        p.rect(2, i, 76, 3, 0x151929);
    }
    frame(&mut p, 0, 0, 80, 112, 0x554b4a);
    p
}

fn balcony(set: &mut Set, x: f32, y: f32, w: f32) {
    set.trim([x, y, 0.55], [w, 0.15, 1.08], 0x121523, 0x42414b);
    for y in [y + 0.24, y + 0.97] {
        set.trim([x, y, 1.02], [w, 0.067, 0.059], 0x0c121c, 0x776454);
        for dx in [-0.49, 0.49] {
            set.block([x + w * dx, y, 0.55], [0.056, 0.059, 0.98], 0x101620);
        }
    }
    let n = (w * 4.8) as i32;
    for j in 0..=n {
        set.block(
            [x + w * (j as f32 / n as f32 - 0.5), y + 0.51, 1.02],
            [if j % 3 == 0 { 0.061 } else { 0.033 }, 0.96, 0.041],
            0x0b121c,
        );
    }
}

// Beyond the facade the low warehouses, distant tenements and lit roofs
// move past each other as the camera follows the car down to the quay.
fn skyline(set: &mut Set) {
    let mut sky = Plate::new(1080, 600, 0);
    for y in 0..sky.h {
        for x in 0..sky.w {
            let cloud = hash((x + y / 2) / 61, y / 8) % 7 - 3;
            let k = (y as f32 / 282.).clamp(0., 1.);
            let tint = mix(0x071123, 0x395469, (k * k * 19.).floor() / 19.);
            sky.dot(x, y, shade(tint, cloud + hash(x / 5, y / 2) % 3 - 1));
        }
    }
    for layer in 0..2 {
        let mut x = -10;
        while x < sky.w {
            let seed = hash(x, layer + 7);
            let top = 141 + layer * 66 + seed % 100;
            let w = 34 + seed % 48;
            let fill = shade(if layer == 0 { 0x1b2b3e } else { 0x101d2f }, seed % 9);
            sky.rect(x, top, w, 367 - top, fill);
            sky.rect(x + 3, top - 3, w - 7, 3, fill);
            if seed % 4 == 1 {
                sky.rect(x + 7, top - 10, w / 2, 10, fill);
                sky.rect(x + 14, top - 34, 2, 28, fill);
                sky.rect(x + 14, top - 35, 2, 2, 0xec6b46);
            }
            if seed % 5 == 0 {
                for a in [0, 8] {
                    sky.rect(x + 15 + a, top - 11, 2, 11, fill);
                }
                sky.rect(x + 12, top - 20, 16, 13, fill);
                sky.poly(
                    fill,
                    &[(x + 10, top - 20), (x + 20, top - 26), (x + 29, top - 20)],
                );
            }
            for i in (x + 7..x + w - 6).step_by(9) {
                for j in (top + 9..340).step_by(14) {
                    let v = hash(i, j) % 19;
                    let light = match v {
                        0 => 0xbf815a,
                        1 | 2 => 0x847369,
                        3 | 4 => 0x48556a,
                        _ => shade(fill, -7),
                    };
                    sky.rect(i, j, 5, 8, light);
                    sky.rect(i, j + 3, 5, 1, fill);
                }
            }
            x += w - 1;
        }
    }
    for y in 341..sky.h {
        for x in 0..sky.w {
            let v = hash(x / 9, y);
            let c = sky.get((x + v % 9 - 4).clamp(0, 1079), 339 - (y - 341) / 2);
            sky.dot(x, y, mix(0x0a1727, c, if v % 3 == 0 { 0.71 } else { 0.22 }));
        }
    }
    let (e, _) = set.panel(sky, [LOT, 4.70, -6.9], [72., 33.34], Quat::IDENTITY);
    set.commands.entity(e).insert(crate::light::Exposure(2.55));
    for side in [-1., 1.] {
        let x = LOT + side * 18.85;
        set.trim([x, 3.11, -3.98], [11.21, 6.26, 2.14], 0x0d1623, 0x37414e);
        set.trim([x, 6.15, -2.81], [11.23, 0.32, 0.42], 0x181b2a, 0x414553);
        set.trim(
            [x + side * 1.73, 6.81, -4.01],
            [1.08, 1.46, 0.95],
            0x101829,
            0x354552,
        );
        for n in 0..9 {
            let a = x + (n as f32 - 4.) * 1.22;
            set.block(
                [a, 4.31, -2.89],
                [0.69, 1.5, 0.11],
                if n % 4 == 1 { 0x8b675a } else { 0x253447 },
            );
            set.block([a, 4.31, -2.82], [0.72, 0.09, 0.08], 0x0c1421);
            set.block([a, 4.31, -2.82], [0.065, 1.51, 0.08], 0x0c1421);
        }
    }
}

pub fn build(mut set: Set<'_, '_, '_>) {
    let front = Quat::IDENTITY;
    let flat = Quat::from_rotation_x(-FRAC_PI_2);
    let street = set
        .commands
        .spawn((
            crate::architecture::Room(crate::game::Scene::Court),
            Transform::default(),
            Visibility::default(),
        ))
        .id();
    set.group = Some(street);
    let (e, _) = set.panel(road(), [LOT, 0., 6.5], [24., 13.], flat);
    set.commands.entity(e).insert(crate::light::Exposure(0.84));
    bridge(&mut set, flat);
    set.group = Some(crate::architecture::Wall::Facade.root(set.commands));
    skyline(&mut set);
    let (e, _) = set.panel(brick(), [LOT, 7.5, 0.], [24., 15.], front);
    set.commands.entity(e).insert(crate::light::Exposure(0.57));
    let entry = LOT + DOOR.x;
    for y in [0.21, 0.83, 3.98, 4.5, 4.72] {
        set.trim([LOT, y, 0.027], [22., 0.118, 0.20], 0x172331, 0x34404d);
    }
    for x in [-8.35, -5.84, -3.33, -0.82, 4.72, 7.23, 9.74] {
        set.trim([LOT + x, 2., 0.109], [0.24, 4., 0.286], 0x1b2733, 0x6b6662);
        set.trim(
            [LOT + x, 0.49, 0.147],
            [0.31, 0.98, 0.32],
            0x1b2733,
            0x616771,
        );
        for y in [0.19, 3.5, 3.64, 3.74] {
            set.trim([LOT + x, y, 0.15], [0.36, 0.073, 0.352], 0x383741, 0x927959);
        }
    }
    for (i, x) in [-9.65, -7.12, -4.58, -2.08, 0.50, 3.18, 5.99, 8.49, 10.95]
        .into_iter()
        .enumerate()
    {
        for level in 0..4 {
            if level == 0 && (i == 4 || i == 5) {
                continue;
            }
            let y = 2.23 + level as f32 * 3.53;
            let seed = i as i32 + 11 * level;
            let warm = matches!(
                seed,
                2 | 6 | 11 | 13 | 14 | 16 | 18 | 23 | 26 | 30 | 33 | 38 | 39
            );
            let x = LOT + x;
            // The sill and lintel cap this recess. A single jamb keeps
            // the thin edge stable as the camera turns during the pullback.
            set.block([x, y, 0.077], [1.99, 2.59, 0.145], 0x211f2a);
            set.panel(sash(seed, warm), [x, y, 0.16], [1.73, 2.44], front);
            set.trim([x, y - 1.30, 0.17], [2.12, 0.13, 0.38], 0x263844, 0x627178);
            set.trim([x, y + 1.32, 0.14], [2.07, 0.18, 0.32], 0x493c3b, 0x88705b);
            if level > 0 && (i == 2 || i == 6 || i == 4 && level == 3) {
                balcony(&mut set, x, y - 1.4, 2.23);
            }
        }
    }
    for y in [7.79, 11.32, 14.64, 14.85, 15.06] {
        set.trim([LOT, y, 0.112], [24., 0.13, 0.38], 0x20202c, 0x6d5546);
    }
    // Roofline, service stairs and fire escapes rise past the third floor.
    for x in [-9.6, -6., 3.76, 8.32] {
        set.trim(
            [LOT + x, 15.46, -0.67],
            [0.53, 1.53, 0.68],
            0x191d29,
            0x62514d,
        );
        set.trim(
            [LOT + x, 16.18, -0.67],
            [0.76, 0.14, 0.87],
            0x1c2131,
            0x736253,
        );
    }
    for j in 0..3 {
        let x = LOT - 7.03;
        let y = 4.33 + j as f32 * 3.53;
        balcony(&mut set, x, y, 2.41);
        for side in [-1., 1.] {
            set.block(
                [x + side * 0.41, y - 1.31, 1.24],
                [0.07, 4.18, 0.06],
                0x0e131d,
            );
        }
        for step in 0..11 {
            set.block(
                [x, y - 2.96 + step as f32 * 0.33, 1.24],
                [0.88, 0.055, 0.08],
                0x0b101b,
            );
        }
    }
    set.trim([entry, 1.58, 0.086], [2.93, 3.16, 0.27], 0x342229, BRASS);
    set.panel(entrance(), [entry, 1.51, 0.257], [2.62, 2.94], front);
    for side in [-1., 1.] {
        let x = entry + side * 1.68;
        set.trim([x, 2.13, 0.28], [0.41, 0.72, 0.29], 0x4f2922, BRASS);
        set.block([x, 2.15, 0.44], [0.259, 0.58, 0.12], 0xffc960);
        set.block([x, 2.17, 0.504], [0.141, 0.51, 0.026], 0xfff1ba);
        crate::light::halo(&mut set, [x, 2.16, 0.566], 1.44, 0xff8d34, 0.44, true);
        for y in [1.92, 2.37] {
            set.trim([x, y, 0.437], [0.33, 0.064, 0.209], 0x472521, GOLD);
        }
        set.trim(
            [entry + side * 1.34, 1.55, 0.29],
            [0.097, 3.12, 0.11],
            0x6b3d2e,
            GOLD,
        );
    }
    set.trim(
        [entry, 3.104, 0.49],
        [4.72, 0.199, 1.127],
        0x142333,
        0x544d48,
    );
    set.trim(
        [entry, 3.512, 0.495],
        [4.61, 0.763, 0.896],
        0x142931,
        0x936439,
    );
    let mut marquee = Plate::new(53, 11, 0x143339);
    letters(&mut marquee, "BRACKEN", 6, 2, 1, 0xffdfa0);
    for x in [2, 50] {
        marquee.line(x, 3, x, 7, 0x81542f);
        marquee.rect(x - 1, 5, 3, 1, 0x996e3b);
        marquee.dot(x, 5, 0xffdb8b);
    }
    set.panel(marquee, [entry, 3.52, 0.953], [4.51, 0.79], front);
    set.panel(notice(), [entry + 2.243, 1.69, 0.26], [0.82, 1.28], front);
    set.panel(
        house_clock(),
        [entry - 2.19, 2.36, 0.26],
        [0.72, 0.72],
        front,
    );
    set.group = Some(street);
    for n in 0..2 {
        let x = LOT - 5.11 + n as f32 * 0.96;
        set.trim([x, 0.474, 0.81], [0.83, 0.945, 0.775], 0x101f30, 0x425064);
        set.trim([x, 1.014, 0.82], [0.874, 0.11, 0.80], 0x192d37, 0x4b6264);
        for j in 0..5 {
            set.block(
                [x - 0.32 + j as f32 * 0.153, 0.46, 1.203],
                [0.07, 0.84, 0.03],
                0x273848,
            );
        }
    }
    // Enamel parking sign and perimeter bollards, outside the walk mesh.
    set.trim(
        [LOT - 6.95, 1.35, 3.23],
        [0.095, 2.73, 0.093],
        0x131e2b,
        0x9f855c,
    );
    set.panel(
        sign("P", 0xe3dbbc, 0x124259),
        [LOT - 6.95, 2.34, 3.31],
        [0.76, 0.76],
        front,
    );
    for x in [-8.20, -5.40, -2.60, 0.20, 3.00, 5.80] {
        set.trim(
            [LOT + x, 0.342, 9.19],
            [0.18, 0.684, 0.18],
            0x0e1824,
            0x566774,
        );
        // Wrap the band around the raised metal edge, including the shaded
        // return on the right face. Both need their own depth in close view.
        set.block([LOT + x, 0.565, 9.19], [0.194, 0.08, 0.194], 0xdb8547);
    }
    crate::architecture::waterfront(&mut set);
    sedan::build(&mut set);
}
