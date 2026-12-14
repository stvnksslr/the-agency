//! Articulated arrival performance. Ink follows each joint in world space,
//! so the window, sill and swinging frame occlude individual body parts.
mod portrait;
mod pose;

use super::mesh::Skin;
use crate::{
    arrival::ease,
    game::{Game, Scene},
    shot,
};
use agency_camera_study::{hall::Set, ink::*};
use bevy::{
    camera::visibility::NoFrustumCulling,
    image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
};
use pose::Pose;
use std::f32::consts::{FRAC_PI_2, TAU};

/// The walk sprite and the articulated coat trade pixels while the lens
/// pulls clear. Each sample belongs to exactly one drawing.
pub fn handoff(g: &Game) -> f32 {
    if g.scene != Scene::Arrival {
        return 1.;
    }
    (16. * ease(g.age, 6.61, 6.993)).round() / 16.
}

pub fn reveal_walk(p: &mut Plate, center: Vec2, coverage: f32) {
    let corner = center.round().as_ivec2() - ivec2(p.w, p.h) / 2;
    for y in 0..p.h {
        for x in 0..p.w {
            if threshold(corner.x + x, corner.y + y) >= coverage {
                p.dot(x, y, 0);
            }
        }
    }
}
const NAVY: Ink = 0x0f2030;
const WOOL: Ink = 0x1d394b;
const FOLD: Ink = 0x2c5161;
const EDGE: Ink = 0x568093;
const OUTLINE: Ink = 0x060d16;
const SAFFRON: Ink = 0xe18429;

#[derive(Component)]
pub struct Driver;
#[derive(Component)]
pub struct Footprint(usize);

pub(super) fn build(set: &mut Set, root: Entity) {
    set.group = Some(root);
    let mut initial = Skin::default();
    initial.face([Vec3::ZERO; 4], VOID);
    let mut mask = Plate::new(4, 4, 0xffffff).image();
    let bytes = mask.data.as_mut().unwrap();
    for i in 0..16 {
        bytes[4 * i + 3] = (255. * threshold(i as i32 % 4, i as i32 / 4)).round() as u8;
    }
    mask.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        ..ImageSamplerDescriptor::nearest()
    });
    let material = set.materials.add(StandardMaterial {
        unlit: true,
        cull_mode: None,
        alpha_mode: AlphaMode::Mask(0.),
        base_color_texture: Some(set.images.add(mask)),
        ..default()
    });
    set.commands.spawn((
        Driver,
        NoFrustumCulling,
        Visibility::Hidden,
        ChildOf(root),
        Transform::default(),
        Mesh3d(
            set.meshes
                .add(initial.screen_mesh(None::<fn(Vec3) -> Vec2>)),
        ),
        MeshMaterial3d(material),
        crate::light::Exposure(0.48),
    ));
    for i in 0..2 {
        let (e, _) = crate::light::contact(set, [0., 0.022, 0.], [0.678, 0.429], true);
        set.commands
            .entity(e)
            .insert((Footprint(i), Visibility::Hidden));
    }
}

struct Drawing {
    mesh: Skin,
    x: Vec3,
    y: Vec3,
    z: Vec3,
}

impl Drawing {
    // Each horizontal run from the ink drawing is a single depth-tested
    // facet. The pivot can roll, duck and turn independently of the coat.
    fn plate(&mut self, p: Plate, center: Vec3, pivot: Vec2, unit: f32, roll: f32) {
        let (s, c) = roll.sin_cos();
        let dx = (self.x * c + self.y * s) * unit;
        let dy = (self.x * s - self.y * c) * unit;
        let origin = center - dx * pivot.x - dy * pivot.y;
        for y in 0..p.h {
            let mut x = 0;
            while x < p.w {
                let ink = p.get(x, y);
                let mut end = x + 1;
                while end < p.w && p.get(end, y) == ink {
                    end += 1;
                }
                if ink != 0 {
                    let a = origin + dy * y as f32 + dx * x as f32;
                    let b = origin + dy * y as f32 + dx * end as f32;
                    self.mesh.face([a, b, b + dy, a + dy], ink);
                }
                x = end;
            }
        }
    }

