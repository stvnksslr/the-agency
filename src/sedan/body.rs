//! Formed steel, brightwork and wheel arches. The beltline is continuous
//! across the cut lines, even though the driver's panel has its own pivot.
use super::{BLACK, CHROME, PAINT, mesh::Skin};
use crate::arrival::{AXLES, HINGE, LATCH_X, WHEEL_RADIUS};
use agency_camera_study::ink::*;
use bevy::prelude::*;
use std::f32::consts::{PI, TAU};

const ARCH: f32 = 0.416;
const NOSE: f32 = -2.367;
const TAIL: f32 = 2.356;
const SEAM: f32 = 0.013;

// Actual height, half beam and the two colors of each horizontal facet.
const FLANK: &[(f32, f32, Ink, Ink)] = &[
    (0.222, 0.851, 0x04060b, 0x0c131f),
    (0.268, 0.889, 0x293849, 0x35475b),
    (0.297, 0.923, 0x586973, 0x38495b),
    (0.312, 0.934, 0x05080f, 0x090d17),
    (0.361, 0.948, 0x101827, 0x162638),
    (0.459, 0.961, 0x182637, 0x0f1929),
    (0.542, 0.974, 0x050913, 0x0b0f1a),
    (0.579, 0.978, 0x344659, 0x627781),
    (0.598, 0.978, 0x0a111b, 0x060a11),
    (0.625, 0.973, 0x09101c, 0x121e2d),
    (0.762, 0.969, 0x152233, 0x22394a),
    (0.832, 0.957, 0x263848, 0x3d5468),
    (0.854, 0.948, 0x728999, 0x476376),
    (0.867, 0.939, 0x1c3040, 0x111d2a),
    (0.909, 0.903, 0x09101b, 0x070d18),
];
const BELT: f32 = 0.909;

fn taper(x: f32) -> f32 {
    ((x.abs() - 2.091) / 0.305).clamp(0., 1.).powi(2) * 0.131
}
fn rake(x: f32) -> f32 {
    -0.079 * ((-x - 1.042) / 1.33).clamp(0., 1.).powf(1.43)
        + 0.035 * ((x - 0.21) / 1.52).clamp(0., 1.)
        - 0.021 * ((x - 2.08) / 0.29).clamp(0., 1.)
}

fn arch(x: f32) -> f32 {
    let dx = AXLES.into_iter().map(|a| (x - a).abs()).fold(5., f32::min);
    if dx > ARCH + 0.0001 {
        return 0.;
    }
    WHEEL_RADIUS + (ARCH * ARCH - dx * dx).max(0.).sqrt()
}

fn swatch(x: f32, y: f32, c: Ink) -> Ink {
    // Amber from the lobby strikes only the shoulders. The road catches
    // a broken sliver of it below the rub strip.
    let line = x + (y - 0.76) * 1.48;
    let warm = (1. - (line - 1.07).abs() / 0.66).max(0.);
    let cold = (1. - (line + 1.7).abs() / 0.45).max(0.);
    let mask = if y > 0.76 {
        0.35
    } else if y < 0.52 {
        0.087
    } else {
        0.045
    };
    mix(mix(c, 0xf2a657, warm * mask), 0x7eb3c0, cold * mask * 0.54)
}

fn at(x: f32, i: usize, side: f32) -> Vec3 {
    let (h, z, ..) = FLANK[i];
    vec3(
        x,
        h + rake(x) * ((h - 0.45) / 0.459).clamp(0., 1.),
        side * (z - taper(x)),
    )
}

fn panel(s: &mut Skin, side: f32, xs: &[f32], first: usize) {
    for pair in xs.windows(2) {
        let [x0, x1] = [pair[0], pair[1]];
        let in_arch = arch((x0 + x1) * 0.5) > 0.;
        for (i, band) in FLANK.windows(2).enumerate().skip(first) {
            let (_, _, dark, light) = band[0];
            let edge = |x: f32| {
                let a = at(x, i, side);
                let b = at(x, i + 1, side);
                let cut = if in_arch { arch(x) } else { 0. };
                let bottom = a.lerp(b, ((cut - a.y) / (b.y - a.y)).clamp(0., 1.));
                [bottom, b]
            };
            let [a, b] = edge(x0);
            let [c, d] = edge(x1);
            if a == b && c == d {
                continue;
            }
            s.shade(
                [a, c, d, b],
                [
                    swatch(x0, a.y, dark),
                    swatch(x1, c.y, dark),
                    swatch(x1, d.y, light),
                    swatch(x0, b.y, light),
                ],
            );
        }
    }
}

