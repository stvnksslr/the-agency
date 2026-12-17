//! Witness is drawn in the perspective camera's pixel grid. The head and
//! torso have their own cels. The sleeve follows the projected elbow and
//! wrist, disappearing behind the near shoulder as the arms extend.
use super::{blink, sidearm};
use crate::game::Game;
use agency_camera_study::{
    ink::*,
    lens::{Rig, smooth},
};
use bevy::prelude::*;

mod coat;
mod hand;
mod portrait;
mod sleeve;

// The registration point of the walk cycle at the end of the camera move.
pub(super) const EAR: Vec2 = vec2(84., 127.);
pub(super) const DENSITY: f32 = 504.;
// Resting landmarks in the settled view. The arm runs away from us, with
// the elbow just outside the wrist in projection.
const SHOULDER: Vec2 = vec2(127., 225.);
const ELBOW: Vec2 = vec2(162., 215.);
const WRIST: Vec2 = vec2(150., 180.);

#[derive(Resource)]
pub struct Art {
    coat: Plate,
    face: [Plate; 4],
}

impl Default for Art {
    fn default() -> Self {
        Self {
            coat: coat::draw(),
            face: [-1, 0, 1, 2].map(portrait::draw),
        }
    }
}

pub(super) struct Pose {
    bob: Vec2,
    scale: f32,
    head: Vec2,
    tilt: Vec2,
    gaze: usize,
    elbow: Vec2,
    wrist: Vec2,
    twist: Vec2,
    palm: Vec2,
    turn: Vec2,
    support: Vec2,
    fresh_magazine: bool,
    wet: bool,
    clock: f32,
    rain: i32,
}

impl Pose {
    pub fn new(g: &Game) -> Self {
        let phase = std::f32::consts::PI * g.stride;
        let breath = (g.clock * 1.54).sin();
        let (sway, step) = if g.walking {
            (phase.sin() * 2.7, -phase.cos().abs() * 3.8)
        } else {
            ((g.clock * 1.1).sin() * 0.68, breath * 1.2)
        };
        let pulse = (g.flash / crate::combat::FLASH_TIME).powi(2);
        let (reload, strike) = super::handling(g);
        // The mid shot sees both shoulders and more of her back. Shift from
        // the spine to the right ear as the camera comes alongside.
        let middle = 1. - smooth((g.lens - 0.55) / 0.4);
        let scale = 1. + 0.18 * middle;
        let lean = g.turn_lean;
        let bob = vec2(sway - 1.2 * pulse - 3. * lean + 9. * strike, step - pulse).round()
            + 40. * middle * Vec2::X;

        // Evaluate the settled look direction, even on a reversal. The live
        // cursor may already be back in Survey when the arm is still visible.
        let view = Rig::at(1.);
        let (target, pitch) = sightline(g, &view);
        let head = vec2(
            4.6 * lean - sway * 0.45 + strike * 6.,
            -step * 0.43 - breath * 0.45 + 3. * reload,
        )
        .round();
        let tilt = Vec2::from_angle(pitch * 0.17 - pulse * 0.038 + 0.026 * lean + reload * 0.07);

        // Lift the three bind points into camera space (metres, +Y down).
        // Each segment has a fixed length. Only the angles change.
        let focal = view.lens.distance * 135. / view.lens.span;
        let center = (view.lens.center * vec2(1., -1.) + 1.) * vec2(240., 135.);
        let lift = |p: Vec2, depth: f32| ((p - center) * (depth / focal)).extend(depth);
        let project = |p: Vec3| center + p.truncate() * (focal / p.z);
        let s = lift(SHOULDER, 0.636);
        let e = lift(ELBOW, 0.932);
        let w = lift(WRIST, 1.181);
        let settle = 0.12 * middle;
        let raise = -pitch * 0.164 * (1. - reload) + pulse * 0.044 - settle + strike * 0.07;
        // As the hand drops it swings clear of the near shoulder. Keep the
        // high pose compact and let the head lead through a change of bearing.
        let roll = 0.006 * sway
            + 0.024 * lean
            + 0.11 * pitch.max(0.) * (1. - reload)
            + 0.08 * middle
            + 0.14 * reload
            + 0.052 * strike;
        let upper = Quat::from_rotation_y(roll) * Quat::from_rotation_x(raise);
        let bend = 0.007 * breath + 0.009 * step + 0.042 * pulse + 0.36 * reload;
        let elbow = s + upper * (e - s);
        let forearm = Quat::from_rotation_x(bend);
        let wrist = elbow + upper * forearm * (w - e);
        let elbow = project(elbow);
        let wrist = project(wrist) + vec2(-3. * pulse - sway, -step * 0.62);
        let twist =
            Vec2::from_angle(0.10 + pitch * 0.10 - pulse * 0.09 - 0.47 * reload + 0.26 * strike);
        let palm = wrist + twist.rotate(hand::PALM);
        let line = target - bob - palm;
        let turn =
            Vec2::from_angle((line.to_angle() - pulse * 0.16).lerp(-0.93, reload) - strike * 0.39);
        let elapsed = crate::combat::RELOAD_TIME - g.reload;
        let support = vec2(-9., 65.) * super::magazine_travel(g);

        Self {
            bob,
            scale,
            head,
            tilt,
            gaze: if blink(g) {
                3
            } else {
                (1. + pitch.round()) as usize
            },
            elbow,
            wrist,
            twist,
            palm,
            turn,
            support,
            fresh_magazine: elapsed > 0.4,
            wet: g.outdoor(),
            clock: g.clock,
            rain: (g.clock * 9.) as i32,
        }
    }

    pub fn tip(&self) -> Vec2 {
        (self.bob + hand::tip(self) - EAR) * self.scale
    }

