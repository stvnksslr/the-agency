//! The street and all five levels share a 480 × 270 depth-tested stage.
//! Only projection and placement change between Survey and Witness.
use crate::building::Scene;
use crate::{building::*, game::Game};
use agency_camera_study::lens::{ANCHOR, FOOT, Rig, TRAVEL, smooth};
use bevy::prelude::*;

pub const LOT: f32 = 48.;
pub const TURN_PER_PIXEL: f32 = 0.0029;
pub fn yaw(outdoor: bool) -> f32 {
    (if outdoor { -14.0f32 } else { 17.0f32 }).to_radians()
}

pub fn point(p: Vec2, y: f32, scene: Scene) -> Vec3 {
    scene.origin() + vec3(p.x, y, p.y)
}

// The directory looks at the same meshes from almost straight on. Use the
// storey spacing to align each level with its floor button at any window size.
fn directory() -> Rig {
    let mut r = Rig::at(0.);
    r.yaw = 4.5_f32.to_radians();
    r.pitch = 6_f32.to_radians();
    let facing = Quat::from_rotation_y(r.yaw) * Quat::from_rotation_x(-r.pitch);
    let focus = vec3(0., 6.08, 3.7);
    r.lens.distance = 17.;
    r.lens.span = 405. * STOREY * r.pitch.cos() / crate::game::LIFT_STEP as f32;
    r.lens.center = vec2(507. / 720. - 1., 1. - 412.5 / 405.);
    r.transform = Transform::from_translation(focus + facing * Vec3::Z * r.lens.distance)
        .with_rotation(facing);
    r
}

pub fn map_center(scene: Scene) -> Vec2 {
    directory().project(scene.origin() + vec3(0., 1.88, 3.70)) * 3.
}

