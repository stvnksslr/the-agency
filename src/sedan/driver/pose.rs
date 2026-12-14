//! The road, the seat and the door are three different supports. Keep a hand
//! or boot in the coordinate system of its support until contact is over.
use crate::arrival::{self, door_point, ease, path, ride};
use bevy::prelude::*;

pub const RELEASE: f32 = 5.77;
pub const GRIP: Vec3 = vec3(arrival::LATCH_X - 0.005, 1.001, 0.878);
pub const REST: Vec3 = vec3(-0.509, 0.727, 0.774);

pub struct Limb {
    pub root: Vec3,
    pub bend: Vec3,
    pub end: Vec3,
}

impl Limb {
    fn new(root: Vec3, end: Vec3, pole: Vec3, radius: f32) -> Self {
        let axis = (end - root).normalize_or_zero();
        let orthogonal = (pole - axis * axis.dot(pole)).normalize_or_zero();
        let half = (end - root) * 0.5;
        let extent = (radius * radius - half.length_squared()).max(0.).sqrt();
        Self {
            root,
            bend: root + half + orthogonal * extent,
            end,
        }
    }
}

pub struct Pose {
    pub pelvis: Vec3,
    pub chest: Vec3,
    pub ear: Vec3,
    pub facing: Vec3,
    pub gaze: Vec3,
    pub lean: f32,
    pub feet: [Vec3; 2],
    pub legs: [Limb; 2],
    pub arms: [Limb; 2],
    pub stand: f32,
}

fn turn(a: f32) -> Vec3 {
    Quat::from_rotation_y(a) * Vec3::NEG_X
}

fn reach(t: f32) -> Vec3 {
    let rest = door_point(t, REST);
    let grip = door_point(t, GRIP);
    let initial = vec3(-0.673, 0.902, 0.59);
    let slide = path(
        t,
        &[
            (3.73, door_point(3.73, REST)),
            (4.01, vec3(-0.567, 0.83, 1.474)),
            (4.33, vec3(-0.523, 0.89, 1.78)),
            (4.61, door_point(4.61, GRIP)),
        ],
    );
    let pull = initial
        .lerp(rest, ease(t, 2.704, 3.214))
        .lerp(slide, ease(t, 3.65, 3.75))
        .lerp(grip, ease(t, 4.36, 4.61));
    let drop = path(
        t,
        &[
            (RELEASE, door_point(RELEASE, GRIP)),
            (5.901, vec3(0.246, 0.972, 1.115)),
            (6.07, vec3(0.424, 0.841, 1.273)),
            (6.349, vec3(0.42, 0.892, 1.556)),
            (6.6, vec3(0.548, 0.903, 1.463)),
        ],
    );
    // Preserve the velocity on release as the door coasts into the latch.
    if t <= RELEASE { pull } else { drop }
}

impl Pose {
    pub fn at(t: f32) -> Self {
        let sprung = ride(t);
        let stand = ease(t, 4.01, 4.83);
        let shift = |p: Vec3| sprung.transform_point(p).lerp(p, stand);
        let pelvis = shift(arrival::hips(t));
        let yaw = 0.604 * ease(t, 3.22, 4.07)
            - 0.692 * ease(t, 4.09, 5.32)
            - 1.069 * ease(t, 5.25, 5.96)
            - 0.823 * ease(t, 5.93, 6.57);
        let facing = turn(yaw);
        let left = facing.cross(Vec3::NEG_Y);
        let look = 1.035 * ease(t, 3.02, 3.79)
            - 0.349 * ease(t, 4.22, 4.87)
            - 1.446 * ease(t, 4.97, 5.878)
            - 1.236 * ease(t, 5.86, 6.371);
        let gaze = turn(look);
        // First lean into the handle, duck below the rain gutter, then
        // rise only after the head and both shoulders have cleared it.
        let chest = shift(path(
            t,
            &[
                (2.32, vec3(-0.221, 1.003, 0.441)),
                (2.69, vec3(-0.259, 0.977, 0.441)),
                (2.984, vec3(-0.215, 1.005, 0.463)),
                (3.25, vec3(-0.193, 0.994, 0.538)),
                (3.61, vec3(-0.253, 0.963, 0.653)),
                (3.943, vec3(-0.30, 0.918, 0.882)),
                (4.127, vec3(-0.333, 0.924, 1.109)),
                (4.371, vec3(-0.323, 1.052, 1.319)),
                (4.62, vec3(-0.242, 1.268, 1.448)),
                (4.877, vec3(-0.102, 1.304, 1.517)),
                (5.167, vec3(0.018, 1.348, 1.585)),
                (5.48, vec3(0.187, 1.318, 1.601)),
                (5.74, vec3(0.318, 1.287, 1.487)),
                (5.94, vec3(0.475, 1.326, 1.471)),
                (6.25, vec3(0.705, 1.354, 1.563)),
                (6.62, vec3(0.831, 1.335, 1.529)),
            ],
        ));
        let duck = ease(t, 3.44, 3.998) * (1. - ease(t, 4.12, 4.688));
        let lean = 0.12 * duck + 0.036 * ease(t, 5.18, 5.58) * (1. - ease(t, 5.67, 5.979));
        let ear = chest
            + Vec3::Y * (0.186 - 0.04 * duck + 0.063 * stand)
            + gaze * (0.02 + 0.03 * duck)
            + Vec3::Z * (0.087 * duck);

        let feet = arrival::boots(t).map(shift);
        let legs = std::array::from_fn(|i| {
            let side = if i == 0 { 1. } else { -1. };
            let root = pelvis + left * 0.101 * side;
            let end = feet[i] + Vec3::Y * 0.094;
            let pole = facing + left * 0.144 * side + Vec3::Y * (1. - stand);
            Limb::new(root, end, pole, 0.413)
        });
        let hands = [
            shift(reach(t)),
            shift(path(
                t,
                &[
                    (3.443, vec3(-0.674, 0.923, 0.306)),
                    (3.89, vec3(-0.588, 0.797, 0.622)),
                    (4.14, vec3(-0.497, 0.676, 0.93)),
                    (4.357, vec3(-0.334, 0.698, 1.104)),
                    (4.685, vec3(-0.107, 0.784, 1.142)),
                    (4.955, vec3(-0.083, 0.817, 1.25)),
                    (5.318, vec3(0.086, 0.824, 1.309)),
                    (5.84, vec3(0.639, 0.813, 1.424)),
                    (6.144, vec3(0.869, 0.841, 1.647)),
                    (6.424, vec3(1.024, 0.801, 1.641)),
                    (6.621, vec3(1.074, 0.838, 1.615)),
                ],
            )),
        ];
        let arms = std::array::from_fn(|i| {
            let side = if i == 0 { 1. } else { -1. };
            let root = chest + left * 0.183 * side;
            let pole = Vec3::NEG_Y * 1.25 + left * side * 0.22 - facing * 0.86;
            Limb::new(root, hands[i], pole, if i == 0 { 0.343 } else { 0.286 })
        });
        Self {
            pelvis,
            chest,
            ear,
            facing,
            gaze,
            lean,
            feet,
            legs,
            arms,
            stand,
        }
    }
}
