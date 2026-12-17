//! Optional render proofs. Use the live scene and renderer at the problematic
//! wall angles, between the two drawings and on every directional walk cycle.
use super::*;
use agency_camera_study::ink::Plate;
use bevy::render::view::window::screenshot::{Screenshot, ScreenshotCaptured};
use game::{ENTRY, Scene};
use std::path::Path;

#[derive(Resource)]
struct Proof {
    frames: Vec<Game>,
    index: usize,
    sheet: Plate,
    warm: u32,
    pending: bool,
}

fn view(scene: Scene, pos: Vec2, degrees: f32, t: f32) -> Game {
    let mut g = Game::default();
    g.scene = scene;
    g.player = pos;
    g.pan = shot::shoulder() - degrees.to_radians();
    g.aiming = true;
    g.lens = t;
    g.foe.hp = 0;
    let i = Input {
        aim: true,
        ..default()
    };
    g.tick(&i, 0.);
    assert!(
        g.passable(pos),
        "camera outside walkable area in {scene:?} at {pos}"
    );
    g
}

// Replay the approach to 2A, hold right mouse, look from the window across
// the mirror to the tripod, then release. Exercise the frames between the
// fixed angles as well as the return to the exact same Survey composition.
fn inspect_apartment(frames: &mut Vec<Game>) {
    const DT: f32 = 1. / 30.;
    let mut driver = playthrough::Driver::default();
    let mut g = Game::default();
    let mut audio = sound::FilmAudio::default();
    loop {
        let (input, mark) = driver.next(&g, DT);
        if mark == Some("09-crime") {
            break;
        }
        // Preserve score phase, weather and room tails across the film cut.
        audio.preroll(&g);
        g.tick(&input, DT);
    }
    assert_eq!(g.scene, Scene::Crime);
    let survey = shot::rig(&g);
    let position = g.player;
    let cursor = survey.project(shot::point(game::BODY, 1.17, g.scene)) * 3.;
    let mut previous = 0.;
    for n in 0..180 {
        frames.push(g.clone());
        audio.frame(&g);
        let ease =
            |start, duration| agency_camera_study::lens::smooth((n as f32 - start) / duration);
        let turn = 1.47 * ease(21., 98.) - 0.71 * ease(127., 36.);
        g.tick(
            &Input {
                aim: n < 164,
                mouse: Some(cursor),
                look: vec2((turn - previous) / shot::TURN_PER_PIXEL, 0.),
                ..default()
            },
            DT,
        );
        previous = turn;
        assert_eq!(g.player, position);
        if (12..164).contains(&n) {
            assert_eq!(g.lens, 1.);
            let to_body = shot::bearing(game::BODY - position);
            assert!((shot::bearing(g.facing) - to_body - turn).abs() < 0.001);
        }
    }
    assert_eq!(g.lens, 0.);
    assert_eq!(survey.transform, shot::rig(&g).transform);
    audio.save(Path::new("captures/house-angles/inspection.wav"));
}

fn capture(
    mut proof: ResMut<Proof>,
    mut g: ResMut<Game>,
    mut commands: Commands,
    target: Res<Output>,
    mut exit: MessageWriter<AppExit>,
) {
    if proof.warm > 0 {
        proof.warm -= 1;
        return;
    }
    if proof.pending {
        return;
    }
    let i = proof.index;
    if i == proof.frames.len() {
        exit.write(AppExit::Success);
        return;
    }
    *g = proof.frames[i].clone();
    proof.pending = true;
    commands.spawn(Screenshot::image(target.0.clone())).observe(
        move |s: On<ScreenshotCaptured>, mut proof: ResMut<Proof>| {
            let shot = s.image.clone().try_into_dynamic().unwrap().to_rgb8();
            let path = Path::new("captures/house-angles");
            shot.save(path.join(format!("angle-{i:03}.png"))).unwrap();
            let x0 = i as i32 % 4 * 480;
            let y0 = i as i32 % 12 / 4 * 270;
            for y in 0..270 {
                for x in 0..480 {
                    let [r, g, b] = shot.get_pixel(x * 3 + 1, y * 3 + 1).0;
                    proof.sheet.dot(
                        x0 + x as i32,
                        y0 + y as i32,
                        u32::from_be_bytes([0, r, g, b]),
                    );
                }
            }
            if i % 12 == 11 {
                proof
                    .sheet
                    .image()
                    .try_into_dynamic()
                    .unwrap()
                    .save(path.join(format!("views-{}.png", i / 12)))
                    .unwrap();
            }
            proof.index += 1;
            proof.pending = false;
        },
    );
}

