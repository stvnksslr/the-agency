//! Water, steam and the work tables below Bracken House.
use super::*;
use crate::craft::mounted;

fn washer(s: &mut Set, z: f32) {
    let x = 4.03;
    s.trim([x, 0.698, z], [1.19, 1.38, 1.264], 0x455666, 0x738590);
    let aisle = Quat::from_rotation_y(-FRAC_PI_2);
    let washer_no = if z < 5. { 1 } else { 2 };
    let mut p = Plate::new(122, 132, 0x5c6b72);
    for j in 0..132 {
        for i in 0..122 {
            let tone = hash(i / 7, j / 5) % 6 - 3 + (110 - j) / 6;
            let tarnish = if hash(i / 3, washer_no + j / 9) % 32 == 1 {
                -9
            } else {
                0
            };
            p.dot(i, j, shade(0x586a73, tone + tarnish));
        }
    }
    frame(&mut p, 2, 2, 118, 125, 0x263646);
    frame(&mut p, 3, 3, 116, 123, 0x9faaa0);
    p.rect(4, 4, 114, 23, 0x213240);
    p.rect(4, 25, 114, 2, 0x0c1924);
    for i in [17, 37, 57] {
        p.oval(i, 15, 9, 9, 0x101721);
        p.oval(i, 14, 7, 7, 0xbdc2af);
        p.oval(i, 15, 6, 6, 0x536267);
        p.oval(i, 16, 5, 5, 0x28333a);
        let delta = hash(i, washer_no) % 9 - 4;
        p.line(i, 15, i + delta, 9, BONE);
        p.line(i + 1, 15, i + delta + 1, 9, BONE);
    }
    p.rect(73, 8, 39, 14, 0x101825);
    p.rect(76, 10, 33, 9, 0x54261d);
    letters(
        &mut p,
        if washer_no == 1 { "00 00" } else { "  END" },
        78,
        11,
        1,
        0xf59545,
    );
    if washer_no == 1 {
        p.rect(91, 12, 2, 2, 0xf59545);
        p.rect(91, 16, 2, 2, 0xf59545);
    }
    p.oval(61, 76, 46, 46, 0x253340);
    p.oval(61, 73, 45, 45, 0x9ca99f);
    s.panel(p, [x - 0.608, 0.696, z], [1.22, 1.32], aisle);
    // A chrome lip with real depth around the recessed glass.
    let at = vec3(x - 0.606, 0.618, z);
    mounted(
        s,
        at,
        Vec3::NEG_X,
        &[
            (0., 0.44, 0x121928),
            (0.039, 0.44, 0x374b57),
            (0.056, 0.428, 0x8da3a5),
            (0.064, 0.414, 0xdfdfc4),
            (0.074, 0.364, 0x758789),
            (0.069, 0.349, 0x344e58),
            (0.042, 0.327, 0x1a2934),
            (0.038, 0.307, 0x617a7e),
            (0.025, 0.296, 0x101924),
            (0.025, 0., 0x16212e),
        ],
    );
    let mut glass = Plate::new(72, 72, 0);
    glass.oval(36, 36, 35, 35, 0x091927);
    for n in 0..3 {
        glass.oval(
            25 + n * 9,
            45 + n * 3,
            18,
            10,
            if (n + washer_no) % 2 == 0 {
                0x2b424e
            } else {
                0x182f3c
            },
        );
    }
    for u in 0..72 {
        for v in 0..72 {
            let c = glass.get(u, v);
            if c == 0 {
                continue;
            }
            let edge = (u - 36) * (u - 36) + (v - 36) * (v - 36);
            let ray = u + v * 2 / 3;
            let k = match ray {
                33..=40 => 0.44,
                44..=45 => 0.59,
                69..=90 => 0.09,
                _ if edge > 1024 => 0.19,
                _ => 0.,
            };
            glass.dot(u, v, mix(c, 0xc3ebe3, k));
        }
    }
    glass.line(41, 65, 55, 59, 0x648585);
    glass.oval(15, 25, 3, 4, 0x90b4b8);
    s.panel(glass, (at - Vec3::X * 0.029).to_array(), [0.634; 2], aisle);
    for dy in [-0.132, 0.132] {
        s.trim(
            [x - 0.661, 0.618 + dy, z - 0.41],
            [0.101, 0.103, 0.152],
            0x23333b,
            0x899691,
        );
    }
    s.trim(
        [x - 0.686, 0.618, z + 0.401],
        [0.061, 0.228, 0.082],
        0xbda982,
        0xf0d9ad,
    );
    s.trim([x, 1.586, z], [1.18, 0.388, 1.25], 0x26333e, 0x586a70);
    let mut coin = Plate::new(120, 31, 0x162535);
    frame(&mut coin, 1, 1, 118, 29, 0x647078);
    coin.rect(6, 5, 22, 21, 0x966542);
    coin.rect(7, 6, 20, 19, 0xc9b078);
    letters(
        &mut coin,
        if washer_no == 1 { "1" } else { "2" },
        12,
        8,
        2,
        0x26303b,
    );
    for u in (34..83).step_by(5) {
        coin.rect(u, 7, 3, 17, 0x071320);
        coin.rect(u, 7, 1, 16, 0x4c6269);
    }
    coin.rect(88, 6, 25, 18, 0x62685e);
    coin.rect(91, 9, 19, 5, VOID);
    coin.rect(92, 16, 17, 4, 0xd8a75f);
    s.panel(coin, [x - 0.602, 1.58, z], [1.199, 0.309], aisle);

    for y in [0.11, 1.37, 1.77] {
        s.trim([x, y, z], [1.21, 0.071, 1.29], 0x192b35, 0x819291);
    }
    s.trim(
        [x - 0.13, 1.817, z],
        [0.72, 0.035, 0.96],
        0x23323c,
        0x445661,
    );
    s.trim(
        [x + 0.39, 1.92, z],
        [0.309, 0.241, 1.015],
        0x162635,
        0x657374,
    );
    for dx in [-0.21, 0.21] {
        s.trim(
            [x + 0.381, 2.051, z + dx],
            [0.143, 0.039, 0.21],
            0x9b835e,
            0xdbb376,
        );
        s.block([x + 0.381, 2.075, z + dx], [0.039, 0.017, 0.138], VOID);
    }
    let mut vent = Plate::new(60, 64, 0x3b4c59);
    frame(&mut vent, 1, 1, 58, 62, 0x243746);
    for i in 0..5 {
        vent.rect(10, 33 + i * 5, 40, 3, 0x202e38);
        vent.rect(10, 33 + i * 5, 40, 1, 0x829091);
    }
    vent.rect(9, 8, 27, 12, 0xb39f73);
    for y in [11, 15] {
        vent.rect(12, y, 20, 2, 0x574332);
    }
    s.panel(vent, [x, 0.75, z + 0.645], [0.99, 1.055], FRONT);
}
pub(super) fn build(s: &mut Set) {
    table(s, vec2(3.48, 0.95), 2.81, 0.923, 0.86);
    ledger(s, LEDGER, 0.86);
    bottles(s, 2.41, 0.82, 0.90, 4);
    for z in [4.17, 5.60] {
        washer(s, z);
    }
    contact(s, vec2(4.04, 4.94), 1.84, 3.36);
    for x in [-4.14, -2.76] {
        contact(s, vec2(x, 1.17), 1.73, 1.48);
        s.trim([x, 1.4, 1.09], [1.15, 2.71, 1.126], 0x273342, 0x916550);
        s.trim([x, 1.4, 1.58], [0.785, 2.61, 0.424], 0x354553, 0x483d40);
        for y in [0.18, 0.93, 2.21, 2.53] {
            s.trim([x, y, 1.19], [1.234, 0.124, 1.302], 0x151e2a, 0x977458);
        }
        boiler(s, x);
    }
    // The shared riser between the two gauges exhales in time with the bed.
    let [x, y, z] = crate::weather::VENT.to_array();
    s.trim([x, 1.21, z], [1.49, 0.079, 0.074], 0x794431, 0xbb8857);
    s.trim(
        [x, (y + 1.21) * 0.5, z],
        [0.108, y - 1.21, 0.108],
        0x603426,
        BRASS,
    );
    for y in [1.21, 1.58, y - 0.064] {
        s.trim([x, y, z], [0.165, 0.112, 0.157], 0x463532, 0xc17d49);
    }
    crate::weather::steam(s);
    table(s, vec2(-3.23, 5.83), 2.91, 1.34, 0.83);
    press(s);
}

