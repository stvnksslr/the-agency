//! A listener in the room, with a separate source for each exposed window.
//! The street noise keeps running across room changes. Its higher bands fall
//! away behind the panes, heavy curtains and two floors of concrete.
use super::{HZ, dsp::*};
use crate::{
    building::{LIFT, Scene},
    game::Game,
};
use bevy::prelude::*;

#[derive(Clone, Copy, Default)]
pub(super) struct Room {
    street: f32,
    rain: Vec2,
    runoff: Vec2,
    clock: Vec2,
    vent: Vec2,
    lift: Vec2,
    boiler: Vec2,
    pressure: f32,
    sink: Vec2,
    draft: Vec2,
    harbor: Vec2,
    pub reflection: f32,
}
impl Room {
    pub fn new(g: &Game, right: Vec2) -> Self {
        use Scene::*;
        let source = |at: Vec2| {
            let offset = at - g.player;
            let distance = offset.length();
            pan(0.82 * offset.dot(right) / (1. + distance)) * (3.5 / (distance + 2.0))
        };
        let mut room = Self {
            reflection: 0.69,
            ..default()
        };
        if g.outdoor() {
            // Close to the doors the awning cuts the high wash. Hear the
            // individual drips off its two corners over the sheltered air.
            let under = agency_camera_study::lens::smooth;
            let cover = under((2.92 - g.player.y) / 1.93)
                * under((3.26 - (g.player.x - crate::building::DOOR.x).abs()) / 1.28);
            room.street = 1. - cover * 0.67;
            room.rain = Vec2::splat(1. - cover * 0.21 - crate::weather::crosswind(g.clock) * 0.104);
            for side in [-1., 1.] {
                let at = crate::weather::eave(side).xz();
                room.runoff += source(at) * under(1. - at.distance(g.player) / 4.6) * 1.14;
            }
            room.harbor = pan(-right.y * 0.58 - right.x * 0.42);
            room.reflection = 0.48 + cover * 0.19;
            return room;
        }
        let mut glass = Vec2::ZERO;
        for side in [-1., 1.] {
            for z in [1.96, 5.44] {
                glass += source(vec2(side * 5.2, z));
            }
            glass += source(vec2(side * 3.58, 7.3));
        }
        if matches!(g.scene, Crime | Vacant | Porter) {
            glass += source(vec2(if g.scene == Crime { -3.6 } else { 0. }, 0.));
        }
        room.rain = glass * 0.19;
        room.harbor = pan(-right.x * 0.45) * 0.26;
        match g.scene {
            Lobby => {
                room.clock = source(vec2(-3.42, 0.18));
                room.lift = source(LIFT) * 0.75;
                room.rain += source(vec2(0., 7.32)) * 0.43;
                room.reflection = 0.78;
            }
            Second | Third | Fourth => {
                room.lift = source(LIFT);
                room.clock = source(vec2(0., 7.32)) * 0.77;
                room.reflection = 0.73;
            }
            Basement => {
                room.boiler = source(crate::weather::VENT.xz());
                room.pressure = crate::weather::pressure(g.age);
                room.sink = source(vec2(4.03, 4.56));
                room.lift = source(LIFT) * 0.48;
                room.harbor = Vec2::ZERO;
                room.rain = Vec2::splat(0.12);
                room.reflection = 0.807;
            }
            Crime => room.draft = source(vec2(-3.61, 0.05)) * 0.45,
            Vacant => {
                room.draft = source(vec2(0., 0.34));
                room.rain *= 1.44;
                room.reflection = 0.735;
            }
            Studio => {
                room.vent = source(vec2(1.94, 0.7));
                room.sink = source(vec2(-4.2, 5.37)) * 0.60;
                room.rain *= 0.34;
                room.harbor *= 0.15;
                room.reflection = 0.59;
            }
            Porter => room.clock = source(vec2(3.42, 0.17)) * 1.36,
            Suite | Report => {
                room.harbor *= 1.92;
                room.reflection = 0.65;
            }
            _ => unreachable!(),
        }
        room
    }
    fn move_to(&mut self, target: &Self) {
        let k = 0.00024;
        self.street += (target.street - self.street) * k;
        self.rain += (target.rain - self.rain) * k;
        self.runoff += (target.runoff - self.runoff) * k;
        self.clock += (target.clock - self.clock) * k;
        self.vent += (target.vent - self.vent) * k;
        self.lift += (target.lift - self.lift) * k;
        self.boiler += (target.boiler - self.boiler) * k;
        self.pressure += (target.pressure - self.pressure) * 0.001;
        self.sink += (target.sink - self.sink) * k;
        self.draft += (target.draft - self.draft) * k;
        self.harbor += (target.harbor - self.harbor) * k;
    }
}

