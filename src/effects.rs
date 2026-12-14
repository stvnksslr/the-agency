//! Visual feedback for the encounters. Paint warning marks on the actual
//! floor. Characters and furniture hide them naturally as the camera moves.
use crate::{
    combat::{Phase, RUSH_RADIUS, SEAL_RADIUS, rush_distance},
    game::{Game, Panel, Scene},
};
use agency_camera_study::ink::*;
use bevy::prelude::*;
use std::f32::consts::TAU;

#[derive(Component)]
pub struct Floor {
    pub image: Handle<Image>,
    pub clean: Plate,
}

#[derive(Clone, Copy, PartialEq)]
struct Warning {
    phase: Phase,
    from: Vec2,
    to: Vec2,
    q: f32,
}

impl Warning {
    fn for_game(g: &Game) -> Option<Self> {
        use Phase::*;
        let b = g.boss?;
        if g.scene != Scene::Suite
            || g.panel != Panel::None
            || !matches!(b.phase, Mark | Rush | Seal | Burst)
        {
            return None;
        }
        Some(Self {
            phase: b.phase,
            from: match b.phase {
                Mark => b.start,
                Rush => g.foe.pos,
                _ => b.target,
            },
            to: b.target,
            q: b.fraction(),
        })
    }

    fn paint(self, ground: &Plate) -> Plate {
        let mut p = ground.clone();
        let circle = matches!(self.phase, Phase::Seal | Phase::Burst);
        let radius = if circle { SEAL_RADIUS } else { RUSH_RADIUS };
        let axis = (self.to - self.from).normalize_or(Vec2::Y);
        let len = self.from.distance(self.to);
        let pitch = len / (len / 0.44).ceil().max(1.);
        let center = vec2(p.w as f32 * 0.5, 0.);
        let margin = Vec2::splat(radius + 0.26);
        let lo = (center + (self.from.min(self.to) - margin) * 50.)
            .floor()
            .as_ivec2()
            .max(IVec2::ZERO);
        let hi = (center + (self.from.max(self.to) + margin) * 50.)
            .ceil()
            .as_ivec2()
            .min(ivec2(p.w, p.h));
        let burst = self.phase == Phase::Burst;
        for y in lo.y..hi.y {
            for x in lo.x..hi.x {
                let at = (vec2(x as f32, y as f32) - center) / 50.;
                let rel = at - self.from;
                let d = if circle {
                    rel.length()
                } else {
                    rush_distance(self.from, self.to, at)
                };
                let edge = d - radius;
                if edge > 0.22 {
                    continue;
                }
                let base = ground.get(x, y);
                let mut ink = if edge.abs() < 0.041 {
                    0xff8b6d
                } else if edge.abs() < 0.093 {
                    0x4c0f24
                } else if edge < 0. {
                    let k = (1. + edge / radius).powi(4);
                    mix(base, 0xd91d31, 0.18 + 0.44 * k)
                } else {
                    mix(base, 0xff3924, (0.21 - edge).max(0.) * 1.10)
                };
                if circle {
                    // The gold ring reaches the boundary at the instant the
                    // seal erupts. Twelve silver lozenges mark the perimeter.
                    let wedge = rel.to_angle() * 12. / TAU;
                    let tangent = (wedge - wedge.round()).abs();
                    let gem = edge.abs() * 5.8 + tangent * 8.;
                    let band = (d - radius * self.q).abs();
                    if gem < 1.35 {
                        ink = if gem < 0.78 { 0xffe7bb } else { 0x471420 };
                    } else if burst {
                        let wave = (d - 1.81 * self.q).abs();
                        if wave < 0.085 {
                            ink = 0xffeb93;
                        } else if edge < 0. {
                            ink = mix(ink, 0xff923e, 0.69);
                        }
                    } else if band < 0.044 && tangent > 0.076 {
                        ink = 0xffdf80;
                    } else if band < 0.17 && d < radius {
                        ink = mix(ink, 0xff7742, (0.17 - band) * 3.9);
                    } else if (d - 0.24).abs() < 0.033 || d < 0.105 {
                        ink = 0xffad52;
                    }
                } else if pitch > 0. {
                    // Chevrons point from Vale toward the end of his rush.
                    let a = axis.dot(rel);
                    let b = axis.perp_dot(rel).abs();
                    let t = a + b * 0.72;
                    if (0.0..=len).contains(&t) && b < 0.29 {
                        let arrow = (t.rem_euclid(pitch) - pitch * 0.62).abs();
                        if arrow < 0.095 {
                            ink = if arrow > 0.047 {
                                0x391024
                            } else if t < len * self.q || self.phase == Phase::Rush {
                                0xffdf8c
                            } else {
                                0xff6747
                            };
                        }
                    }
                }
                p.dot(
                    x,
                    y,
                    if burst {
                        mix(ink, base, self.q * self.q)
                    } else {
                        ink
                    },
                );
            }
        }
        p
    }
}

pub fn install(app: &mut App) {
    app.add_systems(Update, floor.in_set(crate::CaseSet::Draw));
}

