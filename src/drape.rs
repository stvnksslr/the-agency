//! Cloth for Bracken House. The crime scene linen and the curtains have
//! real folds, so their edges and shadows read from both cameras.
use crate::building::BODY;
use agency_camera_study::{hall::Set, ink::*};
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

fn sample(u: f32, v: f32) -> Vec3 {
    let x = u * 2.34 - 1.17;
    let side = v * 2. - 1.;
    let bell = |c: f32, w: f32| (-((x - c) / w).powi(2)).exp();
    let shoulders = bell(-0.44, 0.39);
    let end = (u.min(1. - u) * 11.).min(1.);
    let width = 0.36 + 0.15 * shoulders + 0.062 * bell(0.11, 0.29) - 0.10 * (1. - end)
        + 0.038 * (x * 14. + side).sin();
    let z = side * width + 0.025 * (x * 4.).sin();
    let peak = 0.15
        + 0.136 * bell(-0.863, 0.163)
        + 0.217 * shoulders
        + 0.075 * bell(0.06, 0.22)
        + 0.034 * bell(0.41, 0.2)
        + 0.074 * bell(0.87, 0.121);
    let drape = (1. - side.abs().powf(1.73)).max(0.).powf(1.6);
    let tension = (x * 18. + z * 7. + (x * 10.).sin() * 1.3 + z * z * 20.).cos();
    let ridge = (x * 8. + z * 29. + x.sin()).sin();
    let folds = (tension * 0.030 + ridge * 0.016) * (0.47 + side.abs());
    let height = (peak * drape * end.sqrt() + folds).max(0.);
    vec3(x + side * 0.013, 0.018 + height, z)
}
fn weave() -> Plate {
    let mut p = Plate::new(150, 76, 0);
    let source = vec3(-0.55, 0.72, -0.39).normalize();
    for y in 0..p.h {
        for x in 0..p.w {
            let u = (x as f32 + 0.5) / p.w as f32;
            let v = (y as f32 + 0.5) / p.h as f32;
            let point = sample(u, v);
            let tangent = sample(u + 0.003, v) - sample(u - 0.003, v);
            let across = sample(u, v + 0.004) - sample(u, v - 0.004);
            let normal = across.cross(tangent).normalize_or_zero();
            let shade_amount = normal.dot(source) * 0.62 + 0.23 + point.y * 0.91;
            let mut light = (shade_amount * 6. + threshold(x, y) * 0.60).floor() / 6.;
            if x.min(p.w - 1 - x) < 3 || y.min(p.h - 1 - y) < 4 {
                light *= 0.61;
            }
            let tint = mix(0x585462, 0xffebc7, light);
            p.dot(x, y, shade(tint, hash(x / 3, y) % 6 - 3));
        }
    }
    p
}
pub fn lay(s: &mut Set) {
    const X: u32 = 64;
    const Z: u32 = 30;
    let mut positions = Vec::new();
    let mut uvs = Vec::new();
    let mut indices = Vec::new();
    for y in 0..=Z {
        for x in 0..=X {
            let u = x as f32 / X as f32;
            let v = y as f32 / Z as f32;
            positions.push(sample(u, v).to_array());
            uvs.push([u, v]);
            if x < X && y < Z {
                let a = y * (X + 1) + x;
                let b = a + X + 1;
                indices.extend([a, b, a + 1, a + 1, b, b + 1]);
            }
        }
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh.compute_normals();
    let mat = s.materials.add(StandardMaterial {
        base_color_texture: Some(s.images.add(weave().image())),
        unlit: true,
        ..default()
    });
    s.commands.spawn((
        Mesh3d(s.meshes.add(mesh)),
        MeshMaterial3d(mat),
        Transform::from_xyz(BODY.x, 0., BODY.y).with_rotation(Quat::from_rotation_y(-0.098)),
        ChildOf(s.group.expect("crime scene")),
    ));
}

/// Draw both halves on a single mesh. The fabric gathers at the tiebacks
/// and flares at the sill. Shared edges keep the pleats from z-fighting
/// when the camera looks down the wall.
pub fn curtains(s: &mut Set, window: f32, colors: crate::decor::Palette) {
    use crate::decor::BRONZE;
    use std::f32::consts::TAU;
    const PLEATS: u32 = 3;
    const STEPS: u32 = 6 * PLEATS;
    // Extra rows hold the narrow woven hem and tie without a second surface.
    let rows = [
        0.36, 0.38, 0.39, 0.411, 0.425, 0.56, 0.77, 1.01, 1.23, 1.36, 1.408, 1.42, 1.434, 1.475,
        1.491, 1.505, 1.55, 1.71, 1.97, 2.26, 2.55, 2.84, 3.11, 3.32, 3.42, 3.47,
    ];
    let mut positions = Vec::new();
    let mut paint = Vec::new();
    let mut indices = Vec::new();
    s.trim(
        [window, 3.48, 0.293],
        [2.37, 0.046, 0.064],
        BRONZE,
        colors.gilt,
    );
    for side in [-1., 1.] {
        s.block(
            [window + side * 1.185, 3.48, 0.294],
            [0.086, 0.087, 0.088],
            colors.gilt,
        );
        crate::craft::mounted(
            s,
            vec3(window + side * 0.996, 1.227, 0.346),
            Vec3::Y,
            &[
                (0., 0.032, BRONZE),
                (0.059, 0.021, colors.gilt),
                (0.073, 0.023, BRONZE),
                (0.096, 0.009, colors.gilt),
                (0.192, 0.009, BRONZE),
                (0.215, 0.033, colors.gilt),
                (0.243, 0., BRONZE),
            ],
        );
        for (j, &y) in rows.iter().enumerate() {
            let rise: f32 = y - 1.46;
            let loose = (rise / if rise < 0. { 1.1 } else { 2.01 }).abs().powf(0.69);
            let width = 0.16 + loose * if rise < 0. { 0.182 } else { 0.28 };
            let tie = (1.42..=1.491).contains(&y);
            for i in 0..=STEPS {
                let u = i as f32 / STEPS as f32;
                let wave = TAU * (PLEATS as f32 * u - 0.18);
                let (slope, crest) = wave.sin_cos();
                let x = 1.116 - width * (1. - u);
                let scallop = 0.031 * crest * ((0.79 - y) / 0.43).max(0.);
                let depth = 0.312
                    + 0.013 * (rise * 3.3).sin()
                    + crest * (0.011 + 0.026 * loose)
                    + 0.009 * (1. - u);
                let pull = (u - 0.5) * 0.047 * (1. - rise.abs() * 2.6).max(0.);
                positions.push([side * x, y + scallop + pull, depth]);
                let velvet = mix(colors.rug, 0x0f1221, 0.21 + 0.17 * u);
                let yarn = if tie {
                    if (1.434..=1.475).contains(&y) {
                        colors.gilt
                    } else {
                        BRONZE
                    }
                } else if (0.39..=0.411).contains(&y) {
                    mix(velvet, colors.gilt, 0.41)
                } else {
                    mix(velvet, 0x88bcce, 0.18 * (1. - u).powi(5))
                };
                let ink = shade(yarn, (crest * 19. - slope * 10. - 5. * rise.abs()) as i32);
                let c = Color::srgb_u8((ink >> 16) as u8, (ink >> 8) as u8, ink as u8).to_linear();
                paint.push([c.red, c.green, c.blue, 1.]);
                if j > 0 && i > 0 {
                    let d = positions.len() as u32 - 1;
                    let b = d - (STEPS + 1);
                    indices.extend([b - 1, b, d - 1, d - 1, b, d]);
                }
            }
        }
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, paint)
    .with_inserted_indices(Indices::U32(indices));
    mesh.compute_normals();
    let mat = s.materials.add(StandardMaterial {
        unlit: true,
        cull_mode: None,
        ..default()
    });
    s.commands.spawn((
        Mesh3d(s.meshes.add(mesh)),
        MeshMaterial3d(mat),
        Transform::from_xyz(window, 0., 0.),
        ChildOf(s.group.expect("window wall")),
    ));
}
