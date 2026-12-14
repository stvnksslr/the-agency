//! Glazing and upholstery. Each front window and its mirror are a unit with
//! its lower door. Only the weather seals and pillars belong to the roof.
use super::{
    BLACK, CHROME, PAINT,
    mesh::{Skin, linear},
};
use crate::arrival::LATCH_X;
use agency_camera_study::ink::*;
use bevy::prelude::*;
use std::f32::consts::TAU;

fn glass(s: &mut Skin, corners: [Vec3; 4], driver: bool, warm: bool) {
    let [a, b, c, d] = corners;
    let at = |u: f32, v: f32| a.lerp(b, u).lerp(d.lerp(c, u), v);
    let amber = if warm { 0x946145 } else { 0x254358 };
    let clear = if driver { 0.30 } else { 0.64 };
    for (lo, hi, lower, upper) in [
        (0., 0.13, (0x122433, clear + 0.21), (0x213e50, clear)),
        (0.13, 0.70, (0x213e50, clear), (0x122a40, clear + 0.04)),
        (
            0.70,
            0.84,
            (0x0f1e30, clear + 0.12),
            (0x0e1c2c, clear + 0.18),
        ),
        (0.84, 1., (0x09101d, clear + 0.21), (0x0a0e17, clear + 0.27)),
    ] {
        s.rgba(
            [at(0., lo), at(1., lo), at(1., hi), at(0., hi)],
            [
                linear(lower.0, lower.1),
                linear(mix(lower.0, amber, 0.33), lower.1),
                linear(mix(upper.0, amber, 0.22), upper.1),
                linear(upper.0, upper.1),
            ],
        );
    }
    // Reflected transoms and beads of water move with the pane.
    let reflection = if warm { 0xf3ae64 } else { 0x74adbc };
    for (u, w, strength) in [
        (0.055, 0.018, 0.20),
        (0.092, 0.081, 0.12),
        (0.52, 0.19, 0.14),
        (0.73, 0.021, 0.21),
    ] {
        let shift = 0.233;
        s.rgba(
            [
                at(u, 0.02),
                at(u + w, 0.02),
                at(u + w + shift, 0.98),
                at(u + shift, 0.98),
            ],
            [
                linear(reflection, strength),
                linear(reflection, strength),
                linear(0x79b5c4, 0.026),
                linear(0x79b5c4, 0.026),
            ],
        );
    }
    let width = a.distance(b);
    let seed = (a.x * 100.) as i32;
    for i in 1..(width * 37.) as i32 {
        let k = hash(i, seed);
        let u = 0.04 + (k % 908) as f32 * 0.001;
        let v = 0.1 + ((k / 921) % 800) as f32 * 0.001;
        let w = 0.008 / width;
        let h = if k % 5 == 0 { 0.057 } else { 0.02 };
        s.rgba(
            [at(u, v), at(u + w, v), at(u + w, v + h), at(u, v + h)],
            [
                linear(0xa7d4dc, 0.41),
                linear(0x96c4d8, 0.48),
                linear(CHROME, 0.03),
                linear(CHROME, 0.),
            ],
        );
    }
}

fn side_window(x: f32, h: f32, side: f32) -> Vec3 {
    vec3(x, h, side * (0.899 - (h - 0.915) * 0.327))
}

fn trim(s: &mut Skin, points: [Vec3; 4], side: f32) {
    for i in 0..4 {
        let a = points[i];
        let b = points[(i + 1) % 4];
        let shift = Vec3::Z * side;
        s.bead(a, b, 0.024, BLACK);
        s.bead(a + shift * 0.014, b + shift * 0.014, 0.015, 0x31455a);
        s.bead(
            a + shift * 0.026,
            b + shift * 0.026,
            0.007,
            if i == 0 { 0xb7c3b9 } else { CHROME },
        );
    }
}