fn floor(
    g: Res<Game>,
    floor: Single<&Floor>,
    mut images: ResMut<Assets<Image>>,
    mut last: Local<Option<Warning>>,
) {
    let mark = Warning::for_game(&g);
    if *last == mark {
        return;
    }
    *last = mark;
    let data = match mark {
        Some(mark) => mark.paint(&floor.clean).bytes(),
        None => floor.clean.bytes(),
    };
    images.get_mut(&floor.image).unwrap().data = Some(data);
}

/// Catch a hit on silhouette edges, eyes and folds without obscuring the face.
pub fn impact(p: &mut Plate, hit: f32, glow: Ink) {
    if hit <= 0. {
        return;
    }
    let energy = (hit / 0.24).min(1.).powi(2);
    for y in 0..p.h {
        for x in 0..p.w {
            let ink = p.get(x, y);
            if ink == 0 {
                continue;
            }
            let rim = p.get(x - 2, y) == 0 || p.get(x + 2, y) == 0 || p.get(x, y - 2) == 0;
            let light = (((ink >> 16) & 255) + ((ink >> 8) & 255) + (ink & 255)) as f32 / 765.;
            let mix_in = if rim {
                0.97
            } else {
                0.04 + light.min(0.7) * 0.91
            };
            p.dot(x, y, mix(ink, glow, energy * mix_in));
        }
    }
}

/// A deterministic front burns up the coat. Fragments rise from the same
/// source pixel for their whole life so the effect holds still during pause.
pub fn ash(p: &mut Plate, q: f32, cold: bool) {
    let original = p.clone();
    p.px.fill(0);
    let (bright, ember, coal) = if cold {
        (0xf2fff5, 0x72d7bc, 0x18485b)
    } else {
        (0xfff2ad, 0xff7138, 0x602133)
    };
    for y in 0..p.h {
        for x in 0..p.w {
            let c = original.get(x, y);
            if c == 0 {
                continue;
            }
            let n = hash(x, y);
            let altitude = 1. - y as f32 / p.h as f32;
            let noise = (hash(x / 8, y / 6) % 101) as f32 / 100.;
            let grit = (hash(x / 2, y / 2) % 101) as f32 / 100.;
            let curl = ((x as f32 * 0.16 + altitude * 13.).sin() + 1.) * 0.04;
            let time = 0.62 * altitude + 0.12 * noise + 0.086 * grit + curl;
            let age = q * 1.18 - time;
            if age < 0. {
                let ink = if age > -0.024 {
                    mix(ember, bright, noise)
                } else if age > -0.09 {
                    mix(coal, ember, (age + 0.09) * 13.)
                } else if age > -0.155 {
                    mix(c, coal, (age + 0.155) * 12.)
                } else {
                    c
                };
                p.dot(x, y, ink);
            } else if n % 41 == 0 && age < 0.30 {
                let progress = age / 0.30;
                let drift = progress * ((n % 51) as f32 - 25.)
                    + 8. * (age * 19. + curl * 41.).sin() * progress;
                let u = x + drift as i32;
                let v = y - (progress * (40. + (n % 36) as f32)) as i32;
                let fleck = if progress < 0.16 {
                    bright
                } else if progress < 0.6 {
                    ember
                } else {
                    coal
                };
                p.rect(u, v, if n % 3 == 0 { 2 } else { 1 }, 2, fleck);
                if progress < 0.5 {
                    p.dot(u, v - 1, bright);
                }
            }
        }
    }
}

/// The silver moth survives its owner. It drops from the lapel onto the rug
/// as a separate piece of the 3D set. The mixer uses the same contact time.
pub const RELEASE: f32 = 0.70;
pub const LANDING: f32 = RELEASE + 0.59;
pub const BOUNCE: f32 = 0.137;

pub fn silver_moth() -> Plate {
    let mut p = Plate::new(24, 16, 0);
    crate::decor::moth(&mut p, 12, 8, 0x3a2734);
    crate::decor::moth(&mut p, 12, 7, 0xefe5c5);
    for d in [-1, 1] {
        p.line(12 + d, 7, 12 + d * 9, 2, 0xfffff4);
        p.line(12 + 5 * d, 11, 12 + d * 3, 10, 0x977964);
        p.dot(12 + 6 * d, 5, 0x6c5d60);
    }
    p.rect(11, 5, 2, 7, 0xd5ac68);
    p.rect(11, 5, 1, 4, 0xffffd2);
    p
}

/// The brass lamp catches the metal for a fraction of a second as the pin
/// comes to rest. Keep the highlight small and on the plane of the floor.
pub fn shine(g: &Game) -> f32 {
    use agency_camera_study::lens::smooth;
    if g.instant {
        return 0.;
    }
    let t = g.foe.dissolve - LANDING;
    smooth(t / 0.046) * (1. - smooth((t - 0.046) / 0.236))
}
pub fn glint() -> Plate {
    let mut p = Plate::new(19, 19, 0);
    for dy in -9i32..=9 {
        for dx in -9i32..=9 {
            let (u, v) = (dx.abs(), dy.abs());
            let k = u.max(v) + 5 * u.min(v);
            if k <= 9 {
                p.dot(9 + dx, 9 + dy, if k < 6 { 0xffffeb } else { 0xf6c075 });
            }
        }
    }
    p
}