#[test]
#[ignore = "GPU review of room rotations, wall clearance and camera reversals"]
fn camera_contact_sheets() {
    std::fs::create_dir_all("captures/house-angles").unwrap();
    let mut frames = vec![];
    use Scene::*;
    for scene in building::PLAYABLE {
        let position = if scene == Court {
            vec2(2.2, 6.57)
        } else {
            vec2(0., 4.28)
        };
        for n in 0..12 {
            frames.push(view(scene, position, n as f32 * 30., 1.));
        }
    }
    for (scene, position, azimuth) in [
        (Court, vec2(1.94, 1.02), 180.),
        (Court, vec2(-4.55, 4.85), 90.),
        (Court, vec2(-1.52, 3.83), 180.),
        (Lobby, vec2(-3.47, 3.28), 20.),
        (Second, vec2(-3.33, 1.53), 180.),
        (Crime, vec2(3.13, 2.72), -90.),
        (Vacant, vec2(2.34, 5.91), 140.),
        (Studio, vec2(-2.61, 3.63), 0.),
        (Porter, vec2(2.92, 6.41), 125.),
        (Basement, vec2(-3.66, 3.32), -170.),
        (Suite, vec2(-0.24, 4.62), 11.),
        (Suite, vec2(0.76, 0.85), -50.),
    ] {
        for t in [0., 0.27, 0.43, 0.56, 0.79, 1.] {
            let mut g = view(scene, position, azimuth, t);
            g.aiming = t > 0.;
            frames.push(g);
        }
    }
    for scene in [Court, Lobby] {
        let mut g = Game::default();
        g.scene = scene;
        g.player = if scene == Court {
            vec2(1.92, 6.5)
        } else {
            ENTRY
        };
        for n in 1..=61 {
            g.tick(
                &Input {
                    axis: Vec2::NEG_Y,
                    aim: n > 48,
                    ..default()
                },
                1. / 60.,
            );
            if [12, 20, 31, 42, 53, 61].contains(&n) {
                assert!(g.walking);
                frames.push(g.clone());
            }
        }
    }
    inspect_apartment(&mut frames);
    presentation(&mut frames);
    // Keep the two movie edits reproducible and use one Bevy instance for
    // every GPU proof, including when the suite runs on concurrent threads.
    assert_eq!(frames.len(), 480);
    witness_motion(&mut frames);
    survival(&mut frames);
    supply_boxes(&mut frames);
    assert_eq!(frames.len() % 12, 0);
    let mut app = game_app();
    offscreen(&mut app);
    app.insert_resource(Proof {
        frames,
        index: 0,
        sheet: Plate::new(1920, 810, 0),
        warm: 72,
        pending: false,
    })
    .add_systems(Update, capture.in_set(CaseSet::Think));
    assert_eq!(run_stage(&mut app), AppExit::Success);
}

// Keep the film's camera frame numbers intact. The first sheet follows the
// entire magazine exchange, the second checks the close strike in both views.
fn survival(frames: &mut Vec<Game>) {
    let mut g = view(Scene::Suite, vec2(0., 4.93), 0., 1.);
    g.ammo.loaded = 0;
    g.captions = true;
    for i in 0..=36 {
        g.tick(
            &Input {
                aim: true,
                reload: i == 0,
                ..default()
            },
            1. / 30.,
        );
        if i % 3 == 1 {
            frames.push(g.clone());
        }
    }
    assert_eq!(g.ammo.loaded, combat::MAGAZINE);
    for aim in [false, true] {
        let mut g = view(
            Scene::Vacant,
            vec2(1.7, 3.36),
            0.,
            if aim { 1. } else { 0. },
        );
        g.aiming = aim;
        g.foe.pos = g.scene.zombie().unwrap().1;
        g.foe.hp = game::FOE_HP;
        g.health = 1;
        g.ammo.loaded = 0;
        g.ammo.reserve = 0;
        for i in 0..=18 {
            g.tick(
                &Input {
                    aim,
                    strike: i == 1,
                    ..default()
                },
                1. / 30.,
            );
            if [0, 2, 5, 7, 12, 18].contains(&i) {
                frames.push(g.clone());
            }
        }
        assert_eq!(g.foe.hp, game::FOE_HP - 1);
    }
}