    fn axis(&self, a: Vec3, b: Vec3) -> Vec3 {
        let v = self.z.cross(b - a);
        let n = if v.length_squared() < 0.00003 {
            self.x
        } else {
            v.normalize()
        };
        if n.dot(self.x) > 0. { n } else { -n }
    }

    fn line(&mut self, a: Vec3, b: Vec3, r: f32, c: Ink) {
        let v = self.axis(a, b) * r;
        self.mesh.face([a - v, b - v, b + v, a + v], c);
    }

    fn disc(&mut self, at: Vec3, w: f32, h: f32, c: Ink) {
        let pt = |i: i32| {
            let (s, k) = (TAU * i as f32 / 12.).sin_cos();
            at + self.x * (k * w) + self.y * (h * s)
        };
        for i in 0..12 {
            self.mesh.face([pt(i), pt(i + 1), at, at], c);
        }
    }

    fn band(&mut self, a: Vec3, b: Vec3, width: Vec2, colors: [Ink; 4]) {
        let dir = self.axis(a, b);
        let [edge, lit, base, shadow] = colors;
        let profile = [
            (-1., 0., OUTLINE),
            (-0.86, 0.09, edge),
            (-0.733, 0.13, lit),
            (-0.403, 0.19, base),
            (0.32, 0.19, shadow),
            (0.842, 0.08, OUTLINE),
            (1., 0., OUTLINE),
        ];
        for p in profile.windows(2) {
            let at = |root: Vec3, w: f32, i: usize| root + w * (dir * p[i].0 + self.z * p[i].1);
            self.mesh.face(
                [
                    at(a, width.x, 0),
                    at(b, width.y, 0),
                    at(b, width.y, 1),
                    at(a, width.x, 1),
                ],
                p[0].2,
            );
        }
    }

    fn legs(&mut self, p: &Pose, t: f32) {
        let z = self.z;
        let x = self.x;
        let y = self.y;
        for (i, leg) in p.legs.iter().enumerate() {
            let near = leg.end.dot(z) > p.legs[1 - i].end.dot(z);
            let deep = if near { 0x352d3c } else { 0x241f30 };
            let light = if near { 0x71505a } else { 0x453847 };
            let part = [light, 0x493644, deep, 0x151829];
            let knee = leg.bend;
            self.band(leg.root, knee, vec2(0.118, 0.086), part);
            self.disc(knee, 0.086, 0.081, OUTLINE);
            self.disc(knee + z * 0.003, 0.081, 0.073, deep);
            self.band(knee + z * 0.004, leg.end, vec2(0.088, 0.059), part);
            self.line(
                knee + z * 0.03 - x * 0.052 + y * 0.02,
                knee + z * 0.03 + x * 0.024 - y * 0.02,
                0.012,
                light,
            );
            // The leather rises with the shin. The sole stays on the ground
            // through the weight transfer, with the toe turning on each step.
            let raised = leg.end.lerp(knee, 0.43);
            let boot = leg.end + z * 0.018;
            self.band(
                raised + z * 0.019,
                boot,
                vec2(0.082, 0.068),
                [0xaa6347, 0x774232, 0x4c2930, 0x201927],
            );
            let rim = raised.lerp(boot, 0.17) + z * 0.041;
            let width = self.axis(raised, boot);
            self.line(rim - width * 0.079, rim + width * 0.079, 0.017, OUTLINE);
            self.disc(rim - width * 0.053 + z * 0.006, 0.014, 0.014, GOLD);
            let direction = (-1. + 1.25 * ease(t, 5.09 + i as f32 * 0.17, 6.51)).clamp(-1., 1.);
            let sole = p.feet[i] + z * 0.025;
            let toe = sole + x * (0.094 * direction);
            let outer = toe + x * 0.074 * direction.signum();
            let heel = sole - x * 0.068 * direction.signum();
            let tip = outer + y * 0.052;
            self.disc(toe + y * 0.058, 0.075, 0.054, OUTLINE);
            self.mesh
                .face([outer, heel, heel + y * 0.133, tip + y * 0.029], OUTLINE);
            self.disc(sole + y * 0.088, 0.078, 0.073, OUTLINE);
            let leather = if near { 0x8e4931 } else { 0x603023 };
            self.disc(toe + y * 0.064 + z * 0.009, 0.067, 0.039, leather);
            self.disc(sole + y * 0.09 + z * 0.01, 0.065, 0.05, 0x573033);
            self.line(
                toe + y * 0.096 + z * 0.018 - x * 0.027,
                toe + y * 0.1 + z * 0.018 + x * 0.017,
                0.012,
                0xcf7b42,
            );
            self.line(
                heel + y * 0.014 + z * 0.023,
                outer + y * 0.014 + z * 0.023,
                0.015,
                OUTLINE,
            );
        }
    }

