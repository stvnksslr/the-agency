//! Original score in D minor. The four descending notes of the case theme
//! are played on damped keys, then answered by glass in the upper register.
//! The transport continues across doors so a room change never resets a bar.
use super::{HZ, dsp::*};
use crate::{
    case::Fact,
    game::{Game, Scene},
};
use bevy::prelude::*;

const STEP: u64 = 20160; // 420 ms, an eighth note at the case tempo

#[derive(Clone, Copy)]
pub(super) struct Theme {
    tension: f32,
    combat: f32,
    pulse: f32,
    rage: f32,
    report: bool,
    lost: bool,
}
impl Theme {
    pub fn new(g: &Game) -> Self {
        let tension = if g.scene == Scene::Report {
            0.
        } else if g.file.ready() || g.scene == Scene::Suite {
            1.
        } else if g.file.has(Fact::Prints) || matches!(g.scene, Scene::Vacant | Scene::Basement) {
            0.73
        } else if g.file.count() > 1 {
            0.46
        } else {
            0.12
        };
        let combat = if !g.threat() {
            0.
        } else if g.boss.is_some() {
            1.
        } else {
            0.63
        };
        let rage = if g.boss.is_some_and(|b| b.enraged) && g.threat() {
            1.
        } else {
            0.
        };
        Self {
            tension,
            combat,
            pulse: if g.critical() {
                1.
            } else if g.foe.alert || g.foe.hp == 0 {
                0.
            } else {
                g.foe.noise * 0.66
            },
            rage,
            report: g.scene == Scene::Report,
            lost: g.health <= 0,
        }
    }
}

#[derive(Clone, Copy)]
enum Timbre {
    Felt,
    Glass,
    Bass,
    Bow,
}

fn pitch(note: i32) -> f32 {
    440. * 2_f32.powf((note - 69) as f32 / 12.)
}

struct Key {
    age: f32,
    duration: f32,
    attack: f32,
    at: Vec2,
    phase: [Vec2; 4],
    ratio: [Vec2; 4],
    tail: f32,
    hammer: f32,
    noise: Noise,
    body: Filter,
}
impl Key {
    /// Four independently damped partials. The small difference in string
    /// lengths gives the notes a slow beating, especially in the bass.
    fn new(note: i32, level: f32, tone: Timbre, side: f32) -> Self {
        let (life, rise, decay, partial, harmonics) = match tone {
            Timbre::Felt => (
                5.1,
                0.009,
                1.20,
                [0.91, 0.31, 0.38, 0.174],
                [1., 1.0023, 2.005, 3.017],
            ),
            Timbre::Glass => (
                4.9,
                0.027,
                0.77,
                [1., 0.26, 0.15, 0.031],
                [1., 1.003, 2.993, 6.77],
            ),
            Timbre::Bass => (
                2.62,
                0.012,
                1.46,
                [0.92, 0.69, 0.21, 0.09],
                [1., 2.002, 3.001, 4.14],
            ),
            Timbre::Bow => (
                5.84,
                1.62,
                0.12,
                [0.73, 0.48, 0.22, 0.138],
                [1., 0.9971, 2.009, 3.011],
            ),
        };
        let hz = pitch(note);
        let ratio = std::array::from_fn(|i| {
            let damp = (-decay * (1. + [0., 0.13, 1.29, 3.91][i]) / HZ as f32).exp();
            Vec2::from_angle(std::f32::consts::TAU * hz * harmonics[i] / HZ as f32) * damp
        });
        Self {
            age: 0.,
            duration: life,
            attack: rise,
            at: pan(side) * level,
            phase: partial.map(|weight| vec2(weight, 0.)),
            ratio,
            tail: 1.,
            hammer: match tone {
                Timbre::Felt => 1.43,
                Timbre::Bass => 0.94,
                _ => 0.,
            },
            noise: Noise::new(note as u32 * 12412),
            body: default(),
        }
    }
    fn next(&mut self) -> Vec2 {
        let mut total = 0.;
        for (v, step) in self.phase.iter_mut().zip(self.ratio) {
            *v = step.rotate(*v);
            total += v.y;
        }
        if self.hammer > 0. && self.age < 0.089 {
            let noise = self.body.follow(self.noise.next(), 0.11);
            total += noise * self.hammer * envelope(self.age, 0.002, 0.089);
        }
        let attack = (self.age / self.attack).min(1.);
        let release = ((self.duration - self.age) / (self.duration * 0.37)).clamp(0., 1.);
        self.age += 1. / HZ as f32;
        self.at * (total * attack * release * self.tail)
    }
}

