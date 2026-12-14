//! Original world-space surfaces. A small set with fixed light can afford
//! painted light and contact shadows at the material's own pixel pitch.
use crate::ink::*;

pub fn floor(glass: bool) -> Plate {
    floor_with_shadow(glass, true)
}

pub fn floor_with_shadow(glass: bool, fixed_actor: bool) -> Plate {
    // X -6..6. Z 0..9 or -9..0 in the mirror stage.
    let mut p = Plate::new(672, 504, VOID);
    for y in 0..p.h {
        for x in 0..p.w {
            let u = x % 28;
            let v = y % 28;
            let a = x / 28;
            let b = y / 28;
            let key = hash(a, b);
            let px = x as f32 / 56. - 6.;
            let z = y as f32 / 56. - if glass { 9. } else { 0. };
            let wear = hash(x / 3 + y / 2, y / 3);
            let shade_a = key % 9 - 4 + if wear % 14 == 0 { 3 } else { 0 };
            let dark = (a + b) % 2 == 0;
            let line = u == 0 || v == 0;
            let mut c = if dark { 0x1a2b2e } else { 0x555453 };
            if line {
                c = 0x112127;
            }
            if (v == 1 || u == 1) && wear % 7 < 4 {
                c = shade(c, 8)
            }
            c = shade(c, shade_a);
            if glass {
                let t = (0.04 + z.abs() * 0.25).min(0.95);
                c = mix(c, 0x08202b, 0.56);
                c = mix(c, VOID, 0.42 + 0.53 * t);
                if (x - 268).abs() < 10 && hash(x / 2, y) % 7 == 1 {
                    c = 0x182f41
                }
                p.dot(x, y, c);
                continue;
            }
            let edge = ((px + 5.5).min(5.4 - px).min(z) * 2.4).clamp(0., 1.);
            let falloff = (((px + 0.7) / 7.).powi(2) + ((z - 2.6) / 6.4).powi(2)).min(1.);
            c = mix(c, VOID, (1. - edge) * 0.65 + (falloff * 6.).round() * 0.09);
            if z < 0.25 || (px < -2.55 && z < 1.) || (px > 2.6 && z < 0.81) {
                c = mix(c, VOID, 0.66)
            }
            // Warm spill and a broken band of reflected light below the counter.
            let warm = (((px + 3.58) * 0.57).powi(2) + ((z - 0.8) * 0.37).powi(2)).sqrt();
            if warm < 1.25 && !line {
                c = mix(c, 0xbe7236, ((1.25 - warm) * 7.).floor() * 0.068)
            }
            let glint = (px + 3.48 - 0.18 * z).abs() + 0.013 * (hash(y, 9) % 12) as f32;
            if glint < 0.44 && z > 0.94 && z < 3.9 && hash(x / 7, y) % 10 < 6 && !line {
                c = mix(
                    c,
                    if glint < 0.26 { 0xffc665 } else { 0xdf8034 },
                    (4. - z) * 0.22,
                )
            }
            // Cross-cast from the arched windows. The grating stays in world space.
            let beam = z + 0.23 * (px + 5.4);
            let pane = beam.rem_euclid(2.35);
            if beam > 2.35 && beam < 7.0 && px < 0.1 + z * 0.18 && pane > 0.17 && pane < 2.02 {
                let bars = pane % 0.61 < 0.057 || ((px + 5.5) % 1.92 < 0.105);
                let mut light = (0.12 - px * 0.10).max(0.04);
                if bars {
                    light *= 0.14;
                }
                if line {
                    light *= 0.42;
                }
                let tone = if dark { 0x32678b } else { 0x76acc0 };
                c = mix(c, tone, (light * 11.).round() / 11.);
                if !bars && wear % 31 < 2 && px < -1.6 {
                    c = mix(c, 0xa4b6bf, 0.22)
                }
            }
            // The water stops in a closed ring at the stand. Dry approach.
            let dx = px - 0.35;
            let dz = z - 0.92;
            let wet = (dx * dx + dz * dz * 1.54).sqrt() + 0.014 * (hash(x / 4, y / 3) % 8) as f32;
            if wet < 0.75 {
                c = mix(c, 0x0c1c26, 0.55);
                if (0.685..0.746).contains(&wet) && hash(x / 4, y) % 6 < 3 {
                    c = 0x5d7783;
                }
                if dx.abs() < 0.09 && dz > 0.09 && hash(x / 4, y) % 5 != 0 {
                    c = mix(c, RED, 0.78)
                }
                if dx.abs() < 0.165 && dz > 0. && hash(x / 4, y) % 7 == 0 {
                    c = mix(c, GOLD, 0.66)
                }
            }
            // Grazing reflections from the brass sill break at tile seams.
            let reflection = (dx - 0.21 * dz).abs();
            if dz > 0.03 && dz < 2.05 && !line && !dark && hash(x / 10, y) % 5 < 3 {
                let f = (1. - 0.46 * dz) * (1. - 0.57 * reflection).max(0.);
                c = mix(c, 0xba8553, (f * 6.).floor() / 24.);
            }
            if dx * dx + dz * dz < 0.05 {
                c = VOID;
            }
            // A thin dark contact and a wider, offset shadow for the agent.
            let ax = px + 0.235;
            let az = z - 4.02;
            let along = ax * 0.81 + az * 0.59;
            let across = ax * 0.59 - az * 0.81;
            if fixed_actor && ((along - 0.61) / 0.98).powi(2) + (across / 0.258).powi(2) < 1. {
                c = mix(c, VOID, 0.67)
            }
            if fixed_actor && (ax / 0.325).powi(2) + (az / 0.19).powi(2) < 1. {
                c = 0x0a121b;
            }
            if z > 6.45 {
                c = mix(c, VOID, ((z - 6.4) * 0.5).min(0.8));
            }
            p.dot(x, y, c);
        }
    }
    p
}
pub fn masonry(side: bool) -> Plate {
    let mut p = Plate::new(768, 256, 0);
    for y in 0..256 {
        for x in 0..768 {
            let u = x as f32 / 64. - 6.;
            let h = 4. - y as f32 / 64.;
            if !side && (-1.42..2.57).contains(&u) && (0.46..3.08).contains(&h) {
                continue;
            }
            let patch = hash(x / 6, y / 8);
            let speck = hash(x / 2, y / 3);
            let wear = patch % 17 == 0 || hash(x / 15, y / 13) % 29 == 3;
            let mut c = if y < 166 {
                let delta = hash(x / 24, y / 18) % 5 + patch % 6 - 5;
                let d = if wear && speck % 7 < 4 {
                    -22
                } else if speck % 47 == 0 {
                    -10
                } else {
                    0
                };
                shade(if side { 0x414958 } else { 0x978166 }, delta + d)
            } else {
                let tx = (x + ((y / 14) % 2) * 12) % 24;
                let ty = (y - 166) % 14;
                let id = hash((x + ((y / 14) % 2) * 12) / 24, y / 14);
                let mut t = shade(TILE, id % 11 - 7);
                if ty == 0 || tx == 0 {
                    t = 0x101d21;
                }
                if (ty == 1 || tx == 1) && speck % 5 < 3 {
                    t = 0x426065;
                }
                if ty == 13 || tx == 23 {
                    t = 0x142527;
                }
                if wear && speck % 19 < 2 {
                    t = 0x725945
                }
                t
            };
            if y == 164 || y == 167 {
                c = 0x10171d
            }
            if y == 165 {
                c = if patch % 3 == 0 { GOLD } else { BRASS }
            }
            if y > 245 {
                c = 0x172026
            }
            if y > 252 {
                c = VOID
            }
            let dim = if side {
                0.42
            } else {
                0.13 + 0.035 * u.abs() + (0.16 - 0.08 * h).max(0.)
            };
            c = mix(c, VOID, dim);
            let lamp = ((u + 2.4).powi(2) * 0.25 + (h - 2.).powi(2) * 0.44).sqrt();
            if !side && lamp < 1.3 {
                c = mix(
                    c,
                    if y < 166 { 0xffcf82 } else { 0x836440 },
                    ((1.3 - lamp) * 6.).floor() / 13.,
                );
            }
            if !side && (2.92..3.15).contains(&u) {
                c = mix(c, 0x281e23, 0.47)
            }
            if y < 16 {
                c = mix(c, 0x131923, 0.4)
            }
            p.dot(x, y, c);
        }
    }
    p
}