    fn sleeves(&mut self, p: &Pose) {
        let z = self.z;
        let x = self.x;
        let y = self.y;
        for (i, arm) in p.arms.iter().enumerate() {
            let bright = i == 0;
            let cloth = if bright {
                [EDGE, FOLD, WOOL, NAVY]
            } else {
                [FOLD, WOOL, 0x162a39, 0x0b1422]
            };
            let a = arm.root;
            let b = arm.bend;
            let end = arm.end;
            let cuff = b.lerp(end, 0.809);
            self.disc(a, 0.099, 0.101, OUTLINE);
            self.disc(a + z * 0.003, 0.083, 0.084, cloth[2]);
            self.disc(b, 0.084, 0.087, OUTLINE);
            self.disc(b + z * 0.003, 0.074, 0.077, cloth[2]);
            self.band(a + z * 0.003, b + z * 0.003, vec2(0.099, 0.082), cloth);
            self.band(b + z * 0.009, cuff, vec2(0.081, 0.072), cloth);
            self.line(
                a + z * 0.043 - x * 0.065 + y * 0.054,
                a + z * 0.043 + y * 0.093,
                0.011,
                if bright { 0x97aaa5 } else { EDGE },
            );
            self.line(
                b + z * 0.041 - x * 0.053,
                b + z * 0.041 + x * 0.009 - y * 0.022,
                0.012,
                FOLD,
            );
            let axis = self.axis(b, end);
            let seam = cuff + z * 0.034;
            self.line(seam - axis * 0.078, seam + axis * 0.078, 0.033, OUTLINE);
            self.line(
                seam - axis * 0.065 + z * 0.003,
                seam + axis * 0.065 + z * 0.003,
                0.017,
                0x315165,
            );
            self.disc(seam - axis * 0.039 + z * 0.008, 0.014, 0.014, GOLD);
            let wrist = end + z * 0.013;
            self.line(cuff, wrist, 0.043, 0x753327);
            self.disc(wrist, 0.064, 0.067, OUTLINE);
            self.disc(wrist + z * 0.004, 0.054, 0.055, 0x9b4b32);
            self.disc(
                wrist + z * 0.007 - x * 0.008 + y * 0.011,
                0.046,
                0.042,
                0xd67f47,
            );
            self.line(
                wrist + z * 0.013 - x * 0.044 + y * 0.023,
                wrist + z * 0.013 - x * 0.006 + y * 0.041,
                0.012,
                0xf1a85c,
            );
            self.line(
                wrist + z * 0.015 + x * 0.003 - y * 0.017,
                wrist + z * 0.015 + x * 0.043,
                0.009,
                0x833825,
            );
        }
    }

