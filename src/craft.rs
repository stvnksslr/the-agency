//! Small-scale surface work for furniture seen in both camera positions.
use crate::{
    art::frame,
    decor::{BRONZE, IVORY},
};
use agency_camera_study::{hall::Set, ink::*};
use bevy::prelude::*;
use std::f32::consts::FRAC_PI_2;

pub fn timber(w: i32, h: i32, base: Ink, seed: i32) -> Plate {
    let mut p = Plate::new(w, h, base);
    for y in 0..h {
        for x in 0..w {
            let stroke = hash(x / 23 + seed, y / 2);
            let curl = (x as f32 * 0.083 + seed as f32).sin() * (y as f32 * 0.53).sin();
            let grain = hash(100 + seed, (y as f32 + curl * 0.86).round() as i32);
            let dark = if stroke % 9 == 2 { -9 } else { 0 };
            let edge = x.min(w - 1 - x).min(y.min(h - 1 - y));
            let tone = match edge {
                0 => -34,
                1 => 16,
                _ => dark,
            };
            p.dot(
                x,
                y,
                shade(
                    base,
                    tone + grain % 10 + stroke % 7 + hash(x / 5, y) % 4 - 9,
                ),
            );
        }
    }
    p
}

pub fn slab(s: &mut Set, at: Vec2, w: f32, d: f32, h: f32) {
    let width = (w * 56.) as i32;
    let depth = (d * 56.) as i32;
    let seed = (at.x * 124. + at.y * 99.) as i32;
    let mut p = timber(width, depth, 0x955939, seed);
    let x = width / 6 + hash(seed, 6) % (width * 2 / 3);
    let y = depth / 3 + hash(seed, 11) % (depth / 3);
    for n in 0..51 {
        let a = n as f32 * 0.124;
        let (u, v) = (
            x + (a.sin() * 5.).round() as i32,
            y + (a.cos() * 5.).round() as i32,
        );
        if hash(n, seed) % 6 >= 2 {
            p.dot(u, v, mix(p.get(u, v), 0x482628, 0.26));
        }
    }
    frame(&mut p, 4, 4, width - 8, depth - 8, 0x65322b);
    frame(&mut p, 5, 5, width - 10, depth - 10, 0xb87748);
    s.panel(
        p,
        [at.x, h + 0.0075, at.y],
        [w, d],
        Quat::from_rotation_x(-FRAC_PI_2),
    );
}

pub fn plank(s: &mut Set, i: i32) {
    let rot = Quat::from_rotation_z(if i % 2 == 0 { 0.15 } else { -0.13 });
    let at = vec3(0., 1.18 + i as f32 * 0.55, 0.123 + 0.023 * i as f32);
    let c = if i % 2 == 0 { 0x693d31 } else { 0x52362e };
    let e = s.piece(at.to_array(), [2.88, 0.205, 0.075], c);
    s.commands.entity(e).insert(
        Transform::from_translation(at)
            .with_rotation(rot)
            .with_scale(vec3(2.88, 0.205, 0.075)),
    );
    let mut p = timber(154, 13, c, 13 + i);
    for x in [6, 145] {
        for y in [3, 8] {
            let u = x + hash(i + 1, x + y) % 3;
            p.rect(u, y, 3, 3, 0x2b1e23);
            p.rect(u, y, 2, 1, 0xb09370);
        }
    }
    let x = hash(i, 194) % 86 + 34;
    p.line(x, 1, x + 9, 6, 0x251921);
    p.line(x + 9, 6, x + 21, 7, 0x412622);
    s.panel(p, (at + Vec3::Z * 0.039).to_array(), [2.88, 0.205], rot);
}

