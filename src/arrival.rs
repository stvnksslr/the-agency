//! The arrival uses the same clock in the game, the movie and the sound
//! mixer. Lengths are in metres in the sedan's local XZ plane. The nose is
//! at -X and the left-hand driver's seat faces the quay (+Z) when exiting.
use crate::game::{Cue, DOOR, EXIT, Game, PARKED, Scene};
use agency_camera_study::lens::smooth;
use bevy::prelude::*;

pub const STREET: f32 = 1.70;
pub const PARK: f32 = 2.72;
pub const DRIVER: f32 = 3.10;
pub const UNLATCH: f32 = 3.23;
pub const OPEN: f32 = 3.91;
pub const FIRST_BOOT: f32 = 4.12;
pub const SECOND_BOOT: f32 = 4.84;
pub const PULL: f32 = 5.22;
pub const SHUT: f32 = 5.88;
pub const HANDOFF: f32 = 7.25;

pub const HINGE: Vec3 = vec3(-1.036, 0., 0.945);
pub const LATCH_X: f32 = 0.149;
pub const TRAVEL: f32 = 1.16;
pub const WHEEL_RADIUS: f32 = 0.346;
pub const AXLES: [f32; 2] = [-1.535, 1.475];

pub fn ease(t: f32, a: f32, b: f32) -> f32 {
    smooth((t - a) / (b - a))
}

/// Constant speed on approach, then a progressive stop. Wheel rotation,
/// displaced water, the lamp pools and the passenger cell share this path.
pub fn remaining(t: f32) -> f32 {
    let u = (1. - t / PARK).clamp(0., 1.);
    10.8 * u * u * (1.33 - 0.33 * u)
}

pub fn speed(t: f32) -> f32 {
    let u = (1. - t / PARK).clamp(0., 1.);
    10.8 / PARK * u * (2.66 - 0.99 * u)
}

pub fn door(t: f32) -> f32 {
    // The driver eases the door onto its check strap. It accelerates
    // through the last few degrees on closing and stops at the latch.
    let pull = ((t - PULL) / (SHUT - PULL)).clamp(0., 1.);
    let check = ease(t, OPEN - 0.11, OPEN) * (1. - ease(t, OPEN, OPEN + 0.14));
    (TRAVEL + 0.022 * check) * ease(t, UNLATCH, OPEN) * (1. - pull * pull * (1.64 - 0.64 * pull))
}

pub fn swing(angle: f32) -> Quat {
    Quat::from_rotation_y(-angle)
}

pub fn door_point(t: f32, closed: Vec3) -> Vec3 {
    HINGE + swing(door(t)) * (closed - HINGE)
}

/// The sprung mass settles on its suspension. The axles stay on the road.
pub fn ride(t: f32) -> Transform {
    let load = ease(t, PARK - 1.18, PARK - 0.12) * (1. - ease(t, PARK - 0.07, PARK + 0.24));
    let rebound = ease(t, PARK, PARK + 0.22) * (1. - ease(t, PARK + 0.22, DRIVER));
    let unload = ease(t, FIRST_BOOT, SECOND_BOOT) * (1. - ease(t, SECOND_BOOT, PULL));
    let shut = (t - SHUT).clamp(0., 0.33);
    let rock = (shut * std::f32::consts::TAU / 0.33).sin() * (1. - shut / 0.33).powi(2);
    Transform::from_xyz(0., -0.012 * load + 0.007 * rebound + 0.008 * unload, 0.).with_rotation(
        Quat::from_rotation_z(0.016 * load - 0.006 * rebound)
            * Quat::from_rotation_x(-0.009 * unload + 0.013 * rock),
    )
}

/// Smooth interpolation with tangents from adjacent keys. Endpoints with
/// repeated positions stay planted, including each boot's contact interval.
pub(crate) fn path(t: f32, keys: &[(f32, Vec3)]) -> Vec3 {
    let index = keys.partition_point(|(time, _)| *time <= t);
    if index == 0 {
        return keys[0].1;
    }
    if index == keys.len() {
        return keys[index - 1].1;
    }
    let (a, p) = keys[index - 1];
    let (b, q) = keys[index];
    let slope = |j: usize| {
        if j == 0 || j + 1 == keys.len() {
            return Vec3::ZERO;
        }
        let v = (keys[j].1 - keys[j - 1].1) / (keys[j].0 - keys[j - 1].0);
        let w = (keys[j + 1].1 - keys[j].1) / (keys[j + 1].0 - keys[j].0);
        // Limit each component at an extremum. In particular the boots
        // cannot dip below the paving or graze the sill between keys.
        (v.signum() + w.signum()) * 0.5 * v.abs().min(w.abs())
    };
    let u = (t - a) / (b - a);
    p.lerp(q, smooth(u)) + (b - a) * u * (1. - u) * ((1. - u) * slope(index - 1) - u * slope(index))
}

