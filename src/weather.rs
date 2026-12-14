//! One night and one storm. Street drops have world positions and cast rings
//! on the ground. In the building only the window panes carry moving water.
mod car;

use crate::{
    CaseSet,
    building::{DOOR, Scene},
    game::Game,
    shot::{self, LOT},
};
use agency_camera_study::{
    hall::Set,
    ink::*,
    lens::{Rig, smooth},
};
use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use std::f32::consts::TAU;

const FRONT: Quat = Quat::IDENTITY;
const PERIOD: f32 = 151.;
const ROLLS: [f32; 5] = [0.74, 27.3, 65.7, 86.9, 122.4];
const DELAY: f32 = 1.84;

pub fn crosswind(clock: f32) -> f32 {
    0.58 * (clock * 0.84).sin() + 0.29 * (clock * 1.96).sin()
}

pub fn eave(side: f32) -> Vec3 {
    vec3(DOOR.x + side * 2.22, 3.01, 1.065)
}

/// Muted sheet lightning behind rain clouds. No full-screen flash, and
/// reduced motion keeps the sky at its resting brightness throughout.
pub fn cloud_light(g: &Game) -> f32 {
    if g.instant
        || g.map_open()
        || matches!(g.scene, Scene::Studio | Scene::Basement | Scene::Report)
    {
        return 0.;
    }
    let t = g.clock.rem_euclid(PERIOD);
    ROLLS
        .into_iter()
        .map(|start| smooth((t - start) / 0.26) * (1. - smooth((t - start - 0.26) / 0.93)))
        .sum()
}

pub fn thunder(from: f32, to: f32) -> bool {
    let t = from.rem_euclid(PERIOD);
    ROLLS
        .into_iter()
        .any(|start| t < start + DELAY && t + (to - from) >= start + DELAY)
}

pub fn install(app: &mut App) {
    app.add_systems(Startup, setup)
        .add_systems(Update, (rain, glass, vapor).in_set(CaseSet::Draw));
}

/// Shared position and valve timing for steam in the basement. Age is scene
/// time so the visible pulse and its hiss both hold while reading a clue.
pub const VENT: Vec3 = vec3(-3.45, 2.04, 1.849);

pub fn pressure(age: f32) -> f32 {
    let t = age.rem_euclid(11.6);
    let puff = |start: f32, duration: f32| {
        let q = (t - start) / duration;
        smooth(q * 6.) * (1. - smooth((q - 0.18) / 0.82))
    };
    puff(0.54, 3.88) + 0.58 * puff(6.43, 1.87)
}

#[derive(Component)]
struct Steam(u8);

pub fn steam(s: &mut Set) {
    for i in 0..10 {
        let (e, tex) = s.panel(
            Plate::new(32, 32, 0xa5ced2),
            VENT.to_array(),
            [0.24; 2],
            FRONT,
        );
        let mut image = s.images.get_mut(&tex).unwrap();
        for (n, pixel) in image
            .data
            .as_mut()
            .unwrap()
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .enumerate()
        {
            let x = (n % 32) as i32;
            let y = (n / 32) as i32;
            let uv = (vec2(x as f32, y as f32) - 15.5) / 16.;
            let grain = (hash(x / 3 + i * 2, y / 3) % 24) as f32 / 100.;
            let billow = (1. - uv.length_squared() - grain).max(0.);
            pixel[3] = (billow * billow * 240.) as u8;
        }
        let material = s.materials.add(StandardMaterial {
            base_color_texture: Some(tex),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        });
        s.commands
            .entity(e)
            .insert((MeshMaterial3d(material), Steam(i as u8), Visibility::Hidden));
    }
}