fn wing(s: &mut Skin, side: f32, front: bool) {
    let axle = AXLES[usize::from(!front)];
    let mut xs = if front {
        vec![NOSE, -2.31, -2.225, -2.09]
    } else {
        vec![1.014]
    };
    for i in 0..=22 {
        xs.push(axle - ARCH * (PI * i as f32 / 22.).cos());
    }
    if front {
        xs.push(HINGE.x - SEAM);
    } else {
        xs.extend([2.09, 2.17, 2.25, 2.32, TAIL]);
    }
    panel(s, side, &xs, 0);
    // A continuous dark well behind the lip, with a return that extends
    // beyond the tire. Nothing passes across the wheel itself.
    let point = |i: i32, r: f32, z: f32| {
        let h = PI * (i as f32 / 22.).clamp(0., 1.);
        let y = if (0..=22).contains(&i) {
            WHEEL_RADIUS + r * h.sin()
        } else {
            0.222
        };
        vec3(axle - r * h.cos(), y, side * z)
    };
    for i in -1..23 {
        let strip = |s: &mut Skin, r0, z0, r1, z1, c| {
            s.face(
                [
                    point(i, r0, z0),
                    point(i + 1, r0, z0),
                    point(i + 1, r1, z1),
                    point(i, r1, z1),
                ],
                c,
            );
        };
        strip(s, 0.392, 0.66, 0.392, 0.978, BLACK);
        strip(s, 0.392, 0.978, 0.406, 0.988, 0x070c13);
        let light = if i < 8 {
            0x637984
        } else if i < 15 {
            0x425261
        } else {
            0x1c3042
        };
        strip(s, 0.406, 0.988, 0.426, 0.977, light);
        strip(s, 0.426, 0.977, 0.441, 0.919, 0x152333);
    }
    let turn = if front { -2.205 } else { 2.179 };
    if front {
        s.block(
            vec3(turn, 0.693, 0.949 * side),
            vec3(0.149, 0.058, 0.014),
            0x95452b,
        );
        s.block(
            vec3(turn - 0.009, 0.707, 0.959 * side),
            vec3(0.118, 0.018, 0.012),
            0xf19842,
        );
    } else {
        // Wrap the tail lenses onto the quarter panels.
        for (y, h, c) in [
            (0.731, 0.143, 0x5c1523),
            (0.794, 0.045, 0xb82a32),
            (0.764, 0.011, 0xde5737),
        ] {
            let a = if h > 0.10 { 0.0 } else { 0.006 };
            for span in [2.09f32, 2.17, 2.25, 2.32, TAIL].windows(2) {
                let corner =
                    |x: f32, k: f32| vec3(x, y + k * h * 0.5, side * (0.978 + a - taper(x)));
                s.face(
                    [
                        corner(span[0], -1.),
                        corner(span[1], -1.),
                        corner(span[1], 1.),
                        corner(span[0], 1.),
                    ],
                    c,
                );
            }
        }
    }
}

fn deck(s: &mut Skin, front: bool) {
    let xs: &[f32] = if front {
        &[
            NOSE, -2.31, -2.225, -2.09, -1.96, -1.82, -1.54, -1.25, -1.055,
        ]
    } else {
        &[1.624, 1.76, 1.98, 2.09, 2.17, 2.25, 2.32, TAIL]
    };
    for side in [-1., 1.] {
        // Camber down to the fender, a pressed ridge and recessed shut line.
        let profile = [
            (0., 0.048, 0x192939),
            (0.49, 0.038, 0x1e3041),
            (0.56, 0.046, 0x334859),
            (0.583, 0.049, 0x1a2b3b),
            (0.675, 0.023, 0x0a1421),
            (0.69, 0.019, 0x2b3f4e),
            (0.748, 0.025, 0x304553),
            (0.84, 0.024, 0x516879),
            (0.903, 0., 0x1a2d41),
        ];
        for pair in xs.windows(2) {
            for band in profile.windows(2) {
                let pos = |x: f32, i: usize| {
                    vec3(
                        x,
                        BELT + rake(x) + band[i].1,
                        side * band[i].0 * (1. - taper(x) / 0.903),
                    )
                };
                let quad = [
                    pos(pair[0], 0),
                    pos(pair[1], 0),
                    pos(pair[1], 1),
                    pos(pair[0], 1),
                ];
                let amount = if front { 0.13 } else { 0.30 };
                let ink = |p: Vec3| {
                    let v = (1.
                        - (p.x + p.z * 0.56 - if front { -1.33 } else { 2.31 }).abs() / 0.34)
                        .max(0.);
                    mix(band[0].2, 0xba8553, amount * v)
                };
                s.shade(quad, quad.map(ink));
            }
        }
    }
}