    fn coat(&mut self, p: &Pose, t: f32) {
        let right = self.x;
        let front = p.facing;
        let side = front.cross(Vec3::NEG_Y);
        let up = Vec3::Y;
        let high = p.chest;
        let waist = p.pelvis + up * 0.056;
        let shoulder = high + up * 0.064;
        let wind = 0.045 * ease(t, 4.21, 4.86) * (1. - ease(t, 5.306, 6.589));
        let seated = (p.legs[0].bend + p.legs[1].bend) * 0.5 + up * 0.047;
        let hem = seated.lerp(p.pelvis - up * 0.436 + Vec3::X * wind, p.stand);
        // Eight tailored panels around the torso and a slightly flared hem.
        let rings = [
            (hem, 0.306, 0.196),
            (hem.lerp(waist, 0.06), 0.31, 0.201),
            (p.pelvis, 0.217, 0.169),
            (waist, 0.2, 0.15),
            (waist + up * 0.068, 0.206, 0.161),
            (high - up * 0.112, 0.214, 0.167),
            (high, 0.233, 0.162),
            (shoulder, 0.147, 0.12),
            (shoulder + up * 0.023, 0.071, 0.093),
        ];
        let point = |n: i32, i: usize| {
            let angle = n as f32 * TAU / 16.;
            let (a, b) = angle.sin_cos();
            let (c, w, h) = rings[i];
            let irregular = if i <= 1 {
                ((a.abs() - 0.47).abs() - 0.13) * 0.116 + 0.084 * b.abs().powi(14)
            } else {
                0.
            };
            c + side * (a * w) + front * (b * h) + up * irregular
        };
        for n in 0..16 {
            let mid = (n as f32 + 0.5) * TAU / 16.;
            let normal = side * mid.sin() + front * mid.cos();
            let x = normal.dot(right);
            let fold = match n % 8 {
                2 | 5 => -7,
                3 | 7 => 6,
                _ => 0,
            };
            for i in 0..rings.len() - 1 {
                let color = match i {
                    0 => OUTLINE,
                    3 => {
                        if x < -0.14 {
                            0x684134
                        } else {
                            0x271d25
                        }
                    }
                    6.. => {
                        if x < -0.54 {
                            EDGE
                        } else if x < 0.42 {
                            FOLD
                        } else {
                            0x233747
                        }
                    }
                    _ => {
                        if x < -0.83 {
                            EDGE
                        } else if x < -0.4 {
                            FOLD
                        } else if x < 0.2 {
                            WOOL
                        } else {
                            NAVY
                        }
                    }
                };
                let low = if i == 1 {
                    shade(color, fold - 9)
                } else {
                    color
                };
                self.mesh.shade(
                    [
                        point(n, i),
                        point(n + 1, i),
                        point(n + 1, i + 1),
                        point(n, i + 1),
                    ],
                    [low, low, shade(color, fold), shade(color, fold)],
                );
            }
            self.mesh
                .face([point(n, 0), point(n + 1, 0), hem, hem], OUTLINE);
            self.mesh
                .face([point(n, 8), point(n + 1, 8), rings[8].0, rings[8].0], NAVY);
        }
        for k in 1..7 {
            let a = point(0, k) + front * 0.008;
            let b = point(0, k + 1) + front * 0.008;
            self.mesh.bead(a, b, 0.009, 0x06111d);
            if k != 3 {
                self.mesh.bead(a, a + front * 0.012, 0.014, BRASS);
            }
        }
        let buckle = waist + up * 0.036 + front * 0.159;
        self.mesh
            .bead(buckle - side * 0.048, buckle + side * 0.048, 0.028, BRASS);
        self.mesh.bead(
            buckle - side * 0.031 + front * 0.027,
            buckle + side * 0.031 + front * 0.027,
            0.013,
            VOID,
        );
        for dir in [-1., 1.] {
            let tip = high - up * 0.193 + front * 0.174;
            let lapel = high + side * 0.168 * dir + front * 0.117;
            let collar = shoulder + side * 0.135 * dir + front * 0.118;
            self.mesh.face(
                [collar, lapel, tip, tip],
                if dir < 0. { 0x476575 } else { 0x25475b },
            );
            self.mesh.bead(lapel, tip, 0.01, EDGE);
            let back = high - front * 0.134 + side * 0.17 * dir;
            self.mesh
                .bead(back, high - front * 0.176 - up * 0.114, 0.017, 0x0c1f2e);
        }
        let strap = |dir: f32, q: f32| {
            let top = shoulder - side * 0.134;
            let bottom = p.pelvis + side * (0.164 + 0.079 * p.stand) + self.z * 0.042;
            let d = 0.155 + 0.046 * (q * std::f32::consts::PI).sin() - q * q * 0.088;
            top.lerp(bottom, q) + front * d * dir
        };
        for dir in [-1., 1.] {
            for j in 0..6 {
                let a = strap(dir, j as f32 / 6.);
                let b = strap(dir, (j + 1) as f32 / 6.);
                self.mesh.bead(a, b, 0.031, 0x733e29);
                self.mesh.bead(
                    a + front * dir * 0.023,
                    b + front * dir * 0.023,
                    0.018,
                    0xd28743,
                );
                if j == 2 {
                    self.mesh.bead(
                        a + front * dir * 0.031,
                        a + front * dir * 0.057,
                        0.032,
                        0xf7b65c,
                    );
                }
            }
        }
        let bag = p.pelvis + side * (0.17 + 0.088 * p.stand)
            - front * (0.042 * p.stand)
            - up * (0.112 * p.stand)
            + Vec3::X * wind
            + self.z * (0.073 + 0.086 * p.stand);
        self.plate(
            portrait::bag(),
            bag,
            vec2(11.5, 10.),
            0.0134 + 0.0024 * p.stand,
            -0.075 - 0.065 * (t * 6.6).sin(),
        );
        let neck = high + up * 0.079;
        self.mesh.bead(neck, p.ear, 0.092, 0x8e402a);
        for (h, r, c) in [
            (0., 0.151, 0x6f3328),
            (0.024, 0.154, 0xab4a24),
            (0.056, 0.158, SAFFRON),
            (0.083, 0.141, 0xe29736),
        ] {
            let at = neck + up * (h * p.stand.max(0.59));
            self.mesh.bead(at, at + up * 0.034, r, c);
        }
        self.mesh.bead(
            neck + up * 0.06 - right * 0.159,
            neck + up * 0.102 - right * 0.079,
            0.012,
            GOLD,
        );
    }