pub fn quilt(s: &mut Set, at: Vec2, side: bool, ruined: bool) {
    let base = if ruined { 0x534744 } else { 0x325264 };
    let mut p = Plate::new(90, 84, base);
    for x in 0i32..90 {
        for y in 0i32..84 {
            let a = x + hash(y / 14, 9) % 2;
            let fold = (y as f32 * 0.28 + x as f32 * 0.04).sin();
            let binding = if (x - 8).abs() < 2 || (x - 76).abs() < 2 {
                18
            } else if x == 80 || x == 12 {
                32
            } else if (a - y).rem_euclid(17) == 0 || (a + y) % 17 == 0 {
                6
            } else {
                0
            };
            let edge = y.min(83 - y).min(x.min(89 - x));
            let mut c = shade(
                base,
                binding + (fold * 5.) as i32 + edge.min(6) * 3 - 16 + hash(x, y) % 4,
            );
            if ruined && ((x - 47).abs() + (y - 36).abs() + hash(x / 4, y / 5) % 13 < 28) {
                c = mix(c, 0x231824, 0.46);
            }
            p.dot(x, y, c);
        }
    }
    if ruined {
        for n in 0..3 {
            let x = 44 + n * 7;
            p.line(x, 24, x - 16, 54 + n * 4, 0x181725);
            p.line(x + 1, 24, x - 15, 54 + n * 4, 0x766251);
        }
    }
    let rot = Quat::from_rotation_y(if side { -FRAC_PI_2 } else { 0. });
    let center = vec3(at.x, 0.700, at.y) + rot * Vec3::X * 0.34;
    s.panel(
        p,
        center.to_array(),
        [1.53, 1.45],
        rot * Quat::from_rotation_x(-FRAC_PI_2),
    );
    for offset in [-0.33, 0.33] {
        let mut p = Plate::new(35, 40, 0);
        for v in 0i32..40 {
            for u in 0i32..35 {
                let d = (u - 17).abs() + (v - 20).abs();
                let corner = (d - 26).max(0);
                let fold = if (u + v) % 9 == 0 && d > 21 { 10 } else { 0 };
                let c = if ruined { 0xae926c } else { 0xeccf97 };
                p.dot(
                    u,
                    v,
                    shade(c, 8 - d / 2 - corner * 4 - fold + hash(u / 4, v) % 4),
                );
            }
        }
        let center = vec3(at.x, 0.756, at.y) + rot * vec3(-0.794, 0., offset);
        s.panel(
            p,
            center.to_array(),
            [0.48, 0.531],
            rot * Quat::from_rotation_x(-FRAC_PI_2),
        );
    }
}

pub(crate) fn leather(c: Ink, w: i32, h: i32, buttons: bool) -> Plate {
    let mut p = Plate::new(w, h, c);
    for y in 0..h {
        for x in 0..w {
            let edge = x.min(w - 1 - x).min(y.min(h - 1 - y));
            let mut tone = match edge {
                0 => -24,
                1 => 16,
                2 => -10,
                3 => 5,
                _ => 0,
            };
            if buttons {
                let inset =
                    ((x + w / 4) % (w / 2) - w / 4).abs() + ((y + h / 4) % (h / 2) - h / 4).abs();
                tone -= (8 - inset).max(0) * 2;
            }
            let k = hash(x, y) % 7 - 3;
            p.dot(x, y, shade(c, tone + k + ((h - y) * 16 / h)));
        }
    }
    if buttons {
        for x in [w / 4, w * 3 / 4] {
            for y in [h / 4, h * 3 / 4] {
                for side in [-1, 1] {
                    p.line(x - 5, y + side * 5, x + 5, y - side * 5, shade(c, -7));
                }
                p.oval(x, y, 2, 2, shade(c, -26));
                p.oval(x, y, 1, 1, BRONZE);
                p.dot(x, y - 1, IVORY);
            }
        }
    }
    p
}

pub fn cushion(s: &mut Set, x: f32, z: f32, side: f32, c: Ink) {
    s.panel(
        leather(c, 52, 40, false),
        [x, 0.631, z],
        [0.86, 0.662],
        Quat::from_rotation_x(-FRAC_PI_2),
    );
    s.panel(
        leather(c, 42, 34, true),
        [x + side * 0.208, 0.89, z],
        [0.666, 0.527],
        Quat::from_rotation_y(-side * FRAC_PI_2),
    );
}