    pub fn sleeve(&self) -> Plate {
        sleeve::draw(self)
    }

    pub fn sample(&self, art: &Art, arm: &Plate, xy: Vec2) -> Ink {
        let at = xy / self.scale + EAR - self.bob;
        let x = at.x.floor() as i32;
        let y = at.y.floor() as i32;
        if y < 205 && x < 150 {
            let nape = vec2(84., 153.);
            let uv = nape + (self.tilt * vec2(1., -1.)).rotate(at - nape - self.head);
            let (u, v) = (uv.x.floor() as i32, uv.y.floor() as i32);
            let hair = art.face[self.gaze].get(u, v);
            if hair != 0 {
                if self.wet {
                    return portrait::rain(hair, u, v, self.rain);
                }
                return hair;
            }
        }
        // The raised collar and the near edge of the coat are closer
        // than the receding sleeve, even at the bottom of a downward look.
        let coat = art.coat.get(x + coat::MARGIN, y);
        if coat != 0 {
            return coat;
        }
        arm.get(x, y)
    }
}

// Use the same elevation in the full-length reflection and the near drawing.
pub(super) fn sightline(g: &Game, view: &Rig) -> (Vec2, f32) {
    let target = crate::shot::witness_center(view, g.aim_range) + Vec2::Y * g.aim_height;
    (target, ((target.y - 134.) / 109.).clamp(-1., 1.))
}

// Draw the cut of a panel in its resting pose. All of its seams, highlights
// and stitches are projected through the same attachment as its outline.
struct Brush<'a, F> {
    ink: &'a mut Plate,
    attach: F,
}

impl<F: Fn(Vec2) -> Vec2> Brush<'_, F> {
    fn point(&self, (x, y): (i32, i32)) -> (i32, i32) {
        let v = (self.attach)(vec2(x as f32, y as f32)).round().as_ivec2();
        (v.x, v.y)
    }

    fn fill<const N: usize>(&mut self, c: Ink, nodes: [(i32, i32); N]) {
        let points = nodes.map(|v| self.point(v));
        self.ink.poly(c, &points);
    }

    fn stroke<const N: usize>(&mut self, c: Ink, nodes: [(i32, i32); N]) {
        let points = nodes.map(|v| self.point(v));
        for pair in points.windows(2) {
            let [(x, y), (u, v)] = [pair[0], pair[1]];
            self.ink.line(x, y, u, v, c);
        }
    }

    fn dot(&mut self, x: i32, y: i32, c: Ink) {
        let (x, y) = self.point((x, y));
        self.ink.dot(x, y, c);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raised_arms_fit_their_cel_through_turns_and_camera_travel() {
        let mut g = Game::default();
        g.walking = true;
        for step in 0..=12 {
            g.lens = super::super::CLOSE.lerp(1., step as f32 / 12.);
            for i in 0..8 {
                g.stride = i as f32 / 4.;
                g.clock = step as f32 * 0.35;
                for (height, lean) in [(-112., -1.), (83., 1.)] {
                    g.aim_height = height;
                    g.turn_lean = lean;
                    for (flash, reload, strike) in [
                        (0., 0., 0.),
                        (crate::combat::FLASH_TIME, 0., 0.),
                        (0., crate::combat::RELOAD_TIME - 0.4, 0.),
                        (0., 0., crate::combat::STRIKE_TIME - 0.12),
                    ] {
                        g.flash = flash;
                        g.reload = reload;
                        g.strike = strike;
                        let arm = Pose::new(&g).sleeve();
                        assert!(
                            (0..arm.h).all(|y| arm.get(arm.w - 1, y) == 0)
                                && (0..arm.w).all(|x| arm.get(x, arm.h - 1) == 0),
                            "clipped sleeve at lens {}, stride {}, elevation {height}, reload {reload}, strike {strike}",
                            g.lens,
                            g.stride
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn sleeve_is_continuous_from_shoulder_to_hand() {
        let art = Art::default();
        let mut g = Game::default();
        g.scene = crate::game::Scene::Court;
        g.walking = true;
        for range in [1.45, 1.95, 3.15, 9.] {
            g.aim_range = range;
            for height in [-112., -55., 0., 45., 83.] {
                g.aim_height = height;
                for i in 0..=16 {
                    g.lens = super::super::CLOSE.lerp(1., i as f32 / 16.);
                    g.stride = i as f32 / 4.;
                    g.turn_lean = (g.stride * 3.).sin();
                    let pose = Pose::new(&g);
                    let arm = pose.sleeve();
                    // The inner edges of the sleeves and the collar overlap
                    // below the cuff, including when the wrist is raised.
                    for y in 176.max(pose.wrist.y.ceil() as i32 + 5)..226 {
                        let right = (110..arm.w).rfind(|&x| arm.get(x, y) != 0).unwrap_or(110);
                        for x in 110..right {
                            assert!(
                                arm.get(x, y) != 0 || art.coat.get(x + coat::MARGIN, y) != 0,
                                "gap between sleeves at {x},{y}, range {range}, height {height}, sample {i}"
                            );
                        }
                    }
                    let joints = [SHOULDER, pose.elbow, pose.wrist, pose.palm];
                    for pair in joints.windows(2) {
                        let across = (pair[1] - pair[0]).normalize().perp();
                        for j in 0..=16 {
                            let at = pair[0].lerp(pair[1], j as f32 / 16.);
                            for offset in -3..=3 {
                                // Check the sleeve itself. The near coat can
                                // otherwise conceal a break at the shoulder.
                                let point = (at + across * offset as f32).floor().as_ivec2();
                                assert_ne!(
                                    arm.get(point.x, point.y),
                                    0,
                                    "hole at {point:?}, range {range}, height {height}, sample {i}"
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}
