//! Local water motion on the car and the patch of pavement in the close-up.
//! Points here are in street space, like the rest of the rain.
use super::RainMesh;
use crate::{
    arrival::{self, AXLES, DRIVER, FIRST_BOOT, HANDOFF, PARK, SECOND_BOOT, STREET, ease},
    game::{Game, Scene},
};
use agency_camera_study::ink::hash;
use bevy::prelude::*;
use std::f32::consts::TAU;

const WATER: Vec3 = vec3(0.39, 0.69, 0.92);

fn random(i: i32, k: i32) -> f32 {
    (hash(i + 47, k) % 8192) as f32 / 8192.
}

pub(super) fn weight(g: &Game) -> f32 {
    if g.scene != Scene::Arrival {
        return 0.;
    }
    ease(g.age, STREET - 0.1, STREET + 0.026) * (1. - ease(g.age, 5.91, HANDOFF - 0.1))
}

pub(super) fn impacts(mesh: &mut RainMesh, g: &Game, right: Vec3) {
    let pos = g.car();
    let car = vec3(pos.x, 0., pos.y);
    let t = g.age;
    let scale = weight(g);
    if t < PARK + 0.35 {
        spray(mesh, car, t, right);
    }
    if scale == 0. {
        return;
    }
    // Splashes follow the impact point, then fall away from the moving roof.
    let ride = arrival::ride(t);
    for i in 0..84 {
        let period = 0.328 + random(i, 715) * 0.65;
        let time = t + period * random(i, 81);
        let cycle = (time / period) as i32;
        let u = time.rem_euclid(period) / 0.094;
        if u >= 1. {
            continue;
        }
        let r = |j| random(i, 41 * cycle + j);
        let z = r(3) * 1.41 - 0.7;
        let (x, y) = match i % 6 {
            0 | 1 => {
                let x = -2.29 + r(9) * 1.159;
                (
                    x,
                    0.954 - 0.072 * ((x + 1.072_f32).abs() / 1.256).powf(1.43) - z.abs() * 0.023,
                )
            }
            2 => (1.668 + r(11) * 0.57, 0.993 - z.abs() * 0.025),
            _ => (-0.329 + r(17) * 1.243, 1.507 - z.abs() * 0.021),
        };
        let p = car + ride.transform_point(vec3(x, y + 0.008, z));
        let c = WATER.lerp(vec3(1., 0.69, 0.31), ((x - 0.3) * 0.71).clamp(0., 1.));
        let alpha = scale * (1. - u) * 0.71;
        let trail = vec3(
            (arrival::speed(t) * 0.37 - 0.76) * u * 0.088,
            (u * std::f32::consts::PI).sin() * 0.041,
            u * 0.02,
        );
        let q = p + trail;
        for side in [-1., 1.] {
            let drop = q + side * right * 0.046 * u;
            mesh.streak(
                drop,
                drop + Vec3::Y * 0.022,
                right * 0.0068,
                c,
                vec2(alpha, 0.),
            );
        }
        mesh.streak(
            p - right * 0.049 * u,
            p + right * 0.049 * u,
            Vec3::Y * 0.007,
            c,
            vec2(alpha * 0.71, alpha * 0.19),
        );
    }
    for (n, when) in [
        (0, FIRST_BOOT),
        (1, SECOND_BOOT),
        (0, 5.42),
        (1, 5.94),
        (0, 6.56),
    ] {
        let since = t - when;
        if !(0.0..0.33).contains(&since) {
            continue;
        }
        let p = car + arrival::boots(when)[n] + Vec3::Y * 0.034;
        let power = if when < 5. { 0.93 } else { 0.54 };
        let c = WATER.lerp(vec3(0.99, 0.68, 0.31), n as f32 * 0.4);
        mesh.ripple(p, since * 0.79, 0.023, c, power);
        for j in 0..32 {
            let u = since / (0.083 + 0.163 * random(j, 50));
            if u >= 1. {
                continue;
            }
            let (s, k) = (TAU * random(j, 272)).sin_cos();
            let v = vec3(s, 0., k);
            let at = |u: f32| {
                p + v * (0.092 + u * (0.082 + 0.163 * random(j, 58)))
                    + Vec3::Y * 4. * u * (1. - u) * (0.023 + 0.081 * random(j, 94))
            };
            mesh.streak(
                at(u),
                at((u + 0.105).min(1.)),
                right * 0.0063,
                c,
                vec2(power * (1. - u), 0.038),
            );
        }
    }
}

fn spray(mesh: &mut RainMesh, car: Vec3, t: f32, right: Vec3) {
    for axle in AXLES {
        for side in [-1., 1.] {
            let offset = car + vec3(axle, 0.031, side * 0.933);
            for i in 0..79 {
                let span = 0.16 + 0.15 * random(i, 909);
                let age = (t + random(i, 90) * span).rem_euclid(span);
                let emit = t - age;
                let speed = arrival::speed(emit);
                if speed < 0.15 {
                    continue;
                }
                let u = age / span;
                let power = (speed / 3.72).min(1.);
                let c = if axle < 0. {
                    WATER.lerp(vec3(1., 0.78, 0.38), 0.18)
                } else {
                    WATER.lerp(vec3(1., 0.314, 0.24), 0.28)
                };
                let start = offset + Vec3::X * (arrival::remaining(emit) - arrival::remaining(t));
                let point = |u: f32| {
                    let vertical = 4. * u * (1. - u) * (0.029 + 0.128 * random(i, 84));
                    start
                        + vec3(
                            0.058 + u * (0.3 * random(i, 441) - 0.127),
                            vertical,
                            side * (0.021 + u * 0.334 * random(i, 901)),
                        ) * power
                };
                let alpha = (1. - u) * power * 0.54;
                mesh.streak(
                    point(u),
                    point((u + 0.143).min(1.)),
                    right * 0.011,
                    c,
                    vec2(alpha, alpha * 0.12),
                );
            }
        }
    }
}

/// Narrow reflections in the wet aggregate. Break the light into streaks
/// fixed to the asphalt, so they wink on as the lamps pass over them.
pub(super) fn reflected(mesh: &mut RainMesh, g: &Game) {
    if g.age >= DRIVER {
        return;
    }
    let at = g.car();
    for i in 0..488 {
        let light = if i < 262 { -2.458 } else { 2.385 };
        let dx = random(i, 601) * 18. - 6.5;
        let d = random(i, 166) * 3.32;
        let center = at.x + light + (if light < 0. { -0.54 } else { 0.21 }) * d;
        let width = 0.375 + 0.15 * d;
        let k = (1. - (dx - center).abs() / width).max(0.) * (1. - d / 3.32);
        if k < 0.013 {
            continue;
        }
        let c = if light < 0. {
            vec3(1., 0.713, 0.347)
        } else {
            vec3(1., 0.068, 0.036)
        };
        let p = vec3(dx, 0.029, at.y + 0.792 + d);
        let line = Vec3::X * (0.032 + 0.153 * random(i, 777));
        mesh.streak(
            p - line,
            p + line,
            Vec3::Z * 0.029,
            c,
            vec2(k * 0.156, k * 0.398),
        );
    }
}
