//! Each sound has an independent noise stream, motion envelope and position.
use super::{HZ, Perspective, Surface, Trigger, dsp::*};
use crate::game::{Cue, Scene};
use bevy::prelude::*;

pub(super) struct Voice {
    event: Trigger,
    sample: u32,
    life: f32,
    pitch: f32,
    noise: Noise,
    body: Filter,
    sub: Filter,
    grain: Filter,
    mids: Filter,
    pan: Vec2,
    target: Vec2,
    fading: bool,
    suspended: bool,
    envelope: f32,
    previous: Vec2,
    gain: f32,
    pub reverb: f32,
}

impl Voice {
    pub fn new(event: Trigger, seed: u32) -> Self {
        use Cue::*;
        let (life, send) = match event.cue {
            Motor => (4.27, 0.25),
            Thunder => (6.70, 0.46),
            Radio => (1.08, 0.14),
            Unlatch => (0.74, 0.24),
            CarDoor => (0.57, 0.37),
            Door => (0.83, 0.41),
            Knock => (0.93, 0.54),
            Step => (0.27, 0.31),
            Splash => (0.44, 0.24),
            Call => (0.52, 0.25),
            Lift => (1.92, 0.43),
            Cloth => (0.21, 0.08),
            Paper => (0.45, 0.11),
            Tap => (0.112, 0.05),
            Select => (0.27, 0.12),
            Back => (0.22, 0.1),
            Wrong => (0.46, 0.16),
            Open => (0.52, 0.16),
            Drop => (0.17, 0.09),
            Record => (1.24, 0.31),
            Pin => (0.23, 0.19),
            Advance => (0.49, 0.15),
            Develop => (1.84, 0.28),
            Shutter => (0.43, 0.29),
            Glass => (2.68, 0.67),
            Growl => (1.37, 0.47),
            Stir => (0.75, 0.37),
            Ammo => (0.47, 0.18),
            Reload => (crate::combat::RELOAD_TIME, 0.18),
            Dry => (0.14, 0.12),
            Strike => (0.33, 0.20),
            Windup => (0.73, 0.26),
            Claw => (0.33, 0.35),
            Fire => (0.56, 0.51),
            Hit => (0.39, 0.32),
            Hurt => (0.74, 0.42),
            Reveal => (2.28, 0.57),
            Rush => (0.60, 0.32),
            Mark => (if event.fast { 0.84 } else { 1.04 }, 0.43),
            Deflect => (0.58, 0.38),
            Scatter => (1.19, 0.39),
            Seal => (1.24, 0.47),
            Burst => (0.77, 0.55),
            Ward => (1.62, 0.54),
            Ash => (2.39, 0.58),
            Brooch => (0.54, 0.37),
            Bell => (3.2, 0.6),
            Lost => (2.68, 0.39),
            Heal => (1.06, 0.39),
        };
        let mut noise = Noise::new(seed);
        let pitch = 1.
            + noise.next()
                * match event.cue {
                    Step | Splash | Windup | Growl | Hit => 0.084,
                    Paper | Fire | Tap | Cloth | Door | Unlatch | CarDoor | Strike | Stir => 0.036,
                    _ => 0.,
                };
        Self {
            event,
            sample: 0,
            life,
            noise,
            pitch,
            body: default(),
            sub: default(),
            grain: default(),
            mids: default(),
            pan: Vec2::ONE,
            target: Vec2::ONE,
            gain: 1.,
            fading: false,
            suspended: false,
            envelope: 1.,
            previous: Vec2::ZERO,
            reverb: send,
        }
    }