pub fn bookcase(s: &mut Set, x: f32, w: f32) {
    let width = (w * 65.) as i32;
    for j in 0..5 {
        let y = 0.33 + j as f32 * 0.45;
        s.trim([x, y, 0.46], [w + 0.04, 0.067, 0.18], 0x532b28, BRONZE);
        // Bindings carry a few gilded ribs and a faded spine label. The
        // shelf has its own depth so the top and sides survive a close pan.
        let seed = (x * 10.) as i32 + 23;
        let mut p = Plate::new(width, 28, 0);
        let mut left = 6;
        while left < width - 9 {
            let n = hash(seed + j, left);
            let spine = 5 + n % 6;
            let h = 13 + (n / 9) % 13;
            let col =
                [0x853b34, 0x324453, 0x542938, 0x735135, 0x274544, 0x855444][(n / 5) as usize % 6];
            let top = 28 - h;
            p.rect(left, top, spine - 1, h, col);
            p.rect(left, top, spine - 1, 1, shade(col, 23));
            p.rect(left + 1, top + 1, 1, h - 1, shade(col, 12));
            for v in [top + 3, 25] {
                p.rect(
                    left + 1,
                    v,
                    spine - 2,
                    1,
                    if n % 3 == 1 { 0xb3804e } else { shade(col, 22) },
                );
            }
            if n % 4 == 2 {
                p.rect(left + 1, top + 5, spine - 3, 5, shade(col, -17));
                p.rect(left + 2, top + 6, spine - 5, 1, 0xd1a46e);
            }
            let h = h as f32 * 0.015;
            let a = x - w * 0.5 + (left as f32 + (spine - 1) as f32 * 0.5) / 65.;
            s.block(
                [a, y + 0.036 + h / 2., 0.496],
                [(spine - 1) as f32 / 65., h, 0.097],
                shade(col, 5),
            );
            left += spine;
        }
        s.panel(p, [x, y + 0.246, 0.549], [w, 0.42], Quat::IDENTITY);
    }
    for side in [-1., 1.] {
        let a = x + side * (w / 2. - 0.04);
        s.trim([a, 1.38, 0.489], [0.078, 2.52, 0.21], 0x502d26, BRONZE);
        s.block([a, 1.38, 0.601], [0.019, 2.33, 0.011], BRONZE);
        for y in [0.24, 2.47] {
            s.trim([a, y, 0.514], [0.124, 0.13, 0.188], 0x37222a, BRONZE);
        }
    }
}

/// Tabletop enlarger, bellows and lens assembly. A contact print sits
/// directly underneath and another copy is in the nearest developing tray.
pub fn enlarger(s: &mut Set, print: Plate) {
    let (x, z) = (-2.45, 0.71);
    s.trim([x, 0.969, z], [0.926, 0.087, 0.636], 0x211b29, 0x936653);
    s.trim(
        [x, 1.52, z - 0.254],
        [0.074, 1.036, 0.079],
        0x5c4648,
        0xdf9c68,
    );
    s.block([x - 0.021, 1.54, z - 0.212], [0.013, 1., 0.012], 0xd79f7c);
    s.trim(
        [x, 1.89, z - 0.071],
        [0.216, 0.14, 0.386],
        0x322431,
        0x937060,
    );
    for (y, width, h, c) in [
        (2.037, 0.26, 0.107, 0x1d1523),
        (1.886, 0.451, 0.238, 0x261925),
        (1.80, 0.473, 0.068, 0x563237),
        (1.726, 0.354, 0.109, 0xb07153),
        (1.556, 0.214, 0.294, 0x1b1621),
        (1.417, 0.18, 0.068, 0x16131d),
    ] {
        s.trim([x, y, z + 0.101], [width, h, width], c, shade(c, 22));
    }
    for i in 0..5 {
        s.block(
            [x, 1.503 + i as f32 * 0.044, z + 0.101],
            [0.263, 0.017, 0.263],
            0x5c3e40,
        );
    }
    s.block([x + 0.24, 1.89, z + 0.083], [0.079, 0.109, 0.083], BRONZE);
    s.block([x, 1.38, z + 0.101], [0.144, 0.028, 0.151], 0xf45523);
    s.panel(
        print,
        [x, 1.022, z + 0.066],
        [0.47, 0.33],
        Quat::from_rotation_x(-FRAC_PI_2),
    );
}

/// The punched card is visible in its clock as well as in the case file.
pub fn punch_clock(s: &mut Set) {
    let mut p = Plate::new(51, 81, 0x344349);
    frame(&mut p, 2, 2, 47, 77, 0x7d8984);
    p.rect(7, 5, 37, 21, 0x0d1b24);
    crate::art::letters(&mut p, "IN", 11, 10, 1, 0xe2974e);
    crate::art::letters(&mut p, "OUT", 25, 10, 1, 0xbed7b3);
    for (x, c) in [(14, 0xe8a354), (31, 0x35514e)] {
        p.rect(x, 20, 6, 3, c);
    }
    p.rect(5, 31, 41, 15, 0x181b25);
    p.rect(7, 32, 37, 4, 0x837660);
    p.rect(11, 35, 27, 37, 0x9d855f);
    p.rect(12, 35, 26, 34, 0xf2d7a3);
    p.rect(13, 38, 24, 5, 0xbd5537);
    for j in 0..5 {
        p.rect(15, 46 + 4 * j, 20, 1, 0x846346);
        p.rect(17 + j % 3, 47 + 4 * j, 6, 1, 0x623329);
    }
    s.panel(p, [3.16, 1.29, 0.976], [0.48, 0.832], Quat::IDENTITY);
    s.trim([3.16, 1.36, 0.998], [0.433, 0.043, 0.09], 0x161820, IVORY);
    s.trim([3.16, 1.75, 0.78], [0.347, 0.072, 0.162], BRONZE, IVORY);
}

