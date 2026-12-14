use crate::{
    cast, figures,
    game::{Footfall, Game, LUZ, NELL, Scene, TRAIL_LEN, VALE},
    investigator, lot, rooms, shot,
};
use agency_camera_study::{
    hall::{Actor, Set},
    ink::*,
    lens::*,
};
use bevy::prelude::*;
use std::f32::consts::FRAC_PI_2;

#[derive(Component)]
pub struct WorldCamera;
#[derive(Component, PartialEq, Eq, Copy, Clone)]
enum Kind {
    Witness,
    Reflection,
    Zombie,
    Vampire,
    Brooch,
    Gleam,
    AgentShade,
    WitnessShade,
    ZombieShade,
    Step(usize),
}

#[derive(Component)]
pub(crate) struct Moving {
    kind: Kind,
    plate: Handle<Image>,
}

fn footfall(step: Footfall, age: f32, outside: bool) -> Plate {
    let mut p = Plate::new(40, 40, 0);
    if outside {
        // Two broken wave fronts on the wet quay. The second is fainter.
        let glow = (1. - step.at.distance(crate::game::DOOR) / 4.).max(0.);
        let glint = mix(0x9bc8d5, 0xffdd96, glow);
        for y in 0..40 {
            for x in 0..40 {
                let d = vec2(x as f32 - 19.5, y as f32 - 19.5).length();
                let wave = d - (3.5 + 15. * age);
                let wet = (hash(x / 3, y / 2) % 19) as f32 / 19.;
                if wet > 1. - age * age {
                    continue;
                }
                if wave.abs() < 1.1 {
                    p.dot(x, y, mix(glint, 0x162737, age * age));
                } else if (wave + 4.).abs() < 0.8 {
                    p.dot(x, y, mix(glint, VOID, 0.64 + age * 0.36));
                }
            }
        }
    } else {
        // The first few steps inside leave a damp toe and heel on the tiles.
        p.oval(20, 16, 3, 5, 0x0c1922);
        p.rect(18, 23, 5, 5, 0x091522);
        p.line(18, 12, 20, 11, 0x435660);
        for y in 11..28 {
            for x in 17..24 {
                if threshold(x, y) >= (1. - age) * step.wet * 0.94 {
                    p.dot(x, y, 0);
                }
            }
        }
    }
    p
}

pub fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    rooms::build(&mut Set::new(
        &mut commands,
        &mut meshes,
        &mut images,
        &mut materials,
    ));
    lot::build(Set::new(
        &mut commands,
        &mut meshes,
        &mut images,
        &mut materials,
    ));
    crate::craft::prepare(&materials, &mut images);
    let mut set = Set::new(&mut commands, &mut meshes, &mut images, &mut materials);
    let (actor, ink) = set.panel(investigator::canvas(), [0.; 3], [1.; 2], Quat::IDENTITY);
    set.commands.entity(actor).insert(Actor(ink));
    for kind in [Kind::AgentShade, Kind::WitnessShade, Kind::ZombieShade] {
        let (e, plate) = crate::light::contact(&mut set, [0.; 3], [1.; 2], true);
        set.commands.entity(e).insert(Moving { kind, plate });
    }
    for (kind, plate) in [
        (Kind::Witness, Plate::new(100, 164, 0)),
        (Kind::Reflection, Plate::new(72, 60, 0)),
        (Kind::Zombie, Plate::new(122, 166, 0)),
        (Kind::Vampire, Plate::new(cast::WING, cast::HEIGHT, 0)),
        (Kind::Brooch, crate::effects::silver_moth()),
        (Kind::Gleam, crate::effects::glint()),
    ]
    .into_iter()
    .chain((0..TRAIL_LEN).map(|n| (Kind::Step(n), Plate::new(40, 40, 0))))
    {
        let (e, h) = set.panel(plate, [0., 0., 0.], [1., 1.], Quat::IDENTITY);
        set.commands.entity(e).insert(Moving { kind, plate: h });
    }
}