    fn draw(g: &Game, p: &Pose) -> Skin {
        let view = shot::rig(g).transform;
        let mut drawing = Self {
            mesh: Skin::default(),
            x: *view.right(),
            y: *view.up(),
            z: *view.back(),
        };
        drawing.legs(p, g.age);
        drawing.coat(p, g.age);
        drawing.sleeves(p);
        let side = p.gaze.dot(drawing.x);
        let front = p.gaze.dot(drawing.z);
        let blink = (3.21..3.298).contains(&g.age) || (5.817..5.91).contains(&g.age);
        let face = portrait::head(front, side, blink);
        drawing.plate(
            face,
            p.ear + drawing.z * 0.112,
            vec2(20.5, 16.5),
            0.0137 + 0.00146 * p.stand,
            p.lean,
        );
        drawing.mesh
    }
}

pub fn perform(
    g: Res<Game>,
    actor: Single<(&Mesh3d, &MeshMaterial3d<StandardMaterial>, &mut Visibility), With<Driver>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut prints: Query<(&Footprint, &mut Transform, &mut Visibility), Without<Driver>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut last: Local<Option<f32>>,
) {
    let (handle, material, mut vis) = actor.into_inner();
    let coverage = handoff(&g);
    let time = (coverage < 1.).then_some(g.age);
    if *last == time {
        return;
    }
    *last = time;
    let Some(t) = time else {
        *vis = Visibility::Hidden;
        for (_, _, mut show) in &mut prints {
            *show = Visibility::Hidden;
        }
        return;
    };
    *vis = Visibility::Inherited;
    let pose = Pose::at(t);
    let view = shot::rig(&g);
    let origin = shot::point(g.car(), 0., g.scene);
    let project = (coverage > 0.).then_some(|v: Vec3| view.project(origin + v));
    *meshes.get_mut(&handle.0).unwrap() = Drawing::draw(&g, &pose).screen_mesh(project);
    materials.get_mut(&material.0).unwrap().alpha_mode = AlphaMode::Mask(coverage);
    for (foot, mut tr, mut show) in &mut prints {
        let point = pose.feet[foot.0];
        *show = if point.z > 1.203 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        let extent = 1. - 0.51 * ease(point.y, 0.01, 0.23);
        tr.translation = point.with_y(0.02) + Vec3::X * 0.039;
        tr.rotation = Quat::from_rotation_x(-FRAC_PI_2);
        tr.scale = vec3(0.671 * extent, 0.459 * extent, 1.);
    }
}
