//! The road, the seat and the door are three different supports. Keep a hand
//! or boot in the coordinate system of its support until contact is over.
use crate::arrival::{self, door_point, ease, path, ride};
use bevy::prelude::*;

pub const RELEASE: f32 = 5.77;
pub const GRIP: Vec3 = vec3(arrival::LATCH_X - 0.005, 1.001, 0.878);
pub const REST: Vec3 = vec3(-0.502, 0.766, 0.728);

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
        // Damp the final centimetres of extension. A direct square root
        // would snap the knee through the last few degrees at full reach.
        let sq = radius * radius - half.length_squared();
        let ease = radius * radius * 0.063;
        let extent = if sq >= ease {
            sq.sqrt()
        } else {
            ease.sqrt() * ((sq / ease - 1.) * 0.5).exp()
        };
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
    if t <= RELEASE {
        // Reach from the steering wheel to the latch. Slide along the open
        // door card to a firm grip on the back of the window channel.
        let contact = path(
            t,
            &[
                (3.73, REST),
                (3.931, vec3(-0.434, 0.794, 0.704)),
                (4.099, vec3(-0.286, 0.832, 0.748)),
                (4.272, vec3(-0.094, 0.874, 0.801)),
                (4.427, vec3(0.077, 0.918, 0.842)),
                (4.583, GRIP),
            ],
        );
        return vec3(-0.673, 0.902, 0.59).lerp(door_point(t, contact), ease(t, 2.704, 3.214));
    }
    // Coast through the last degrees, leaving the hand outside the car.
    path(
        t,
        &[
            (RELEASE - 0.04, door_point(RELEASE - 0.04, GRIP)),
            (RELEASE, door_point(RELEASE, GRIP)),
            (5.901, vec3(0.246, 0.972, 1.115)),
            (6.07, vec3(0.424, 0.841, 1.273)),
            (6.349, vec3(0.42, 0.892, 1.556)),
            (6.6, vec3(0.548, 0.903, 1.463)),
        ],
    )
}

