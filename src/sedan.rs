//! The car has a sprung body, an independent set of axles and a single
//! front-left door. All coordinates are in metres from the axle midline.
mod body;
mod cabin;
pub mod driver;
mod mesh;

use crate::{
    arrival::{self, AXLES, HINGE, WHEEL_RADIUS},
    game::{Game, Scene},
    shot,
};
use agency_camera_study::{hall::Set, ink::*};
use bevy::prelude::*;
use mesh::Skin;
use std::f32::consts::FRAC_PI_2;

const PAINT: Ink = 0x0b111c;
const BLACK: Ink = 0x05080e;
const CHROME: Ink = 0x719093;

#[derive(Component)]
pub enum Part {
    Car,
    Body,
    Door,
    Wheel(Vec3),
    Wiper,
    DoorShadow,
    Lamps,
    Courtesy,
}

/// A feathered pool on the road. Broken specular highlights leave the
/// street markings and the wet cobbles underneath visible.
fn reflections(set: &mut Set, front: bool) {
    let (w, h, center, size, c) = if front {
        (284, 164, [-4.721, 0.026, 0.], [4.88, 4.42], 0xffcd7e)
    } else {
        (118, 134, [3.283, 0.022, 0.], [1.948, 3.36], 0xff291d)
    };
    let (id, tex) = set.panel(Plate::new(w, h, c), center, size, flat());
    let mut image = set.images.get_mut(&tex).unwrap();
    let data = image.data.as_mut().unwrap();
    for y in 0..h {
        for x in 0..w {
            let distance = if front { w - 1 - x } else { x } as f32 / w as f32;
            let z = ((y as f32 + 0.5) / h as f32 - 0.5) * size[1];
            let spread = if front {
                0.216 + distance * 1.42
            } else {
                0.175 + distance * 0.596
            };
            let edge = ((z.abs() - 0.68).abs() / spread).min(1.);
            let cone = (1. - edge * edge).powi(2) * (1. - distance).powi(2);
            let grit = (hash(x / 9, y) % 263) as f32 / 262.;
            let line = threshold(x, y);
            let wet = 0.17 + grit.powi(4) * 0.61 + line.powi(3) * 0.44;
            let alpha = cone * wet * if front { 0.823 } else { 0.989 };
            data[((y * w + x) * 4 + 3) as usize] = (alpha * 255.).round() as u8;
        }
    }
    let material = set.materials.add(StandardMaterial {
        base_color_texture: Some(tex),
        unlit: true,
        alpha_mode: AlphaMode::Add,
        ..default()
    });
    set.commands.entity(id).insert(MeshMaterial3d(material));
}

fn flat() -> Quat {
    Quat::from_rotation_x(-FRAC_PI_2)
}
fn license() -> Plate {
    let mut p = Plate::new(46, 17, 0x182535);
    p.rect(1, 1, 44, 15, 0x8b9e9d);
    p.rect(2, 2, 42, 13, 0xe1d3a5);
    p.line(2, 2, 43, 2, BONE);
    crate::art::letters(&mut p, "NA-027", 6, 5, 1, 0x263143);
    p.dot(4, 3, PAINT);
    p.dot(41, 3, PAINT);
    p
}

fn branch(set: &mut Set, parent: Entity, tr: Transform) -> Entity {
    set.commands
        .spawn((ChildOf(parent), tr, Visibility::Inherited))
        .id()
}

fn lights(set: &mut Set, root: Entity, body: Entity) {
    set.group = Some(root);
    crate::light::contact(set, [0., 0.014, 0.], [6.36, 2.88], false);
    for x in AXLES {
        for side in [-1., 1.] {
            crate::light::contact(set, [x, 0.018, side * 0.848], [1.06, 0.578], false);
        }
    }

    let (shadow, _) = crate::light::contact(set, [-0.44, 0.017, 0.94], [1.64, 0.633], false);
    set.commands.entity(shadow).insert(Part::DoorShadow);
    let ground = branch(set, root, Transform::default());
    set.commands.entity(ground).insert(Part::Lamps);
    set.group = Some(ground);
    for front in [false, true] {
        reflections(set, front);
    }

    let lights = branch(set, body, Transform::default());
    set.commands.entity(lights).insert(Part::Lamps);
    set.group = Some(lights);
    for side in [-1., 1.] {
        for k in 0..2 {
            let z = side * (0.552 + 0.163 * k as f32);
            set.block([-2.45, 0.703, z], [0.01, 0.139, 0.14], 0xffda83);
            set.block([-2.458, 0.706, z], [0.01, 0.102, 0.121], 0xfffee6);
        }
        set.block(
            [-2.429, 0.701, side * 0.835],
            [0.011, 0.122, 0.046],
            0xffb954,
        );
        set.block(
            [2.425, 0.747, side * 0.667],
            [0.019, 0.099, 0.382],
            0xfd332d,
        );
        set.block(
            [2.441, 0.768, side * 0.667],
            [0.014, 0.028, 0.349],
            0xffab67,
        );
        // The tracking shot sees the lamps from the driver's side.
        // Keep the glow in the mist just ahead of the lenses so its
        // plane never cuts a hard diagonal through the fender.
        crate::light::halo(
            set,
            [-2.68, 0.759, side * 0.705 + 0.236],
            0.99,
            0xffc672,
            0.48,
            false,
        );
        crate::light::halo(
            set,
            [2.455, 0.75, side * 0.72],
            0.906,
            0xff241e,
            0.61,
            false,
        );
    }
    let courtesy = branch(set, body, Transform::default());
    set.commands.entity(courtesy).insert(Part::Courtesy);
    set.group = Some(courtesy);
    set.block([-0.078, 1.419, 0.238], [0.172, 0.023, 0.102], 0xffdf9e);
    crate::light::halo(set, [-0.169, 1.321, 0.277], 0.64, 0xffb559, 0.34, false);
    crate::light::halo(set, [-0.462, 0.491, 0.654], 0.411, 0xff993d, 0.39, false);
    set.block([-0.494, 0.326, 0.898], [0.312, 0.009, 0.028], 0xd69d61);
}