pub fn falling_pin(g: &Game, yaw: f32) -> Transform {
    let base = crate::shot::point(g.foe_position(), 0., g.scene);
    let flight = LANDING - RELEASE;
    let time = (g.foe.dissolve - RELEASE).max(0.);
    let q = (time / flight).min(1.);
    let bounce = ((time - flight) / BOUNCE).clamp(0., 1.);
    let height =
        0.021 + 4.905 * (flight * flight - time * time).max(0.) + 0.092 * bounce * (1. - bounce);
    let turn = Quat::from_rotation_y(yaw);
    let pixel = 2.76 / crate::cast::HEIGHT as f32;
    let pos = vec3(
        19. * pixel + 0.10 * q + 0.029 * bounce,
        height,
        0.039 + 0.207 * q + 0.06 * bounce,
    );
    let angle = -std::f32::consts::FRAC_PI_2 * agency_camera_study::lens::smooth(q);
    let roll = if g.instant {
        0.
    } else {
        (q * 5.78 + bounce * 0.31).min(6.09)
    };
    Transform::from_translation(base + turn * pos)
        .with_scale(vec3(24. * pixel, 16. * pixel, 1.))
        .with_rotation(turn * Quat::from_rotation_x(angle) * Quat::from_rotation_z(roll))
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{Cue, Input};

    #[test]
    fn gleam_is_local_to_the_first_contact_and_obeys_instant_mode() {
        let mut g = Game::default();
        for t in [-0.2, 0., 0.31, 1.] {
            g.foe.dissolve = LANDING + t;
            assert_eq!(shine(&g), 0.);
        }
        g.foe.dissolve = LANDING + 0.05;
        assert!(shine(&g) > 0.99);
        g.instant = true;
        assert_eq!(shine(&g), 0.);
    }

    #[test]
    fn the_moth_lands_once_with_no_drift_when_the_case_is_paused() {
        for fps in [20, 30, 60, 120] {
            let mut g = Game::default();
            g.scene = Scene::Suite;
            g.begin_boss();
            g.foe.hp = 0;
            g.instant = fps == 60;
            g.lens = 1.;
            g.foe.hit = 0.24;
            let boss = g.boss.as_mut().unwrap();
            boss.phase = Phase::Ash;
            boss.duration = crate::combat::ASH_TIME;
            let mut contacts = 0;
            for frame in 0..fps * 2 {
                let before = g.foe.dissolve;
                if frame == fps {
                    g.panel = Panel::Pause;
                    for _ in 0..fps / 2 {
                        g.tick(&Input::default(), 1. / fps as f32);
                        assert_eq!(before, g.foe.dissolve);
                        assert!(!g.sound.contains(&Cue::Brooch));
                    }
                    g.panel = Panel::None;
                }
                g.tick(&Input::default(), 1. / fps as f32);
                if frame == 0 {
                    assert_eq!(g.lens == 0., g.instant);
                }
                if g.sound.contains(&Cue::Brooch) {
                    contacts += 1;
                    assert!(before < LANDING && g.foe.dissolve >= LANDING);
                    let floor = falling_pin(&g, 0.).translation.y - g.scene.origin().y;
                    assert!((0.02..0.05).contains(&floor));
                    assert_eq!(g.foe.hit, 0.);
                }
                if g.scene == Scene::Report {
                    break;
                }
            }
            assert_eq!(contacts, 1);
            assert_eq!(g.scene, Scene::Report);
        }
    }

    #[test]
    fn floor_marks_the_exact_rush_and_seal_boundaries() {
        let mut g = Game::default();
        g.scene = Scene::Suite;
        g.begin_boss();
        let clean = Plate::new(530, 370, 0x343434);
        for (phase, radius) in [(Phase::Mark, RUSH_RADIUS), (Phase::Seal, SEAL_RADIUS)] {
            let b = g.boss.as_mut().unwrap();
            b.start = vec2(0., 2.);
            b.target = vec2(0., 4.);
            b.phase = phase;
            b.elapsed = 0.71;
            let mark = Warning::for_game(&g).unwrap();
            let image = mark.paint(&clean);
            for sign in [-1., 1.] {
                let coord = |d: f32| (265. + d * sign * 50.).round() as i32;
                // At the cardinal points of the seal there is an ivory diamond.
                let expected = if phase == Phase::Seal {
                    0xffe7bb
                } else {
                    0xff8b6d
                };
                assert_eq!(image.get(coord(radius), 200), expected);
                assert_ne!(
                    image.get(coord(radius - 0.26), 200),
                    clean.get(coord(radius - 0.26), 200)
                );
                assert_eq!(
                    image.get(coord(radius + 0.29), 200),
                    clean.get(coord(radius + 0.29), 200)
                );
            }
            g.panel = Panel::Inventory;
            assert!(Warning::for_game(&g).is_none());
            g.panel = Panel::None;
        }
    }
}