pub(super) fn front_door(s: &mut Skin, pane: &mut Skin, side: f32) {
    super::body::door_skin(s, side);
    let f = |x, y| side_window(x, y, side);
    let points = [
        f(-1.006, 0.918),
        f(LATCH_X - 0.023, 0.918),
        f(LATCH_X - 0.023, 1.405),
        f(-0.373, 1.405),
    ];
    let [a, b, c, d] = points;
    trim(s, points, side);
    glass(pane, points, side > 0., false);
    // Folded mirror housing on the triangular sail.
    let base = a.lerp(b, 0.161);
    let top = a.lerp(d, 0.283);
    s.face([a, base, top, top], 0x111b26);
    s.bead(base, top, 0.011, 0x3c5164);
    s.bead(
        a.lerp(b, 0.12),
        vec3(-0.872, 0.974, 1.032 * side),
        0.036,
        PAINT,
    );
    let mirror = |u: f32, v: f32| {
        vec3(
            -0.815 - u * 0.103,
            0.977 + v * 0.064,
            side * (0.98 + u * 0.234),
        )
    };
    let outline = [
        mirror(0., -0.82),
        mirror(0.90, -1.),
        mirror(1., -0.49),
        mirror(1., 0.66),
        mirror(0.86, 1.),
        mirror(0.08, 0.94),
        mirror(0., 0.55),
    ];
    let center = mirror(0.49, 0.);
    let face = |p: Vec3| p.lerp(center, 0.22) + vec3(0.005, 0., 0.);
    let back = |p: Vec3| p.lerp(center, 0.25) + vec3(-0.143, 0.011, 0.);
    for i in 0..outline.len() {
        let p = outline[i];
        let q = outline[(i + 1) % outline.len()];
        s.face(
            [p, q, back(q), back(p)],
            if i >= 3 { 0x425a69 } else { PAINT },
        );
        s.face([p, q, face(q), face(p)], 0x09121c);
        s.face(
            [face(p), face(q), face(center), face(center)],
            if i >= 3 { 0x6291a0 } else { 0x263646 },
        );
        s.face([back(p), back(q), back(center), back(center)], 0x1c3142);
    }
    // The integral rear channel and striker have thickness when seen end-on.
    s.bead(
        b - Vec3::Z * 0.032 * side,
        c - Vec3::Z * 0.032 * side,
        0.026,
        0x171d27,
    );
    s.block(
        vec3(LATCH_X + 0.004, 0.711, 0.889 * side),
        vec3(0.011, 0.091, 0.052),
        BLACK,
    );
    s.block(
        vec3(LATCH_X + 0.011, 0.718, 0.885 * side),
        vec3(0.008, 0.028, 0.035),
        0x97a0a1,
    );
}

fn roof(s: &mut Skin) {
    // A shallow compound curve catches a thin blue edge along each gutter.
    let section = [
        (-0.47, 1.439, 0.724),
        (-0.396, 1.47, 0.747),
        (-0.23, 1.486, 0.758),
        (0.079, 1.491, 0.756),
        (0.54, 1.49, 0.751),
        (0.877, 1.478, 0.746),
        (0.968, 1.462, 0.736),
        (1.043, 1.432, 0.729),
    ];
    let cross = [
        (0., 0.017, 0x152738),
        (0.52, 0.012, 0x1d3142),
        (0.79, 0.01, 0x304354),
        (0.88, 0.005, 0x1b3040),
        (0.94, 0., 0x0b1725),
        (0.964, 0.007, 0x567484),
        (0.988, -0.009, 0x2d4559),
        (1., -0.029, 0x0d1524),
        (1., -0.058, BLACK),
    ];
    for side in [-1., 1.] {
        for lane in section.windows(2) {
            for band in cross.windows(2) {
                let pt = |i: usize, j: usize| {
                    vec3(
                        lane[i].0,
                        lane[i].1 + band[j].1,
                        side * lane[i].2 * band[j].0,
                    )
                };
                let corners = [pt(0, 0), pt(1, 0), pt(1, 1), pt(0, 1)];
                let tone = |p: Vec3| {
                    let warm = (1. - (p.x + p.z * 0.4 - 0.915).abs() / 0.294).max(0.);
                    mix(band[0].2, 0xeca75a, warm * 0.28)
                };
                s.shade(corners, corners.map(tone));
            }
            let edge = |i: usize| vec3(lane[i].0, lane[i].1 - 0.054, side * lane[i].2);
            let inside = |i: usize| edge(i).with_z(0.);
            s.face([edge(0), edge(1), inside(1), inside(0)], 0x161724);
        }
    }
}