    pub fn update(&mut self, p: &Perspective, reset: bool) {
        use Cue::*;
        let c = self.event.cue;
        let enemy = matches!(
            c,
            Knock
                | Stir
                | Growl
                | Windup
                | Claw
                | Mark
                | Hit
                | Deflect
                | Reveal
                | Rush
                | Scatter
                | Ash
                | Brooch
        );
        let synced = c.follows_animation();
        self.suspended = p.hold && synced;
        if reset
            || p.mute
            || c == Lost && !p.down
            || c == Windup && !p.winding_up
            || p.down && synced
            || matches!(c, Motor | Unlatch | CarDoor) && p.scene != Scene::Arrival
            || enemy && p.scene != self.event.world && p.scene != Scene::Report
        {
            self.fading = true;
        }
        let azimuth = match c {
            Motor => p.car,
            Unlatch | CarDoor => -0.10,
            Step | Splash => self.event.side * 0.116,
            Thunder => -0.25,
            _ if enemy => p.enemy,
            _ => 0.,
        };
        let gain = if c == Thunder {
            match p.scene {
                Scene::Basement => 0.23,
                Scene::Studio => 0.34,
                _ if p.scene.outside() => 1.,
                _ => 0.61,
            }
        } else {
            1.
        };
        self.target = pan(azimuth) * gain;
        if self.sample == 0 {
            self.pan = self.target;
        }
        if p.paused && matches!(c, Step | Splash | Cloth) {
            self.fading = true;
        }
    }

    pub fn prominent(&self) -> bool {
        matches!(
            self.event.cue,
            Cue::Fire
                | Cue::Mark
                | Cue::Growl
                | Cue::Seal
                | Cue::Reveal
                | Cue::Hurt
                | Cue::Lift
                | Cue::Ward
        ) && !self.suspended
            && self.sample < HZ * 27 / 100
    }
    pub fn alive(&self) -> bool {
        self.gain > 0. && self.sample < (self.life * HZ as f32) as u32
    }

    pub fn next(&mut self, duck: f32) -> Vec2 {
        use Cue::*;
        // A 5 ms taper on the last sample prevents a click while retaining
        // the exact phase, filters and noise stream for the next frame.
        if self.suspended && !self.fading {
            self.envelope = (self.envelope - 1. / 240.).max(0.);
            return self.previous * self.envelope;
        }
        if !self.fading {
            self.envelope = (self.envelope + 1. / 240.).min(1.);
        }
        let t = self.sample as f32 / HZ as f32;
        self.sample += 1;
        self.pan += (self.target - self.pan) * 0.0017;
        if self.fading {
            self.gain = (self.gain - 0.001).max(0.);
        }
        let noise = self.noise.next();
        let mid = self.mids.follow(noise, 0.25);
        let brown = self.body.follow(mid, 0.036);
        let sub = self.sub.follow(brown, 0.009);
        let grain = self.grain.follow(noise, 0.61);
        let x = Sound {
            t,
            d: self.life,
            pitch: self.pitch,
            mid,
            brown,
            sub,
            grain,
        };
        let c = self.event.cue;
        let (mono, level) = match c {
            Thunder | Motor | Radio | Unlatch | CarDoor | Door | Call | Lift | Splash | Step
            | Cloth => (x.field(self.event), if c == Call { 1. } else { duck }),
            Tap | Select | Wrong | Back | Paper | Open | Drop | Record | Shutter | Advance
            | Pin | Glass | Develop => (x.desk(c), 1.),
            _ => (
                x.encounter(c),
                if matches!(c, Lost | Bell | Heal) {
                    1.
                } else {
                    duck
                },
            ),
        };
        let balance = match c {
            Fire => 0.65,
            Hit => 0.73,
            Step | Splash => 0.81,
            Reveal | Thunder | Glass => 0.79,
            Seal | Mark | Ward | Burst | Rush => 0.89,
            _ => 1.,
        };
        let mut position = self.pan * balance;
        if matches!(c, Thunder | Rush | Scatter | Paper | Open) {
            let shift = match c {
                Thunder => 0.47 * (t * 0.83).sin(),
                Rush => 0.49 * sin(t * 1.47),
                Scatter => 0.56 * sin(t * 1.68),
                _ => 0.31 * (t / self.life * 2. - 1.),
            };
            position *= vec2(1. - shift, 1. + shift);
        }
        let gate = (t * 1100.).min(1.) * ((self.life - t) * 85.).clamp(0., 1.);
        self.previous = position * (level * gate * self.gain * mono);
        self.previous * self.envelope
    }
}