fn boiler(s: &mut Set, x: f32) {
    let silver = 0x899590;
    let slate = 0x182231;
    // Copper jackets and dark inset castings. A raised lip catches the
    // window side light on the vertical edges of each panel.
    for a in [-0.515, 0.515] {
        s.trim(
            [x + a, 1.58, 1.65],
            [0.096, 2.32, 0.109],
            0x8c553e,
            0xd69951,
        );
        s.block([x + a - 0.022, 1.55, 1.711], [0.026, 2.14, 0.019], 0xb77d51);
        for y in [0.37, 1.19, 1.92, 2.68] {
            s.trim([x + a, y, 1.662], [0.141, 0.121, 0.144], slate, BRONZE);
        }
    }
    mounted(
        s,
        vec3(x, 0., 1.03),
        Vec3::Y,
        &[
            (2.64, 0.22, 0x654738),
            (2.82, 0.22, 0x816053),
            (2.84, 0.21, BRONZE),
            (2.87, 0.161, 0x4f3130),
            (3.09, 0.161, 0x794833),
            (3.12, 0.20, 0xb17e55),
            (3.18, 0.20, 0x433133),
            (3.18, 0., 0x23161d),
        ],
    );
    s.trim([x, 3.084, 0.59], [0.27, 0.25, 0.823], 0x4b3230, 0x926d4e);
    let mut face = Plate::new(70, 103, 0x394850);
    for v in 0..103 {
        for u in 0..70 {
            let scratch = hash(u / 2, v / 8) % 17;
            let fade = if scratch == 2 { -12 } else { 0 };
            let c = shade(0x364653, hash(u, v) % 7 - 3 + fade);
            face.dot(u, v, c);
        }
    }
    frame(&mut face, 1, 1, 68, 101, 0x151f2a);
    frame(&mut face, 3, 3, 64, 97, 0x64706d);
    for u in [8, 61] {
        for v in (9..101).step_by(21) {
            face.oval(u, v, 3, 3, slate);
            face.oval(u, v - 1, 2, 2, 0x87644a);
            face.rect(u - 1, v - 3, 3, 1, 0xcaa267);
        }
    }
    face.rect(15, 7, 40, 11, slate);
    letters(
        &mut face,
        if x < -3. { "BH 01" } else { "BH 02" },
        20,
        9,
        1,
        0xc9ae82,
    );
    face.oval(35, 42, 24, 24, slate);
    face.rect(19, 68, 32, 3, 0x716451);
    s.panel(face, [x, 1.57, 1.799], [0.781, 1.149], FRONT);
    mounted(
        s,
        vec3(x, 1.675, 1.78),
        Vec3::Z,
        &[
            (0., 0.254, 0x121928),
            (0.067, 0.254, 0x995331),
            (0.087, 0.24, 0xe5b978),
            (0.087, 0., 0x171e29),
        ],
    );
    s.panel(boiler_dial(), [x, 1.675, 1.872], [0.48; 2], FRONT);
    // Small red wheels in front of the common pipe.
    mounted(
        s,
        vec3(x, 1.21, 1.79),
        Vec3::Z,
        &[
            (0., 0.064, slate),
            (0.12, 0.064, 0x92564b),
            (0.126, 0., 0xad8759),
        ],
    );
    let mut wheel = Plate::new(52, 52, 0);
    for (r, c) in [
        (25, 0x40131e),
        (24, 0xd04d34),
        (22, 0x862724),
        (19, 0x601b23),
        (17, 0),
    ] {
        wheel.oval(26, 26, r, r, c);
    }
    for i in 0..6 {
        let dir = Vec2::from_angle(std::f32::consts::FRAC_PI_3 * i as f32 + 0.4) * 20.;
        for du in -1..=1 {
            for dv in -1..=1 {
                wheel.line(
                    26 + du,
                    26 + dv,
                    26 + du + dir.x as i32,
                    26 + dv + dir.y as i32,
                    if dv < 0 { 0xe96747 } else { 0x9d2d26 },
                );
            }
        }
    }
    wheel.oval(26, 26, 8, 8, 0x662225);
    wheel.oval(26, 26, 5, 5, 0xb4915d);
    wheel.oval(26, 26, 3, 3, slate);
    wheel.line(8, 10, 13, 5, 0xfb9b5d);
    s.panel(wheel, [x, 1.21, 1.921], [0.372; 2], FRONT);
    let mut grille = Plate::new(64, 48, slate);
    frame(&mut grille, 1, 1, 62, 46, 0x856647);
    frame(&mut grille, 3, 3, 58, 42, 0x42525a);
    for v in (10..43).step_by(6) {
        grille.rect(10, v, 44, 3, 0x091420);
        grille.rect(10, v - 1, 44, 1, silver);
        grille.rect(11, v, 42, 1, 0x3d4b4e);
        grille.rect(29, v, 5, 3, slate);
    }
    s.panel(grille.clone(), [x, 0.55, 1.808], [0.694, 0.52], FRONT);
    s.panel(
        grille,
        [x + 0.584, 1.67, 1.07],
        [0.735, 0.557],
        Quat::from_rotation_y(FRAC_PI_2),
    );
    for a in [-0.36, 0.36] {
        s.block([x + 0.58, 1.41, 1.1 + a], [0.02, 2.37, 0.053], 0x493833);
    }
}