fn vapor(
    g: Res<Game>,
    mut curls: Query<(
        &Steam,
        &mut Transform,
        &mut Visibility,
        &MeshMaterial3d<StandardMaterial>,
    )>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let show = g.scene == Scene::Basement && !g.map_open();
    let rig = shot::rig(&g);
    for (id, mut tr, mut vis, handle) in &mut curls {
        if !show {
            vis.set_if_neq(Visibility::Hidden);
            continue;
        }
        let i = id.0 as f32;
        let life = 1.37;
        let u = (g.age / life + i * 0.1).fract();
        let opacity = pressure(g.age - u * life) * smooth(u / 0.09) * (1. - u).powf(1.36) * 0.38;
        if opacity < 0.004 {
            vis.set_if_neq(Visibility::Hidden);
            continue;
        }
        vis.set_if_neq(Visibility::Inherited);
        let drift = (g.age * 2.24 + i * 1.41).sin();
        let diameter = 0.134 + u * 0.74;
        tr.translation = VENT
            + vec3(
                u * (0.28 + drift * 0.162),
                1.39 * u,
                0.04 + u * (0.193 + 0.081 * drift),
            );
        tr.rotation = rig.transform.rotation;
        tr.scale = vec3(diameter, diameter * (1.56 - u * 0.48), 1.);
        materials.get_mut(&handle.0).unwrap().base_color = Color::linear_rgba(1., 1., 1., opacity);
    }
}

#[derive(Component)]
struct Showers;

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Showers,
        NoFrustumCulling,
        Transform::from_xyz(LOT, 0., 0.),
        Mesh3d(meshes.add(Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        ))),
        MeshMaterial3d(materials.add(StandardMaterial {
            unlit: true,
            cull_mode: None,
            alpha_mode: AlphaMode::Blend,
            ..default()
        })),
        Visibility::Hidden,
    ));
}

// All drops and expanding arcs are batched into one unlit, depth-tested mesh.
#[derive(Default)]
struct RainMesh {
    positions: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}
impl RainMesh {
    fn streak(&mut self, a: Vec3, b: Vec3, half: Vec3, color: Vec3, opacity: Vec2) {
        let base = self.positions.len() as u32;
        for (point, alpha) in [(a, opacity.x), (b, opacity.y)] {
            for q in [point - half, point + half] {
                self.positions.push(q.to_array());
                self.colors.push(color.extend(alpha).to_array());
            }
        }
        self.indices
            .extend([base, base + 1, base + 2, base + 2, base + 1, base + 3]);
    }
    fn ripple(&mut self, hit: Vec3, t: f32, width: f32, tint: Vec3, strength: f32) {
        let age = (t / 0.26).clamp(0., 1.);
        let r = 0.022 + age * (0.224 - age * 0.072);
        let alpha = strength * (1. - age).powi(2);
        for j in 0..10 {
            if j % 5 == 0 {
                continue;
            }
            let radial = |k: f32| {
                let (sin, cos) = (k * (TAU / 10.)).sin_cos();
                vec3(cos, 0., sin)
            };
            let a = radial(j as f32);
            let b = radial(j as f32 + 1.);
            self.streak(
                hit + a * r,
                hit + b * r,
                (a + b) * width * 0.21,
                tint,
                vec2(alpha * 0.83, alpha),
            );
        }
        if age < 0.37 {
            for side in [-1., 1.] {
                let drop = hit + vec3(side * age * 0.19, (age * 8.48).sin() * 0.062, 0.);
                self.streak(
                    drop,
                    drop + Vec3::Y * 0.032,
                    Vec3::X * width * 0.36,
                    tint,
                    vec2(alpha, alpha * 0.3),
                );
            }
        }
    }
    fn finish(self) -> Mesh {
        let n = self.positions.len();
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0., 1., 0.]; n])
        .with_inserted_indices(Indices::U32(self.indices))
    }
}

#[derive(Copy, Clone, PartialEq)]
struct RainFrame {
    scene: Scene,
    clock: f32,
    lens: f32,
    pan: f32,
    instant: bool,
}