pub fn rig(g: &Game) -> Rig {
    if g.map_open() {
        return directory();
    }
    let outside = g.outdoor();
    let phase = g.lens;
    let mut r = Rig::at(phase);
    let q = smooth(phase);
    let pitch = if outside { 32_f32 } else { 33_f32 }.to_radians();
    let mut yaw = yaw(outside);
    let mut tilt = pitch;
    let mut distance = 14.;
    let mut height = if outside { 4.60 } else { 4.33 };
    let mut k = 0.;
    let p = g.player;
    let mut center = if outside {
        vec3(LOT + 0.22 * p.x, 1.04, 3.12 + 0.22 * (p.y - 3.5))
    } else {
        g.scene.origin() + vec3(0.19 * p.x, 1.20, 3.19 + 0.18 * (p.y - 3.65))
    };
    if g.scene == Scene::Arrival {
        use crate::arrival::{DRIVER, HANDOFF, STREET, ease};
        let t = g.age;
        if t < STREET {
            // Start on the upper windows. Descend just enough for the car
            // to lead the eye across the pools of light at street level.
            let q = t / STREET;
            center = point(vec2(-3.83 + q * 3.31, 1.32), 7.23 - 1.37 * q, g.scene);
            yaw = (-9.0 - 1.2 * q).to_radians();
            tilt = (7.4 + 1.9 * q).to_radians();
            height = 11.45 - 1.55 * q;
            distance = 16.8;
            k = 0.637;
        } else if t < DRIVER {
            // Cut on motion to the near front wheel. The camera travels a
            // little farther than the car so the nose settles into frame.
            let q = (t - STREET) / (DRIVER - STREET);
            let car = g.car();
            center = point(car + vec2(-0.38 + 0.32 * q, 0.19), 0.83, g.scene);
            yaw = (-48. + 18. * q).to_radians();
            tilt = (7.2 + 4.8 * q).to_radians();
            height = 1.54 + q * 0.21;
            distance = 3.19;
            k = distance / 8.3;
        } else {
            // Look past the free edge of the door. Keep the framing level
            // through the exit and rise back to the actual Survey lens.
            let out = ease(t, 5.83, HANDOFF - 0.04);
            let q = ease(t, DRIVER - 0.55, 5.88);
            let focus = point(
                PARKED + vec2(-0.313 + 0.614 * ease(t, 4.57, 5.96), 1.209),
                1.002 - 0.215 * ease(t, 3.234, 4.026) + 0.143 * ease(t, 4.11, 4.92),
                g.scene,
            );
            center = focus.lerp(center, out);
            yaw = (29. + 18. * ease(t, 2.87, 4.22) - 59. * ease(t, 4.79, 6.19))
                .to_radians()
                .lerp(yaw, out);
            tilt = (13.24 - 5.47 * q).to_radians().lerp(tilt, out);
            height = (1.101 + 0.291 * ease(t, 3.62, 4.82) + 0.188 * ease(t, 4.9, 5.93))
                .lerp(height, out);
            // Keep the near plane behind the posts throughout the pullback.
            // The virtual perspective eye stays at 10.1 m for the exit.
            let near = 4.85_f32;
            distance = near.lerp(distance, out);
            k = (near / 10.1) * (1. - out);
        }
    }

    // Interpolate in the orbit's local space. In particular, a half turn
    // must not take a shortcut through the actor or across to the other set.
    let pivot = point(p, 0., g.scene);
    let end_yaw = (-3.5_f32).to_radians();
    let start = Quat::from_rotation_y(-yaw) * (center - pivot);
    let end = Quat::from_rotation_y(-end_yaw) * (ANCHOR - FOOT);
    r.yaw = yaw + (end_yaw + g.pan - yaw) * q;
    let middle = Vec3::Y * 1.05;
    let offset = middle + (start - middle) * (1. - q).powi(3) + (end - middle) * q;
    let aim = pivot + Quat::from_rotation_y(r.yaw) * offset;
    r.pitch = 11_f32.to_radians() + (tilt - 11_f32.to_radians()) * (1. - q).powf(2.4);
    r.lens.distance = 3.9 + (distance - 3.9) * (1. - q).powf(2.45);
    r.lens.span = height * (1.497f32 / height).powf(q);
    r.lens.convergence = 1. - (1. - k) * (1. - q).powf(1.7);
    r.lens.center = vec2(0.178, -0.204) * q;
    let dir = vec3(
        r.yaw.sin() * r.pitch.cos(),
        r.pitch.sin(),
        r.yaw.cos() * r.pitch.cos(),
    );
    r.transform = Transform::from_translation(aim + r.lens.distance * dir).looking_at(aim, Vec3::Y);
    // Only quantize the final orthographic translation. Perspective travel
    // needs the subpixel positions in order to return along the same arc.
    if phase == 0. && k == 0. {
        let scale = 270. / (2. * r.lens.span);
        let local = r.transform.rotation.inverse() * r.transform.translation;
        let delta = ((local.truncate() * scale).round() / scale - local.truncate()).extend(0.);
        r.transform.translation += r.transform.rotation * delta;
    }
    r
}

pub fn target(g: &Game, p: Vec2) -> (Vec2, Vec2) {
    let r = rig(g);
    let center = point(p, 1.17, g.scene);
    if (center - r.transform.translation).dot(*r.transform.forward()) < 0.08 {
        return (Vec2::splat(-1000.), Vec2::ZERO);
    }
    let density = r.density(center);
    let size = if g.boss.is_some() {
        vec2(0.66, 1.04)
    } else {
        vec2(0.46, 0.83)
    };
    (r.project(center), size * density)
}

pub fn bearing(v: Vec2) -> f32 {
    v.x.atan2(-v.y)
}