struct Sound {
    t: f32,
    d: f32,
    pitch: f32,
    grain: f32,
    mid: f32,
    brown: f32,
    sub: f32,
}
impl Sound {
    fn env(&self, at: f32, a: f32, d: f32) -> f32 {
        envelope(self.t - at, a, d)
    }
    fn note(&self, at: f32, hz: f32) -> f32 {
        sin((self.t - at) * self.pitch * hz)
    }
    fn tone(&self, hz: f32) -> f32 {
        self.note(0., hz)
    }
    fn metal(&self, at: f32, hz: f32, d: f32) -> f32 {
        self.env(at, 0.004, d) * (self.note(at, hz) + 0.41 * self.note(at, 2.011 * hz))
            + self.env(at, 0.001, d * 0.31) * 0.23 * self.note(at, 3.094 * hz)
    }
    fn clack(&self, at: f32, hz: f32) -> f32 {
        self.env(at, 0.001, 0.036) * (self.note(at, hz) * 0.37 + 0.84 * self.grain)
            + self.env(at, 0.001, 0.104) * (self.note(at, hz * 0.43) * 0.29 + self.brown)
    }
    fn field(&self, event: Trigger) -> f32 {
        use Cue::*;
        let t = self.t;
        match event.cue {
            Thunder => {
                let thunder = self.env(0., 0.19, 4.78)
                    + self.env(0.33, 0.089, 2.91) * 0.66
                    + self.env(1.33, 0.48, 4.51) * 0.79
                    + self.env(3.13, 0.55, 3.55) * 0.39;
                let crack = self.env(0.071, 0.013, 0.79) + self.env(0.36, 0.04, 0.47) * 0.36;
                let swell = 1. + 0.12 * self.tone(3.41) + 0.086 * self.tone(5.87);
                let roll = 1.23 * self.sub
                    + 0.114 * self.brown
                    + 0.024 * sin(48. * t - 0.72 * t * t)
                    + 0.015 * self.tone(62.41);
                roll * thunder * swell + crack * (0.24 * self.mid + 0.53 * self.brown)
            }
            Motor => {
                // Allow the engine to settle after the wheels stop. Integrating
                // the pitch ramp keeps phase continuous as the car idles.
                let idle_at = crate::arrival::PARK + 0.09;
                let drive = (1. - t / idle_at).max(0.);
                let coast = t.min(idle_at);
                let rev = coast * (94. - 9.85 * coast) + (t - coast) * (94. - 19.7 * coast);
                let idle =
                    (0.18 + 0.82 * (t / 1.82).min(1.)) * (1. - ((t - 2.77) / 0.355).clamp(0., 1.));
                let engine = sin(rev)
                    + 0.56 * sin(2.012 * rev)
                    + 0.31 * sin(3. * rev)
                    + 0.17 * sin(4.007 * rev)
                    + 2.16 * self.brown;
                let tires = (self.mid * 0.18 + self.brown * 0.28)
                    * self.env(0., 1.29, crate::arrival::PARK);
                let brake = self.env(1.89, 0.29, 0.84)
                    * (0.013 * sin(t * 1082. - t * t * 71.) + 0.19 * self.brown);
                idle * (0.059 + 0.006 * self.tone(11.6)) * engine + tires * (1. + drive) + brake
            }
            Radio => {
                let key = self.clack(0., 1482.) + self.clack(0.83, 1396.) * 0.61;
                let squelch = (self.mid - self.brown)
                    * self.env(0.012, 0.033, 0.78)
                    * (0.26 + 0.16 * self.tone(12.));
                let ping = self.env(0.17, 0.01, 0.194) * self.note(0.17, 984.)
                    + self.env(0.29, 0.01, 0.21) * self.note(0.29, 741.);
                key * 0.17 + squelch + ping * 0.069
            }
            Unlatch => {
                let catch = 0.20 * self.clack(0., 1214.) + 0.14 * self.clack(0.047, 726.);
                let gasket = self.env(0.055, 0.015, 0.22)
                    * (self.brown * 0.54 + self.mid * 0.16 + self.note(0.055, 122.) * 0.10);
                let hinge = self.env(0.10, 0.115, 0.40)
                    * (0.013 * sin(t * 163. + 18. * t * t) + self.brown * 0.104);
                catch + gasket + hinge + 0.053 * self.clack(0.625, 436.)
            }
            CarDoor => {
                // The first low transient is at the latch, on the frame of
                // contact. The hollow body and glass rattle die away after.
                self.env(0., 0.003, 0.39)
                    * (self.note(0., 79.) * 0.20 + self.brown * 0.71 + self.mid * 0.26)
                    + self.clack(0.009, 649.) * 0.174
                    + self.clack(0.045, 969.) * 0.069
                    + self.env(0.025, 0.006, 0.28) * self.note(0.025, 132.) * 0.064
            }

            Door => {
                let latch = self.clack(0., 1741.) + 0.72 * self.clack(0.049, 847.);
                let creak = self.env(0.048, 0.16, 0.57)
                    * (0.026 * sin(296. * t - 106. * t * t + 0.063 * self.tone(27.))
                        + self.brown * 0.21);
                let wood = self.env(0.273, 0.005, 0.53)
                    * (self.note(0.273, 85.) * 0.126
                        + self.note(0.273, 142.) * 0.072
                        + self.brown * 0.66);
                0.21 * latch + creak + wood + 0.16 * self.clack(0.316, 578.)
            }
            Step | Splash => {
                let shoe = self.env(0., 0.004, 0.17);
                let toe = self.env(0.061, 0.003, 0.139);
                let weight = if event.creeping {
                    0.29
                } else if event.running {
                    1.18
                } else {
                    0.94
                };
                let hp = self.mid - self.brown;
                let body = shoe
                    * (0.093 * sin((117. - t * 207.) * t * self.pitch) + self.brown * 0.75)
                    + toe * (self.brown * 0.27 + 0.041 * self.note(0.061, 95.));
                let ground = match event.surface {
                    Surface::Wet => {
                        (self.env(0.012, 0.024, 0.388) * 0.27 + toe * 0.09)
                            * hp
                            * (1. + 0.28 * self.tone(26.))
                            + self.env(0.113, 0.004, 0.14) * 0.029 * sin((592. + t * 427.) * t)
                    }
                    Surface::Carpet => {
                        self.env(0., 0.019, 0.17) * (0.083 * self.mid + 0.18 * self.brown)
                            - 0.39 * body
                    }
                    Surface::Wood => {
                        shoe * (0.083 * self.tone(176.) + 0.25 * self.brown)
                            + toe * 0.12 * self.mid
                            + 0.066 * self.clack(0.002, 754.)
                    }
                    Surface::Tile => {
                        self.clack(0.001, 1034.) * 0.17
                            + 0.077 * self.clack(0.070, 1224.)
                            + toe * 0.101 * hp
                    }
                };
                (body + ground) * weight
            }
            Cloth => {
                self.env(0., 0.054, 0.20)
                    * (0.091 * self.mid + 0.19 * self.brown)
                    * (1. + 0.18 * self.tone(42.))
            }
            Call => self.clack(0., 634.) * 0.24 + 0.088 * self.metal(0.047, 880., 0.458),
            Lift => {
                let cable = self.env(0., 0.084, 0.81)
                    * (self.brown * 0.39
                        + 0.086 * sin(60. * t + 26. * t * t)
                        + 0.034 * self.tone(119.39));
                let gates = self.clack(0., 483.) * 0.20
                    + self.clack(0.32, 378.) * 0.24
                    + self.clack(0.45, 279.) * 0.21;
                let bell =
                    0.119 * self.metal(0.21, 739.9, 1.43) + 0.051 * self.metal(0.231, 1108.7, 1.64);
                cable + gates + bell
            }
            _ => unreachable!(),
        }
    }

