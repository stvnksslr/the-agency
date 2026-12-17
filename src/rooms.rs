//! Ten cutaway interiors. Architectural coordinates are relative to the
//! corresponding storey. Free-standing props keep their depth in both lenses.
mod fittings;
mod laundry;

use crate::building::Scene;
use crate::{
    architecture::{Room, Wall},
    art::*,
    building::*,
    cast,
    decor::*,
    evidence,
    weather::window,
};
use agency_camera_study::{hall::Set, ink::*};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI};

const FRONT: Quat = Quat::IDENTITY;

#[derive(Component)]
pub struct AmmoBox(Cache);

pub fn supplies(g: Res<crate::Game>, mut boxes: Query<(&AmmoBox, &mut Visibility)>) {
    for (ammo, mut visibility) in &mut boxes {
        visibility.set_if_neq(if g.ammo.taken(ammo.0) {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
}

// Open teal carton with a cream band and brass cartridges. Turn the opening
// toward the aisle so it is readable from either camera.
fn ammo_box(s: &mut Set, cache: Cache) {
    let room = s.group.unwrap();
    let at = cache.position();
    let angle = match cache {
        Cache::Porter => 0.16,
        Cache::Kells => FRAC_PI_2,
        _ => -FRAC_PI_2,
    };
    let carton = s
        .commands
        .spawn((
            AmmoBox(cache),
            ChildOf(room),
            Visibility::Inherited,
            Transform::from_translation(at).with_rotation(Quat::from_rotation_y(angle)),
        ))
        .id();
    s.group = Some(carton);
    s.trim([0., 0.082, 0.], [0.43, 0.16, 0.235], 0x164449, 0x091720);
    // Inset the folded tab so its sides never share a face with the carton.
    s.trim(
        [0., 0.220, -0.101],
        [0.414, 0.136, 0.024],
        0x44968b,
        0x99e4c1,
    );
    s.block([0., 0.087, 0.], [0.432, 0.083, 0.237], 0xffdc97);
    let mut label = Plate::new(55, 17, 0x164449);
    label.rect(0, 0, 55, 1, 0x76c1a4);
    label.rect(0, 3, 55, 11, 0xffdc97);
    for x in [2, 6, 41, 45] {
        label.poly(0x972628, &[(x, 12), (x + 5, 4), (x + 7, 4), (x + 2, 12)]);
    }
    letters(&mut label, "AMMO", 16, 5, 1, 0x39202a);
    s.panel(label, [0., 0.084, 0.121], [0.43, 0.152], FRONT);
    for j in -2..=2 {
        crate::craft::mounted(
            s,
            vec3(j as f32 * 0.078, 0., 0.024),
            Vec3::Y,
            &[
                (0.163, 0.031, 0x643929),
                (0.212, 0.031, 0xf7b948),
                (0.216, 0.032, 0xffedaa),
                (0.218, 0.027, 0x6d3524),
                (0.238, 0.026, 0xc46933),
                (0.252, 0.020, 0xfb9651),
                (0.263, 0.010, 0xffcf72),
                (0.265, 0., 0xffedaa),
            ],
        );
    }
    s.group = Some(room);
}

fn flat() -> Quat {
    Quat::from_rotation_x(-FRAC_PI_2)
}

fn contact(s: &mut Set, at: Vec2, w: f32, d: f32) {
    crate::light::contact(s, [at.x + 0.08, 0.009, at.y + 0.03], [w, d], false);
}

fn potted(s: &mut Set, at: Vec2, scale: f32) {
    contact(s, at, 1.25 * scale, 0.8 * scale);
    for yaw in [-0.33, 0.76, 2.65, 4.05] {
        s.panel(
            plant(),
            [at.x, 0.95 * scale, at.y],
            [1.55 * scale, 1.9 * scale],
            Quat::from_rotation_y(yaw),
        );
    }
}

fn sconce(s: &mut Set, x: f32, light: Ink) {
    wall_light(s, x, light, 0.);
}
fn wall_light(s: &mut Set, x: f32, light: Ink, z: f32) {
    let bounced = if z < 0. { 0.56 } else { 0. };
    let tint = |c| mix(c, 0x162035, bounced);
    s.trim(
        [x, 2.17, z + 0.11],
        [0.32, 0.77, 0.12],
        tint(LACQUER),
        tint(BRONZE),
    );
    s.block([x, 2.22, z + 0.21], [0.26, 0.45, 0.20], tint(light));
    s.block(
        [x, 2.21, z + 0.313],
        [0.154, 0.416, 0.014],
        tint(mix(light, 0xffffe7, 0.72)),
    );
    for (y, w) in [(1.98, 0.33), (2.49, 0.35), (2.55, 0.23)] {
        s.trim([x, y, z + 0.23], [w, 0.068, 0.27], tint(WOOD), tint(BRASS));
    }
    crate::light::halo(s, [x, 2.21, z + 0.344], 0.89, tint(light), 0.23, false);
    s.block([x, 1.84, z + 0.18], [0.074, 0.26, 0.067], tint(BRASS));
}

fn lamp(s: &mut Set, at: Vec2, reflected: bool) {
    let x = at.x;
    let z = at.y;
    contact(s, at, 0.97, 0.68);
    let adjust = |c| if reflected { mix(c, 0x27505d, 0.32) } else { c };
    for (y, w, h, c) in [
        (0.08, 0.61, 0.15, WOOD),
        (0.42, 0.45, 0.62, LACQUER),
        (0.31, 0.47, 0.041, BRASS),
        (0.8, 0.66, 0.12, WOOD),
    ] {
        s.trim([x, y, z], [w, h, w], adjust(c), adjust(shade(c, 32)));
    }
    crate::craft::reading_lamp(s, at, reflected);
    crate::light::halo(
        s,
        [x, 1.60, z + 0.24],
        0.96,
        adjust(0xff9b42),
        if reflected { 0.19 } else { 0.33 },
        false,
    );
}

// Use an actual opening in the north wall. The little room beyond it is
// reversed in Z. The lamp has a reflected twin at equal distance behind the
// glass. Vale deliberately has none, from any angle of inspection.
fn glass(s: &mut Set, scene: Scene) {
    let suite = scene == Scene::Suite;
    let r = if suite { 2.20 } else { 1.62 };
    let at = if suite { LAMP } else { CRIME_LAMP };
    let mut back = wall(scene, 10.6, false);
    for c in &mut back.px {
        *c = mix(*c, VOID, 0.59);
    }
    s.panel(back, [0., 1.90, -7.25], [10.6, 3.8], FRONT);
    let mut echo = floor(scene);
    for c in &mut echo.px {
        *c = mix(*c, 0x091625, 0.55);
    }
    for y in 0..echo.h / 2 {
        for x in 0..echo.w {
            echo.px.swap(
                (y * echo.w + x) as usize,
                ((echo.h - y - 1) * echo.w + x) as usize,
            );
        }
    }
    // The north wall is already MIRROR_Z inside the room. Clip the
    // reflected boards at the real floor's back edge (world z = 0).
    // Otherwise two coplanar floors flicker along the baseboard.
    let depth = 7.4 - 2. * MIRROR_Z;
    echo.h = (echo.h as f32 * depth / 7.4).round() as i32;
    echo.px.truncate((echo.w * echo.h) as usize);
    s.panel(echo, [0., 0., -3.7], [10.6, depth], flat());
    // The outside of the mirror box disappears into the cutaway surround.
    s.block([0., 3.86, -3.62], [10.64, 0.09, 7.28], 0x05090f);
    for side in [-1., 1.] {
        s.block([side * 5.24, 1.9, -3.62], [0.12, 3.85, 7.28], 0x05090f);
        window(
            s,
            scene,
            [side * 3.58, 2.02, -7.171],
            [1.48, 2.56],
            true,
            if side < 0. { 2 } else { 1 },
        );
        s.trim([side * r, 1.76, 0.075], [0.16, 2.83, 0.16], WOOD, GOLD);
        s.block(
            [side * (r - 0.054), 1.76, 0.165],
            [0.039, 2.62, 0.034],
            GOLD,
        );
        for y in [0.48, 2.96] {
            s.trim([side * r, y, 0.13], [0.24, 0.24, 0.14], BRONZE, GOLD);
            s.block([side * r, y, 0.21], [0.10, 0.10, 0.024], IVORY);
        }
    }
    for y in [0.42, 3.07] {
        s.trim([0., y, 0.073], [r * 2. + 0.26, 0.162, 0.17], WOOD, GOLD);
        s.block([0., y, 0.172], [r * 2. + 0.06, 0.036, 0.04], BRASS);
    }
    passage(s, scene, -7.25);
    lamp(s, vec2(at.x, MIRROR_Z - at.y), true);
    let mut glints = Plate::new((r * 116.) as i32, 155, 0);
    for x in 0..glints.w {
        for y in 0..155 {
            let d = x + y * 2 / 3;
            if (d == 96 || d == 112 || (89..95).contains(&d) || (d - 238).abs() < 2)
                && threshold(x, y) < 0.17
            {
                glints.dot(x, y, 0x557584);
            }
        }
    }
    s.panel(glints, [0., 1.77, 0.01], [r * 2., 2.56], FRONT);
}

fn elevator(s: &mut Set, scene: Scene) {
    s.trim([0., 1.48, 0.064], [2.47, 2.96, 0.12], 0x221b25, BRONZE);
    s.panel(lift(scene.level()), [0., 1.48, 0.137], [2.29, 2.94], FRONT);
    for side in [-1., 1.] {
        let x = side * 1.17;
        s.trim([x, 1.43, 0.13], [0.13, 2.86, 0.18], WOOD, BRONZE);
        s.block([x, 1.43, 0.23], [0.052, 2.83, 0.038], BRASS);
        for y in [0.31, 2.86] {
            s.trim([x, y, 0.15], [0.21, 0.26, 0.21], BRONZE, GOLD);
        }
    }
    for (y, w) in [(2.96, 2.63), (3.04, 2.48), (3.12, 2.32)] {
        s.trim([0., y, 0.134], [w, 0.083, 0.19], WOOD, BRASS);
    }
    s.trim([1.38, 1.25, 0.163], [0.19, 0.52, 0.07], BRONZE, BRASS);
    for y in [1.15, 1.33] {
        s.block([1.38, y, 0.21], [0.099, 0.092, 0.04], IVORY);
    }
    s.trim([0., 0.027, 0.28], [2.46, 0.054, 0.35], 0x39262b, BRONZE);
}
fn number(scene: Scene) -> &'static str {
    match scene {
        Scene::Crime => "2A",
        Scene::Vacant => "2B",
        Scene::Studio => "3A",
        Scene::Porter => "3B",
        Scene::Suite => "4A",
        _ => "1F",
    }
}

/// Both faces use the same dimensions, number, hardware and lettering.
/// The north-wall mirror is a real opening into a second, reversed set.
fn reversed(mut p: Plate) -> Plate {
    for row in p.px.chunks_mut(p.w as usize) {
        row.reverse();
        for c in row.iter_mut().filter(|c| **c != 0) {
            *c = mix(*c, 0x0b2132, 0.54);
        }
    }
    p
}

fn passage(s: &mut Set, scene: Scene, z: f32) {
    let colors = palette(scene);
    if scene.spots().contains(&Spot::Exit) {
        door_at(s, 0., number(scene), colors.wood, true, z);
        let plate = sign("EXIT", 0xf8edb6, 0x235148);
        s.panel(
            if z < 0. { reversed(plate) } else { plate },
            [0., 3.1, z + 0.15],
            [1.14, 0.43],
            FRONT,
        );
    } else {
        s.panel(house_clock(), [0., 2.28, z + 0.13], [0.96, 0.96], FRONT);
        if matches!(scene, Scene::Second | Scene::Third | Scene::Fourth) {
            fittings::hall_prints(s, scene);
        }
    }
    for x in [-2.2, 2.2] {
        wall_light(s, x, colors.light, z);
    }
}

fn doorway(s: &mut Set, x: f32, label: &str, col: Ink, inside: bool) {
    door_at(s, x, label, col, inside, 0.);
}

fn door_at(s: &mut Set, x: f32, label: &str, col: Ink, inside: bool, z: f32) {
    let d: f32 = if z < 0. { -1. } else { 1. };
    let tint = |c| if z < 0. { mix(c, 0x0b2132, 0.54) } else { c };
    let at = |u: f32, y: f32, depth: f32| [x + u * d, y, z + depth];
    let plate = door(label, col, inside);
    s.trim(
        at(0., 1.36, 0.054),
        [1.92, 2.72, 0.105],
        tint(0x251a20),
        tint(EDGE),
    );
    s.panel(
        if z < 0. { reversed(plate) } else { plate },
        at(0., 1.305, 0.115),
        [1.63, 2.61],
        FRONT,
    );
    for y in [0.46, 1.27, 2.15] {
        s.trim(
            at(-0.80, y, 0.151),
            [0.059, 0.21, 0.077],
            tint(BRONZE),
            tint(GOLD),
        );
    }
    s.trim(
        at(0.56, 1.25, 0.164),
        [0.06, 0.079, 0.099],
        tint(BRONZE),
        tint(GOLD),
    );
    s.trim(
        at(0.56, 1.255, 0.222),
        [0.14, 0.124, 0.118],
        tint(BRASS),
        tint(IVORY),
    );
    s.block(at(0.534, 1.28, 0.285), [0.066, 0.028, 0.011], tint(BONE));
    for dx in [-1., 1.] {
        s.block(
            at(dx * 0.89, 2.734, 0.25),
            [0.157, 0.094, 0.025],
            tint(BRASS),
        );
        s.trim(
            at(dx * 0.87, 1.35, 0.116),
            [0.118, 2.70, 0.19],
            tint(WOOD),
            tint(BRONZE),
        );
        s.block(at(dx * 0.87, 1.35, 0.211), [0.028, 2.70, 0.023], tint(EDGE));
    }
    s.trim(
        at(0., 2.70, 0.125),
        [2.05, 0.18, 0.24],
        tint(WOOD),
        tint(BRONZE),
    );
    s.trim(
        at(0., 0.032, 0.23),
        [1.89, 0.058, 0.29],
        tint(WOOD),
        tint(BRONZE),
    );
}

fn mailboxes() -> Plate {
    let mut p = Plate::new(136, 92, 0x281e23);
    for j in 0..4 {
        for i in 0..5 {
            let x = 5 + 25 * i;
            let y = 6 + 20 * j;
            let c = if i == 1 && j == 1 {
                0x917047
            } else {
                shade(0x4b4140, hash(i, j) % 12)
            };
            p.rect(x, y, 23, 18, c);
            p.rect(x + 3, y + 4, 17, 2, VOID);
            p.rect(x + 4, y + 3, 14, 1, BRONZE);
            p.rect(x + 5, y + 10, 10, 4, 0xc0a277);
            p.rect(x + 18, y + 10, 2, 4, VOID);
            frame(&mut p, x, y, 23, 18, BRONZE);
            if (i + j * 5) % 7 == 1 {
                p.poly(
                    IVORY,
                    &[
                        (x + 4, y + 5),
                        (x + 16, y + 5),
                        (x + 18, y + 12),
                        (x + 3, y + 10),
                    ],
                );
                p.line(x + 5, y + 5, x + 11, y + 9, BRONZE);
            }
        }
    }
    frame(&mut p, 1, 1, 134, 90, BRASS);
    p
}
fn bookcase(s: &mut Set, x: f32, w: f32) {
    s.trim([x, 1.33, 0.25], [w, 2.66, 0.46], LACQUER, EDGE);
    crate::craft::bookcase(s, x, w);
    s.trim([x, 2.66, 0.34], [w + 0.12, 0.12, 0.56], WOOD, BRASS);
}
fn portrait(s: &mut Set, x: f32) {
    s.trim([x, 1.93, 0.075], [1.96, 2.23, 0.16], WOOD, BRASS);
    s.panel(
        cast::vale_portrait(true),
        [x, 1.97, 0.18],
        [1.69, 1.84],
        FRONT,
    );
    for side in [-1., 1.] {
        let a = x + side * 0.88;
        s.trim([a, 1.97, 0.19], [0.103, 2.05, 0.13], BRONZE, GOLD);
        s.block([a, 1.97, 0.26], [0.048, 2.0, 0.017], GOLD);
    }
    for y in [1., 2.95] {
        s.trim([x, y, 0.19], [1.91, 0.12, 0.14], BRONZE, IVORY);
    }
    s.panel(
        sign("VALE  1931", BONE, 0x39222b),
        [x, 0.718, 0.18],
        [1.46, 0.37],
        FRONT,
    );
}

fn north(s: &mut Set, scene: Scene) {
    use crate::building::Scene::*;
    let pal = palette(scene);
    let inset = match scene {
        Suite => 2.62,
        Crime => 2.27,
        _ => 1.81,
    };
    for side in [-1., 1.] {
        sconce(s, inset * side, pal.light);
    }
    if scene == scene.landing() {
        elevator(s, scene);
    }
    match scene {
        Lobby => {
            s.panel(mailboxes(), [3.40, 1.64, 0.151], [2.51, 1.56], FRONT);
            s.trim([3.4, 0.68, 0.33], [2.63, 0.18, 0.56], WOOD, BRONZE);
            s.panel(
                sign("MAIL", BONE, TEAL),
                [3.4, 2.73, 0.16],
                [1.64, 0.52],
                FRONT,
            );
            s.panel(
                sign("BRACKEN", IVORY, TEAL),
                [-3.4, 2.95, 0.17],
                [2.87, 0.61],
                FRONT,
            );
            s.panel(house_clock(), [-3.4, 2.08, 0.18], [0.81, 0.81], FRONT);
            for x in [-4.34, -2.46] {
                fittings::keys(s, x);
            }
        }

        Second | Third | Fourth => {
            let (a, b) = match scene {
                Second => ("2A", "2B"),
                Third => ("3A", "3B"),
                _ => ("4A", ""),
            };
            doorway(s, A.x, a, pal.wood, false);
            if scene == Fourth {
                portrait(s, B.x);
            } else {
                doorway(s, B.x, b, pal.wood, false);
            }
        }
        Crime | Suite => {
            glass(s, scene);
            if scene == Suite {
                bookcase(s, -4.00, 1.78);
                bookcase(s, 4.00, 1.78);
            } else {
                window(s, scene, [-3.6, 2.03, 0.088], [1.85, 2.72], false, 3);
                // Index cards pinned around Mara's petition.
                s.trim([3.86, 1.93, 0.072], [1.70, 1.51, 0.124], 0x6f4633, BRONZE);
                let mut p = Plate::new(88, 72, 0x795036);
                for i in 0..7 {
                    let x = 4 + hash(i, 4) % 63;
                    let y = 2 + hash(i, 31) % 39;
                    p.rect(x + 1, y + 2, 21, 24, 0x54312b);
                    p.rect(x, y, 21, 24, 0xe8c388);
                    p.rect(x + 9, y + 2, 3, 3, RED);
                    for j in 0..5 {
                        p.rect(x + 3, y + 7 + j * 3, 12 + hash(i, j) % 5, 1, 0x6b4631);
                    }
                }
                s.panel(p, [3.86, 1.91, 0.15], [1.59, 1.34], FRONT);
            }
        }
        Vacant => {
            window(s, scene, [0., 2., 0.088], [2.60, 2.76], false, 3);
            for i in 0..4 {
                crate::craft::plank(s, i);
            }
            let mut stain = Plate::new(84, 94, 0);
            for z in 0..4 {
                moth(&mut stain, 42 + z, 51, 0x63202a);
            }
            for k in 0..60 {
                let angle = 6.284 * k as f32 / 60.;
                let x = 42 + (angle.cos() * 28.) as i32;
                let y = 47 + (angle.sin() * 31.) as i32;
                stain.rect(x, y, 3, 4, 0x71332b);
                if k % 8 == 1 {
                    stain.line(x, y, x - 1, y + 15, 0x64232c);
                }
            }
            s.panel(stain, [-3.5, 2.03, 0.054], [2., 2.26], FRONT);
        }
        Studio => {
            s.panel(
                sign("DARKROOM", 0xffae80, 0x55202b),
                [0., 2.58, 0.18],
                [3.04, 0.58],
                FRONT,
            );
            for i in 0..2 {
                let a = if i == 0 { -3.33 } else { 3.33 };
                s.block([a, 2.61, 0.40], [3.08, 0.013, 0.02], 0xc99477);
                for j in 0..5 {
                    let x = a - 1.16 + j as f32 * 0.58;
                    let photo = waterfront_print(i * 5 + j);
                    s.block([x, 2.39, 0.40], [0.49, 0.40, 0.014], 0xdf9b76);
                    s.panel(photo, [x, 2.41, 0.416], [0.438, 0.293], FRONT);
                    s.block([x, 2.61, 0.44], [0.061, 0.145, 0.057], BRASS);
                }
            }
            for x in [-4.32, 3.18] {
                s.block([x, 1.78, 0.241], [0.98, 0.35, 0.275], 0x631d20);
                s.block([x, 1.78, 0.39], [0.88, 0.27, 0.058], 0xff3421);
                crate::light::halo(s, [x, 1.79, 0.56], 1.22, 0xff221c, 0.36, false);
                s.block([x, 1.81, 0.426], [0.84, 0.062, 0.018], 0xff9163);
            }
        }
        Porter => {
            bookcase(s, -3.7, 2.20);
            s.panel(house_clock(), [3.42, 2.35, 0.157], [0.82, 0.82], FRONT);

            window(s, scene, [0., 2.03, 0.088], [1.85, 2.69], false, 3);
        }
        Basement => {
            s.panel(
                sign("LAUNDRY", IVORY, TEAL),
                [3.59, 2.21, 0.26],
                [2.86, 0.59],
                FRONT,
            );
            for (y, r) in [(3.42, 0.12), (3.16, 0.07)] {
                s.trim([0., y, 0.154], [10.43, r, r], 0x60504c, 0xa17656);
                for i in 0..8 {
                    s.block(
                        [-4.3 + i as f32 * 1.22, y, 0.154],
                        [0.086, r + 0.069, r + 0.065],
                        0x302a32,
                    );
                }
            }
            // The return pipes turn down before reaching the elevator jambs.
            for side in [-1., 1.] {
                s.trim(
                    [side * 3.39, 0.45, 0.16],
                    [3.65, 0.08, 0.08],
                    0x60504c,
                    0xa17656,
                );
                s.trim(
                    [side * 1.56, 0.23, 0.16],
                    [0.081, 0.46, 0.081],
                    0x60504c,
                    0xa17656,
                );
                for a in [1.56, 2.48, 3.86, 4.71] {
                    s.trim(
                        [side * a, 0.45, 0.16],
                        [0.128, 0.148, 0.143],
                        0x302a32,
                        BRONZE,
                    );
                }
            }
        }
        _ => unreachable!(),
    }
}

fn shell(s: &mut Set, scene: Scene, root: Entity) {
    use crate::building::Scene::*;
    let colors = palette(scene);
    s.trim([0., -0.181, 3.7], [10.61, 0.317, 7.41], 0x0e1420, 0x251e29);
    let clean = floor(scene);
    let (e, image) = s.panel(clean.clone(), [0., 0., 3.7], [10.6, 7.4], flat());
    if scene == Suite {
        s.commands
            .entity(e)
            .insert(crate::effects::Floor { clean, image });
    }
    s.commands.entity(e).insert(crate::light::Exposure(0.27));
    for (face, dir, x, z, w) in [
        (Wall::North, 0., 0., MIRROR_Z, 10.60),
        (Wall::West, FRAC_PI_2, -5.22, 3.70, 7.40),
        (Wall::East, -FRAC_PI_2, 5.22, 3.70, 7.40),
        (Wall::South, PI, 0., 7.32, 10.60),
    ] {
        let parent = s
            .commands
            .spawn((
                face,
                ChildOf(root),
                Transform::from_xyz(x, 0., z).with_rotation(Quat::from_rotation_y(dir)),
                Visibility::Inherited,
            ))
            .id();
        s.group = Some(parent);
        let front = matches!(face, Wall::North);
        let (e, _) = s.panel(wall(scene, w, front), [0., 1.90, 0.], [w, 3.80], FRONT);
        s.commands
            .entity(e)
            .insert(crate::light::Exposure(if front { 0.12 } else { 0.29 }));
        // Mouldings have real returns. Leave the mirror aperture open.
        for (y, d, h, c) in [
            (0.13, 0.14, 0.24, 0x1d1c26),
            (1.14, 0.11, 0.114, colors.wood),
            (3.51, 0.10, 0.071, colors.wood),
            (3.67, 0.19, 0.19, 0x39252a),
            // Seat the crown on the lower cap. Overlapping the two boards
            // puts different colors at the same depth on both exposed ends.
            (3.817, 0.22, 0.096, 0x17151e),
        ] {
            if y == 1.14 && front && matches!(scene, Suite | Crime) {
                let span = if scene == Suite { 3.06 } else { 3.64 };
                for side in [-1., 1.] {
                    s.trim(
                        [side * (w - span) * 0.5, y, 0.02],
                        [span, h, d],
                        c,
                        colors.gilt,
                    );
                }
            } else {
                s.trim([0., y, 0.02], [w, h, d], c, mix(colors.gilt, c, 0.40));
            }
        }
        for dx in [-1., 1.] {
            let a = dx * (w / 2. - 0.105);
            s.trim([a, 1.78, 0.02], [0.164, 3.54, 0.18], colors.wood, BRONZE);
            for y in [0.16, 1., 3.34] {
                s.trim([a, y, 0.034], [0.235, 0.17, 0.24], WOOD, BRASS);
            }
        }
        match face {
            Wall::North => north(s, scene),
            Wall::West | Wall::East if scene == Basement => {
                for y in [0.65, 2.74, 3.11] {
                    s.trim([0., y, 0.143], [w, 0.168, 0.15], 0x38414a, 0x6d7471);
                }
                for x in [-2.5, -2.15, 0.46, 2.6] {
                    s.trim([x, 1.73, 0.31], [0.144, 3.43, 0.15], 0x544b45, BRONZE);
                    for y in [0.85, 2.75] {
                        s.trim([x, y, 0.31], [0.22, 0.16, 0.22], 0x29303a, BRONZE);
                    }
                }
            }
            Wall::West | Wall::East => {
                for u in [-1.75, 1.73] {
                    if scene == Studio {
                        s.trim([u, 1.94, 0.096], [2.36, 2.84, 0.16], 0x1f1721, 0x723631);
                        for j in 0..8 {
                            s.block(
                                [u - 1.02 + j as f32 * 0.26, 1.91, 0.186],
                                [0.14, 2.78, 0.035],
                                0x341921,
                            );
                        }
                    } else {
                        window(
                            s,
                            scene,
                            [u, 2.115, 0.088],
                            [1.82, 2.69],
                            false,
                            (if matches!(face, Wall::West) { 4 } else { 6 }) + i32::from(u > 0.),
                        );
                        for side in [-1., 1.] {
                            let a = u + side * 0.946;
                            s.trim([a, 2.12, 0.118], [0.119, 2.76, 0.16], LACQUER, BRONZE);
                        }
                        if matches!(scene, Suite | Fourth | Crime | Porter) {
                            crate::drape::curtains(s, u, colors);
                        }
                        s.trim([u, 0.78, 0.13], [2.09, 0.13, 0.26], WOOD, BRONZE);
                    }
                }
                sconce(s, 0., colors.light);
            }
            Wall::South => {
                passage(s, scene, 0.);
                for x in [-3.58, 3.58] {
                    if scene == Basement || scene == Studio {
                        s.panel(
                            sign(
                                match (scene, x < 0.) {
                                    (Studio, true) => "PRINTS",
                                    (Studio, false) => "FILM",
                                    (_, true) => "WASH",
                                    _ => "PRESS",
                                },
                                BONE,
                                TEAL,
                            ),
                            [x, if scene == Basement { 2.26 } else { 1.83 }, 0.14],
                            [
                                if scene == Studio && x < 0. {
                                    2.03
                                } else {
                                    1.72
                                },
                                0.54,
                            ],
                            FRONT,
                        );
                    } else {
                        window(
                            s,
                            scene,
                            [x, 2.02, 0.079],
                            [1.48, 2.56],
                            false,
                            if x < 0. { 1 } else { 2 },
                        );
                    }
                }
            }
            _ => unreachable!(),
        }
    }
    s.group = Some(root);
}

fn table(s: &mut Set, at: Vec2, w: f32, d: f32, h: f32) {
    contact(s, at, w * 1.53, d * 1.66);
    // End the legs inside the apron, below the visible tabletop.
    let leg = h - 0.13;
    for side in [-1., 1.] {
        for end in [-1., 1.] {
            s.trim(
                [
                    at.x + side * (w * 0.5 - 0.13),
                    leg * 0.5,
                    at.y + end * (d * 0.5 - 0.12),
                ],
                [0.086, leg, 0.096],
                LACQUER,
                BRONZE,
            );
        }
    }
    s.trim(
        [at.x, h - 0.15, at.y],
        [w - 0.14, 0.23, d - 0.13],
        WOOD,
        BRONZE,
    );
    s.trim([at.x, h - 0.065, at.y], [w, 0.13, d], 0x72432a, 0x9d6440);
    crate::craft::slab(s, at, w, d, h);
}
fn bench(s: &mut Set, at: Vec2, side: f32, c: Ink) {
    let x = at.x;
    let z = at.y;
    contact(s, at, 1.52, 3.32);
    for dx in [-0.31, 0.31] {
        for dz in [-0.93, 0.93] {
            s.trim([x + dx, 0.16, z + dz], [0.145, 0.32, 0.144], WOOD, BRONZE);
        }
    }
    s.trim([x, 0.35, z], [0.92, 0.24, 2.31], LACQUER, EDGE);
    s.trim(
        [x + side * 0.39, 0.79, z],
        [0.215, 0.97, 2.34],
        shade(c, -20),
        shade(c, 17),
    );
    for j in 0..3 {
        let u = z - 0.7 + j as f32 * 0.70;
        s.trim([x, 0.52, u], [0.86, 0.199, 0.662], c, shade(c, 19));
        s.trim(
            [x + side * 0.28, 0.89, u],
            [0.134, 0.527, 0.666],
            c,
            shade(c, 19),
        );
        crate::craft::cushion(s, x, u, side, c);
    }
    for dz in [-1.10, 1.10] {
        s.trim([x, 0.66, z + dz], [0.93, 0.51, 0.157], WOOD, BRONZE);
    }
}

fn paper_stack(s: &mut Set, at: Vec2, y: f32) {
    for n in 0..3 {
        s.block(
            [
                at.x + n as f32 * 0.041,
                y + 0.031 + n as f32 * 0.017,
                at.y + n as f32 * 0.033,
            ],
            [0.443, 0.012, 0.334],
            shade(0xd0ae77, 21 * n),
        );
    }
    for i in 0..4 {
        s.block(
            [at.x + 0.063, y + 0.077, at.y - 0.041 + i as f32 * 0.059],
            [0.29, 0.009, 0.016],
            RUST,
        );
    }
}
fn ledger(s: &mut Set, at: Vec2, h: f32) {
    s.trim([at.x, h + 0.07, at.y], [0.75, 0.12, 0.49], 0x4d2026, BRONZE);
    let mut p = Plate::new(88, 53, 0xe9c990);
    for x in [0, 44] {
        frame(&mut p, x, 1, 44, 50, BRONZE);
        p.rect(x + 12, 3, 1, 47, 0x9e5441);
        for y in (8..46).step_by(5) {
            p.rect(x + 3, y, 37, 1, 0x9a7854);
            p.rect(x + 16, y - 3, hash(y, x) % 16 + 7, 2, 0x5a413a);
        }
    }
    moth(&mut p, 64, 16, 0x8a241e);
    s.panel(p, [at.x, h + 0.143, at.y], [0.71, 0.437], flat());
}
fn desk(s: &mut Set) {
    let x = -3.4;
    let z = 2.53;
    contact(s, vec2(x, z), 3.71, 1.29);
    s.trim([x, 0.48, z], [2.43, 0.96, 0.72], WOOD, EDGE);
    s.trim([x, 0.985, z], [2.65, 0.125, 0.85], BRONZE, 0xc88543);
    for i in -1..=1 {
        let a = x + i as f32 * 0.766;
        s.trim([a, 0.452, z + 0.364], [0.68, 0.691, 0.053], LACQUER, EDGE);
        s.block([a, 0.452, z + 0.404], [0.56, 0.588, 0.024], 0x502827);
    }
    s.panel(
        sign("NELL", BONE, TEAL),
        [x, 0.56, z + 0.43],
        [1.08, 0.388],
        FRONT,
    );
    crate::craft::slab(s, vec2(x, z), 2.64, 0.84, 1.048);
    ledger(s, vec2(x - 0.73, z), 1.055);
    crate::craft::desk_bell(s, vec2(x + 0.955, z));
}

fn bed(s: &mut Set, at: Vec2, side: bool, ruined: bool) {
    let vec = |w, y, d| if side { [d, y, w] } else { [w, y, d] };
    let pos = |x, y, z| {
        if side {
            [at.x + z, y, at.y + x]
        } else {
            [at.x + x, y, at.y + z]
        }
    };
    let c = if ruined { 0x574942 } else { 0x324b55 };
    contact(
        s,
        at,
        if side { 2.21 } else { 3.29 },
        if side { 3.13 } else { 2.49 },
    );
    s.trim(pos(0., 0.24, 0.), vec(2.26, 0.38, 1.48), LACQUER, WOOD);
    s.trim(pos(-1.17, 0.59, 0.), vec(0.14, 1.15, 1.51), WOOD, BRONZE);
    s.trim(pos(0., 0.49, 0.), vec(2.20, 0.24, 1.39), 0x9d886d, 0xe6ce9a);
    s.trim(
        pos(0.34, 0.603, 0.),
        vec(1.53, 0.174, 1.452),
        shade(c, -11),
        c,
    );
    for z in [-0.33, 0.33] {
        s.trim(
            pos(-0.794, 0.69, z),
            vec(0.48, 0.115, 0.531),
            0xb8a380,
            if ruined { 0xb6a37c } else { 0xf6dfa9 },
        );
    }
    crate::craft::quilt(s, at, side, ruined);
    s.trim(
        pos(-0.33, 0.706, 0.),
        vec(0.156, 0.122, 1.44),
        0x9a8469,
        0xe7cf96,
    );
}

fn evidence_tent(s: &mut Set, at: Vec2, n: &str) {
    contact(s, at, 0.47, 0.32);
    s.trim([at.x, 0.15, at.y], [0.352, 0.30, 0.201], 0xe9a929, 0xffdc56);
    let mut p = Plate::new(23, 23, 0xffce44);
    letters(&mut p, n, 6, 4, 2, VOID);
    s.panel(p, [at.x, 0.17, at.y + 0.115], [0.275, 0.26], FRONT);
}
fn crime(s: &mut Set) {
    contact(s, BODY, 2.73, 1.27);
    crate::drape::lay(s);
    evidence_tent(s, BODY + vec2(-0.83, 0.68), "1");
    evidence_tent(s, CAMERA + vec2(-0.47, 0.39), "2");
    let x = CAMERA.x;
    let z = CAMERA.y;
    contact(s, CAMERA, 1.31, 0.73);
    for i in 0..3 {
        let a = 2.094 * i as f32;
        let dir = vec3(a.cos() * 0.41, -1.14, a.sin() * 0.41);
        let t = Transform::from_translation(vec3(x, 1.15, z) + dir / 2.)
            .with_rotation(Quat::from_rotation_arc(Vec3::Y, dir.normalize()))
            .with_scale(vec3(0.048, dir.length(), 0.047));
        let leg = s.piece([0.; 3], [1.; 3], 0x584337);
        s.commands.entity(leg).insert(t);
    }
    // Point Mara's timer camera at the space beside the mirror. Parent the
    // whole head so both the rear film cover and the lens turn together.
    let room = s.group.unwrap();
    let front = vec2(-0.6, MIRROR_Z) - CAMERA;
    let head = s
        .commands
        .spawn((
            ChildOf(room),
            Transform::from_xyz(x, 1.28, z)
                .with_rotation(Quat::from_rotation_y(front.x.atan2(front.y))),
            Visibility::Inherited,
        ))
        .id();
    s.group = Some(head);
    s.trim([0., 0., 0.], [0.62, 0.35, 0.29], 0x142031, 0x9d8871);
    s.trim([-0.037, 0.213, 0.], [0.26, 0.101, 0.23], VOID, 0xb9aba0);
    s.trim([0.21, 0.208, 0.], [0.11, 0.052, 0.16], VOID, BRASS);
    s.panel(evidence::camera(), [0., 0.01, 0.17], [0.71, 0.47], FRONT);
    crate::craft::mounted(
        s,
        vec3(0.02, -0.004, 0.),
        Vec3::Z,
        &[
            (0.141, 0.17, 0x303444),
            (0.22, 0.17, 0x303444),
            (0.23, 0.16, 0xb1926c),
            (0.257, 0.16, 0xaf8e69),
            (0.269, 0.15, 0x111423),
            (0.299, 0.15, 0x131b29),
            (0.304, 0.156, 0x65565b),
            (0.316, 0.156, 0x191c26),
            (0.368, 0.156, 0x25263b),
            (0.378, 0.165, 0x756355),
            (0.419, 0.165, 0x443f46),
            (0.423, 0.148, 0xfce0ad),
            (0.423, 0., 0x131723),
        ],
    );
    let mut iris = Plate::new(40, 40, 0);
    for (r, c) in [(19, 0xbb9d79), (17, 0x262d41), (12, 0x385970), (9, VOID)] {
        iris.oval(20, 20, r, r, c);
    }
    iris.oval(13, 13, 4, 3, 0x94cbd0);
    s.panel(iris, [0.02, -0.004, 0.426], [0.314, 0.314], FRONT);
    let mut back = Plate::new(73, 43, 0x292b32);
    frame(&mut back, 0, 0, 73, 43, 0x7d7565);
    back.rect(1, 2, 71, 7, 0xc3a680);
    back.rect(19, 1, 22, 11, VOID);
    back.rect(23, 3, 14, 6, 0x568793);
    back.rect(6, 14, 52, 24, 0x161926);
    back.rect(19, 17, 27, 18, 0x977656);
    back.rect(22, 19, 21, 10, IVORY);
    back.rect(22, 30, 21, 3, 0xbb4821);
    back.rect(63, 13, 5, 5, 0xf13b24);
    for j in 0..6 {
        back.rect(61, 21 + j * 3, 9, 1, 0x65584c);
    }
    s.panel(
        back,
        [0., -0.001, -0.151],
        [0.61, 0.34],
        Quat::from_rotation_y(PI),
    );
    s.group = Some(room);
    table(s, vec2(-3.56, 0.70), 1.98, 0.70, 0.82);
    paper_stack(s, vec2(-3.83, 0.75), 0.83);
    lamp(s, CRIME_LAMP, false);
    bench(s, vec2(4.37, 5.38), 1., 0x455453);
    bed(s, vec2(-3.58, 5.83), false, false);
}

fn bottles(s: &mut Set, x: f32, z: f32, y: f32, n: i32) {
    for i in 0..n {
        let a = x + i as f32 * 0.21;
        let h = 0.23 + (hash(i, n) % 9) as f32 * 0.014;
        let c = [0x2c4641, 0x3d282e, 0x64382b][i as usize % 3];
        s.trim([a, y + h / 2., z], [0.169, h, 0.17], c, shade(c, 35));
        s.block([a, y + h / 2., z + 0.092], [0.132, 0.105, 0.019], 0xdeaf72);
        s.trim(
            [a, y + h + 0.042, z],
            [0.073, 0.078, 0.079],
            0x201e29,
            IVORY,
        );
    }
}

// Luz's own photographs predate the murder. Mara's pictures are still
// sealed in the camera until the player develops them.
fn waterfront_print(seed: i32) -> Plate {
    let mut p = Plate::new(52, 35, 0xb35137);
    let x = 8 + hash(seed, 7) % 37;
    p.oval(x, 8, 5, 5, 0xf89860);
    for i in 0..8 {
        let y = 6 + hash(seed, i) % 15;
        p.rect(i * 7, y, 8, 24 - y, 0x55202a);
        for j in (y + 2..22).step_by(5) {
            if hash(seed + i, j) % 3 == 1 {
                p.rect(i * 7 + 2, j, 2, 3, 0xe27949);
            }
        }
    }
    p.rect(0, 22, 52, 13, 0x361823);
    for j in 0..30 {
        let x = hash(seed, j + 11) % 51;
        p.rect(x, 23 + hash(j, seed) % 11, 5, 1, 0x82322c);
    }
    if seed % 2 == 0 {
        p.rect(13, 4, 2, 24, 0x2c1522);
        p.line(1, 13, 41, 3, 0x2c1522);
        p.line(41, 3, 41, 17, 0x2c1522);
        p.rect(39, 17, 5, 4, 0x2c1522);
    }
    p
}

fn studio(s: &mut Set) {
    table(s, vec2(-3.27, 0.73), 2.85, 0.764, 0.92);
    bottles(s, -4.42, 0.76, 0.95, 6);
    crate::craft::enlarger(s, waterfront_print(2));
    table(s, vec2(3.12, 1.00), 3.12, 1.06, 0.94);
    bottles(s, 3.88, 0.904, 0.97, 3);
    s.trim(
        [BOX.x, 1.04, BOX.y],
        [1.456, 0.157, 0.56],
        0x17434a,
        0xd5ebcf,
    );
    s.block([BOX.x, 1.128, BOX.y], [1.38, 0.025, 0.478], 0xfffacc);
    for i in 0..4 {
        s.block(
            [BOX.x - 0.50 + i as f32 * 0.329, 1.15, BOX.y],
            [0.285, 0.011, 0.18],
            0x44262c,
        );
    }
    for x in [-4.22, 4.47] {
        table(s, vec2(x, 5.36), 0.88, 2.13, 0.86);
        for z in [4.75, 5.46, 6.14] {
            s.trim([x, 0.95, z], [0.725, 0.13, 0.55], 0x70302d, 0xd68564);
            s.block([x, 1.027, z], [0.61, 0.014, 0.47], 0x492435);
            s.block([x, 1.042, z], [0.39, 0.015, 0.28], 0xeaa386);
            let seed = ((x + z) * 24.) as i32;
            s.panel(
                waterfront_print(seed),
                [x, 1.051, z],
                [0.337, 0.239],
                flat(),
            );
        }
    }
}

fn linen_cart(s: &mut Set) {
    // The porter's abandoned cart sits beside his flat.
    let (x, z) = (4.49, 4.67);
    contact(s, vec2(x, z), 1.43, 2.83);
    for u in [-0.41, 0.41] {
        for v in [-0.95, 0.95] {
            s.trim([x + u, 0.108, z + v], [0.119, 0.21, 0.198], VOID, 0x9e8766);
            s.trim(
                [x + u, 0.74, z + v],
                [0.063, 1.03, 0.068],
                0x586b6c,
                0xb5ba9a,
            );
        }
    }
    for h in [0.27, 0.85] {
        s.trim([x, h, z], [0.94, 0.105, 2.09], 0x24343b, 0x53676b);
        for n in 0..3 {
            let v = z - 0.60 + n as f32 * 0.60;
            for i in 0..(if h < 0.5 { 3 } else { 4 - n }) {
                let u = x + (hash(n, i) % 6 - 3) as f32 * 0.012;
                let y = h + 0.121 + i as f32 * 0.123;
                let c = if (i + n) % 4 == 0 { 0x677e79 } else { 0xaca592 };
                s.trim(
                    [u, y, v],
                    [0.719, 0.115, 0.517],
                    shade(c, -32),
                    shade(c, 14),
                );
                s.block([u - 0.23, y + 0.062, v], [0.063, 0.012, 0.52], 0x863f36);
                s.block([u - 0.23, y, v + 0.262], [0.063, 0.115, 0.012], 0x642e2b);
            }
        }
    }
    s.trim(
        [x, 1.242, z + 0.95],
        [0.887, 0.075, 0.087],
        0x525350,
        0xc1904b,
    );
    for side in [-1., 1.] {
        s.block([x + side * 0.414, 1.14, z], [0.062, 0.037, 1.92], 0x867251);
    }
}

fn darkroom_delivery(s: &mut Set) {
    contact(s, vec2(-4.48, 5.37), 1.68, 3.32);
    for (n, z) in [4.68, 5.37, 6.06].into_iter().enumerate() {
        for j in 0..[2, 3, 1][n] {
            let x = -4.48 + (j as f32) * 0.024;
            let y = 0.266 + 0.53 * j as f32;
            let c = shade(0x8e5438, (n * 8) as i32 - j * 9);
            s.trim([x, y, z], [0.85, 0.519, 0.65], c, shade(c, 42));
            s.block([x, y + 0.266, z], [0.15, 0.013, 0.65], 0xbd905e);
            s.block([x, y, z + 0.328], [0.15, 0.519, 0.011], 0xbb815a);
            fittings::parcel(s, vec3(x, y, z), n as i32 * 8 + j, c);
        }
    }

    s.panel(
        sign("FILM", 0xffdaaa, 0x873626),
        [-4.47, 0.285, 6.405],
        [0.67, 0.25],
        FRONT,
    );
    s.trim([-4.44, 1.617, 5.39], [0.79, 0.062, 0.59], 0xefe2bd, IVORY);
    s.panel(
        waterfront_print(6),
        [-4.44, 1.66, 5.39],
        [0.71, 0.48],
        flat(),
    );
}

fn candelabra(s: &mut Set, x: f32, z: f32) {
    s.trim([x, 0.907, z], [0.37, 0.13, 0.37], BRONZE, GOLD);
    s.trim([x, 1.18, z], [0.093, 0.5, 0.093], BRASS, GOLD);
    s.trim([x, 1.33, z], [0.073, 0.073, 0.68], BRONZE, GOLD);
    for side in [-1., 0., 1.] {
        let a = z + 0.31 * side;
        let h = if side == 0. { 1.603 } else { 1.42 };
        s.trim([x, h - 0.118, a], [0.077, 0.241, 0.077], BRONZE, GOLD);
        s.trim([x, h, a], [0.167, 0.075, 0.167], BRASS, GOLD);
        s.trim([x, h + 0.18, a], [0.092, 0.331, 0.092], 0xd79e5b, IVORY);
        s.block([x, h + 0.395, a], [0.071, 0.139, 0.073], 0xffde75);
        crate::light::halo(s, [x, h + 0.427, a + 0.05], 0.72, 0xff8a26, 0.52, true);
        s.block([x, h + 0.427, a], [0.039, 0.156, 0.043], 0xfff6c7);
    }
}

fn landing(s: &mut Set, scene: Scene) {
    let c = palette(scene);
    for x in [-4.54, 4.54] {
        potted(
            s,
            vec2(x, 1.16),
            if scene == Scene::Fourth { 1.04 } else { 0.74 },
        );
    }
    if scene == Scene::Third {
        linen_cart(s);
        darkroom_delivery(s);
        return;
    }
    bench(s, vec2(-4.47, 5.36), -1., c.rug);
    table(s, vec2(4.49, 4.66), 0.87, 2.27, 0.83);
    if scene == Scene::Fourth {
        candelabra(s, 4.49, 4.19);
        for j in 0..4 {
            let h = 0.9 + j as f32 * 0.139;
            let x = 4.43 + (j % 2) as f32 * 0.083;
            let c = [0x4c1929, 0x312035, 0x393f38, 0x743038][j as usize];
            s.trim([x, h, 5.218], [0.674, 0.122, 0.426], c, shade(c, 19));
            s.block([x, h, 5.434], [0.617, 0.069, 0.016], 0xdfb776);
        }
    } else {
        bottles(s, 4.26, 4.01, 0.86, 3);
        paper_stack(s, vec2(4.29, 4.83), 0.83);
    }
}

// Two packed cases by the door. The brothers had been about to leave.
fn luggage(s: &mut Set) {
    let x = 4.25;
    contact(s, vec2(x, 5.92), 1.58, 1.95);
    for (z, h, c) in [(5.58, 0.91, 0x753d2c), (6.21, 0.74, 0x49302b)] {
        s.trim([x, h * 0.5, z], [0.87, h, 0.558], c, shade(c, 26));
        fittings::travel_case(s, x, z, h, c);
        s.trim([x, h - 0.17, z], [0.888, 0.043, 0.573], LACQUER, BRONZE);
        for side in [-1., 1.] {
            let u = x + side * 0.278;
            s.trim(
                [u, h * 0.5, z],
                [0.078, h + 0.028, 0.579],
                0x1c2024,
                0x31211f,
            );
            s.trim(
                [u, h - 0.17, z + 0.303],
                [0.108, 0.148, 0.044],
                BRONZE,
                GOLD,
            );
            s.block(
                [x + side * 0.13, h + 0.043, z],
                [0.056, 0.087, 0.072],
                BRONZE,
            );
        }
        s.trim([x, h + 0.10, z], [0.295, 0.061, 0.078], LACQUER, WOOD);
    }
}

fn room(s: &mut Set, scene: Scene) {
    use crate::building::Scene::*;
    match scene {
        Lobby => {
            desk(s);
            contact(s, vec2(4.59, 0.799), 0.85, 0.82);
            crate::craft::umbrella_stand(s, 4.59, 0.799);
            bench(s, vec2(4.44, 4.99), 1., 0x703637);
            potted(s, vec2(-4.36, 5.85), 0.97);
        }
        Second | Third | Fourth => landing(s, scene),
        Crime => crime(s),
        Vacant => {
            bed(s, vec2(4.06, 1.63), true, true);
            table(s, vec2(-3.28, 1.03), 2.77, 0.92, 0.85);
            paper_stack(s, LETTER, 0.86);
            bottles(s, -2.68, 0.97, 0.87, 3);
            bench(s, vec2(-4.21, 5.47), -1., 0x39433b);
            luggage(s);
        }
        Studio => studio(s),
        Porter => {
            bed(s, vec2(-3.56, 1.52), false, false);
            table(s, vec2(3.34, 0.99), 2.81, 0.87, 0.847);
            paper_stack(s, CLOCK, 0.86);
            s.trim([3.16, 1.29, 0.77], [0.482, 0.84, 0.39], 0x374447, 0x807769);
            crate::craft::punch_clock(s);
            bottles(s, 4.08, 1.01, 0.86, 2);
            bench(s, vec2(-4.39, 5.20), -1., 0x705335);
            table(s, vec2(4.31, 5.72), 1.08, 1.61, 0.73);
            ledger(s, vec2(4.31, 5.63), 0.75);
        }
        Basement => laundry::build(s),
        Suite => {
            lamp(s, LAMP, false);
            bench(s, vec2(-4.48, 5.32), -1., 0x7e2435);
            bench(s, vec2(4.47, 5.07), 1., 0x7e2435);
        }
        _ => unreachable!(),
    }
}

pub fn build(s: &mut Set) {
    for scene in INTERIORS {
        let root = s
            .commands
            .spawn((
                Room(scene),
                Transform::from_translation(scene.origin()),
                Visibility::Hidden,
            ))
            .id();
        s.group = Some(root);
        shell(s, scene, root);
        room(s, scene);
        for &spot in scene.spots() {
            if let Spot::Ammo(cache) = spot {
                ammo_box(s, cache);
            }
        }
    }
    s.group = None;
}