pub(super) fn coachwork(s: &mut Skin) {
    // The floor and rockers run below the door. There is no side panel
    // or solid block between the instrument panel and the driver's seat.
    s.block(vec3(0., 0.208, 0.), vec3(4.51, 0.153, 1.303), 0x0a101b);
    s.block(vec3(-1.697, 0.542, 0.), vec3(1.284, 0.57, 1.418), BLACK);
    s.block(vec3(1.663, 0.575, 0.), vec3(1.31, 0.59, 1.417), BLACK);
    s.block(vec3(-0.019, 0.249, 0.), vec3(2.111, 0.099, 1.805), 0x161c26);
    for side in [-1., 1.] {
        wing(s, side, true);
        wing(s, side, false);
        // Low sill, weather seal, bright tread and latch post.
        s.block(
            vec3(-0.443, 0.268, side * 0.904),
            vec3(1.232, 0.092, 0.099),
            0x101827,
        );
        s.block(
            vec3(-0.432, 0.315, side * 0.868),
            vec3(1.17, 0.019, 0.115),
            0x49566a,
        );
        s.block(
            vec3(-0.432, 0.297, side * 0.956),
            vec3(1.172, 0.021, 0.019),
            CHROME,
        );
        s.block(
            vec3(0.214, 0.593, side * 0.863),
            vec3(0.136, 0.618, 0.161),
            0x1a1c27,
        );
        s.block(
            vec3(0.143, 0.715, side * 0.875),
            vec3(0.012, 0.049, 0.049),
            CHROME,
        );
        s.block(
            vec3(-1.075, 0.604, side * 0.842),
            vec3(0.092, 0.574, 0.191),
            0x0b1119,
        );
        panel(
            s,
            side,
            &[LATCH_X + SEAM, 0.317, 0.512, 0.72, 0.91, 1.014],
            0,
        );
        s.block(
            vec3(0.598, 0.714, side * 0.858),
            vec3(0.751, 0.351, 0.154),
            0x172029,
        );
        handle(s, 0.857, side);
        s.bead(
            vec3(0.986, 0.909, side * 0.912),
            vec3(1.091, 0.73, side * 0.977),
            0.008,
            BLACK,
        );
    }
    deck(s, true);
    deck(s, false);
}

fn handle(s: &mut Skin, x: f32, side: f32) {
    s.block(
        vec3(x, 0.763, side * 0.975),
        vec3(0.22, 0.062, 0.024),
        BLACK,
    );
    s.block(
        vec3(x - 0.006, 0.774, side * 0.992),
        vec3(0.179, 0.025, 0.028),
        0x899797,
    );
    s.block(
        vec3(x - 0.025, 0.786, side * 0.998),
        vec3(0.116, 0.009, 0.024),
        0xdbd5ba,
    );
    s.block(
        vec3(x + 0.113, 0.752, side * 0.974),
        vec3(0.022, 0.022, 0.024),
        CHROME,
    );
}