pub fn window(mirror: bool) -> Plate {
    let mut p = Plate::new(120, 188, 0);
    for y in 0..188 {
        for x in 0..120 {
            let a = x - 60;
            let b = (56 - y).max(0);
            if a * a + b * b > 3460 {
                continue;
            }
            let g = hash(x / 8, y / 6);
            let mut c = mix(0x172b47, 0x48748a, ((y / 15) as f32) / 12.);
            let wave = hash(x / 9, y);
            let tower = hash(x / 12, 4);
            if y > 99 + tower % 20 {
                c = 0x152b3a;
                if x % 13 < 3 && y % 11 < 3 && g % 12 < 3 {
                    c = 0xd99342;
                }
            }
            if y > 132 {
                c = if wave % 5 == 0 { 0x3d6272 } else { 0x223f57 };
                if (x - 27).abs() < 3 + hash(y, 0) % 9 && wave % 6 < 3 {
                    c = 0xd68b41;
                }
            }
            if hash(x, y / 7) % 73 == 1 {
                c = shade(c, 12)
            }
            let upright = (x + 1) % 30 < 3 || (x - 60).abs() < 3;
            let cross = (y - 53).abs() < 3 || y % 42 == 10 || y % 42 == 11;
            let arch = a * a + b * b > 2820;
            if upright || cross || arch || y > 181 {
                c = VOID;
            }
            if (!upright && x % 30 == 2 || y % 42 == 12) && !arch && g % 3 != 0 {
                c = 0x587183;
            }
            if arch && a * a + b * b < 3020 && g % 5 != 1 {
                c = 0x7b5d3c
            }
            if mirror {
                c = mix(c, 0x040c13, 0.67);
            }
            p.dot(x, y, c);
        }
    }
    p
}