impl Pose {
    pub fn at(t: f32) -> Self {
        let sprung = ride(t);
        let stand = ease(t, 4.01, 4.83);
        let shift = |p: Vec3| sprung.transform_point(p).lerp(p, stand);
        let pelvis = shift(arrival::hips(t));
        let yaw = 0.518 * ease(t, 3.22, 4.07)
            - 0.606 * ease(t, 4.09, 5.32)
            - 1.069 * ease(t, 5.25, 5.96)
            - 0.823 * ease(t, 5.93, 6.57);
        let facing = turn(yaw);
        let left = facing.cross(Vec3::NEG_Y);
        let look = 0.152 * ease(t, 2.782, 3.126) + 1.044 * ease(t, 3.134, 3.844)
            - 0.366 * ease(t, 4.28, 4.962)
            - 1.590 * ease(t, 4.97, 5.878)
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
                (5.74, vec3(0.372, 1.287, 1.487)),
                (5.94, vec3(0.569, 1.326, 1.471)),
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

        let feet = arrival::boots(t).map(|p| shift(p).lerp(p, ease(p.z, 1.01, 1.24)));
        let legs = std::array::from_fn(|i| {
            let side = if i == 0 { 1. } else { -1. };
            let root = pelvis + left * 0.101 * side;
            let end = feet[i] + Vec3::Y * 0.094;
            let pole = facing + left * 0.144 * side + Vec3::Y * (1. - stand);
            Limb::new(root, end, pole, 0.418)
        });
        let contact = reach(t);
        let hands = [
            sprung
                .transform_point(contact)
                .lerp(contact, ease(t, RELEASE, arrival::SHUT)),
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arrival::{DRIVER, FIRST_BOOT, HANDOFF, HINGE, LATCH_X, OPEN, SECOND_BOOT, UNLATCH};

    #[test]
    fn exit_clears_the_sill_and_roof_before_standing() {
        let mut previous = Pose::at(0.);
        for step in 0..(HANDOFF * 240.) as usize {
            let t = step as f32 / 240.;
            let p = Pose::at(t);
            for (i, foot) in p.feet.iter().enumerate() {
                if (0.782..1.052).contains(&foot.z) {
                    assert!(
                        foot.y > 0.358 && foot.x > HINGE.x + 0.12 && foot.x < LATCH_X - 0.071,
                        "boot {i} struck the sill or post at {t}: {foot:?}"
                    );
                }
                for joint in [p.legs[i].bend, p.arms[i].root] {
                    if (0.78..1.).contains(&joint.z) {
                        assert!(
                            joint.x > HINGE.x + 0.11 && joint.x < LATCH_X - 0.067,
                            "joint {i} struck the edge at {t}: {joint:?}"
                        );
                    }
                }
                let leg = &p.legs[i];
                let arm = &p.arms[i];
                for (limb, prev) in [(leg, &previous.legs[i]), (arm, &previous.arms[i])] {
                    let speed = limb.bend.distance(prev.bend) * 240.;
                    assert!(speed < 4.6, "joint snapped at {t}: {speed} m/s");
                }
                assert!(arm.root.distance(arm.end) < 0.696 && leg.root.distance(leg.end) < 0.858);
            }
            if p.ear.z < 0.911 {
                assert!(p.ear.y + 0.21 < 1.426, "head contacts the roof at {t}");
            }
            if (OPEN..=FIRST_BOOT).contains(&t) {
                assert!(p.pelvis.y < 0.616);
            }
            previous = p;
        }
        assert!(Pose::at(SECOND_BOOT).ear.y > 1.51);
        assert!(Pose::at(DRIVER).ear.z < 0.577);
    }

    #[test]
    fn legs_clear_the_turning_door_and_armrest() {
        use crate::sedan::{cabin, mesh::Skin};
        let (mut door, mut glass) = (Skin::default(), Skin::default());
        cabin::front_door(&mut door, &mut glass, 1.);
        // A conservative box around each actual facet includes the
        // armrest, release, map pocket and the edge of the inner trim.
        let bounds: Vec<_> = door.bounds().chain(glass.bounds()).collect();
        for frame in 0..=(HANDOFF * 240.) as i32 {
            let t = frame as f32 / 240.;
            let pose = Pose::at(t);
            let local = ride(t).to_matrix().inverse();
            let unrotate = Quat::from_rotation_y(arrival::door(t));
            for leg in pose.legs {
                for (joint, radius) in [
                    (leg.bend, 0.086),
                    (leg.bend.lerp(leg.end, 0.5), 0.082),
                    (leg.end, 0.078),
                ] {
                    let p = HINGE + unrotate * (local.transform_point3(joint) - HINGE);
                    for &(a, b) in &bounds {
                        let distance = p.distance_squared(p.clamp(a, b));
                        assert!(
                            distance > radius * radius,
                            "leg touches the door at {t}: {p:?} vs {a:?}..{b:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn closeup_keeps_the_swing_and_both_steps_inside_the_bars() {
        use crate::{
            game::{Game, Input, Scene},
            shot,
        };
        let mut game = Game::default();
        while game.scene == Scene::Arrival {
            game.tick(&Input::default(), 1. / 120.);
            let t = game.age;
            if t < DRIVER || t >= 6.61 {
                continue;
            }
            let pose = Pose::at(t);
            let rig = shot::rig(&game);
            let origin = shot::point(game.car(), 0., game.scene);
            let inside = |v: Vec3| {
                let p = rig.project(origin + v);
                assert!(
                    (8.0..472.).contains(&p.x) && (20.0..250.).contains(&p.y),
                    "camera cropped {v:?} at {t} ({p:?})"
                );
            };
            inside(pose.ear + Vec3::Y * 0.22);
            inside(pose.arms[0].end);
            // Leave the latch on the left of the satchel while the hand
            // follows it in. The coat and bag occupy about 40 cm here.
            if (arrival::PULL..=arrival::SHUT).contains(&t) {
                let latch = door_point(t, vec3(LATCH_X, 0.711, 0.889));
                let edge = rig.project(origin + ride(t).transform_point(latch));
                let hip = rig.project(origin + pose.pelvis);
                assert!(
                    hip.x - edge.x > 32.,
                    "closing seam behind the coat at {t} ({hip:?}, {edge:?})"
                );
            }
            for foot in pose.feet {
                inside(foot);
            }
            for p in [vec3(LATCH_X, 0.316, 0.933), vec3(LATCH_X, 1.405, 0.74)] {
                inside(ride(t).transform_point(door_point(t, p)));
            }
        }
    }

    #[test]
    fn hand_holds_the_release_and_then_the_sash() {
        // Reconstruct the actual hierarchy. This catches a sign change, a
        // forgotten suspension offset, or a hand sliding on the glass.
        for (from, to, anchor) in [(UNLATCH, 3.73, REST), (4.59, RELEASE, GRIP)] {
            for i in 0..=130 {
                let t = from.lerp(to, i as f32 / 130.);
                let hand = Pose::at(t).arms[0].end;
                let at = ride(t).to_matrix().inverse().transform_point3(hand);
                let closed = HINGE + Quat::from_rotation_y(arrival::door(t)) * (at - HINGE);
                assert!(
                    closed.distance(anchor) < 0.0001,
                    "lost contact at {t}: {closed:?}"
                );
            }
        }
        assert!(Pose::at(arrival::SHUT).arms[0].end.z > 1.081);
    }
}