    fn desk(&self, c: Cue) -> f32 {
        use Cue::*;
        let t = self.t;
        match c {
            Tap => 0.071 * self.clack(0., 1350.) + 0.035 * self.metal(0., 880., 0.10),
            Select => {
                0.09 * self.clack(0., 1090.)
                    + 0.063 * self.metal(0., 659., 0.23)
                    + 0.047 * self.metal(0.067, 880., 0.20)
            }
            Back => {
                0.083 * self.clack(0., 711.)
                    + 0.056 * self.metal(0., 587., 0.177)
                    + 0.031 * self.metal(0.061, 440., 0.156)
            }
            Wrong => {
                0.17 * self.clack(0., 360.)
                    + 0.071 * self.metal(0., 246., 0.36)
                    + 0.076 * self.metal(0.086, 207., 0.35)
            }
            Open => {
                let zip = self.env(0.014, 0.107, 0.362)
                    * (self.mid * 0.26 + self.brown * 0.37)
                    * (0.74 + 0.23 * sin(t * (106. + 99. * t)));
                zip + 0.191 * self.clack(0., 972.)
                    + 0.21 * self.clack(0.294, 1371.)
                    + 0.088 * self.clack(0.34, 1097.)
            }
            Drop => 0.199 * self.clack(0., 451.) + 0.114 * self.clack(0.043, 740.),
            Paper | Record => {
                let leaf = self.env(0., 0.061, 0.31) + self.env(0.123, 0.017, 0.289) * 0.68;
                let paper = leaf
                    * (0.133 * self.mid + 0.065 * self.grain + 0.103 * self.brown)
                    * (0.86 + 0.22 * self.tone(17.7) + 0.12 * self.tone(61.));
                let stamp = 0.149 * self.clack(0.188, 515.);
                let noted = if c == Record {
                    0.083 * self.metal(0.206, 440., 0.78) + 0.069 * self.metal(0.374, 659.25, 0.86)
                } else {
                    0.
                };
                paper + stamp + noted
            }
            Advance => {
                let teeth = self.env(0., 0.027, 0.41)
                    * (0.11 * self.mid + 0.39 * self.brown)
                    * (0.81 + 0.66 * sin(t * 66. - t * t * 56.));
                teeth
                    + 0.20 * self.clack(0.001, 854.)
                    + 0.21 * self.clack(0.26, 1284.)
                    + 0.087 * self.clack(0.32, 1187.)
            }
            Pin => 0.184 * self.clack(0., 1396.) + 0.056 * self.metal(0.024, 1175., 0.20),
            Shutter => {
                0.297 * self.clack(0., 661.)
                    + 0.136 * self.clack(0.024, 1144.)
                    + 0.226 * self.clack(0.103, 1674.)
                    + 0.164 * self.clack(0.144, 765.)
                    + 0.171 * self.mid * self.env(0.04, 0.083, 0.34)
            }
            Develop => {
                let splash = self.env(0.16, 0.212, 1.41)
                    * (self.mid * 0.156 + self.brown * 0.431)
                    * (1. + 0.33 * self.tone(5.27));
                let mut bubbles = 0.;
                for (at, hz) in [
                    (0.22, 810.),
                    (0.467, 570.),
                    (0.614, 740.),
                    (0.886, 485.),
                    (1.11, 556.),
                ] {
                    let u = t - at;
                    bubbles += self.env(at, 0.011, 0.157) * sin((hz + u * 840.) * u) * 0.045;
                }
                self.clack(0., 746.) * 0.20
                    + splash
                    + bubbles
                    + 0.081 * self.metal(1.02, 587., 0.80)
                    + 0.153 * self.clack(1.16, 1948.)
            }
            Glass => {
                let halo = self.env(0., 0.286, 2.53)
                    * (0.049 * sin(t * 879.6 + 0.041 * self.tone(6.27)) + 0.26 * self.brown);
                0.086 * self.metal(0., 587.33, 2.18)
                    + 0.053 * self.metal(0.202, 880., 2.36)
                    + 0.030 * self.metal(0.398, 1318.51, 2.15)
                    + halo
            }
            _ => unreachable!(),
        }
    }