fn rain(
    g: Res<Game>,
    drops: Single<(&Mesh3d, &mut Visibility), With<Showers>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut last: Local<Option<RainFrame>>,
) {
    let (mesh, mut vis) = drops.into_inner();
    if !g.outdoor() {
        vis.set_if_neq(Visibility::Hidden);
        return;
    }
    vis.set_if_neq(Visibility::Visible);
    let state = RainFrame {
        scene: g.scene,
        clock: g.clock,
        lens: g.lens,
        pan: g.pan,
        instant: g.instant,
    };
    if *last == Some(state) {
        return;
    }
    *last = Some(state);
    let view = shot::rig(&g);
    let mut geometry = RainMesh::default();
    let gust = crosswind(g.clock);
    let lift = cloud_light(&g);
    let car = g.car();
    let right = *view.transform.right();
    // Spread the highest drops past the edges of the roof, including a
    // finer layer behind the building. Keep impacts on the street.
    let establishing = g.scene == Scene::Arrival && g.age < crate::arrival::STREET;
    // The shoulder lens sees only a sliver of the full 18 m rain column.
    // Fade in extra low drops with that lens. Their world-space positions
    // stay fixed through a turn, including rings behind the player.
    let low_weight = smooth(g.lens).max(car::weight(&g));
    let end = if establishing {
        4600
    } else if car::weight(&g) > 0. {
        5590
    } else if low_weight > 0. {
        4320
    } else {
        2940
    };
    for n in 0..end {
        let random = |k| (hash(n + 9, k) % 8192) as f32 / 8192.;
        let speed = 7.2 + 3.2 * random(14);
        let far = n >= 2940 && establishing;
        let low = n >= 2940 && !establishing;
        let period = (if far {
            21.
        } else if low {
            4.6
        } else {
            17.62
        }) / speed
            + 0.26;
        let t = g.clock + random(30) * period;
        let cycle = (t / period).floor() as i32;
        let age = period - t.rem_euclid(period) - 0.26;
        let hit = vec3(
            (if far { 54. } else { 29. }) * (random(41 + 17 * cycle) - 0.5),
            0.031,
            if far {
                -5.92 + random(53 + 17 * cycle) * 6.0
            } else {
                0.12 + random(53 + 17 * cycle) * 13.76
            },
        );
        let on_car = (hit.x - car.x).abs() < 2.42 && (hit.z - car.y).abs() < 0.94;
        let porch = (hit.x - DOOR.x).abs() < 2.38 && hit.z < 1.08;
        let drift = vec3(-2.32 + gust + (random(18) - 0.5) * 0.91, -speed, 0.43);
        // A drop falls toward its eventual impact. Base the phase on the
        // impact time so rings do not slide when the player turns.
        let p = hit - drift * age.max(0.);
        if (on_car && p.y < 1.4)
            || (porch && p.y < 3.25)
            || (!far && (p.x.abs() > 11.96 || p.z > 12.92))
            || (far && p.x.abs() < 12. && p.y < 15.12)
        {
            continue;
        }
        let world = p + Vec3::X * LOT;
        if !in_front(&view, world) {
            continue;
        }
        let screen = view.project(world);
        if !(-28.0..508.).contains(&screen.x) || !(-34.0..304.).contains(&screen.y) {
            continue;
        }
        let density = view.density(world);
        let width = (0.97 / density).clamp(0.006, 0.078);
        let proximity = (1. - (density - 110.) / 320.).clamp(0., 1.);
        let amber = (1. - hit.xz().distance(DOOR) / 3.4).max(0.) * (1. - p.y / 4.8).max(0.);
        let color = vec3(0.38, 0.64, 0.92).lerp(vec3(1., 0.64, 0.28), amber);
        let strength = (0.119 + random(22).powi(2) * 0.29 + lift * 0.047)
            * proximity
            * if low {
                low_weight * 0.79 * smooth((4.56 - p.y) / 1.6)
            } else if far {
                0.53
            } else if establishing {
                0.80
            } else {
                1.
            };
        if age <= 0. {
            if !far && p.z > 0.2 {
                geometry.ripple(hit, -age, width * 1.42, color, strength * 1.83);
            }
        } else {
            let dt = (0.036 + 0.046 * random(27)).min(26. / (density * speed));
            geometry.streak(
                p - drift * dt,
                p,
                right * width * 0.5,
                color,
                vec2(strength * 0.085, strength),
            );
        }
    }
    if g.scene == Scene::Arrival {
        car::impacts(&mut geometry, &g, right);
        car::reflected(&mut geometry, &g);
    }
    runoff(&mut geometry, &view, g.clock);
    glints(&mut geometry, &g, lift);
    *meshes.get_mut(&mesh.0).unwrap() = geometry.finish();
}