struct Measure {
    root: i32,
    chord: [i32; 3],
    phrase: [i32; 4],
}
// Phrases enter on beat one, the "and" of two, three, and the "and" of
// four. Resting for whole bars leaves the glass and the rain in the clear.
const fn bar(root: i32, chord: [i32; 3], phrase: [i32; 4]) -> Measure {
    Measure {
        root,
        chord,
        phrase,
    }
}
const VERSE: [Measure; 16] = [
    bar(38, [53, 57, 64], [74, 69, 65, 64]),
    bar(34, [53, 57, 62], [0, 0, 0, 0]),
    bar(41, [57, 60, 67], [0, 69, 72, 0]),
    bar(36, [52, 55, 62], [67, 0, 64, 0]),
    bar(38, [53, 57, 64], [0, 0, 0, 0]),
    bar(33, [52, 58, 62], [65, 64, 62, 0]),
    bar(34, [50, 53, 60], [0, 0, 0, 69]),
    bar(33, [52, 55, 61], [0, 0, 0, 0]),
    bar(38, [53, 57, 60], [74, 69, 65, 64]),
    bar(41, [52, 57, 60], [0, 0, 0, 0]),
    bar(43, [53, 58, 62], [70, 0, 67, 0]),
    bar(34, [53, 57, 62], [0, 0, 65, 0]),
    bar(36, [52, 55, 62], [64, 0, 0, 0]),
    bar(33, [52, 55, 61], [0, 0, 0, 0]),
    bar(38, [53, 57, 64], [62, 0, 69, 0]),
    bar(38, [50, 57, 64], [0, 0, 0, 0]),
];

pub(super) struct Score {
    sample: u64,
    voices: Vec<Key>,
    tension: Filter,
    combat: Filter,
    pulse: Filter,
    rage: Filter,
    hush: Filter,
    rumble: Osc,
    cello: Osc,
    fifth: Osc,
    second: Osc,
    sway: Osc,
    tremolo: Osc,
    heartbeat: Osc,
    release: bool,
}

impl Default for Score {
    fn default() -> Self {
        Self {
            sample: 0,
            voices: Vec::with_capacity(28),
            tension: default(),
            combat: default(),
            pulse: default(),
            rage: default(),
            hush: default(),
            rumble: default(),
            cello: default(),
            fifth: default(),
            second: default(),
            sway: default(),
            tremolo: default(),
            heartbeat: default(),
            release: false,
        }
    }
}