fn windows(s: &mut Skin, pane: &mut Skin) {
    for side in [-1., 1.] {
        let f = |x, y| side_window(x, y, side);
        let a = f(-1.066, 0.929);
        let d = f(-0.45, 1.436);
        s.bead(a, d, 0.051, 0x182736);
        s.bead(a - Vec3::X * 0.037, d - Vec3::X * 0.037, 0.018, CHROME);
        // Narrow, fixed windlace at the top of the opening.
        s.bead(d, f(0.916, 1.443), 0.026, BLACK);
        s.bead(f(0.183, 0.896), f(0.183, 1.449), 0.053, 0x0b121f);
        s.bead(
            f(0.193, 0.894) + Vec3::Z * 0.046 * side,
            f(0.193, 1.435) + Vec3::Z * 0.046 * side,
            0.009,
            0x405764,
        );
        let points = [
            f(0.24, 0.92),
            f(1.395, 0.953),
            f(0.882, 1.406),
            f(0.24, 1.406),
        ];
        trim(s, points, side);
        let [a, b, c, d] = points;
        glass(pane, points, false, true);
        s.bead(a.lerp(b, 0.691), d.lerp(c, 0.91), 0.022, 0x080f1a);
        s.bead(f(0.224, 0.906), f(1.563, 0.944), 0.023, BLACK);
        // Sloping C-pillar from the rear glass to the deck.
        let end = f(1.625, 0.956);
        let crown = f(1.033, 1.438);
        s.shade([b, end, crown, c], [0x152233, 0x4f5556, 0x3e454b, 0x152133]);
        s.bead(end, crown, 0.026, 0x445864);
        s.bead(c, crown, 0.032, 0x283745);
        s.bead(b, end, 0.018, CHROME);
    }
    for rear in [false, true] {
        let (x, h, x1) = if rear {
            (1.625, 0.954, 1.032)
        } else {
            (-1.072, 0.922, -0.464)
        };
        let at = |u: f32, v: f32| {
            let arch = 1. - u * u;
            let base = vec3(x, h + 0.036 * arch, u * 0.899);
            let top = vec3(x1, 1.441 + 0.012 * arch, u * 0.729);
            base.lerp(top, v)
        };
        let out = if rear { 1. } else { -1. };
        for i in -6..6 {
            let a = i as f32 / 6.;
            let b = (i + 1) as f32 / 6.;
            let p = |u: f32, v: f32| at(u, v);
            let strip = [p(a, 0.), p(b, 0.), p(b, 1.), p(a, 1.)];
            let tint = |u: f32| {
                let turn = 1. - (u + 0.33).abs().min(1.);
                mix(
                    0x14273a,
                    if rear { 0x9b714b } else { 0x305264 },
                    turn * 0.83,
                )
            };
            pane.rgba(
                strip,
                [
                    linear(tint(a), 0.72),
                    linear(tint(b), 0.72),
                    linear(0x0a1928, 0.82),
                    linear(0x0a1928, 0.82),
                ],
            );
            s.bead(p(a, 0.), p(b, 0.), 0.026, 0x0b1723);
            s.bead(p(a, 1.), p(b, 1.), 0.029, 0x142437);
            s.bead(
                p(a, 0.998) + Vec3::Y * 0.021,
                p(b, 0.998) + Vec3::Y * 0.021,
                0.008,
                0x60788a,
            );
            if rear {
                for j in 1..7 {
                    let v = j as f32 / 7.;
                    pane.rgba(
                        [p(a, v), p(b, v), p(b, v + 0.015), p(a, v + 0.015)],
                        [linear(0x967b66, 0.28); 4],
                    );
                }
            }
        }
        for (u, w) in [
            (-0.923, 0.032),
            (-0.844, 0.17),
            (-0.115, 0.055),
            (0.36, 0.25),
            (0.64, 0.024),
        ] {
            let col = if rear { 0xc28c51 } else { 0x779fb4 };
            pane.rgba(
                [
                    at(u, 0.018),
                    at(u + w, 0.018),
                    at(u + w + 0.3, 0.956),
                    at(u + 0.3, 0.956),
                ],
                [
                    linear(col, 0.17),
                    linear(col, 0.16),
                    linear(col, 0.034),
                    linear(col, 0.079),
                ],
            );
        }
        if !rear {
            for u in [-0.83, 0.077] {
                let tip = vec3(out * 0.025, 0.028, 0.);
                s.bead(at(u, 0.01), at(u + 0.35, 0.151) + tip, 0.013, BLACK);
                s.bead(
                    at(u + 0.033, 0.098) + tip,
                    at(u + 0.738, 0.212) + tip,
                    0.014,
                    BLACK,
                );
            }
            s.block(vec3(-0.597, 1.292, 0.), vec3(0.05, 0.076, 0.278), 0x101820);
            s.bead(
                vec3(-0.635, 1.33, 0.),
                vec3(-0.592, 1.292, 0.),
                0.019,
                BLACK,
            );
        }
    }
}