/// Two small leaks on the lit edge of the entrance canopy. Each bead starts
/// from the metal lip, accelerates, then throws a ring at its landing site.
fn runoff(mesh: &mut RainMesh, view: &Rig, clock: f32) {
    let color = vec3(1., 0.65, 0.29);
    for i in 0..20 {
        let side = if i < 10 { -1. } else { 1. };
        let seed = |n| (hash(i, n) % 1024) as f32 / 1024.;
        let cycle = 1.25 + seed(5) * 1.29;
        let age = (clock + seed(3) * cycle).rem_euclid(cycle);
        if age > 1.04 {
            continue;
        }
        let from = eave(side) + Vec3::X * (side * (seed(11) - 0.5) * 0.18);
        let pos = |t: f32| from + vec3(-0.21 * t * t, -4.9 * t * t, 0.19 * t);
        let p = pos(age.min(0.78));
        let world = p + Vec3::X * LOT;
        if !in_front(view, world) {
            continue;
        }
        let density = view.density(world);
        let width = (1.13 / density).clamp(0.006, 0.045);
        let a = (0.31 + seed(8) * 0.37) * (1. - (density - 100.) / 170.).clamp(0., 1.);
        if age > 0.78 {
            mesh.ripple(p, age - 0.78, width * 1.36, color, a);
        } else {
            let dt = (0.057 + 0.029 * seed(4)).min(21. / (density * 9.8 * age.max(0.01)));
            mesh.streak(
                pos((age - dt).max(0.)),
                p,
                *view.transform.right() * width * 0.5,
                color,
                vec2(a * 0.18, a),
            );
        }
    }
}

fn in_front(view: &Rig, world: Vec3) -> bool {
    (world - view.transform.translation).dot(*view.transform.forward()) > 0.4
}

// A plate is local to a particular view of the harbor. Reversing a pane in
// the physical mirror set reverses the city, rivulets and beads together.
#[derive(Component)]
struct Pane {
    scene: Scene,
    seed: i32,
    reflected: bool,
    base: Plate,
    image: Handle<Image>,
}

fn in_glass(x: i32, y: i32) -> bool {
    let a = x - 60;
    let b = (56 - y).max(0);
    a * a + b * b < 2820
        && y < 182
        && (x + 1) % 30 >= 3
        && a.abs() >= 3
        && (y - 53).abs() >= 3
        && !matches!(y % 42, 10 | 11)
}

fn city(scene: Scene, seed: i32) -> Plate {
    let mut p = Plate::new(120, 188, 0);
    let water = 129 + 4 * i32::from(scene.level());
    for y in 0..188 {
        for x in 0..120 {
            let a = x - 60;
            let b = (56 - y).max(0);
            let r = a * a + b * b;
            if r > 3460 {
                continue;
            }
            let grain = hash(x + seed, y) % 7 - 3;
            let mut ink = if in_glass(x, y) {
                let clouds = (hash(x / 31 + seed, y / 4) % 13 + hash(x / 11 + seed, y / 3) % 7)
                    as f32
                    / 205.;
                let sky = mix(
                    0x0c1b38,
                    0x698caa,
                    (y as f32 / water as f32).powf(1.3) + clouds,
                );
                let mut c = sky;
                for (layer, w) in [(1, 9), (2, 17)] {
                    let col = (x + seed.rem_euclid(47) + 8 * layer) / w;
                    let u = (x + seed.rem_euclid(47) + 8 * layer) % w;
                    let n = hash(col + seed, 124 + layer);
                    let top = water - 11 - n % 53 + (layer - 1) * 15;
                    let tower = if n % 3 == 0 && (3..w - 3).contains(&u) {
                        top - 6
                    } else {
                        top
                    };
                    if y >= tower && y <= water {
                        c = if layer == 1 { 0x304c67 } else { 0x112537 };
                        if u % 5 <= 1
                            && (y - top) % 7 < 3
                            && y > top + 1
                            && hash(x / 5 + seed, (y - top) / 7 + col) % 7 < 2
                        {
                            c = mix(
                                c,
                                if n % 4 == 0 { 0x99c9dc } else { 0xffbb67 },
                                0.30 * layer as f32,
                            );
                        }
                    }
                    if n % 3 == 0 && u == w / 2 && y == tower - 1 {
                        c = 0xec6745;
                    }
                }
                if y > water {
                    let wave = hash(x / 6, y + seed) % 100;
                    let shine = if ((x + seed + wave % 8) % 37).abs() < 3 {
                        0xe09556
                    } else {
                        0x679dba
                    };
                    c = mix(0x102539, shine, (wave as f32 / 103.).powi(3) * 0.8);
                }
                let sheen = if matches!((x + y / 2 + seed).rem_euclid(77), 0..=3 | 8 | 9) {
                    0.074
                } else {
                    0.
                };
                mix(c, 0x82cde7, 0.08 + sheen)
            } else if r > 2950 || y >= 182 {
                if r > 3270 || (2951..3020).contains(&r) || y == 184 {
                    0x92633a
                } else {
                    0x231e28
                }
            } else if in_glass(x - 1, y) || in_glass(x, y - 1) {
                0x385467
            } else {
                0x0a1623
            };
            if scene == Scene::Vacant {
                ink = mix(ink, 0x111922, 0.39);
            }
            p.dot(x, y, shade(ink, grain));
        }
    }
    p
}