pub fn hips(t: f32) -> Vec3 {
    path(
        t,
        &[
            (3.30, vec3(-0.183, 0.60, 0.441)),
            (3.79, vec3(-0.217, 0.572, 0.606)),
            (4.12, vec3(-0.213, 0.57, 0.82)),
            (4.42, vec3(-0.174, 0.716, 1.215)),
            (4.76, vec3(-0.092, 0.88, 1.468)),
            (4.90, vec3(0.017, 0.875, 1.53)),
            (5.19, vec3(0.137, 0.917, 1.603)),
            (5.51, vec3(0.357, 0.892, 1.65)),
            (5.88, vec3(0.505, 0.90, 1.623)),
            (6.25, vec3(0.701, 0.921, 1.598)),
            (6.58, vec3(EXIT.x - PARKED.x, 0.9, EXIT.y - PARKED.y)),
        ],
    )
}

pub fn boots(t: f32) -> [Vec3; 2] {
    let lead = path(
        t,
        &[
            (3.38, vec3(-0.839, 0.289, 0.547)),
            (3.64, vec3(-0.67, 0.433, 0.663)),
            (3.82, vec3(-0.482, 0.453, 0.985)),
            (3.98, vec3(-0.384, 0.216, 1.309)),
            (FIRST_BOOT, vec3(-0.322, 0., 1.476)),
            (4.98, vec3(-0.322, 0., 1.476)),
            (5.19, vec3(-0.048, 0.107, 1.645)),
            (5.42, vec3(0.313, 0., 1.755)),
            (5.95, vec3(0.313, 0., 1.755)),
            (6.22, vec3(0.508, 0.088, 1.755)),
            (6.56, vec3(0.716, 0., 1.558)),
        ],
    );
    let trailing = path(
        t,
        &[
            (3.60, vec3(-0.829, 0.29, 0.322)),
            (4.08, vec3(-0.543, 0.306, 0.567)),
            (4.36, vec3(-0.333, 0.439, 0.853)),
            (4.51, vec3(-0.115, 0.415, 1.091)),
            (4.68, vec3(0.087, 0.207, 1.354)),
            (SECOND_BOOT, vec3(0.19, 0., 1.497)),
            (5.35, vec3(0.19, 0., 1.497)),
            (5.65, vec3(0.473, 0.079, 1.548)),
            (5.94, vec3(0.761, 0., 1.483)),
            (6.31, vec3(0.761, 0., 1.483)),
            (6.46, vec3(0.857, 0.039, 1.497)),
            (6.62, vec3(0.924, 0., 1.502)),
        ],
    );
    [lead, trailing]
}

impl Game {
    pub fn car(&self) -> Vec2 {
        if self.scene != Scene::Arrival {
            return PARKED;
        }
        PARKED + vec2(remaining(self.age), 0.)
    }

    pub fn door_angle(&self) -> f32 {
        if self.scene == Scene::Arrival {
            door(self.age)
        } else {
            0.
        }
    }

    pub(super) fn arrival(&mut self, prev: f32) {
        let t = self.age;
        if prev == 0. {
            self.sound.push(Cue::Motor);
        }
        for (time, cue) in [
            (UNLATCH, Cue::Unlatch),
            (FIRST_BOOT, Cue::Splash),
            (SECOND_BOOT, Cue::Splash),
            (5.42, Cue::Step),
            (SHUT, Cue::CarDoor),
            (6.56, Cue::Step),
        ] {
            if prev < time && t >= time {
                self.sound.push(cue);
            }
        }
        self.stride = [FIRST_BOOT, SECOND_BOOT, 5.42, 6.56]
            .into_iter()
            .filter(|when| t >= *when)
            .count() as f32;
        self.player = self.car() + hips(t).xz();
        let heading = (DOOR - EXIT).normalize();
        self.facing = Vec2::Y
            .lerp(Vec2::NEG_X, ease(t, 4.36, 5.19))
            .normalize()
            .lerp(heading, ease(t, 5.72, 6.56))
            .normalize();
    }
}