pub fn build(set: &mut Set) {
    let root = set
        .commands
        .spawn((
            Part::Car,
            crate::architecture::Room(Scene::Court),
            Transform::default(),
            Visibility::Inherited,
        ))
        .id();
    set.group = Some(root);
    for side in [-1., 1.] {
        for x in AXLES {
            let hub = vec3(x, WHEEL_RADIUS, 0.853 * side);
            let e = body::wheel(side).attach(set, AlphaMode::Opaque);
            set.commands
                .entity(e)
                .insert((Part::Wheel(hub), Transform::from_translation(hub)));
        }
    }
    let sprung = branch(set, root, Transform::default());
    set.commands.entity(sprung).insert(Part::Body);
    set.group = Some(sprung);
    let mut paint = Skin::default();
    let mut glass = Skin::default();
    body::coachwork(&mut paint);
    body::finish(&mut paint);
    cabin::build(&mut paint, &mut glass);
    paint.attach(set, AlphaMode::Opaque);
    for (z, y) in [(-0.677, 0.958), (0.057, 0.978)] {
        let mut blade = Skin::default();
        let at = |u: f32| Vec3::Z * u;
        blade.bead(Vec3::ZERO, at(0.32) + Vec3::Y * 0.025, 0.013, BLACK);
        blade.bead(at(0.32) + Vec3::Y * 0.025, at(0.334), 0.012, 0x314255);
        blade.bead(at(0.068), at(0.692), 0.014, BLACK);
        blade.bead(
            at(0.076) + Vec3::Y * 0.012,
            at(0.687) + Vec3::Y * 0.012,
            0.005,
            0x485866,
        );
        let id = blade.attach(set, AlphaMode::Opaque);
        set.commands
            .entity(id)
            .insert((Part::Wiper, Transform::from_xyz(-1.093, y, z)));
    }
    glass.attach(set, AlphaMode::Blend);
    for (side, at) in [(-1., [-2.501, 0.432, 0.]), (1., [2.42, 0.696, 0.])] {
        set.panel(
            license(),
            at,
            [0.50, 0.186],
            Quat::from_rotation_y(side * FRAC_PI_2),
        );
    }

    // Store the door in its closed coordinates. A local origin at the
    // actual hinge keeps the sill and both cut lines aligned at rest.
    let pivot = branch(set, sprung, Transform::from_translation(HINGE));
    set.commands.entity(pivot).insert(Part::Door);
    set.group = Some(branch(set, pivot, Transform::from_translation(-HINGE)));
    let mut door = Skin::default();
    let mut window = Skin::default();
    cabin::front_door(&mut door, &mut window, 1.);
    door.attach(set, AlphaMode::Opaque);
    window.attach(set, AlphaMode::Blend);
    lights(set, root, sprung);
    driver::build(set, root);
    set.group = None;
}

pub fn move_car(
    g: Res<Game>,
    mut parts: Query<(&Part, &mut Transform, &mut Visibility)>,
    mut last: Local<Option<f32>>,
) {
    let arrival = g.scene == Scene::Arrival;
    let t = if arrival { g.age } else { arrival::HANDOFF };
    if *last == Some(t) {
        return;
    }
    *last = Some(t);
    for (piece, mut tr, mut vis) in &mut parts {
        match *piece {
            Part::Car => tr.translation = shot::point(g.car(), 0., Scene::Court),
            Part::Body => *tr = arrival::ride(t),
            Part::Door => tr.rotation = arrival::swing(g.door_angle()),
            Part::DoorShadow => {
                let at = arrival::door_point(t, vec3(-0.445, 0.017, 0.93));
                tr.translation = at;
                tr.rotation = arrival::swing(g.door_angle()) * flat();
            }
            Part::Wiper => {
                let normal = vec3(-0.632, 0.775, 0.).normalize();
                let sweep = std::f32::consts::PI * t.min(2.876) / 1.438;
                tr.rotation = Quat::from_axis_angle(normal, 0.124 + 1.153 * sweep.sin().powi(2));
            }
            Part::Wheel(hub) => {
                tr.translation = hub;
                tr.rotation = Quat::from_rotation_z(-arrival::remaining(t) / WHEEL_RADIUS);
            }
            Part::Lamps | Part::Courtesy => {
                let show = match piece {
                    Part::Lamps => t < arrival::DRIVER,
                    _ => (arrival::UNLATCH..arrival::SHUT).contains(&t),
                };
                vis.set_if_neq(if show {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                });
            }
        }
    }
}