/// Wet umbrellas tucked between the mailboxes and the corner.
pub fn umbrella_stand(s: &mut Set, x: f32, z: f32) {
    for (y, w, h, c) in [
        (0.10, 0.49, 0.083, 0x382329),
        (0.345, 0.441, 0.471, 0x23404a),
        (0.552, 0.479, 0.085, 0x4c3a2e),
        (0.595, 0.389, 0.04, VOID),
    ] {
        s.trim([x, y, z], [w, h, w], c, BRONZE);
    }
    for n in 0..3 {
        let i = n as f32 - 1.;
        let axis = Quat::from_rotation_z(i * 0.22);
        let bottom = vec3(x - i * 0.107, 0.47, z + i * 0.119);
        let c = [0x752d31, 0x182539, 0x455056][n];
        let mut part = |p: Vec3, size: Vec3, col| {
            let e = s.piece([0.; 3], [1.; 3], col);
            s.commands.entity(e).insert(
                Transform::from_translation(bottom + axis * p)
                    .with_rotation(axis)
                    .with_scale(size),
            );
        };
        part(vec3(0., 0.37, 0.), vec3(0.094, 0.673, 0.104), c);
        part(vec3(0., 0.488, 0.), vec3(0.134, 0.421, 0.151), shade(c, 11));
        part(vec3(0., 0.37, 0.), vec3(0.147, 0.052, 0.167), 0x9e6540);
        part(vec3(0., 0.79, 0.), vec3(0.039, 0.209, 0.039), BRONZE);
        part(vec3(0.054, 0.90, 0.), vec3(0.146, 0.041, 0.047), IVORY);
        part(vec3(0.115, 0.866, 0.), vec3(0.035, 0.076, 0.046), BRONZE);
    }
}

/// Keep magnification sharp. Minification averages the nearest four
/// texels so thin strokes survive at an angle without softening the floor.
pub fn prepare(materials: &Assets<StandardMaterial>, images: &mut Assets<Image>) {
    use bevy::image::{ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
    for (_, mat) in materials.iter() {
        let Some(id) = &mat.base_color_texture else {
            continue;
        };
        let mut image = images.get_mut(id).unwrap();
        if image.width() < 20 || image.height() < 13 {
            continue;
        }
        image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
            min_filter: ImageFilterMode::Linear,
            mag_filter: ImageFilterMode::Nearest,
            ..default()
        });
    }
}

/// Revolve a painted profile around the vertical axis. Flat color steps on
/// adjoining facets give the brass and pleated fabric distinct highlights
/// even on the 480-wide render target. The profile is (height, radius, ink).
fn turned(
    s: &mut Set,
    at: Vec2,
    profile: &[(f32, f32, Ink)],
    pleats: bool,
    reflected: bool,
) -> Entity {
    use bevy::{
        asset::RenderAssetUsages,
        mesh::{Indices, PrimitiveTopology},
    };
    use std::f32::consts::TAU;
    let sides = if pleats { 32 } else { 16 };
    let mut vertices = Vec::new();
    let mut colors = Vec::new();
    let mut indices = Vec::new();
    let radial = |n: i32| {
        let (x, z) = (TAU * n as f32 / sides as f32).sin_cos();
        vec3(x, 0., z) * if pleats && n % 2 == 0 { 0.946 } else { 1. }
    };
    for n in 0..sides {
        let a = radial(n);
        let b = radial(n + 1);
        let k = if pleats {
            if n % 2 == 0 { 8 } else { -26 }
        } else {
            [
                -7, -29, -37, -16, 24, -20, -44, -24, -17, -6, 21, 43, 14, -22, -9, 22,
            ][n as usize]
        };
        for pair in profile.windows(2) {
            let base = vertices.len() as u32;
            for &(y, r, c) in pair {
                let color = shade(c, k);
                let color = if reflected {
                    mix(color, 0x27505d, 0.38)
                } else {
                    color
                };
                let ink = Color::srgb_u8((color >> 16) as u8, (color >> 8) as u8, color as u8)
                    .to_linear();
                for dir in [a, b] {
                    vertices.push((dir * r + Vec3::Y * y).to_array());
                    colors.push([ink.red, ink.green, ink.blue, 1.]);
                }
            }
            indices.extend([base, base + 1, base + 2, base + 2, base + 1, base + 3]);
        }
    }
    let mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0., 1., 0.]; vertices.len()])
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vertices)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(Indices::U32(indices));
    let material = s.paint(0xffffff);
    let mut piece = s.commands.spawn((
        Mesh3d(s.meshes.add(mesh)),
        MeshMaterial3d(material),
        Transform::from_xyz(at.x, 0., at.y),
    ));
    if let Some(group) = s.group {
        piece.insert(ChildOf(group));
    }
    piece.id()
}