pub fn counter() -> Plate {
    let mut p = Plate::new(201, 186, 0x110f18);
    for y in 0..186 {
        for x in 0..201 {
            let d = ((x - 100) * (x - 100) + ((92_i32 - y).max(0)).pow(2)) as f32;
            if d > 9760. && y < 92 {
                p.dot(x, y, 0);
                continue;
            }
            let v = hash(x / 3, y / 9);
            let c = if d > 8850. && y < 92 {
                shade(0x4c342d, v % 14 - 6)
            } else if y < 68 {
                shade(0x241e21, v % 8 - 6)
            } else {
                shade(0x1d1720, hash(x / 10, y / 6) % 5 - 4)
            };
            p.dot(x, y, c)
        }
    }
    for y in [82, 122, 162] {
        for (i, &x) in [7, 53, 116, 151].iter().enumerate() {
            let w = if i == 1 { 36 } else { 31 };
            let h = 17 + hash(x, y) % 12;
            let leather = [0x613a2d, 0x493a31, 0x31313a, 0x774532][(hash(x, y) % 4) as usize];
            p.rect(x + w / 2 - 5, y - h - 5, 12, 6, 0x574134);
            p.rect(x + w / 2 - 3, y - h - 3, 8, 4, 0x201920);
            p.rect(x, y - h, w, h, leather);
            p.rect(x, y - h, w, 1, 0x976142);
            p.rect(x, y - h + 6, w, 1, 0x25171a);
            for b in [x + 5, x + w - 7] {
                p.rect(b, y - h, 3, h, 0x302226);
                p.rect(b, y - h + 6, 3, 2, BRASS);
            }
            if i % 2 == 0 {
                p.rect(x + 9, y - h + 3, 6, 4, 0xa88855);
            }
        }
        p.rect(3, y, 193, 4, 0x3d2926);
        p.rect(4, y, 193, 1, 0xb36f3d);
    }
    for y in 0..186 {
        for x in 0..201 {
            let c = p.get(x, y);
            if c == 0 {
                continue;
            }
            let d = (((x - 103) as f32 / 85.).powi(2) + ((y - 156) as f32 / 103.).powi(2)).sqrt();
            p.dot(x, y, mix(c, 0x090e14, 0.21 + (d * 10.).floor() * 0.039));
            if y < 48 && x % 13 < 2 {
                p.dot(x, y, 0x0b1016)
            }
            if (52..84).contains(&y) && ((x + y) % 12 == 0 || (x - y) % 12 == 0) {
                p.dot(x, y, 0x94582b)
            }
        }
    }
    for y in [47, 50, 84, 87] {
        p.rect(0, y, 201, 3, 0x583323);
        p.rect(1, y, 200, 1, 0xcf873e);
    }
    p
}