// One column per box. Walkable approach in Survey, close view, same view
// after pickup. The supplies on the desk must not hide the timecard.
fn supply_boxes(frames: &mut Vec<Game>) {
    use building::{Cache, Spot};
    for row in 0..3 {
        for (scene, position, cache) in [
            (Scene::Second, vec2(3.08, 5.42), Cache::Landing),
            (Scene::Vacant, vec2(-2.75, 5.47), Cache::Kells),
            (Scene::Porter, vec2(2.35, 2.45), Cache::Porter),
            (Scene::Suite, vec2(2.99, 5.07), Cache::Suite),
        ] {
            let spot = Spot::Ammo(cache);
            let look = shot::bearing(spot.at() - position).to_degrees();
            let mut g = view(scene, position, look, if row == 0 { 0. } else { 1. });
            g.aiming = row > 0;
            assert_eq!(g.visible_spot(), Some(spot));
            if row == 2 {
                g.tick(
                    &Input {
                        aim: true,
                        accept: true,
                        ..default()
                    },
                    1. / 30.,
                );
                assert!(g.ammo.taken(cache));
                assert_ne!(g.visible_spot(), Some(spot));
            }
            frames.push(g);
        }
    }
}

// Approach the lobby in Witness, look up and down while moving, then
// release. Exercise both extreme elevations using ordinary pointer input.
fn witness_motion(frames: &mut Vec<Game>) {
    let mut g = Game::default();
    let mut audio = sound::FilmAudio::default();
    let mut driver = playthrough::Driver::default();
    const DT: f32 = 1. / 30.;
    loop {
        let (input, _) = driver.next(&g, DT);
        // Start before the driver's first camera move. The street still
        // comes from later in the route, already at the shoulder.
        if g.scene == Scene::Court && input.aim {
            break;
        }
        audio.preroll(&g);
        g.tick(&input, DT);
    }
    assert_eq!(g.lens, 0.);
    let cursor = shot::rig(&g).project(shot::point(game::DOOR, 1.17, g.scene)) * 3.;
    let mut last = Vec2::ZERO;
    for n in 0..240 {
        let ease = |s, len| agency_camera_study::lens::smooth((n as f32 - s) / len);
        let turn = 0.58 * ease(36., 52.) - 0.96 * ease(93., 60.) + 0.38 * ease(161., 39.);
        // The door's distance determines how much vertical travel fits on
        // screen. Reverse at the visible limits to finish back at neutral.
        let center = shot::witness_center(&agency_camera_study::lens::Rig::at(1.), g.aim_range).y;
        let up = (center - 17.).min(112.);
        let down = (252. - center).min(83.);
        let pitch = -up * ease(47., 34.) + (up + down) * ease(97., 51.) - down * ease(167., 31.);
        let look = vec2(turn / shot::TURN_PER_PIXEL, pitch / 0.24);
        let axis = match n {
            37..=60 | 119..=142 => Vec2::NEG_Y,
            72..=89 => Vec2::X,
            147..=164 => Vec2::NEG_X,
            _ => Vec2::ZERO,
        };
        g.tick(
            &Input {
                aim: (12..220).contains(&n),
                mouse: Some(cursor),
                look: look - last,
                axis,
                ..default()
            },
            DT,
        );
        if matches!(n, 85 | 149 | 205) {
            assert_eq!(g.walking, n != 205);
            assert!(
                (g.aim_height - pitch).abs() < 0.01,
                "frame {n}: {} vs {pitch}",
                g.aim_height
            );
        }
        last = look;
        frames.push(g.clone());
        audio.frame(&g);
    }
    assert_eq!(g.lens, 0.);
    audio.save(Path::new("captures/house-angles/witness.wav"));
    // Two sheets beyond the eight-second take. Look for wrist or shoulder
    // breaks at short focus, and check the same silhouette under room lights.
    for (scene, range) in [
        (Scene::Crime, 1.45),
        (Scene::Studio, 1.85),
        (Scene::Basement, 3.15),
        (Scene::Vacant, 9.),
    ] {
        for (i, height) in [-112., -62., -22., 0., 38., 83.].into_iter().enumerate() {
            let mut g = view(scene, vec2(0., 4.28), 0., 1.);
            g.aim_range = range;
            g.aim_height = height;
            g.clock = if i == 4 { 3.24 } else { 7.25 };
            g.tick(
                &Input {
                    aim: true,
                    ..default()
                },
                0.,
            );
            frames.push(g);
        }
    }
}