struct Water {
    noise: Noise,
    hiss: Filter,
    wash: Filter,
    wind: Filter,
    buffeting: Filter,
    drops: [Drop; 4],
}
struct Drop {
    age: f32,
    wait: u32,
    pitch: f32,
    level: f32,
}
impl Water {
    fn new(seed: u32) -> Self {
        let mut noise = Noise::new(seed);
        let drops = std::array::from_fn(|_| Drop {
            age: 1.,
            wait: (noise.next().abs() * 7500.) as u32,
            pitch: 0.,
            level: 0.,
        });
        Self {
            noise,
            drops,
            hiss: default(),
            wash: default(),
            wind: default(),
            buffeting: default(),
        }
    }
    fn next(&mut self, sky: f32, breeze: f32, runoff: f32) -> f32 {
        let white = self.noise.next();
        let mid = self.hiss.follow(white, 0.29);
        let wash = self.wash.follow(mid, 0.044);
        let wind = self.wind.follow(wash, 0.009);
        let flutter = self.buffeting.follow(white, 0.00022);
        let air = (mid - wash) * 0.123 + white * 0.007;
        let distant = wash * 0.146 + wind * 0.258;
        let mut drops = 0.;
        for d in &mut self.drops {
            if d.wait == 0 {
                let v = self.noise.next().abs();
                d.wait = 900 + (self.noise.next().abs() * 18000.) as u32;
                d.pitch = 454. + v * v * 1490.;
                d.level = 0.021 + 0.069 * self.noise.next().abs().powi(2);
                d.age = 0.;
            }
            d.wait -= 1;
            if d.age < 0.042 {
                let a = d.age;
                let ring = sin(d.pitch * a) + 0.38 * sin(d.pitch * a * 1.6);
                drops += d.level * envelope(a, 0.0014, 0.042) * (1.32 * mid + 0.14 * ring)
                    + d.level * 0.27 * envelope(a, 0.0008, 0.012) * white;
                d.age += 1. / HZ as f32;
            }
        }
        (air * (0.247 + 0.753 * sky) + distant) * (breeze + flutter * 4.2)
            + drops * (0.77 + 0.23 * sky + runoff)
    }
}

