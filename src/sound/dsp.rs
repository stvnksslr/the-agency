//! Small building blocks shared by the synth, Foley and room beds.
use super::HZ;
use bevy::prelude::{Vec2, vec2};
use std::f32::consts::TAU;

#[inline]
pub fn sin(cycles: f32) -> f32 {
    (TAU * cycles).sin()
}

/// A finite body with a soft onset and no discontinuity at either end.
#[inline]
pub fn envelope(t: f32, rise: f32, life: f32) -> f32 {
    if t <= 0. || t >= life {
        return 0.;
    }
    let attack = (t / rise).min(1.);
    let decay = 1. - ((t - rise) / (life - rise)).max(0.);
    attack * decay * decay
}

#[inline]
pub fn pan(p: f32) -> Vec2 {
    let p = p.clamp(-0.94, 0.94);
    vec2((1. - p).sqrt(), (1. + p).sqrt())
}

pub struct Noise(u32);
impl Noise {
    pub fn new(seed: u32) -> Self {
        Self(seed.max(1))
    }
    #[inline]
    pub fn next(&mut self) -> f32 {
        let mut n = self.0;
        n ^= n << 13;
        n ^= n >> 17;
        n ^= n << 5;
        self.0 = n;
        (n as i32) as f32 / 2147483648.
    }
}

#[derive(Default)]
pub struct Filter(f32);
impl Filter {
    #[inline]
    pub fn follow(&mut self, x: f32, k: f32) -> f32 {
        self.0 += (x - self.0) * k;
        self.0
    }
}

/// An oscillator holds a phase in cycles. Modulating the rate preserves
/// phase, including the glide between two chords and the Doppler drop.
#[derive(Default)]
pub struct Osc(f32);
impl Osc {
    #[inline]
    pub fn next(&mut self, hz: f32) -> f32 {
        self.0 += hz / HZ as f32;
        if self.0 >= 1. {
            self.0 -= 1.;
        }
        sin(self.0)
    }
}

struct Line {
    buffer: Box<[Vec2]>,
    index: usize,
    damp: Vec2,
}
impl Line {
    fn new(n: usize) -> Self {
        Self {
            buffer: vec![Vec2::ZERO; n].into_boxed_slice(),
            index: 0,
            damp: Vec2::ZERO,
        }
    }

    #[inline]
    fn tap(&mut self, x: Vec2) -> Vec2 {
        let delayed = self.buffer[self.index];
        self.buffer[self.index] = x;
        self.index += 1;
        if self.index == self.buffer.len() {
            self.index = 0;
        }
        self.damp += (delayed - self.damp) * 0.31;
        self.damp
    }
}

/// Four incommensurate paths. Orthogonal feedback spreads the early
/// reflections across the room while high frequencies decay first.
pub struct Space {
    lines: [Line; 4],
    feedback: [Vec2; 4],
}
impl Default for Space {
    fn default() -> Self {
        Self {
            lines: [1381, 1949, 2371, 3037].map(Line::new),
            feedback: [Vec2::ZERO; 4],
        }
    }
}
impl Space {
    pub fn next(&mut self, sent: Vec2, amount: f32) -> Vec2 {
        let [a, b, c, d] = std::array::from_fn(|j| self.lines[j].tap(sent + self.feedback[j]));
        let k = 0.5 * amount;
        self.feedback = [
            (a + b + c + d) * k,
            (a - b + c - d) * k,
            (a + b - c - d) * k,
            (a - b - c + d) * k,
        ];
        self.feedback[1] = vec2(self.feedback[1].y, self.feedback[1].x);
        let late = a - b + c;
        (late + vec2(d.y, d.x)) * 0.255
    }
}

#[derive(Default)]
pub struct Output {
    dc: Vec2,
    follower: f32,
}
impl Output {
    pub fn stage(&mut self, signal: Vec2) -> Vec2 {
        self.dc += (signal - self.dc) * 0.0022;
        let dry = signal - self.dc;
        // Gentler than clipping the transients. Couple the channels to
        // preserve the stereo position of a loud, off-axis impact.
        let level = dry.abs().max_element();
        self.follower += (level - self.follower)
            * if level > self.follower {
                0.012
            } else {
                0.00018
            };
        let v = dry * (1. + 1.1 * (self.follower - 0.35).max(0.)).recip();
        let excess = v.abs().max_element() - 0.409;
        if excess <= 0. {
            return v;
        }
        v * ((0.409 + 0.207 * (excess / 0.207).tanh()) / (0.409 + excess))
    }
}
