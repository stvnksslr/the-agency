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
    Lamps,
    Courtesy,
}

fn wet_light() -> Plate {
    let mut p = Plate::new(288, 168, 0);
    for y in 0_i32..168 {
        for x in 0..288 {
            let dx = (288 - x) as f32 / 288.;
            let dy = ((y - 84).abs() - 21).abs() as f32;
            let spread = 5. + dx * 42.;
            let v = ((1. - dx) * (1. - dy / spread).max(0.)).sqrt();
            if v > 0.2 && (threshold(x, y) < v * 0.65 || hash(x / 10, y) % 16 == 0) {
                p.dot(x, y, mix(0x233f54, 0xffe5a4, v * v * 0.86));
            }
        }
    }
    p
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

    let ground = branch(set, root, Transform::default());
    set.commands.entity(ground).insert(Part::Lamps);
    set.group = Some(ground);
    set.panel(wet_light(), [-4.53, 0.027, 0.], [4.37, 4.56], flat());
    let mut tail = Plate::new(90, 120, 0);
    for y in 0_i32..120 {
        for x in 0..90 {
            let k = (1. - x as f32 / 90.)
                * (1. - ((y - 60).abs() - 27).abs() as f32 / (13. + x as f32 * 0.22));
            if threshold(x, y) < k * 0.79 {
                tail.dot(x, y, mix(0x421e31, 0xf73823, k.max(0.)));
            }
        }
    }
    set.panel(tail, [3.19, 0.018, 0.], [1.79, 2.95], flat());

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
        crate::light::halo(
            set,
            [-2.602, 0.698, side * 0.705],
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
    crate::light::halo(set, [-0.462, 0.398, 0.755], 0.62, 0xff993d, 0.21, false);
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

pub fn move_car(g: Res<Game>, mut parts: Query<(&Part, &mut Transform, &mut Visibility)>) {
    let arrival = g.scene == Scene::Arrival;
    let t = if arrival { g.age } else { arrival::HANDOFF };
    for (piece, mut tr, mut vis) in &mut parts {
        match *piece {
            Part::Car => tr.translation = shot::point(g.car(), 0., Scene::Court),
            Part::Body => *tr = arrival::ride(t),
            Part::Door => tr.rotation = arrival::swing(g.door_angle()),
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
