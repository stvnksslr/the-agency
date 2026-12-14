//! The survey composition is a cutaway. The other sides are actual walls
//! with depth, lit recesses and return faces, revealed as the camera orbits.
//! Group each wall with its trim so crossing behind it never strands a sign.
use crate::{
    game::{Game, Scene},
    shot::{self, LOT},
};
use agency_camera_study::{hall::Set, ink::*};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI};

#[derive(Component, Clone, Copy)]
pub enum Wall {
    North,
    West,
    East,
    South,
    Facade,
    WaterWest,
    WaterEast,
    Shoreline,
    Pier,
}

impl Wall {
    pub fn root(self, commands: &mut Commands) -> Entity {
        commands
            .spawn((self, Transform::default(), Visibility::default()))
            .id()
    }
    fn visible(self, eye: Vec3) -> bool {
        match self {
            Self::North => eye.z > 0.30,
            Self::West => eye.x > -5.13,
            Self::East => eye.x < 5.11,
            Self::South => eye.z < 7.20,
            Self::Facade => eye.z > 0.59,
            Self::WaterWest => eye.x > LOT - 9.38,
            Self::WaterEast => eye.x < LOT + 9.38,
            Self::Shoreline => true,
            Self::Pier => eye.z < 10.90,
        }
    }
}

/// A complete level is one transform hierarchy. Its static children do not
/// need to be moved, rebuilt, or assigned a different camera on an elevator ride.
#[derive(Component)]
pub struct Room(pub Scene);