// Keep the original 396 review frames stable for the short edit. The sheets
// that follow exercise presentation states missing from a successful run.
fn presentation(frames: &mut Vec<Game>) {
    use Scene::*;
    use game::Panel;
    let mut g = Game::default();
    let mut driver = playthrough::Driver::default();
    let mut milestone = |wanted: &str| {
        while !driver.done() {
            let (input, label) = driver.next(&g, 1. / 30.);
            if label == Some(wanted) {
                return g.clone();
            }
            g.tick(&input, 1. / 30.);
        }
        panic!("Missing capture {wanted}")
    };
    let mut street = milestone("03-court");
    let mut lobby = milestone("04-lobby");
    let mut nell = milestone("05-nell");
    let mut injury = milestone("12-witness");
    let shot = milestone("13-shot");
    let mut luz = milestone("17-luz");
    let mut bag = milestone("18-bag");
    let mut photos = milestone("20-lightbox");
    let mut compare = milestone("21b-detail");
    let mut assessment = milestone("33-suspect");
    let mut rush = milestone("37-rush");
    let mut seal = milestone("39-seal");
    let mut duel = milestone("40-duel");
    let ash = milestone("41-ash");
    let mut report = milestone("42-report");

    street.captions = true;
    street.muted = true;
    street.instant = true;
    frames.push(street.clone());
    street.panel = Panel::Pause;
    street.panel_age = 1.;
    frames.push(street.clone());
    street.option = 4;
    street.effects = 10;
    street.music = 0;
    frames.push(street);
    lobby.panel = Panel::Directory;
    lobby.option = 0;
    frames.push(lobby.clone());
    lobby.panel = Panel::File;
    frames.push(lobby);
    injury.foe.alert = true;
    injury.foe.windup = 0.48;
    injury.health = 1;
    injury.shock = 0.27;
    injury.captions = true;
    injury.caption = "A sharp intake of breath";
    injury.caption_time = 0.6;
    frames.push(injury.clone());
    injury.health = 0;
    injury.shock = 0.;
    injury.panel = Panel::Down;
    injury.panel_age = 0.7;
    frames.push(injury);
    bag.bag.toggle();
    frames.push(bag);
    photos.note("One frame is empty. Pin the two visitors.");
    frames.push(photos);
    compare.option = 2;
    compare.note("The same lamp burns in both frames. Even its reflection is clear.");
    frames.push(compare);
    rush.player = rush.boss.unwrap().target;
    rush.captions = true;
    rush.caption = "A rising snarl";
    rush.caption_time = 0.83;
    frames.push(rush);
    seal.lens = 1.;
    seal.aiming = true;
    seal.captions = true;
    seal.caption = "Three rising chimes";
    seal.caption_time = 1.;
    frames.push(seal);
    for f in case::FINDINGS {
        report.panel = Panel::Finding(f);
        frames.push(report.clone());
    }
    report.panel = Panel::None;
    report.file.challenged = true;
    report.file.theory = case::Theory::Human;
    frames.push(report.clone());
    report.panel = Panel::File;
    report.reading_file = true;
    report.option = 4;
    frames.push(report);
    for t in [
        0.19, 1.32, 1.85, 2.65, 3.31, 3.68, 4.11, 4.41, 4.90, 5.58, 5.96, 6.64,
    ] {
        let mut arrival = Game::default();
        while arrival.age < t {
            arrival.tick(&Input::default(), 1. / 60.);
        }
        frames.push(arrival);
    }
    for (scene, pos, yaw) in [
        (Lobby, vec2(-3.35, 3.48), 3.),
        (Lobby, vec2(-3.82, 3.55), 21.),
        (Studio, vec2(-3.31, 3.57), 2.),
        (Studio, vec2(-2.39, 3.56), -28.),
        (Suite, vec2(0., 3.59), -7.),
        (Suite, vec2(1.16, 3.73), -36.),
        (Crime, vec2(-2.87, 3.79), -9.),
        (Crime, vec2(-1.23, 3.68), 15.),
        (Porter, vec2(3.34, 2.28), 0.),
        (Basement, vec2(1.43, 4.43), 90.),
        (Fourth, vec2(3.19, 2.66), 5.),
        (Vacant, vec2(1.44, 3.18), -28.),
    ] {
        frames.push(view(scene, pos, yaw, 1.));
    }
    frames.push(nell.clone());
    frames.push(luz.clone());
    frames.push(assessment.clone());
    frames.push(shot.clone());
    for npc in [&mut nell, &mut luz, &mut assessment] {
        npc.captions = true;
        npc.caption_time = 1.;
        npc.caption = "Rain on glass";
    }
    nell.panel_age = 3.46;
    luz.panel_age = 4.02;
    assessment.panel_age = 4.21;
    frames.extend([nell, luz, assessment, duel.clone()]);
    for fraction in [0.04, 0.25, 0.46, 0.70] {
        let mut g = ash.clone();
        let b = g.boss.as_mut().unwrap();
        b.elapsed = b.duration * fraction;
        g.foe.dissolve = b.elapsed;
        g.foe.hit = (0.24 - b.elapsed).max(0.);
        frames.push(g);
    }
    for fraction in [0.04, 0.25, 0.46, 0.70] {
        let mut zombie = shot.clone();
        zombie.foe.hp = 0;
        zombie.foe.dissolve = crate::combat::FADE_TIME * (1. - fraction);
        zombie.foe.hit = (0.24 - fraction * crate::combat::FADE_TIME).max(0.);
        zombie.flash = 0.;
        frames.push(zombie);
    }
    duel.flash = 0.;
    duel.foe.hit = 0.;
    for phase in [
        crate::combat::Phase::Mark,
        crate::combat::Phase::Seal,
        crate::combat::Phase::Burst,
        crate::combat::Phase::Rush,
    ] {
        for lens in [0., 0.63] {
            let mut g = duel.clone();
            g.player = vec2(0., 4.95);
            g.foe.pos = vec2(-1., 1.85);
            g.facing = (g.foe.pos - g.player).normalize();
            g.aiming = lens > 0.;
            g.lens = lens;
            let b = g.boss.as_mut().unwrap();
            b.phase = phase;
            b.start = g.foe.pos;
            b.target = vec2(0.5, 5.43);
            b.elapsed = b.duration * 0.59;
            frames.push(g);
        }
    }
    for (scene, pos, yaw, age) in [
        (Court, vec2(2.2, 5.73), 0., 1.00),
        (Court, vec2(2.2, 5.73), 0., 1.12),
        (Court, vec2(2.2, 5.73), 0., 1.22),
        (Court, vec2(2.2, 5.73), 145., 1.61),
        (Basement, vec2(-3.51, 4.36), 0., 1.25),
        (Basement, vec2(-2.32, 4.22), -23., 1.68),
        (Basement, vec2(-3.38, 3.08), 178., 2.05),
        (Basement, vec2(-1.28, 3.86), 95., 3.45),
        (Vacant, vec2(1.17, 5.95), 90., 4.15),
        (Third, vec2(-1.87, 5.48), -90., 4.56),
        (Crime, vec2(0.13, 1.43), 102., 5.01),
        (Second, vec2(2.05, 3.92), 29., 5.10),
    ] {
        let mut pose = view(scene, pos, yaw, 1.);
        pose.clock = age;
        pose.age = age;
        frames.push(pose);
    }
}