fn standing(p: Vec2, h: f32, w: f32, r: &Rig, scene: Scene) -> Transform {
    // Stand on a vertical plane, rotating around Y only. Retain the floor
    // contact through the change in pitch. The slight lift clears the floor.
    let mut t = Transform::from_translation(shot::point(p, h * 0.5 + 0.014, scene));
    t.rotation = Quat::from_rotation_y(r.yaw);
    t.scale = vec3(w, h, 1.);
    t
}
fn shade_at(p: Vec2, scene: Scene, s: f32) -> Transform {
    Transform {
        translation: shot::point(p + vec2(0.145, 0.023), 0.034, scene),
        rotation: Quat::from_rotation_x(-FRAC_PI_2),
        scale: vec3(1.31 * s, 0.72 * s, 1.),
    }
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn apply(
    g: Res<Game>,
    art: Res<investigator::Art>,
    mut images: ResMut<Assets<Image>>,
    mut camera: Single<
        (&mut Transform, &mut Projection),
        (With<WorldCamera>, Without<Actor>, Without<Moving>),
    >,
    mut actor: Single<
        (&Actor, &mut Transform, &mut Visibility),
        (Without<Moving>, Without<WorldCamera>),
    >,
    mut moving: Query<
        (&Moving, &mut Transform, &mut Visibility),
        (Without<Actor>, Without<WorldCamera>),
    >,
) {
    let r = shot::rig(&g);
    let coverage = crate::sedan::driver::handoff(&g);
    let visible = !g.map_open() && coverage > 0.;
    *actor.2 = if visible {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    if visible {
        let feet = shot::point(g.player, 0., g.scene);
        let (mut screen, tr) = investigator::card(&g, &r, feet, &art);
        crate::light::portrait(&mut screen, &g, g.player);
        if coverage < 1. {
            crate::sedan::driver::reveal_walk(&mut screen, r.project(tr.translation), coverage);
        }
        *actor.1 = tr;
        images.get_mut(&actor.0.0).unwrap().data = Some(screen.bytes());
    }
    let trail_lifetime = if g.outdoor() { 0.46 } else { 1.35 };
    let witness = match g.scene {
        Scene::Lobby => Some(NELL),
        Scene::Studio => Some(LUZ),
        Scene::Suite if g.boss.is_none() => Some(VALE),
        _ => None,
    };
    let threat = g.scene != Scene::Report && (g.foe.hp > 0 || g.foe.dissolve > 0.);
    for (m, mut transform, mut vis) in &mut moving {
        let mut set_plate = |mut p: Plate| {
            match m.kind {
                Kind::Witness => crate::light::portrait(&mut p, &g, witness.unwrap()),
                Kind::Zombie | Kind::Vampire => {
                    crate::light::portrait(&mut p, &g, g.foe_position())
                }
                Kind::Reflection => crate::light::portrait(&mut p, &g, g.player),
                _ => {}
            }
            images.get_mut(&m.plate).unwrap().data = Some(p.bytes());
        };
        let show = !g.map_open()
            && match m.kind {
                Kind::Step(n) => {
                    g.field() && g.trail[n].is_some_and(|step| g.clock - step.time < trail_lifetime)
                }
                Kind::WitnessShade | Kind::Witness => witness.is_some(),
                Kind::Reflection => {
                    matches!(g.scene, Scene::Crime | Scene::Suite)
                        && r.transform.translation.z > 0.30
                        && r.transform.forward().z < 0.
                }
                Kind::AgentShade => visible,
                Kind::Zombie => threat && g.boss.is_none(),
                Kind::Vampire => threat && g.boss.is_some(),
                Kind::Brooch => threat && g.won() && g.foe.dissolve >= crate::effects::RELEASE,
                Kind::Gleam => threat && g.won() && crate::effects::shine(&g) > 0.,
                Kind::ZombieShade => threat,
            };
        *vis = if show {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        if !show {
            continue;
        }
        *transform = match m.kind {
            Kind::Step(n) => {
                let step = g.trail[n].unwrap();
                let age = (g.clock - step.time) / trail_lifetime;
                set_plate(footfall(step, age, g.outdoor()));
                let y = if g.outdoor() { 0.037 } else { 0.022 };
                Transform::from_translation(shot::point(step.at, y, g.scene))
                    .with_rotation(
                        Quat::from_rotation_y(-shot::bearing(step.heading))
                            * Quat::from_rotation_x(-FRAC_PI_2),
                    )
                    .with_scale(vec3(0.88, 0.88, 1.))
            }
            Kind::Witness => {
                let (offset, period) = match g.scene {
                    Scene::Lobby => (0.87, 3.95),
                    Scene::Studio => (2.34, 4.52),
                    _ => (1.4, 6.47),
                };
                let time = g.clock + offset;
                let blink = time % period < 0.126;
                let breath = if g.instant {
                    0
                } else {
                    (time * 1.92).sin().round() as i32
                };
                let (portrait, height) = match g.scene {
                    Scene::Lobby => (
                        figures::nell(!g.file.has(crate::case::Fact::Key), blink, breath),
                        1.74,
                    ),
                    Scene::Studio => (cast::luz(blink, breath), 1.71),
                    _ => (cast::vale(blink, breath), 1.96),
                };
                set_plate(portrait);
                standing(witness.unwrap(), height, height * 50. / 82., &r, g.scene)
            }
            Kind::Zombie => {
                set_plate(figures::zombie(&g));
                standing(g.foe_position(), 2.04, 1.51, &r, g.scene)
            }
            Kind::Brooch => crate::effects::falling_pin(&g, r.yaw),
            Kind::Gleam => {
                let pin = crate::effects::falling_pin(&g, r.yaw);
                let size = crate::effects::shine(&g);
                Transform::from_translation(pin.translation + Vec3::Y * 0.021)
                    .with_rotation(Quat::from_rotation_y(r.yaw) * Quat::from_rotation_x(-FRAC_PI_2))
                    .with_scale(vec3(0.556 * size, 0.74 * size, 1.))
            }
            Kind::Vampire => {
                set_plate(cast::vampire(&g));
                standing(
                    g.foe_position(),
                    2.76,
                    2.76 * cast::WING as f32 / cast::HEIGHT as f32,
                    &r,
                    g.scene,
                )
            }
            Kind::Reflection => {
                set_plate(investigator::reflection(&g, &r));
                standing(
                    crate::building::reflected(g.player),
                    1.99,
                    2.39,
                    &r,
                    g.scene,
                )
            }
            Kind::AgentShade => shade_at(g.player, g.scene, 1.),
            Kind::WitnessShade => shade_at(witness.unwrap(), g.scene, 1.),
            Kind::ZombieShade => {
                let scale = match g.boss {
                    Some(b) if g.won() => 1.47 * (1. - b.fraction() * 1.62),
                    Some(_) if g.phased() => 0.45,
                    Some(_) => 1.47,
                    None if g.foe.hp == 0 => (g.foe.dissolve / crate::combat::FADE_TIME).max(0.12),
                    _ => 1.19,
                };
                shade_at(g.foe_position(), g.scene, scale.max(0.01))
            }
        };
    }
    *camera.0 = r.transform;
    *camera.1 = Projection::custom(r.lens);
}