/// Mount a turned profile on a non-vertical axis, e.g. a lens or a porthole.
pub fn mounted(s: &mut Set, at: Vec3, normal: Vec3, profile: &[(f32, f32, Ink)]) {
    let part = turned(s, Vec2::ZERO, profile, false, false);
    s.commands.entity(part).insert(
        Transform::from_translation(at).with_rotation(Quat::from_rotation_arc(Vec3::Y, normal)),
    );
}

pub fn desk_bell(s: &mut Set, at: Vec2) {
    turned(
        s,
        at,
        &[
            (1.056, 0.174, 0x190e16),
            (1.088, 0.174, 0x412023),
            (1.099, 0.161, 0xaf663b),
            (1.106, 0.126, 0x402228),
            (1.12, 0.126, 0x4a2e28),
            (1.13, 0.133, 0xf6aa4d),
            (1.148, 0.128, 0x855535),
            (1.19, 0.118, 0xe5a050),
            (1.22, 0.093, 0xffedac),
            (1.231, 0.06, 0xaa6940),
            (1.234, 0.017, 0x54362d),
            (1.265, 0.014, 0xfcb456),
            (1.269, 0.046, 0xaa6423),
            (1.286, 0.045, 0xffec96),
            (1.289, 0., 0xfff9be),
        ],
        false,
        false,
    );
}

pub fn reading_lamp(s: &mut Set, at: Vec2, reflected: bool) {
    turned(
        s,
        at,
        &[
            (0.87, 0.18, 0x45252a),
            (0.913, 0.18, BRONZE),
            (0.93, 0.13, 0xffbd59),
            (0.972, 0.086, BRONZE),
            (1.025, 0.04, 0x5f342b),
            (1.16, 0.036, BRASS),
            (1.266, 0.060, 0xdaa356),
            (1.30, 0.092, BRONZE),
            (1.337, 0.091, BRASS),
            (1.358, 0.051, 0xeeac58),
            (1.466, 0.05, BRASS),
            (1.47, 0., 0xffc65d),
        ],
        false,
        reflected,
    );
    turned(
        s,
        at,
        &[
            (1.39, 0., 0xffeb92),
            (1.39, 0.293, 0xc47833),
            (1.413, 0.293, 0xd98230),
            (1.429, 0.278, 0xffc056),
            (1.546, 0.23, 0xffdc84),
            (1.62, 0.208, 0xfff5b5),
            (1.725, 0.169, 0xffdc84),
            (1.743, 0.173, BRASS),
            (1.762, 0.172, 0xffdf93),
            (1.762, 0., 0xfff5b6),
        ],
        true,
        reflected,
    );
    turned(
        s,
        at,
        &[
            (1.759, 0.06, BRONZE),
            (1.781, 0.044, BRASS),
            (1.828, 0.018, 0x71402b),
            (1.856, 0.037, BRASS),
            (1.883, 0.03, GOLD),
            (1.896, 0., BONE),
        ],
        false,
        reflected,
    );
    // Short beaded pull-chain on the side closest to the chair.
    for i in 0..6 {
        let y = 1.383 - i as f32 * 0.045;
        let c = if reflected { 0x987058 } else { 0xffc857 };
        let w = if i == 5 { 0.049 } else { 0.017 };
        s.block([at.x + 0.166, y, at.y], [w, 0.043, w], c);
    }
}