pub fn reveal(
    g: Res<Game>,
    mut walls: Query<(&Wall, &mut Visibility)>,
    mut rooms: Query<(&Room, &mut Visibility), Without<Wall>>,
) {
    let current = match g.scene {
        Scene::Arrival => Scene::Court,
        Scene::Report => Scene::Suite,
        other => other,
    };
    let rig = shot::rig(&g);
    // Orthographic rays converge at infinity. Use the effective eye during
    // interpolation so a wall never cuts across the playable floor.
    let setback = rig.lens.distance * (rig.lens.convergence.max(0.001).recip() - 1.);
    let mut eye = rig.transform.translation + *rig.transform.back() * setback;
    if !g.outdoor() {
        eye -= g.scene.origin();
    }
    for (wall, mut vis) in &mut walls {
        let street = matches!(
            wall,
            Wall::Facade | Wall::WaterEast | Wall::WaterWest | Wall::Shoreline | Wall::Pier
        );
        let show = g.outdoor() == street
            && wall.visible(eye)
            && (!matches!(wall, Wall::Shoreline) || g.scene != Scene::Arrival);
        vis.set_if_neq(if show {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    for (room, mut vis) in &mut rooms {
        vis.set_if_neq(if room.0 == current || g.map_open() && !room.0.outside() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

fn harbor(seed: i32) -> Plate {
    let mut p = Plate::new(1152, 384, VOID);
    let horizon = 312;
    for y in 0..horizon {
        for x in 0..p.w {
            let grain = hash(x / 13, y / 5 + seed) % 5 - 2;
            let k = (y as f32 / 312.).powi(3);
            let fog = hash((x + y / 3) / 71 + seed, y / 8) % 4;
            let c = mix(0x070f1f, 0x527386, (k * 16.).floor() / 16.);
            p.dot(x, y, shade(c, grain + fog - 2));
        }
    }
    for n in 0..110 {
        let key = hash(n, seed);
        let x = n * 11;
        let h = 16 + key % 53;
        let y = horizon - h;
        let w = 12 + hash(n, 2 * seed) % 15;
        let color = shade(0x1a3042, key % 20);
        p.rect(x, y, w, h, color);
        if key % 3 == 1 {
            p.rect(x + 3, y - 4, w / 2, 5, color);
            p.rect(x + 5, y - 15, 1, 12, color);
            p.dot(x + 5, y - 15, 0xe25c40);
        }
        for j in (y + 4..horizon).step_by(6) {
            for a in (x + 3..x + w - 1).step_by(5) {
                let light = hash(a + seed, j) % 23;
                if light < 5 {
                    p.rect(a, j, 2, 2, if light == 1 { 0xffc370 } else { 0x908277 });
                }
            }
        }
    }
    for n in 0..29 {
        let x = n * 41;
        let y = horizon - 9 - hash(n + seed, 2) % 20;
        p.rect(x, y, 44, 32, 0x0d1927);
        p.poly(0x0d1927, &[(x, y + 1), (x + 20, y - 8), (x + 44, y + 1)]);
        for a in 0..4 {
            if hash(a, n + seed) % 3 == 2 {
                p.rect(x + a * 9 + 3, y + 4, 5, 3, 0xcb8b50);
            }
        }
    }
    for x in [153, 533, 881] {
        let x = x + seed * 11;
        let c = 0x0b192a;
        p.rect(x - 4, 235, 9, 75, c);
        p.rect(x - 10, 237, 19, 18, c);
        p.rect(x - 8, 239, 5, 5, 0xf3b859);
        p.rect(x - 1, 239, 6, 5, 0x935134);
        p.line(x - 39, 234, x + 86, 206, c);
        p.line(x - 39, 241, x + 86, 210, c);
        for j in 0..15 {
            let a = x - 39 + j * 8;
            let y = 235 - (j * 8 * 28) / 125;
            p.line(a, y, a + 4, y + 5, c);
            p.line(a + 4, y + 5, a + 8, y - 2, c);
        }
        p.line(x + 2, 239, x + 2, 201, c);
        p.line(x - 38, 235, x + 2, 201, c);
        p.line(x + 2, 201, x + 78, 209, c);
        p.line(x + 86, 206, x + 86, 252, 0x1b3040);
        p.rect(x + 84, 251, 5, 5, c);
        p.rect(x + 1, 199, 3, 2, 0xf65c37);
        p.line(x, 253, x - 21, 298, c);
        p.line(x, 253, x + 21, 298, c);
    }
    for y in horizon..p.h {
        for x in 0..p.w {
            let wave = hash(x / 8, y + seed);
            let p0 = p.get(
                (x + wave % 11 - 5).clamp(0, p.w - 1),
                horizon - 3 - (y - horizon) / 2,
            );
            let shimmer = if wave % 8 < 4 { 0.56 } else { 0.15 };
            let c = mix(0x102233, p0, shimmer);
            p.dot(x, y, shade(c, wave % 13 - 6));
        }
    }
    p
}

pub fn waterfront(set: &mut Set) {
    for (seed, wall, x, z, yaw) in [
        (1, Wall::WaterEast, 12., 6., -FRAC_PI_2),
        (2, Wall::WaterWest, -12., 6., FRAC_PI_2),
        (3, Wall::Pier, 0., 13., PI),
    ] {
        let angle = Quat::from_rotation_y(yaw);
        let at = |u, y, d| (vec3(LOT + x, 0., z) + angle * vec3(u, y, d)).to_array();
        set.group = Some(wall.root(set.commands));
        let (horizon, _) = set.panel(harbor(seed), at(0., 3.99, 0.), [24.02, 8.], angle);
        // From above the street we see the distant skyline beyond the roof.
        // Keep the close waterline only for the walkable quay camera.
        set.commands
            .entity(horizon)
            .insert((Wall::Shoreline, crate::light::Exposure(1.86)));
        let depth = if seed == 3 { 1.58 } else { 2.08 };
        let beam = |w, h, d| if seed == 3 { [w, h, d] } else { [d, h, w] };
        let span = if seed == 3 { 19.84 } else { 11.42 };
        let center = if seed == 1 {
            -0.29
        } else if seed == 2 {
            0.29
        } else {
            0.
        };
        set.trim(
            at(center, 0.155, depth),
            beam(span, 0.31, 0.38),
            0x192432,
            0x505464,
        );
        for y in [0.67, 1.04] {
            set.trim(
                at(center, y, depth),
                beam(span, 0.055, 0.06),
                0x0c1721,
                0x5a6871,
            );
        }
        let count = if seed == 3 { 12 } else { 7 };
        for i in 0..=count {
            let u = center - span * 0.5 + span * (i as f32 / count as f32);
            set.trim(
                at(u, 0.709, depth),
                [0.098, 0.813, 0.098],
                0x101b25,
                0x7c7565,
            );
            set.block(at(u, 0.902, depth), [0.11, 0.06, 0.11], 0xb06736);
            if i % 4 == 2 {
                set.trim(
                    at(u, 1.515, depth + 0.26),
                    [0.109, 3.06, 0.109],
                    0x101721,
                    0x586674,
                );
                set.trim(
                    at(u, 0.448, depth + 0.26),
                    [0.265, 0.896, 0.265],
                    0x131c29,
                    0x415362,
                );
                set.block(at(u, 3.15, depth + 0.26), [0.21, 0.46, 0.21], 0xe98e48);
                set.block(at(u, 3.15, depth + 0.298), [0.17, 0.413, 0.17], 0xffe7a5);
                crate::light::halo(set, at(u, 3.15, depth + 0.39), 1.47, 0xff9543, 0.48, true);
                for y in [2.903, 3.40] {
                    set.trim(
                        at(u, y, depth + 0.26),
                        [0.34, 0.083, 0.34],
                        0x39232a,
                        0xa26a41,
                    );
                }
            }
        }
    }
    set.group = None;
}