pub(super) fn door_skin(s: &mut Skin, side: f32) {
    let nose = HINGE.x + 0.008;
    panel(s, side, &[nose, -0.875, -0.5, -0.221, 0., LATCH_X], 3);
    // Fold the outer pressing around the inner door card, including both
    // exposed ends. The mirror, handle and window all travel with it.
    let inner = side * 0.828;
    for x in [nose, LATCH_X] {
        for i in 3..FLANK.len() - 1 {
            let a = at(x, i, side);
            let b = at(x, i + 1, side);
            s.face(
                [a, b, b.with_z(inner), a.with_z(inner)],
                if i == 7 { 0x586671 } else { 0x263442 },
            );
        }
    }
    for i in [3, FLANK.len() - 1] {
        let a = at(nose, i, side);
        let b = at(LATCH_X, i, side);
        s.face(
            [a, b, b.with_z(inner), a.with_z(inner)],
            if i == 3 { BLACK } else { 0x293847 },
        );
    }
    let base = (nose + LATCH_X) * 0.5;
    s.block(
        vec3(base, 0.608, side * 0.849),
        vec3(1.164, 0.574, 0.069),
        0x241f28,
    );
    // Padded leather, wood insert and the recessed chrome release.
    let p = |x, y, z| vec3(x, y, side * z);
    for (y, h, half, z, color) in [
        (0.874, 0.048, 0.558, 0.813, 0x151420),
        (0.846, 0.012, 0.545, 0.804, 0xb27c4b),
        (0.778, 0.114, 0.546, 0.81, 0x583728),
        (0.737, 0.025, 0.544, 0.8, 0x734323),
        (0.715, 0.014, 0.548, 0.792, 0xd19752),
        (0.585, 0.213, 0.55, 0.807, 0x35252a),
        (0.476, 0.011, 0.544, 0.803, 0x693b2c),
        (0.367, 0.052, 0.569, 0.81, 0x12151e),
    ] {
        s.block(p(base, y, z), vec3(half * 2., h, 0.033), color);
    }
    s.block(p(-0.502, 0.768, 0.783), vec3(0.294, 0.082, 0.039), BLACK);
    s.block(p(-0.494, 0.77, 0.757), vec3(0.223, 0.036, 0.036), 0xab9271);
    s.block(p(-0.49, 0.782, 0.736), vec3(0.148, 0.012, 0.016), 0xffdb97);
    // Armrest, pull strap, switch cluster and a pleated map pocket.
    s.block(p(-0.398, 0.652, 0.758), vec3(0.698, 0.088, 0.108), 0x221b23);
    s.block(p(-0.397, 0.687, 0.751), vec3(0.682, 0.048, 0.105), 0x70402c);
    s.block(p(-0.394, 0.707, 0.706), vec3(0.647, 0.009, 0.023), 0x9e663e);
    for i in 0..3 {
        s.block(
            p(-0.679 + i as f32 * 0.058, 0.719, 0.742),
            vec3(0.042, 0.016, 0.041),
            0x1b1b21,
        );
    }
    let a = p(-0.369, 0.682, 0.714);
    let b = p(-0.283, 0.777, 0.741);
    s.bead(a, b, 0.032, 0x362124);
    s.bead(a - Vec3::X * 0.018, b - Vec3::X * 0.018, 0.014, 0x86573a);
    s.block(p(-0.519, 0.465, 0.773), vec3(0.54, 0.113, 0.069), 0x211925);
    s.block(p(-0.519, 0.518, 0.741), vec3(0.536, 0.024, 0.034), 0x623929);
    for i in 0..8 {
        s.block(
            p(-0.749 + i as f32 * 0.065, 0.453, 0.736),
            vec3(0.02, 0.086, 0.012),
            0x3d2b2b,
        );
    }
    s.block(p(-0.051, 0.463, 0.781), vec3(0.244, 0.1, 0.062), 0x170f19);
    s.block(p(-0.051, 0.463, 0.742), vec3(0.198, 0.058, 0.024), 0xb1281d);
    s.block(p(-0.038, 0.467, 0.725), vec3(0.124, 0.025, 0.016), 0xf4632c);
    s.block(p(-0.023, 0.476, 0.715), vec3(0.069, 0.013, 0.008), 0xffc676);
    // The catch and weather seal are readable from the end of the door.
    s.bead(
        p(LATCH_X + 0.005, 0.335, 0.835),
        p(LATCH_X + 0.005, 0.899, 0.835),
        0.014,
        0x080c13,
    );
    s.block(
        p(LATCH_X + 0.006, 0.463, 0.885),
        vec3(0.014, 0.086, 0.052),
        0x7d2224,
    );
    s.block(
        p(LATCH_X + 0.015, 0.479, 0.885),
        vec3(0.009, 0.021, 0.041),
        0xe56937,
    );
    handle(s, -0.044, side);
}