impl Pane {
    fn paint(&self, t: f32, lift: f32) -> Plate {
        let mut p = self.base.clone();
        if lift > 0. {
            for (i, c) in p.px.iter_mut().enumerate() {
                let (x, y) = ((i % 120) as i32, (i / 120) as i32);
                if in_glass(x, y) {
                    let factor = (0.46 - y as f32 / 309.).max(0.085);
                    *c = mix(*c, 0xa8d8fc, lift * factor);
                }
            }
        }
        for i in 0..163 {
            let n = hash(i + 1, self.seed);
            let u = n % 108 + 6;
            let slow = i < 96;
            let speed = if slow {
                1.8 + (n % 15) as f32
            } else {
                144. + (n % 146) as f32
            };
            let track = t * speed + (n % 173) as f32;
            let v = track.rem_euclid(202.) as i32;
            let length = if slow { 4 + n % 17 } else { 11 + n % 11 };
            for j in 0..length {
                let y = v - j;
                let x = if slow {
                    u + ((y + n % 21) / 13) % 2
                } else {
                    u + j / 4
                };
                if !in_glass(x, y) {
                    continue;
                }
                let f = 1. - j as f32 / length as f32;
                let alpha = if slow && j == 0 {
                    0.84
                } else if slow {
                    0.18 * f
                } else {
                    0.43 * f
                };
                p.dot(x, y, mix(p.get(x, y), 0xa6daf4, alpha));
                if slow && j == 0 && in_glass(x, y + 1) {
                    p.dot(x, y + 1, mix(p.get(x, y + 1), 0x07142a, 0.6));
                }
            }
        }
        if self.reflected {
            for row in p.px.as_chunks_mut::<120>().0 {
                row.reverse();
                for c in row.iter_mut().filter(|c| **c != 0) {
                    *c = mix(*c, 0x0c2130, 0.42);
                }
            }
        }
        p
    }
}

pub fn window(
    s: &mut Set,
    scene: Scene,
    at: [f32; 3],
    size: [f32; 2],
    reflected: bool,
    index: i32,
) {
    let seed = index * 1237 + scene as i32 * 71;
    let base = city(scene, seed);
    let (e, image) = s.panel(base.clone(), at, size, FRONT);
    let pane = Pane {
        scene,
        seed,
        reflected,
        base,
        image,
    };
    s.images.get_mut(&pane.image).unwrap().data = Some(pane.paint(0., 0.).bytes());
    s.commands.entity(e).insert(pane);
}

fn glass(
    g: Res<Game>,
    panes: Query<&Pane>,
    mut images: ResMut<Assets<Image>>,
    mut last: Local<Option<(Scene, i32, bool)>>,
) {
    if g.outdoor() || g.map_open() {
        return;
    }
    let frame = (g.clock * 18.) as i32;
    let state = (g.scene, frame, g.instant);
    if *last == Some(state) {
        return;
    }
    *last = Some(state);
    let lift = cloud_light(&g);
    for pane in &panes {
        if pane.scene != g.scene {
            continue;
        }
        let p = pane.paint(frame as f32 / 18., lift);
        images.get_mut(&pane.image).unwrap().data = Some(p.bytes());
    }
}

