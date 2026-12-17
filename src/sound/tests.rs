use super::*;

#[test]
#[ignore = "Export the game mix and cue positions without rendering video"]
fn soundtrack() {
    use std::io::Write;
    let path = Path::new("captures/sound-stage");
    std::fs::create_dir_all(path).unwrap();
    let mut log = std::fs::File::create(path.join("events.txt")).unwrap();
    let mut driver = crate::playthrough::Driver::default();
    let mut g = Game::default();
    let mut film = FilmAudio::default();
    while !driver.done() {
        let n = driver.frames;
        let (input, mark) = driver.next(&g, 1. / 30.);
        if !g.sound.is_empty() || mark.is_some() {
            writeln!(
                log,
                "{:.3} {:?} {:?} {} {:?}",
                n as f32 / 30.,
                g.scene,
                g.panel,
                mark.unwrap_or(""),
                g.sound
            )
            .unwrap();
        }
        film.frame(&g);
        g.tick(&input, 1. / 30.);
    }
    assert_eq!(g.scene, Scene::Report);
    assert_eq!(film.bytes.len(), driver.frames * 1600 * 4);
    film.save(&path.join("mix.wav"));
}

fn trigger(cue: Cue) -> Trigger {
    Trigger {
        cue,
        surface: Surface::Wood,
        side: 1.,
        running: false,
        creeping: false,
        world: Scene::Suite,
        fast: false,
    }
}

#[test]
fn every_effect_is_finite_audible_and_releases() {
    use Cue::*;
    for c in [
        Thunder, Motor, Unlatch, CarDoor, Radio, Advance, Develop, Pin, Select, Back, Cloth, Call,
        Claw, Windup, Mark, Seal, Burst, Scatter, Deflect, Record, Drop, Door, Step, Splash, Paper,
        Tap, Wrong, Open, Glass, Growl, Fire, Hit, Hurt, Ash, Brooch, Lift, Shutter, Reveal, Rush,
        Ward, Bell, Lost, Heal, Ammo, Reload, Dry, Strike, Stir, Knock,
    ] {
        let mut voice = fx::Voice::new(trigger(c), 41924);
        let mut peak = 0_f32;
        let mut last = Vec2::ZERO;
        for _ in 0..HZ * 7 {
            if !voice.alive() {
                break;
            }
            last = voice.next(1.);
            assert!(last.is_finite(), "{c:?}");
            peak = peak.max(last.abs().max_element());
        }
        assert!(
            !voice.alive() && last.abs().max_element() < 0.002,
            "tail {last:?} for {c:?}"
        );
        assert!(peak > 0.018 && peak < 1.75, "{c:?} peak {peak}");
    }
}

#[test]
fn simultaneous_effects_leave_headroom_for_playback() {
    let mut g = Game::default();
    g.scene = Scene::Suite;
    g.sound = vec![
        Cue::Thunder,
        Cue::Fire,
        Cue::Hit,
        Cue::Hurt,
        Cue::Growl,
        Cue::Ash,
    ];
    g.effects = 10;
    g.music = 10;
    let mut state = Events::default();
    let mut m = Mixer::default();
    state.send(&g);
    m.receive(&mut state);
    let mut peak = 0_f32;
    for _ in 0..HZ {
        let sample = m.next();
        assert!(sample.is_finite());
        peak = peak.max(sample.abs().max_element());
    }
    assert!(peak > 0.49 && peak <= 0.617, "peak = {peak}");
}