/// A rounded tire sidewall, inset polished rim and eight cast spokes. The
/// depth differences stay visible when looking down the length of the car.
pub(super) fn wheel(side: f32) -> Skin {
    let mut s = Skin::default();
    let radial = |angle: f32, r: f32, z: f32| {
        let (sn, cs) = angle.sin_cos();
        vec3(r * cs, r * sn, z * side)
    };
    let profile = [
        (0., -0.099, BLACK),
        (0.31, -0.099, 0x0d1018),
        (0.341, -0.079, 0x0a0c12),
        (WHEEL_RADIUS, 0.057, 0x141923),
        (0.339, 0.087, 0x080b13),
        (0.311, 0.109, 0x111722),
        (0.293, 0.113, 0x0b1018),
        (0.264, 0.109, 0x1e2634),
        (0.243, 0.107, 0x080c13),
        (0.221, 0.106, 0x4d616e),
        (0.216, 0.116, 0xb7c2ba),
        (0.201, 0.115, 0x73818a),
        (0.187, 0.091, 0x253748),
        (0.176, 0.053, 0x1a232e),
        (0.08, 0.052, 0x060b14),
        (0.077, 0.101, 0x6b8388),
        (0.062, 0.112, 0x9aafaf),
        (0.054, 0.116, 0x435867),
        (0.035, 0.12, 0x829699),
        (0., 0.12, 0x121b24),
    ];
    for n in 0..36 {
        let a = TAU * n as f32 / 36.;
        let b = TAU * (n + 1) as f32 / 36.;
        for pair in profile.windows(2) {
            let [(r, z, c), (r1, z1, _)] = [pair[0], pair[1]];
            s.face(
                [
                    radial(a, r, z),
                    radial(b, r, z),
                    radial(b, r1, z1),
                    radial(a, r1, z1),
                ],
                c,
            );
        }
    }
    for i in 0..8 {
        let angle = i as f32 * PI / 4.;
        let low = |x: f32| radial(angle + x, 0.069, 0.101);
        let high = |x: f32| radial(angle + x, 0.198, 0.112);
        s.shade(
            [low(-0.27), low(0.27), high(0.103), high(-0.103)],
            [0x364854, 0x8da5a9, 0x9fb5b7, 0x526879],
        );
        s.face(
            [low(-0.27), high(-0.103), high(-0.044), low(-0.15)],
            0xbec6b8,
        );
        let bolt = radial(angle, 0.093, 0.106);
        s.block(bolt, vec3(0.016, 0.016, 0.014), 0x172233);
    }
    s
}

fn bumper(s: &mut Skin, front: bool) {
    let dir = if front { -1. } else { 1. };
    let end = if front { NOSE } else { TAIL };
    let sections = [
        (0.215, 0.024, 0x050812),
        (0.284, 0.075, 0x121d2a),
        (0.345, 0.116, 0x334454),
        (0.368, 0.115, 0x638290),
        (0.385, 0.116, 0x0d141e),
        (0.445, 0.124, 0x192532),
        (0.486, 0.111, 0x536779),
        (0.499, 0.105, 0x101a27),
        (0.535, 0.023, 0x080c14),
        (0.563, 0.009, 0x202b38),
        (0.739, 0.003, 0x263849),
        (0.804, 0., 0x172333),
    ];
    for side in [-1., 1.] {
        let curve = [
            (0., 0.),
            (0.744, 0.),
            (0.834, -0.022),
            (0.91, -0.112),
            (0.954, -0.259),
        ];
        for (j, band) in sections.windows(2).enumerate() {
            for seg in curve.windows(2) {
                let pt = |i: usize, k: usize| {
                    vec3(
                        end + dir * (band[i].1 + seg[k].1),
                        band[i].0,
                        side * seg[k].0,
                    )
                };
                let color = if j == 3 && seg[0].0 == 0. {
                    0xa3a79e
                } else {
                    band[0].2
                };
                s.face([pt(0, 0), pt(0, 1), pt(1, 1), pt(1, 0)], color);
            }
        }
        // Fold the front and rear caps into the sides.
        let lip = at(end, FLANK.len() - 1, side);
        let top = if front { 0.851 } else { 0.939 };
        s.shade(
            [
                vec3(end, 0.799, 0.),
                vec3(end, 0.799, side * 0.793),
                lip,
                vec3(end, top + 0.024, 0.),
            ],
            [PAINT, 0x142435, 0x263a50, 0x40536a],
        );
        s.block(
            vec3(end - dir * 0.048, top - 0.037, side * 0.401),
            vec3(0.11, 0.091, 0.778),
            PAINT,
        );
    }
}