impl Score {
    pub fn restart(&mut self) {
        self.sample = 0;
        self.release = false;
        self.fade();
    }
    fn fade(&mut self) {
        for v in &mut self.voices {
            v.tail = 0.998;
        }
    }
    fn strike(&mut self, note: i32, gain: f32, color: Timbre, side: f32) {
        if note > 0 && gain > 0.0001 && self.voices.len() < 28 {
            self.voices.push(Key::new(note, gain, color, side));
        }
    }
    fn arrange(&mut self, t: Theme) {
        use Timbre::*;
        let n = self.sample / STEP;
        let i = (n / 8) as usize % VERSE.len();
        let step = n % 8;
        let m = &VERSE[i];
        let alt = n / 128 % 2 == 1;
        if t.report {
            if n == 0 {
                self.strike(38, 0.072, Bass, -0.08);
                self.strike(53, 0.048, Bow, -0.42);
                self.strike(57, 0.038, Bow, 0.32);
            }
            if n < 11 {
                self.strike(
                    [74, 0, 69, 0, 65, 64, 0, 62, 0, 0, 50][n as usize],
                    0.061,
                    Felt,
                    0.12,
                );
            } else if n.is_multiple_of(16) {
                self.strike(50, 0.031, Bow, -0.26);
            }
            return;
        }
        let calm = 1. - t.combat * 0.68;
        if step == 0 {
            self.strike(m.root, 0.046 + 0.023 * t.combat, Bass, -0.06);
            self.strike(m.chord[0] - 12, 0.028, Bow, -0.43);
            if !i.is_multiple_of(4) || t.tension > 0.3 {
                self.strike(m.chord[1], 0.014 + 0.015 * t.tension, Bow, 0.40);
            }
            if i.is_multiple_of(4) {
                self.strike(m.chord[2], 0.037 * calm, Felt, -0.34);
            }
        }
        if let Some(j) = [0, 3, 4, 7].iter().position(|v| *v == step) {
            let n = m.phrase[j];
            if n > 0 {
                self.strike(n, calm * if j == 0 { 0.060 } else { 0.043 }, Felt, 0.19);
                if t.tension > 0.42 || alt {
                    self.strike(n + 12, calm * 0.012, Glass, -0.46);
                }
            }
        }
        if step == 5 && (alt || i % 3 == 2) {
            self.strike(m.chord[1], 0.025 * calm, Glass, -0.29);
        }
        if t.combat > 0. {
            let n = if step.is_multiple_of(4) {
                m.root
            } else {
                m.root + 7
            };
            if step.is_multiple_of(2) || t.rage > 0. {
                self.strike(
                    n + 12,
                    if step % 2 == 1 { 0.025 } else { 0.049 } * t.combat,
                    Bass,
                    if step.is_multiple_of(4) { -0.12 } else { 0.16 },
                );
            }
        }
    }

    pub fn next(&mut self, t: Theme) -> Vec2 {
        if t.report && !self.release {
            self.sample = 0;
            self.fade();
            self.release = true;
        }
        if self.sample.is_multiple_of(STEP) {
            self.arrange(t);
        }
        let mut v = Vec2::ZERO;
        self.voices.retain_mut(|note| {
            if note.tail < 1. {
                note.tail *= 0.99945;
            }
            v += note.next();
            note.age < note.duration && note.tail > 0.001
        });
        let tension = self.tension.follow(t.tension, 0.000058);
        let combat = self.combat.follow(t.combat, 0.00017);
        let pulse = self.pulse.follow(t.pulse, 0.00015);
        let rage = self.rage.follow(t.rage, 0.000094);
        let dim = self.hush.follow(if t.lost { 0.85 } else { 0. }, 0.00026);
        let sway = self.sway.next(0.216);
        let tremolo = self.tremolo.next(5.18 + rage * 2.4);
        let drone = self.rumble.next(73.416 + 0.03 * sway);
        let cello = self.cello.next(146.83 + 0.37 * sway + 0.19 * tremolo);
        let fifth = self.fifth.next(219.86 + 0.52 * sway);
        let dissonance = self.second.next(155.56 + 0.71 * tremolo);
        let over =
            0.017 * tension * (0.84 + 0.16 * sway) + 0.024 * combat * (0.66 + 0.34 * tremolo);
        v += vec2(cello + 0.48 * fifth, 0.59 * cello + 0.96 * fifth) * over;
        v += vec2(0.92, 1.06) * dissonance * (0.011 * combat + 0.021 * rage) * (0.8 + 0.2 * sway);
        v += Vec2::splat(drone * (0.008 + 0.021 * tension + 0.018 * combat));
        let beat = (self.sample % (STEP * 2)) as f32 / HZ as f32;
        let throb = envelope(beat, 0.022, 0.32) + 0.63 * envelope(beat - 0.21, 0.026, 0.27);
        v += Vec2::splat(
            self.heartbeat.next(50. + throb * 19.)
                * throb
                * (0.084 * combat + 0.035 * rage + 0.065 * pulse),
        );
        self.sample += 1;
        v * (1. - dim)
    }
}
