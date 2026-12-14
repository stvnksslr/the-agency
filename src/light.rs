//! Atmospheric light for the unlit, painted set. Keep the color of a brass
//! lamp local to its glass. Only surfaces exposed to the sky take a storm tint.
use crate::{CaseSet, building::Scene, game::Game, shot, weather};
use agency_camera_study::{hall::Set, ink::*};
use bevy::prelude::*;

pub fn install(app: &mut App) {
    app.add_systems(Update, (glow, illuminate).in_set(CaseSet::Draw));
}

#[derive(Component)]
pub struct Exposure(pub f32);

fn illuminate(
    g: Res<Game>,
    surfaces: Query<(&Exposure, &MeshMaterial3d<StandardMaterial>)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut previous: Local<f32>,
) {
    let pulse = weather::cloud_light(&g);
    if *previous == pulse {
        return;
    }
    *previous = pulse;
    for (scale, handle) in &surfaces {
        let k = scale.0 * pulse;
        materials.get_mut(&handle.0).unwrap().base_color =
            Color::linear_rgb(1. + 0.49 * k, 1. + 0.79 * k, 1. + k);
    }
}

#[derive(Component)]
struct Halo {
    radius: f32,
    phase: f32,
    flicker: bool,
}

/// Depth-tested, soft additive falloff on a quad parented to the bulb. Keeping
/// these small lets the 480px silhouette stay sharp, even through the mirror.
pub fn halo(s: &mut Set, at: [f32; 3], radius: f32, ink: Ink, power: f32, flicker: bool) -> Entity {
    let level = 64;
    let (e, texture) = s.panel(
        Plate::new(level, level, ink),
        at,
        [radius * 2.; 2],
        Quat::IDENTITY,
    );
    let mut image = s.images.get_mut(&texture).unwrap();
    let bytes = image.data.as_mut().unwrap();
    for y in 0..level {
        for x in 0..level {
            let uv = (vec2(x as f32 + 0.5, y as f32 + 0.5) - Vec2::splat(32.)) / 32.;
            let v = (1. - uv.length()).max(0.);
            let fall = v * v * (0.36 + 0.64 * v * v);
            bytes[((y * level + x) * 4 + 3) as usize] = (power * fall * 255.).round() as u8;
        }
    }
    let material = s.materials.add(StandardMaterial {
        base_color_texture: Some(texture),
        unlit: true,
        alpha_mode: AlphaMode::Add,
        cull_mode: None,
        ..default()
    });
    s.commands.entity(e).insert((
        MeshMaterial3d(material),
        Halo {
            radius,
            phase: at[0] * 17. + at[2] * 5.,
            flicker,
        },
    ));
    e
}

fn glow(
    g: Res<Game>,
    mut bulbs: Query<(&Halo, &ChildOf, &mut Transform)>,
    pivots: Query<&Transform, Without<Halo>>,
) {
    let rig = shot::rig(&g);
    for (bulb, parent, mut tr) in &mut bulbs {
        let Ok(pivot) = pivots.get(parent.parent()) else {
            continue;
        };
        let rotation = pivot.rotation.inverse() * rig.transform.rotation;
        let scale = if bulb.flicker && !g.instant && !g.map_open() {
            let k = bulb.phase;
            1. + 0.062 * (g.clock * 7.4 + k).sin() + 0.040 * (g.clock * 17.2 + k * 0.3).sin()
        } else {
            1.
        };
        let radius = bulb.radius * scale * 2.;
        let size = vec3(radius, radius, 1.);
        if tr.rotation != rotation || tr.scale != size {
            tr.rotation = rotation;
            tr.scale = size;
        }
    }
}

/// Local amber fill, blue rim, and the red wash of the darkroom. Lighting in
/// both camera drawings is sampled at the same point on the walkable floor.
pub fn portrait(p: &mut Plate, g: &Game, at: Vec2) {
    let distance = if g.outdoor() {
        at.distance(crate::building::DOOR)
    } else {
        g.scene
            .lighting()
            .into_iter()
            .map(|pos| pos.distance(at))
            .fold(12., f32::min)
    };
    let (light, fall) = match g.scene {
        Scene::Studio => (0xff391f, 0.11),
        Scene::Basement => (0x67c4cb, 0.063),
        Scene::Vacant => (0x9cc673, 0.049),
        Scene::Court | Scene::Arrival => (0xf7a233, 0.115),
        _ => (0xf29747, 0.061),
    };
    let fill = fall * (1. - distance / 3.4).max(0.);
    let cool = if g.outdoor() {
        0.18
    } else if matches!(g.scene, Scene::Studio | Scene::Basement) {
        0.
    } else {
        0.10 * (at.x.abs() / 4.9)
    };
    let rim = cool + weather::cloud_light(g) * 0.29;
    let warm = fill + if g.scene == Scene::Studio { 0.07 } else { 0. };
    if rim + warm < 0.004 {
        return;
    }
    for y in 0..p.h {
        for x in 0..p.w {
            let c = p.get(x, y);
            if c == 0 {
                continue;
            }
            let edge = p.get(x, y - 2) == 0 || p.get(x - 1, y - 1) == 0;
            let blue = rim * if edge { 1. } else { 0.11 };
            let color = mix(mix(c, light, warm), 0x93d7ff, blue);
            p.dot(x, y, color);
        }
    }
}

/// Soft contact where a shoe or piece of furniture meets the floor. Alpha
/// coverage keeps the grain of the floor visible at every viewing angle.
pub fn contact(
    s: &mut Set,
    at: [f32; 3],
    extent: [f32; 2],
    actor: bool,
) -> (Entity, Handle<Image>) {
    let w = 90;
    let h = 54;
    let (e, image) = s.panel(
        Plate::new(w, h, 0x060b14),
        at,
        extent,
        Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2),
    );
    let mut tex = s.images.get_mut(&image).unwrap();
    let data = tex.data.as_mut().unwrap();
    for y in 0..h {
        for x in 0..w {
            let u = (x as f32 + 0.5) / 45. - 1.;
            let v = (y as f32 + 0.5) / 27. - 1.;
            let radius = vec2(u, v).length();
            let alpha = if actor {
                // Center the densest area beneath the feet. A small offset
                // leaves some diffuse occlusion trailing into the room.
                let core = vec2((u + 0.21) * 1.37, (v + 0.064) * 1.42).length();
                let dark = 1. - agency_camera_study::lens::smooth((core - 0.32) * 1.57);
                let penumbra = 1. - agency_camera_study::lens::smooth(radius);
                (0.71 * dark + 0.46 * penumbra).min(0.93)
            } else {
                0.83 * (1. - agency_camera_study::lens::smooth((radius - 0.52) / 0.48))
            };
            data[((y * w + x) * 4 + 3) as usize] = (255. * alpha).round() as u8;
        }
    }
    let material = s.materials.add(StandardMaterial {
        base_color_texture: Some(image.clone()),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    s.commands.entity(e).insert(MeshMaterial3d(material));
    (e, image)
}