fn interior(s: &mut Skin) {
    // Dark leather, warmer piping, a recessed footwell and two separate
    // front headrests. The left bolster stops short of the tread.
    s.block(vec3(0.643, 0.442, 0.), vec3(0.692, 0.288, 1.559), 0x221d25);
    s.block(vec3(0.953, 0.756, 0.), vec3(0.231, 0.554, 1.526), 0x271f26);
    for side in [-1., 1.] {
        let z = side * 0.441;
        s.block(vec3(0.992, 1.086, z), vec3(0.161, 0.153, 0.329), 0x1f1a24);
        s.block(vec3(-0.245, 0.423, z), vec3(0.522, 0.173, 0.601), 0x35242a);
        s.block(vec3(-0.251, 0.463, z), vec3(0.53, 0.08, 0.608), 0x62412f);
        for tray in [-1., 1.] {
            let edge = z + tray * 0.261;
            s.bead(
                vec3(-0.471, 0.496, edge),
                vec3(-0.064, 0.496, edge),
                0.047,
                0x452e27,
            );
            s.bead(
                vec3(-0.475, 0.533, edge),
                vec3(-0.065, 0.533, edge),
                0.009,
                0x975637,
            );
            s.bead(
                vec3(-0.016, 0.478, edge),
                vec3(0.061, 1.01, edge),
                0.054,
                0x31242a,
            );
            s.bead(
                vec3(-0.057, 0.478, edge),
                vec3(0.013, 1.01, edge),
                0.011,
                0x764734,
            );
            s.bead(
                vec3(0.071, 0.986, z + tray * 0.073),
                vec3(0.071, 1.18, z + tray * 0.073),
                0.014,
                CHROME,
            );
        }
        for i in -2..=2 {
            let a = z + 0.094 * i as f32;
            s.bead(
                vec3(-0.02, 0.478, a),
                vec3(0.048, 1.028, a),
                0.068,
                0x50322a,
            );
        }
        s.block(vec3(0.072, 1.169, z), vec3(0.152, 0.172, 0.32), 0x2e2228);
        s.block(vec3(0.059, 1.182, z), vec3(0.134, 0.164, 0.327), 0x452d2b);
        s.bead(
            vec3(-0.017, 1.23, z - 0.139),
            vec3(-0.017, 1.23, z + 0.139),
            0.011,
            0x935f40,
        );
    }
    s.block(vec3(-0.909, 0.731, 0.), vec3(0.293, 0.323, 1.583), 0x121624);
    s.block(vec3(-0.842, 0.827, 0.), vec3(0.226, 0.039, 1.521), 0x69362a);
    s.block(vec3(-0.865, 0.898, 0.), vec3(0.325, 0.121, 0.732), 0x172333);
    s.block(vec3(-0.777, 0.859, 0.441), vec3(0.184, 0.135, 0.466), BLACK);
    for i in 0..8 {
        let c = if i == 2 || i == 6 { 0x85c5ab } else { 0xe37d36 };
        s.block(
            vec3(-0.677, 0.881, 0.27 + i as f32 * 0.049),
            vec3(0.017, 0.013, 0.029),
            c,
        );
    }
    // The wheel is angled towards the seat. The seated pose rests against
    // the rim before the left hand moves to the driver-side armrest.
    let hub = vec3(-0.652, 0.823, 0.441);
    let rim = |n: i32| {
        let (a, b) = (TAU * n as f32 / 24.).sin_cos();
        hub + vec3(-0.052 * a, 0.166 * a, 0.179 * b)
    };
    s.bead(hub, vec3(-0.81, 0.738, 0.441), 0.039, BLACK);
    s.block(hub, vec3(0.066, 0.082, 0.155), 0x2a303a);
    for i in 0..24 {
        s.bead(
            rim(i),
            rim(i + 1),
            0.018,
            if i < 12 { 0x303341 } else { BLACK },
        );
        if matches!(i, 0 | 12 | 18) {
            s.bead(rim(i), hub, 0.017, 0x3a3d42);
        }
    }
    s.block(vec3(-0.261, 0.419, 0.), vec3(0.773, 0.236, 0.247), 0x1a202d);
    s.bead(
        vec3(-0.479, 0.506, 0.),
        vec3(-0.481, 0.719, 0.),
        0.021,
        BLACK,
    );
    s.block(vec3(-0.48, 0.721, 0.), vec3(0.073, 0.072, 0.084), 0x574336);
}

pub(super) fn build(s: &mut Skin, glass: &mut Skin) {
    roof(s);
    windows(s, glass);
    interior(s);
    front_door(s, glass, -1.);
}