fn wrap(a: f32) -> f32 {
    (a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
}

// The art was drawn with a slight rightward turn relative to the camera.
pub fn shoulder() -> f32 {
    bearing((ANCHOR - FOOT).xz())
}

/// Project the point straight ahead in the settled camera. A pan rotates
/// the camera and subject together, so this is independent of room and yaw.
pub fn witness_center(view: &Rig, range: f32) -> Vec2 {
    let axis = (ANCHOR - FOOT).with_y(0.).normalize();
    view.project(FOOT + axis * range + Vec3::Y * 1.17)
}

impl Game {
    pub fn on_rug(&self) -> bool {
        self.scene == Scene::Suite
            && self.boss.is_none()
            && self.player.x.abs() <= 1.84
            && (3.2..=6.68).contains(&self.player.y)
    }

    /// A live comparison requires both the living figure and the lamp, as
    /// well as the reflected image of the lamp, to be in front of the lens.
    pub fn can_test_glass(&self) -> bool {
        if !(self.aiming && self.on_rug() && self.lens == 1.) {
            return false;
        }
        let view = rig(self);
        let in_frame = |pos: Vec2| {
            let p = point(pos, 1.54, self.scene);
            let v = view.project(p);
            (p - view.transform.translation).dot(*view.transform.forward()) > 0.
                && (145.0..461.).contains(&v.x)
                && (7.0..235.).contains(&v.y)
        };
        let lamp = point(LAMP, 1.56, self.scene);
        let reflection = point(reflected(LAMP), 1.56, self.scene);
        let separation = (view.project(lamp).x - view.project(reflection).x).abs();
        let needed = 0.21 * view.density(lamp) + 0.10 * view.density(reflection);
        in_frame(VALE) && in_frame(LAMP) && in_frame(reflected(LAMP)) && separation > needed
    }

    pub fn visible_spot(&self) -> Option<Spot> {
        let spot = self.nearby()?;
        let delta = spot.at() - self.player;
        (!self.aiming || delta.length() < 0.27 || self.facing.dot(delta.normalize_or_zero()) > 0.30)
            .then_some(spot)
    }

    /// Unproject the survey cursor on the horizontal plane through the agent.
    pub fn cursor_offset(&self, pixel: Vec2) -> Vec2 {
        let view = rig(self);
        let origin = point(self.player, 1.17, self.scene);
        let relative = (pixel - view.project(origin)) / view.density(origin);
        Vec2::from_angle(-view.yaw).rotate(vec2(relative.x, relative.y / view.pitch.sin()))
    }

    fn initial_aim(&self, mouse: Option<Vec2>) -> Vec2 {
        let foe = self.foe_position() - self.player;
        let mirror = self.on_rug();
        if let Some(cursor) = mouse {
            if self.over_foe(cursor) {
                return foe;
            }
            let offset = self.cursor_offset(cursor);
            // The glass is a broad target, but holding aim anywhere else
            // on the rug still honors that direction.
            let glass = rig(self).project(point(vec2(0.36, 0.6), 1.5, self.scene));
            let over_glass = mirror && ((cursor - glass).abs() / vec2(78., 55.)).max_element() < 1.;
            if offset.length() > 0.48 && !over_glass {
                return offset;
            }
        }
        if mirror {
            vec2(0.45, 1.42) - self.player
        } else if self.foe.hp > 0 && (self.foe.alert || mouse.is_none()) {
            foe
        } else {
            self.facing * 3.15
        }
    }

    pub fn camera_step(&self, dt: f32) -> f32 {
        if self.instant { 1. } else { dt / TRAVEL }
    }

    pub fn update_view(&mut self, i: &crate::game::Input, dt: f32) {
        if i.aim || !self.armed() {
            self.latched = false;
        } else if i.toggle_view {
            self.latched = !self.latched;
        }
        let close = self.armed() && (i.aim || self.latched);
        let base = yaw(self.outdoor()) + 3.5_f32.to_radians();
        // The head leads the coat slightly through a pan. This affects the
        // drawing only. Keep the camera and cursor response immediate.
        if self.instant || self.lens == 0. {
            self.turn_lean = 0.;
        } else if dt > 0. {
            let speed = if close {
                i.look.x * TURN_PER_PIXEL / dt
            } else {
                0.
            };
            let weight = 1. - (-12. * dt).exp();
            self.turn_lean = self.turn_lean.lerp((speed / 1.65).clamp(-1., 1.), weight);
        }
        if close && !self.aiming && self.lens == 0. {
            let focus = self.initial_aim(if i.aim { i.mouse.map(|m| m / 3.) } else { None });
            self.pan = base + wrap(shoulder() - bearing(focus) - base);
            self.aim_range = focus.length().clamp(1.45, 9.);
            self.aim_height = 0.;
        } else if close {
            self.pan -= i.look.x * TURN_PER_PIXEL;
            // Keep all four ticks in view, including their expanded pose.
            // Limit the input here so reversing immediately moves the mark.
            let y = witness_center(&Rig::at(1.), self.aim_range).y;
            let low = (-112_f32).max(17. - y);
            let high = 83_f32.min(252. - y);
            self.aim_height = (self.aim_height + i.look.y * 0.24).clamp(low, high);
        }
        // Normalize at the endpoint only. Reversing mid-move retraces the
        // same arc, even when the cursor originally pointed behind us.
        if self.lens == 1. {
            self.pan = base + wrap(self.pan - base);
        }
        self.aiming = close;
        let step = self.camera_step(dt);
        self.lens = (self.lens + if close { step } else { -step }).clamp(0., 1.);
        if self.lens < 0.00001 {
            self.lens = 0.;
            self.pan = 0.;
        } else if self.lens > 0.99999 {
            self.lens = 1.;
        }
        if close || self.lens > 0. {
            self.facing = Vec2::from_angle(shoulder() - self.pan).rotate(Vec2::NEG_Y);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use agency_camera_study::lens::EAR;
    #[test]
    fn shoulder_turn_keeps_the_ear_stable_and_camera_above_ground() {
        for scene in PLAYABLE {
            let mut g = Game::default();
            g.scene = scene;
            for z in 2..=16 {
                for x in -13..=13 {
                    let pos = vec2(x as f32, z as f32) * 0.5;
                    if !g.passable(pos) {
                        continue;
                    }
                    g.player = pos;
                    let head = point(pos, EAR.y, g.scene);
                    let foot = point(pos, 0., g.scene);
                    for step in 0..12 {
                        g.pan = yaw(g.outdoor())
                            + 3.5_f32.to_radians()
                            + (step as f32 - 6.) * std::f32::consts::PI / 6.;
                        for k in 0..=12 {
                            g.lens = k as f32 / 12.;
                            let r = rig(&g);
                            let ear = r.project(head);
                            let feet = r.project(foot);
                            assert!(r.transform.translation.y - g.scene.origin().y > 1.4);
                            assert!(ear.is_finite() && feet.y > ear.y);
                            assert!(
                                (15.0..465.).contains(&ear.x) && (6.0..251.).contains(&ear.y),
                                "{scene:?} {pos:?} pan {} t {} head {ear:?}",
                                g.pan,
                                g.lens
                            );
                            if k == 0 {
                                assert!(feet.y < 268.);
                                let d = vec2(-2.5, 3.9);
                                let cursor = r.project(point(pos + d, 1.17, g.scene));
                                assert!(g.cursor_offset(cursor).distance(d) < 0.001);
                            }
                            if k == 12 {
                                assert!(ear.distance(Rig::at(1.).project(EAR)) < 0.02);
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn head_leads_turns_without_changing_the_camera_or_reduced_motion() {
        let mut g = Game::default();
        g.scene = Scene::Crime;
        g.player = ENTRY;
        g.lens = 1.;
        g.aiming = true;
        let mut instant = g.clone();
        instant.instant = true;
        let mut input = crate::game::Input {
            aim: true,
            ..default()
        };
        for n in 0..90 {
            input.look.x = match n {
                0..30 => 10.,
                30..60 => -10.,
                _ => 0.,
            };
            g.update_view(&input, 1. / 60.);
            instant.update_view(&input, 1. / 60.);
            assert_eq!(rig(&g).transform, rig(&instant).transform);
            assert_eq!(instant.turn_lean, 0.);
            if n == 29 {
                assert!(g.turn_lean > 0.9);
            }
            if n == 59 {
                assert!(g.turn_lean < -0.9);
            }
        }
        assert!(g.turn_lean.abs() < 0.01);
    }

    #[test]
    fn the_lamp_and_vale_must_both_be_in_the_frame() {
        let mut g = Game::default();
        g.scene = Scene::Suite;
        g.instant = true;
        for x in -9..=9 {
            for z in 16..=33 {
                g.player = vec2(x as f32, z as f32) / 5.;
                assert!(g.on_rug());
                let aim = crate::game::Input {
                    aim: true,
                    ..default()
                };
                g.update_view(&aim, 0.02);
                // Center and left side of the runner give a clear comparison.
                // Off to the right, the lamp can cover its own image.
                if x <= 1 && z >= 20 {
                    assert!(g.can_test_glass(), "{:?}", g.player);
                }
                g.pan += std::f32::consts::PI;
                g.update_view(&aim, 0.02);
                assert!(!g.can_test_glass() && g.visible_spot() != Some(Spot::Vale));
                g.update_view(&default(), 0.02);
                assert!(!g.can_test_glass());
            }
        }
    }
}