fn press(s: &mut Set) {
    // A raised, hinged platen and counterweight. All parts stay within the
    // worktop and the front corners leave the aisle beside the table clear.
    let x = -2.8;
    let z = 5.89;
    let steel = 0x394a55;
    s.trim([x, 0.932, z], [1.71, 0.17, 0.969], 0x23313c, 0x798a85);
    s.trim(
        [x, 1.057, z - 0.11],
        [1.49, 0.077, 0.66],
        0x958d79,
        0xdbcdab,
    );
    for v in [-0.61, 0.61] {
        s.trim(
            [x + v, 1.267, z + 0.356],
            [0.149, 0.56, 0.153],
            steel,
            0xab9c81,
        );
        mounted(
            s,
            vec3(x + v, 1.48, z + 0.236),
            Vec3::Z,
            &[
                (0., 0.105, 0x1b2732),
                (0.189, 0.105, 0x82725d),
                (0.20, 0., BRONZE),
            ],
        );
        s.trim(
            [x + v, 1.235, z - 0.503],
            [0.15, 0.424, 0.052],
            steel,
            BRONZE,
        );
    }
    let mut lint = Plate::new(95, 41, 0xccbc99);
    for u in [9, 13, 77, 81] {
        lint.rect(u, 0, 2, lint.h, 0x76362c);
    }
    for v in (0..41).step_by(4) {
        lint.rect(21, v, 44, 1, 0xbbaa8d);
    }
    s.panel(lint, [x, 1.104, z - 0.11], [1.42, 0.655], flat());
    let room = s.group.unwrap();
    let pivot = s
        .commands
        .spawn((
            ChildOf(room),
            Visibility::Inherited,
            Transform::from_xyz(x, 1.37, z + 0.18).with_rotation(Quat::from_rotation_x(0.36)),
        ))
        .id();
    s.group = Some(pivot);
    s.trim([0., 0., -0.267], [1.522, 0.135, 0.704], 0x1c2a36, 0x829184);
    s.trim(
        [0., -0.08, -0.267],
        [1.534, 0.04, 0.705],
        0xa0a59b,
        0xbf9a65,
    );
    s.trim([0., 0.109, -0.21], [1.22, 0.136, 0.452], steel, 0x4a646a);
    for dx in [-0.446, 0.446] {
        s.trim([dx, 0.176, -0.48], [0.07, 0.108, 0.367], 0x24323d, 0xb49969);
    }
    s.trim([0., 0.18, -0.647], [1.034, 0.09, 0.084], 0x3d2022, 0xa14a37);
    s.group = Some(room);
    for i in 0..4 {
        let u = -4.155 + (hash(i, 1) % 7 - 3) as f32 * 0.009;
        let y = 0.911 + 0.122 * i as f32;
        let v = 5.82 + (hash(i, 31) % 7 - 3) as f32 * 0.014;
        let c = if i == 1 { 0x72918e } else { 0xb0a58a };
        s.trim([u, y, v], [0.693, 0.119, 0.857], shade(c, -27), shade(c, 9));
        s.block(
            [u, y - 0.012, v - 0.43],
            [0.55, 0.022, 0.017],
            shade(c, -61),
        );
        s.block([u + 0.207, y, v - 0.436], [0.054, 0.117, 0.013], 0x7f3932);
        s.block([u + 0.207, y + 0.069, v], [0.054, 0.01, 0.862], 0xa84a31);
    }
}