pub(super) fn finish(s: &mut Skin) {
    bumper(s, true);
    bumper(s, false);
    // Swept, recessed grille with a single brass diamond on the centre bar.
    s.block(vec3(-2.374, 0.695, 0.), vec3(0.047, 0.257, 0.944), 0x4a5d63);
    s.block(vec3(-2.398, 0.694, 0.), vec3(0.021, 0.222, 0.896), BLACK);
    for i in -9..=9 {
        s.block(
            vec3(-2.412, 0.693, i as f32 * 0.0449),
            vec3(0.014, 0.196, 0.012),
            0x4b5e65,
        );
    }
    for (h, w, ink) in [(0.816, 0.912, 0xb8b9a3), (0.575, 0.893, CHROME)] {
        s.block(vec3(-2.418, h, 0.), vec3(0.018, 0.017, w), ink);
    }
    for (r, x, c) in [
        (0.089, -2.424, BLACK),
        (0.068, -2.427, 0xbda871),
        (0.04, -2.43, PAINT),
    ] {
        let p = vec3(x, 0.693, 0.);
        s.face(
            [
                p + Vec3::Y * r,
                p + Vec3::Z * r,
                p - Vec3::Y * r,
                p - Vec3::Z * r,
            ],
            c,
        );
    }
    // Twin headlight reflectors with an amber outer lens.
    for side in [-1., 1.] {
        s.block(
            vec3(-2.363, 0.69, side * 0.669),
            vec3(0.098, 0.214, 0.396),
            0x0b121c,
        );
        for k in 0..2 {
            let z = side * (0.552 + 0.163 * k as f32);
            s.block(vec3(-2.417, 0.697, z), vec3(0.029, 0.163, 0.148), 0x636f76);
            s.block(vec3(-2.435, 0.703, z), vec3(0.014, 0.131, 0.133), 0xadb7ad);
            s.block(vec3(-2.443, 0.693, z), vec3(0.009, 0.067, 0.118), 0x5c6e75);
        }
        s.block(
            vec3(-2.398, 0.692, side * 0.83),
            vec3(0.058, 0.157, 0.063),
            0xdd702e,
        );
        // The amber indicator wraps around the end of the housing.
        for (h, rise, ink) in [(0.619f32, 0.144f32, 0x983e20), (0.703, 0.035, 0xeb8b37)] {
            let z = if rise < 0.05 { 0.005 } else { 0. };
            let front = |y: f32| vec3(-2.413, h + y, side * (0.868 + z));
            let rear = |y: f32| vec3(-2.318, h + y, side * (0.895 + z + y * 0.04));
            s.face([front(0.), rear(0.), rear(rise), front(rise)], ink);
        }
        s.block(
            vec3(-2.453, 0.315, side * 0.629),
            vec3(0.03, 0.063, 0.228),
            0x1c2226,
        );
        s.block(
            vec3(-2.471, 0.314, side * 0.629),
            vec3(0.013, 0.036, 0.184),
            0x7a817b,
        );
        // Tail clusters and trim surround a recessed, backlit plate.
        s.block(
            vec3(2.371, 0.713, side * 0.659),
            vec3(0.046, 0.201, 0.438),
            0x390f1b,
        );
        s.block(
            vec3(2.394, 0.73, side * 0.668),
            vec3(0.022, 0.144, 0.389),
            0x9b1d33,
        );
        s.block(
            vec3(2.406, 0.678, side * 0.532),
            vec3(0.013, 0.053, 0.105),
            0xe6c68a,
        );
        s.block(
            vec3(2.395, 0.818, side * 0.653),
            vec3(0.017, 0.019, 0.442),
            0x556372,
        );
        for i in 1..7 {
            s.block(
                vec3(2.408, 0.752, side * (0.472 + i as f32 * 0.054)),
                vec3(0.011, 0.095, 0.008),
                0x741422,
            );
        }
    }
    s.block(vec3(2.375, 0.735, 0.), vec3(0.041, 0.235, 0.856), 0x0b121c);
    s.block(vec3(2.409, 0.851, 0.), vec3(0.041, 0.027, 0.925), CHROME);
    s.block(vec3(2.422, 0.87, 0.), vec3(0.035, 0.068, 0.069), 0x4d6974);
}