#[test]
fn live_channels_match_export_and_mute_fades_to_exact_zero() {
    let mut g = Game::default();
    let radio = Radio::default();
    let mut live = radio.decoder();
    let mut film = FilmAudio::default();
    assert_eq!(live.channels().get(), 2);
    assert_eq!(live.sample_rate().get(), HZ);
    g.sound.push(Cue::Motor);
    radio.0.lock().unwrap().send(&g);
    film.frame(&g);
    let mut channels_differ = false;
    for stereo in film.bytes.as_chunks::<4>().0 {
        channels_differ |= stereo[..2] != stereo[2..];
        for channel in stereo.as_chunks::<2>().0 {
            let sample = live.next().unwrap();
            assert_eq!(*channel, ((sample * 32767.).round() as i16).to_le_bytes());
        }
    }
    assert!(channels_differ);
    g.muted = true;
    g.sound = vec![Cue::Fire, Cue::Lost];
    radio.0.lock().unwrap().send(&g);
    for _ in 0..HZ / 10 {
        live.next();
    }
    assert!(live.by_ref().take(5000).all(|x| x == 0.));
    assert!(live.mixer.voices.is_empty());
    g.sound.clear();
    g.muted = false;
    radio.0.lock().unwrap().send(&g);
    assert!(live.by_ref().take(4096).any(|v| v.abs() > 0.0001));
    assert!(live.mixer.voices.is_empty());
}

#[test]
fn listener_tracks_camera_rotation_and_visible_floor() {
    let mut g = Game::default();
    g.scene = Scene::Lobby;
    g.player = vec2(0., 3.28);
    assert_eq!(ground(&g), Surface::Carpet);
    g.player.x = 2.22;
    assert_eq!(ground(&g), Surface::Tile);
    g.scene = Scene::Crime;
    assert_eq!(ground(&g), Surface::Wood);
    g.scene = Scene::Court;
    assert_eq!(ground(&g), Surface::Wet);
    g.scene = Scene::Suite;
    g.player = vec2(0., 3.);
    g.foe.pos = vec2(2.6, 3.);
    g.lens = 1.;
    let p = Perspective::listen(&g);
    g.pan = std::f32::consts::PI;
    let reversed = Perspective::listen(&g);
    assert!(p.enemy > 0.5 && reversed.enemy < -0.5);
    let mut enemy = fx::Voice::new(trigger(Cue::Growl), 124850);
    enemy.update(&p, false);
    let mut right = Vec2::ZERO;
    for _ in 0..9600 {
        right += enemy.next(1.).abs();
    }
    assert!(right.y > right.x * 1.7);
    enemy.update(&reversed, false);
    let mut left = Vec2::ZERO;
    for _ in 0..9600 {
        left += enemy.next(1.).abs();
    }
    assert!(left.x > left.y * 1.4);
}

/// The animation clock stops when looking in the bag. A second uninterrupted
/// voice supplies a sample-for-sample reference once the short fade is over.
#[test]
fn paused_warnings_resume_in_phase_and_never_replay_after_a_reset() {
    use Cue::*;
    for cue in [
        Motor, Unlatch, CarDoor, Windup, Mark, Seal, Scatter, Reveal, Rush, Burst, Ash, Brooch,
        Reload, Strike,
    ] {
        let mut g = Game::default();
        if cue == Windup {
            g.foe.windup = 0.73;
        }
        g.scene = if matches!(cue, Motor | Unlatch | CarDoor) {
            Scene::Arrival
        } else {
            Scene::Suite
        };
        let mut event = trigger(cue);
        event.world = g.scene;
        let live = Perspective::listen(&g);
        let mut reference = fx::Voice::new(event, 937);
        let mut paused = fx::Voice::new(event, 937);
        for voice in [&mut reference, &mut paused] {
            voice.update(&live, false);
            for _ in 0..HZ / 8 {
                voice.next(1.);
            }
        }
        g.panel = if g.scene == Scene::Arrival {
            Panel::Pause
        } else {
            Panel::Inventory
        };
        let held = Perspective::listen(&g);
        paused.update(&held, false);
        for _ in 0..250 {
            paused.next(0.53);
        }
        for _ in 0..HZ * 2 {
            assert_eq!(paused.next(0.53), Vec2::ZERO);
        }
        assert!(paused.alive());
        paused.update(&live, false);
        let mut peak = 0_f32;
        for i in 0..HZ / 5 {
            let sample = paused.next(1.);
            let control = reference.next(1.);
            if i > 250 {
                assert_eq!(sample, control, "{cue:?}");
                peak = peak.max(sample.abs().max_element());
            }
        }
        assert!(peak > 0.001, "{cue:?} missing after resume");
        paused.update(&held, true);
        for _ in 0..HZ / 40 {
            paused.next(1.);
        }
        assert!(!paused.alive());
    }
}