pub(super) struct Bed {
    sample: u64,
    room: Room,
    left: Water,
    right: Water,
    machine: Noise,
    body: Filter,
    air: Filter,
    drone: Osc,
    motor: Osc,
    high: Osc,
    horn: Osc,
    overtone: Osc,
    wind: Osc,
    gust: Osc,
    gust2: Osc,
    vent: Osc,
}
impl Default for Bed {
    fn default() -> Self {
        Self {
            sample: 0,
            room: default(),
            left: Water::new(0x370aa23d),
            right: Water::new(0x825bd71e),
            machine: Noise::new(13971),
            body: default(),
            air: default(),
            drone: default(),
            motor: default(),
            high: default(),
            horn: default(),
            overtone: default(),
            wind: default(),
            gust: default(),
            gust2: default(),
            vent: default(),
        }
    }
}
impl Bed {
    pub fn next(&mut self, target: &Room) -> Vec2 {
        self.room.move_to(target);
        let r = &self.room;
        let seconds = |period: u64| (self.sample % (HZ as u64 * period)) as f32 / HZ as f32;
        let breeze = 0.93 + 0.103 * self.gust.next(0.129) + 0.117 * self.gust2.next(0.067);
        let mut out = r.rain
            * vec2(
                self.left.next(r.street, breeze, r.runoff.x),
                self.right.next(r.street, breeze, r.runoff.y),
            );
        let n = self.machine.next();
        let hiss = self.air.follow(n, 0.28);
        let low = self.body.follow(hiss, 0.016);
        // A low ship horn carries across the quay, then loses its upper
        // partials behind glass. Long gaps leave the score room to breathe.
        let t = seconds(71);
        let call = |a: f32, life: f32| envelope(t - a, 0.77, life);
        let breath = call(9.7, 4.7) + call(45.53, 3.7) + call(49.72, 2.76) * 0.66;
        let horn = self.horn.next(98. + 0.31 * breeze);
        let air = self.overtone.next(147.12 + 0.33 * breeze);
        out += r.harbor * breath * (0.049 * horn + 0.019 * air + 0.016 * low);
        // Escapement, bellows and cables are separate point sources.
        let t = seconds(2);
        let a = t.fract();
        let hz = if t < 1. { 1240. } else { 989. };
        if a < 0.076 {
            let snap = envelope(a, 0.001, 0.017) * hiss * 0.21;
            let gear = envelope(a, 0.002, 0.076) * (sin(hz * a) + 0.41 * sin(3074. * a)) * 0.022;
            out += r.clock * (snap + gear);
        }
        let drum = self.drone.next(58.58);
        let fan = self.vent.next(7.43);
        let whine = self.high.next(176.3 + breeze);
        let motor = self.motor.next(88.1 + 0.36 * fan);
        let t = seconds(23);
        let lift = envelope(t - 4.8, 1.6, 7.6);
        out += r.lift
            * ((drum + 0.3 * whine) * (0.011 + 0.019 * lift) + low * 0.159 + lift * 0.027 * motor);
        out += r.vent * ((0.054 * hiss + 0.204 * low + 0.016 * motor) * (0.84 + 0.15 * fan));
        let pipes = 0.021 * drum + 0.014 * motor + 0.36 * low + 0.104 * r.pressure * (hiss - low);
        out += r.boiler * pipes;
        let whistle = self.wind.next(216. + 13. * breeze);
        let draft = envelope(seconds(19) - 1.07, 2.7, 10.2);
        out += r.draft * (low * 0.28 + draft * (whistle * 0.014 + 0.048 * hiss));
        if r.sink.max_element() > 0.001 {
            let t = seconds(13);
            for (when, f) in [
                (0.4, 720.),
                (2.31, 633.),
                (2.66, 907.),
                (6.83, 761.),
                (11.13, 584.),
            ] {
                let k = t - when;
                if (0.0..0.34).contains(&k) {
                    let ring = sin(f * k * (1. + k * 0.41)) + 0.24 * sin(f * k * 1.5);
                    out += r.sink * (ring * 0.050 + hiss * 0.089) * envelope(k, 0.003, 0.34);
                }
            }
        }
        self.sample += 1;
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_marquee_shelters_the_listener_and_turning_swaps_the_runoff() {
        let mut g = Game::default();
        g.scene = Scene::Court;
        let street = Room::new(&g, Vec2::X);
        assert_eq!(street.runoff, Vec2::ZERO);
        g.player = vec2(crate::building::DOOR.x + 1.37, 1.16);
        let near = Room::new(&g, Vec2::X);
        let back = Room::new(&g, Vec2::NEG_X);
        assert!(near.street < 0.5 && near.rain.x < street.rain.x);
        assert!(near.runoff.y > near.runoff.x * 1.2);
        assert_eq!(near.runoff, back.runoff.yx());
        g.scene = Scene::Lobby;
        assert_eq!(Room::new(&g, Vec2::X).runoff, Vec2::ZERO);
    }
}