    fn encounter(&self, c: Cue) -> f32 {
        use Cue::*;
        let t = self.t;
        let u = t / self.d;
        let wings = |speed| {
            (0.60 + 0.40 * sin(speed * t + 0.11 * self.tone(9.))).powi(2)
                * (0.40 * self.mid + 0.93 * self.brown + 0.12 * self.tone(89.))
        };
        match c {
            Knock => {
                // A single blow to the wood, then the pipes ringing in the wall.
                self.env(0., 0.003, 0.27)
                    * (0.19 * self.tone(137.) + 0.082 * self.tone(218.) + 0.55 * self.brown)
                    + 0.10 * self.clack(0.004, 603.)
                    + self.env(0.016, 0.011, 0.58) * 0.097 * self.note(0.016, 72.)
                    + 0.033 * self.metal(0.052, 421., 0.84)
            }
            Stir => {
                self.env(0., 0.18, 0.72)
                    * (self.brown * 0.41 + self.mid * 0.093 + self.tone(101.) * 0.043)
                    * (0.73 + 0.22 * self.tone(17.))
            }
            Ammo => {
                0.13 * self.clack(0., 528.)
                    + 0.052 * self.metal(0.051, 2130., 0.18)
                    + 0.047 * self.metal(0.112, 1664., 0.24)
                    + 0.043 * self.metal(0.19, 2020., 0.24)
            }
            Reload => {
                // Catch, scrape of steel, the fresh magazine seating and
                // a short, brighter snap as the slide comes forward.
                0.19 * self.clack(0., 1460.)
                    + 0.12 * self.clack(0.073, 762.)
                    + self.env(0.065, 0.085, 0.26) * (0.14 * self.mid + 0.26 * self.brown)
                    + self.env(0.46, 0.15, 0.31) * (0.16 * self.mid + 0.29 * self.brown)
                    + 0.25 * self.clack(0.76, 612.)
                    + 0.06 * self.metal(0.76, 1290., 0.14)
                    + 0.17 * self.clack(0.96, 945.)
                    + 0.22 * self.clack(1.044, 1570.)
            }
            Dry => 0.21 * self.clack(0., 1920.) + 0.059 * self.clack(0.026, 810.),
            Strike => {
                self.env(0., 0.074, 0.31)
                    * (0.66 * self.brown + 0.19 * self.mid + 0.046 * sin(t * (158. - 216. * t)))
            }
            Growl => {
                let rasp = (self.tone(67.)
                    + 0.58 * self.tone(98.)
                    + 0.47 * self.tone(193.)
                    + 1.34 * self.brown)
                    .tanh();
                self.env(0., 0.206, 1.37)
                    * (0.19 * rasp + 0.30 * self.brown)
                    * (0.88 + 0.16 * self.tone(12.1))
            }
            Windup => {
                self.env(0., 0.51, 0.73)
                    * (0.15 * sin(t * (78. + 44. * t)) + 0.20 * self.mid + 0.28 * self.brown)
            }
            Claw => {
                self.env(0., 0.047, 0.33)
                    * (0.29 * self.mid + 0.36 * self.brown + 0.082 * sin(t * (334. - 469. * t)))
            }
            Fire => {
                // A hard front, short low body and diffuse tail. The impact
                // has its own delayed attack so it remains identifiable.
                let snap = self.env(0., 0.0015, 0.047)
                    * ((self.grain * 0.34 + self.mid * 0.42) + 0.16 * sin((830. - t * 5320.) * t));
                let body = self.env(0.002, 0.005, 0.19)
                    * (0.281 * sin(t * (149. - t * 287.)) + self.mid * 0.58 + self.brown * 0.97);
                let room = self.env(0.025, 0.014, 0.52)
                    * (0.45 * self.brown + 0.087 * self.mid + 0.039 * self.tone(71.7));
                snap + body + room
            }
            Hit => {
                self.env(0.052, 0.004, 0.33)
                    * (self.brown * 1.46 + 0.156 * self.note(0.052, 109.) + self.mid * 0.26)
                    + 0.179 * self.clack(0.063, 1360.)
            }
            Hurt => {
                self.env(0., 0.012, 0.74)
                    * (0.176 * sin(119. * t - 43. * t * t)
                        + 0.12 * sin(t * (162. - t * 49.))
                        + 0.51 * self.brown)
            }
            Reveal => {
                let veil = self.env(0., 0.091, 1.86)
                    * (0.16 * sin((104. - t * 22.) * t)
                        + 0.091 * self.tone(73.41)
                        + 0.59 * self.brown);
                let shriek = self.env(0.11, 0.307, 1.83)
                    * (0.079 * sin(t * (432. - t * 77.) + 0.12 * self.tone(5.4))
                        + 0.033 * self.tone(310.));
                veil + shriek + self.env(0.156, 0.39, 2.12) * wings(4.69)
            }
            Mark => {
                let growl = self.env(0., self.d * 0.79, self.d)
                    * (0.146 * sin(t * (83. + u * 83.) + 0.053 * self.tone(21.))
                        + 0.079 * sin(t * (126. + u * 112.))
                        + self.brown * 0.89);
                growl + 0.102 * self.metal(0., 293., self.d * 0.91)
            }
            Rush => {
                self.env(0., 0.123, 0.59)
                    * (self.mid * 0.37 + self.brown * 0.92 + 0.148 * sin(t * (221. - t * 159.)))
            }
            Deflect => {
                self.env(0.043, 0.05, 0.52)
                    * (self.mid * 0.193 + 0.117 * sin(t * (1152. - t * 515.)))
                    + 0.11 * self.metal(0.041, 1578., 0.501)
            }
            Scatter => {
                self.env(0., 0.18, 1.19)
                    * (wings(8.51) + self.mid * 0.178 + 0.069 * sin((366. + t * 77.) * t))
            }
            Seal => {
                0.132 * self.metal(0., 369.99, 1.14)
                    + 0.129 * self.metal(0.36, 523.25, 0.85)
                    + 0.111 * self.metal(0.72, 739.99, 0.514)
                    + self.env(0., 1.11, 1.24) * (0.111 * self.tone(73.41) + 0.138 * self.mid)
            }
            Burst => {
                self.env(0., 0.014, 0.76)
                    * (0.198 * sin(t * (113. - t * 53.)) + 1.41 * self.brown + 0.24 * self.mid)
                    + 0.12 * self.metal(0., 185., 0.62)
            }
            Ward => {
                self.env(0., 0.007, 0.33) * self.grain * 0.237
                    + 0.107 * self.metal(0., 880., 1.48)
                    + 0.090 * self.metal(0.039, 1320., 1.56)
                    + 0.056 * self.metal(0.11, 1759., 1.42)
            }
            Brooch => {
                let bounce = crate::effects::BOUNCE;
                0.038 * self.metal(0., 1479.98, 0.221)
                    + 0.032 * self.metal(0., 2406., 0.137)
                    + 0.16 * self.clack(0., 703.)
                    + 0.094 * self.clack(0.039, 2338.)
                    + 0.018 * self.metal(bounce, 1510., 0.176)
                    + 0.084 * self.clack(bounce, 938.)
                    + 0.056 * self.clack(bounce + 0.053, 1804.)
            }
            Ash => {
                self.env(0., 0.056, 1.113) * (0.088 * sin((171. - t * 65.) * t) + self.brown * 0.42)
                    + self.env(0.19, 0.21, 2.17)
                        * (0.14 * self.mid + 0.043 * self.grain)
                        * (0.77 + 0.16 * self.tone(12.))
                    + 0.045 * self.metal(0.43, 293.66, 1.68)
            }
            Heal => {
                0.102 * self.metal(0., 329.63, 0.823) + 0.086 * self.metal(0.164, 493.88, 0.889)
            }
            Bell => {
                0.083 * self.metal(0., 293.66, 2.58)
                    + 0.067 * self.metal(0.087, 440., 2.84)
                    + 0.034 * self.metal(0.24, 659.25, 2.9)
            }
            Lost => {
                self.env(0., 0.097, 2.67)
                    * (0.122 * sin(t * (128. - t * 21.))
                        + 0.112 * sin(t * (98. - t * 13.))
                        + 0.39 * self.sub)
            }
            _ => unreachable!(),
        }
    }
}