// Broken highlights on the same pools of light painted into the road.
// Each fragment fades in place as the water moves below its light source.
fn glints(mesh: &mut RainMesh, g: &Game, lift: f32) {
    let warm = vec3(1., 0.54, 0.15);
    let cold = vec3(0.19, 0.40, 0.66);
    for n in 0..820 {
        let phase = g.clock * (0.88 + (hash(n, 7) % 70) as f32 * 0.009) + n as f32 * 0.613;
        let age = phase.fract();
        let random = |index| (hash(n + 1, index + phase.floor() as i32 * 41) % 8192) as f32 / 8192.;
        let z = 1.14 + random(5) * 9.6;
        let u = random(6) - 0.5;
        let (x, color, opacity) = match n {
            0..=233 => (
                DOOR.x - z * 0.13 + u * (2.2 + z * 0.29),
                warm,
                (1. - z / 8.7).max(0.) * 0.72,
            ),
            234..=451 => {
                let lane = [-7.12, -4.58, -2.08, 5.99, 8.49][n as usize % 5];
                let color = if n % 5 == 1 || n % 5 == 3 { warm } else { cold };
                (lane + u * 1.83 - z * 0.08, color, 0.23)
            }
            _ => (u * 19.2, cold, 0.15 + lift * 0.26),
        };
        let center = vec3(x, 0.008, z);
        let half = Vec3::Z * (0.008 + random(9) * 0.016);
        let dx = Vec3::X * (0.022 + random(10).powi(3) * 0.16);
        let shine = (age * std::f32::consts::PI).sin().powi(2) * opacity * (1. - u.abs() * 1.4);
        mesh.streak(
            center - dx,
            center + dx,
            half,
            color,
            vec2(shine, shine * 0.72),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basement_pressure_is_bounded_and_settles_between_bursts() {
        assert_eq!(pressure(0.), 0.);
        assert!(pressure(1.25) > 0.99);
        assert_eq!(pressure(5.), 0.);
        assert!((pressure(6.76) - 0.58).abs() < 0.001);
        for frame in -60..700 {
            let t = frame as f32 / 60.;
            assert!((0.0..=1.0).contains(&pressure(t)));
            assert!((pressure(t) - pressure(t + 11.6)).abs() < 0.0001);
        }
    }

    #[test]
    fn storm_light_precedes_thunder_once_per_roll_at_all_rates() {
        let mut g = Game::default();
        for start in ROLLS {
            g.clock = start + 0.26;
            assert!(cloud_light(&g) > 0.99);
            g.instant = true;
            assert_eq!(cloud_light(&g), 0.);
            g.instant = false;
            g.clock = start + DELAY;
            assert_eq!(cloud_light(&g), 0.);
        }
        for fps in [30, 60, 120] {
            let steps = 2 * PERIOD as u32 * fps;
            let time = |i: u32| i as f32 / fps as f32;
            let calls = (0..steps)
                .filter(|i| thunder(time(*i), time(i + 1)))
                .count();
            assert_eq!(calls, 2 * ROLLS.len());
        }
    }

    #[test]
    fn water_is_confined_to_panes_and_the_reflection_is_synchronous() {
        let mut pane = Pane {
            scene: Scene::Suite,
            seed: 245,
            reflected: false,
            base: city(Scene::Suite, 245),
            image: default(),
        };
        let before = pane.paint(0., 0.);
        let after = pane.paint(0.69, 0.);
        pane.reflected = true;
        let reverse = pane.paint(0.69, 0.);
        let mut moving = 0;
        for y in 0..188 {
            for x in 0..120 {
                let c = after.get(x, y);
                if c != before.get(x, y) {
                    assert!(in_glass(x, y));
                    moving += 1;
                }
                assert_eq!(
                    reverse.get(119 - x, y),
                    if c == 0 { 0 } else { mix(c, 0x0c2130, 0.42) }
                );
            }
        }
        assert!(moving > 350);
    }
}
