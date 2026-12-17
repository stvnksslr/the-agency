//! Route B exercises the native input adapter, including pointer coordinates
//! in a scaled, letterboxed window. Nothing in these tests teleports the player.
use super::*;
use KeyCode::*;
use bag::Item;
use case::{Fact, Talk, Theory};
use game::{CELL, DOOR, FOE_HP, GRID, MAX_HP, NELL, Panel, Scene};

struct Play {
    app: App,
    window: Entity,
}

impl Play {
    fn new() -> Self {
        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<AccumulatedMouseMotion>()
            .init_resource::<Game>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .add_systems(Update, play);
        let window = app
            .world_mut()
            .spawn((
                Window {
                    resolution: WindowResolution::new(1152, 800),
                    focused: true,
                    ..default()
                },
                PrimaryWindow,
            ))
            .id();
        Self { app, window }
    }
    fn game(&self) -> &Game {
        self.app.world().resource::<Game>()
    }
    fn window(&mut self) -> Mut<'_, Window> {
        self.app.world_mut().get_mut::<Window>(self.window).unwrap()
    }
    fn frame(&mut self, keys: &[KeyCode], cursor: Option<Vec2>, left: bool) {
        self.mouse_frame(keys, cursor, left, false, Vec2::ZERO);
    }
    fn mouse_frame(
        &mut self,
        keys: &[KeyCode],
        cursor: Option<Vec2>,
        left: bool,
        right: bool,
        look: Vec2,
    ) {
        let mut w = self.window();
        let mapped = cursor
            .map(|p| (p - DISPLAY * 0.5) * (w.size() / DISPLAY).min_element() + w.size() * 0.5);
        w.set_cursor_position(mapped);
        let world = self.app.world_mut();
        let mut input = world.resource_mut::<ButtonInput<KeyCode>>();
        input.reset_all();
        for &k in keys {
            input.press(k);
        }
        let mut mouse = world.resource_mut::<ButtonInput<MouseButton>>();
        mouse.clear();
        if left {
            mouse.press(MouseButton::Left)
        } else {
            mouse.release(MouseButton::Left)
        }
        if right {
            mouse.press(MouseButton::Right);
        } else {
            mouse.release(MouseButton::Right);
        }
        world.resource_mut::<AccumulatedMouseMotion>().delta = look;
        world
            .resource_mut::<Time>()
            .advance_by(Duration::from_secs_f64(1. / 60.));
        self.app.update();
    }
    fn hold(&mut self, n: i32, cursor: Option<Vec2>) {
        for _ in 0..n {
            self.mouse_frame(&[], cursor, false, true, Vec2::ZERO);
        }
    }
    fn cursor(&self) -> &CursorOptions {
        self.app.world().get::<CursorOptions>(self.window).unwrap()
    }
    fn aim_at_foe(&self) -> Vec2 {
        shot::target(self.game(), self.game().foe_position()).0 * 3.
    }
    fn key(&mut self, k: KeyCode) {
        self.frame(&[k], None, false);
    }
    fn wait(&mut self, n: i32) {
        for _ in 0..n {
            self.frame(&[], None, false);
        }
    }
    fn walk(&mut self, point: Vec2) {
        self.move_to(point, false);
    }
    fn creep(&mut self, point: Vec2) {
        self.move_to(point, true);
        assert!(!self.game().threat());
    }
    fn move_to(&mut self, point: Vec2, quiet: bool) {
        for _ in 0..700 {
            let delta = point - self.game().player;
            if delta.length() < 0.10 {
                return;
            }
            let v = Vec2::from_angle(shot::rig(self.game()).yaw).rotate(delta.normalize());
            let mut keys = vec![];
            if quiet {
                keys.push(KeyC);
            }
            if v.x.abs() > 0.38 {
                keys.push(if v.x > 0. { KeyD } else { KeyA });
            }
            if v.y.abs() > 0.38 {
                keys.push(if v.y > 0. { KeyS } else { KeyW });
            }
            self.frame(&keys, None, false);
        }
        panic!("Could not reach {point:?} from {:?}", self.game().player);
    }
    fn enter(&mut self) {
        self.key(Space);
        assert_eq!(self.game().scene, Scene::Court);
        self.walk(vec2(DOOR.x, 6.65));
        self.walk(DOOR + vec2(0., 1.));
        self.key(KeyE);
        assert_eq!(self.game().scene, Scene::Lobby);
        self.wait(33);
    }
    fn floor(&mut self, key: KeyCode, dest: Scene) {
        self.walk(vec2(0., 1.74));
        self.key(KeyE);
        assert_eq!(self.game().panel, Panel::Lift);
        self.key(key);
        assert_eq!(self.game().scene, dest);
        self.wait(31);
    }
    fn visit(&mut self, x: f32, room: Scene) {
        self.walk(vec2(x, 1.85));
        self.key(KeyE);
        assert_eq!(self.game().scene, room);
        self.wait(24);
    }
    fn leave(&mut self) {
        let landing = self.game().scene.landing();
        self.walk(vec2(0., 6.32));
        self.key(KeyE);
        assert_eq!(self.game().scene, landing);
        self.wait(21);
    }
    fn click(&mut self, x: f32, y: f32) {
        self.frame(&[], Some(vec2(x, y)), true);
        self.frame(&[], Some(vec2(x, y)), false);
    }
    fn examine(&mut self, x: f32, z: f32, f: Fact) {
        self.walk(vec2(x, z));
        self.key(KeyE);
        assert_eq!(self.game().panel, Panel::Finding(f));
        self.key(KeyE);
    }
    fn infected(&mut self) {
        self.enter();
        self.floor(Digit2, Scene::Second);
        self.visit(3.34, Scene::Vacant);
    }
}

#[test]
fn car_is_solid_and_key_flags_work() {
    let mut p = Play::new();
    p.key(Enter);
    assert!(p.game().passable(p.game().player));
    for _ in 0..14 {
        p.frame(&[KeyW], None, false);
    }
    assert!(p.game().player.y >= game::PARKED.y + 1.22);
    p.key(KeyM);
    assert!(p.game().muted);
    p.key(Tab);
    p.key(KeyR);
    assert!(p.game().bag.held.unwrap().turned);
    p.key(ArrowRight);
    p.key(Enter);
    assert_eq!(p.game().bag.slots[0].at, ivec2(1, 0));
    p.key(Escape);
    assert_eq!(p.game().panel, Panel::None);
    p.key(Escape);
    p.key(ArrowUp);
    p.key(Enter);
    assert!(p.game().quit);
}

#[test]
fn mouse_can_open_and_close_layers_without_interacting_with_world() {
    let mut p = Play::new();
    p.key(Enter);
    p.frame(&[], Some(vec2(1321., 55.)), true);
    assert_eq!(p.game().panel, Panel::Inventory);
    p.wait(2);
    p.frame(&[], Some(vec2(1173., 691.)), true);
    assert_eq!(p.game().panel, Panel::None);
    p.wait(2);
    p.frame(&[], Some(vec2(1303., 751.)), true);
    assert_eq!(p.game().panel, Panel::Pause);
    assert_eq!(p.game().scene, Scene::Court);
    p.wait(1);
    p.frame(&[], Some(vec2(722., 302.)), true);
    assert_eq!(p.game().panel, Panel::None);
}

#[test]
fn window_fits_laptop_and_desktop_and_f11_switches_back() {
    for (width, height, expected) in [
        (1366, 768, vec2(960., 540.)),
        (1920, 1080, vec2(1440., 810.)),
        (3840, 2160, vec2(1440., 810.)),
    ] {
        let mut p = Play::new();
        p.app.world_mut().spawn((
            PrimaryMonitor,
            Monitor {
                name: None,
                physical_width: width,
                physical_height: height,
                physical_position: IVec2::ZERO,
                refresh_rate_millihertz: None,
                scale_factor: 1.,
                video_modes: vec![],
            },
        ));
        p.app.add_systems(Startup, fit_window);
        p.wait(1);
        assert_eq!(p.window().size(), expected);
        p.key(F11);
        assert!(matches!(
            p.window().mode,
            WindowMode::BorderlessFullscreen(MonitorSelection::Current)
        ));
        p.wait(2);
        p.key(F11);
        assert_eq!(p.window().mode, WindowMode::Windowed);
    }
}

#[test]
fn right_hold_reverses_in_place_and_never_advances_the_story() {
    for (outside, point) in [
        (true, game::EXIT),
        (true, vec2(2.15, 6.77)),
        (false, game::ENTRY),
        (false, vec2(0., 3.4)),
        (false, vec2(-3.6, 3.6)),
    ] {
        let mut p = Play::new();
        if outside {
            p.key(Space);
        } else {
            p.enter();
        }
        p.walk(point);
        let start = p.game().player;
        let here = p.game().scene;
        for delay in [1, 3, 8, 20, 26, 47] {
            p.hold(delay, Some(vec2(810., 290.)));
            let g = p.game();
            assert!(g.aiming && g.lens > 0. && g.passable(g.player));
            assert_eq!(p.cursor().grab_mode, CursorGrabMode::Locked);
            assert!(!p.cursor().visible);
            let lens = g.lens;
            p.wait(1);
            assert!(p.game().lens < lens && !p.game().aiming);
            assert!(p.cursor().visible);
            p.wait(26);
            assert_eq!(p.game().lens, 0.);
            assert_eq!(p.game().scene, here);
            assert_eq!(p.game().player, start);
            assert_eq!(p.game().panel, Panel::None);
            assert_eq!(p.game().shots, 0);
            assert_eq!(p.game().file.count(), 0);
        }
    }
}

#[test]
fn fire_requires_active_aim_even_during_camera_travel() {
    let mut p = Play::new();
    p.infected();
    let here = p.game().player;
    let mouse = Some(p.aim_at_foe());
    p.mouse_frame(&[], mouse, true, true, Vec2::ZERO);
    assert_eq!(p.game().foe.hp, FOE_HP - 1);
    assert_eq!(p.game().shots, 1);
    assert!(p.game().aiming && p.game().lens < 1.);
    p.hold(26, mouse);
    assert!(p.game().on_target(p.game().reticle));
    p.mouse_frame(&[], Some(vec2(1300., 60.)), true, true, Vec2::ZERO);
    assert_eq!(p.game().panel, Panel::None);
    assert_eq!(p.game().foe.hp, FOE_HP - 2);
    let before = p.game().pan;
    for _ in 0..21 {
        p.mouse_frame(&[KeyD], None, false, true, vec2(3., -1.));
    }
    assert!(p.game().player.distance(here) > 0.72);
    assert!(p.game().pan < before - 0.12 && p.game().aim_height < 0.);
    // Release and click on the same frame. The camera is still close.
    let mouse = Some(p.aim_at_foe());
    p.frame(&[], mouse, true);
    assert!(!p.game().aiming && p.game().lens > 0.);
    assert!(p.cursor().visible && !p.game().aim_active());
    assert_eq!(p.game().shots, 2);
    assert_eq!(p.game().cooldown, 0.);
    assert_eq!(p.game().flash, 0.);
    p.key(Space);
    assert_eq!(p.game().shots, 2);
    p.wait(26);
    let mouse = Some(p.aim_at_foe());
    p.frame(&[], mouse, true);
    assert_eq!(p.game().shots, 2);
    assert_eq!(p.game().foe.hp, FOE_HP - 2);
    p.key(KeyQ);
    assert!(p.game().aim_active() && p.game().latched);
    p.key(Space);
    assert_eq!(p.game().shots, 3);
    p.wait(25);
    p.key(Space);
    assert_eq!(p.game().shots, 4);
    assert_eq!(p.game().foe.hp, 0);
    assert_eq!(p.game().scene, Scene::Vacant);
    p.wait(21);
    p.frame(&[KeyQ, Space], None, false);
    assert!(!p.game().aim_active() && p.game().lens > 0.);
    assert_eq!(p.game().shots, 4);
    let here = p.game().player;
    p.key(KeyD);
    assert!(p.game().player.distance(here) > 0.);
    p.wait(28);
    p.key(Space);
    assert_eq!(p.game().shots, 4);
    assert!(p.game().last_hit);
}

#[test]
fn survey_clicks_are_not_queued_when_aim_starts() {
    for instant in [false, true] {
        let mut p = Play::new();
        p.key(Space);
        if instant {
            p.key(KeyT);
        }
        let mouse = Some(vec2(760., 395.));
        p.frame(&[], mouse, true);
        for _ in 0..28 {
            p.mouse_frame(&[], mouse, true, true, Vec2::ZERO);
        }
        assert!(p.game().aim_active());
        assert_eq!(p.game().shots, 0);
        p.hold(1, mouse);
        p.mouse_frame(&[], mouse, true, true, Vec2::ZERO);
        assert_eq!(p.game().shots, 1);
        // Dropping and re-entering aim must also respect the cooldown.
        p.wait(1);
        p.mouse_frame(&[], mouse, true, true, Vec2::ZERO);
        assert!(p.game().cooldown > 0.);
        assert_eq!(p.game().shots, 1);
        p.hold(22, mouse);
        p.mouse_frame(&[Space], mouse, false, true, Vec2::ZERO);
        assert_eq!(p.game().shots, 2);
    }
}

#[test]
fn reloading_survives_view_changes_doors_and_panels_but_r_still_rotates_in_the_bag() {
    let mut p = Play::new();
    p.enter();
    p.key(KeyQ);
    p.key(Space);
    p.key(KeyR);
    assert!(p.game().sound.contains(&game::Cue::Reload));
    assert!(p.game().aim_active());
    p.key(KeyR);
    p.key(Space);
    let left = p.game().reload;
    assert!(left > 0. && left < combat::RELOAD_TIME);
    assert_eq!(p.game().shots, 1);
    for key in [Tab, KeyJ, Escape] {
        p.key(key);
        p.key(KeyR);
        if key == Tab {
            assert!(p.game().bag.held.unwrap().turned);
        }
        p.wait(100);
        p.key(key);
        assert_eq!(p.game().panel, Panel::None);
        assert_eq!(p.game().reload, left);
        assert_eq!(p.game().ammo.loaded, 6);
        assert_eq!(p.game().ammo.reserve, 14);
    }
    p.key(KeyQ);
    p.walk(vec2(0., 6.32));
    p.key(KeyE);
    assert_eq!(p.game().scene, Scene::Court);
    assert!(p.game().reload > 0. && p.game().reload < left);
    p.wait(80);
    assert_eq!(p.game().reload, 0.);
    assert_eq!((p.game().ammo.loaded, p.game().ammo.reserve), (7, 13));
    p.mouse_frame(&[], Some(DISPLAY * 0.5), true, true, Vec2::ZERO);
    p.key(KeyR);
    assert!(!p.game().aim_active());
    p.hold(80, None);
    assert!(p.game().aim_active());
    assert_eq!((p.game().ammo.loaded, p.game().ammo.reserve), (7, 12));
}

#[test]
fn both_optional_leads_can_be_taken_quietly_and_the_ammo_box_stays_empty() {
    let mut p = Play::new();
    p.infected();
    for _ in 0..32 {
        p.key(KeyW);
    }
    assert!(p.game().foe.noise > 0.4);
    p.wait(60);
    assert_eq!(p.game().foe.noise, 0.);
    p.creep(vec2(-2.94, 5.47));
    p.key(KeyE);
    assert!(p.game().sound.contains(&game::Cue::Ammo));
    assert_eq!(p.game().ammo.reserve, 19);
    assert_eq!(p.game().nearby(), None);
    p.key(KeyE);
    assert_eq!(p.game().ammo.reserve, 19);
    p.creep(vec2(-3.41, 2.48));
    p.examine(-3.41, 2.48, Fact::Letter);
    p.creep(vec2(0., 6.32));
    p.leave();
    p.visit(3.36, Scene::Vacant);
    assert!(
        !p.game()
            .spots()
            .any(|s| matches!(s, building::Spot::Ammo(_)))
    );
    p.leave();
    p.floor(Digit0, Scene::Basement);
    p.creep(vec2(3.75, 2.31));
    p.examine(3.75, 2.31, Fact::Ledger);
    p.creep(vec2(0., 1.87));
    assert_eq!(p.game().cleared(), 0);
    assert_eq!((p.game().shots, p.game().health), (0, MAX_HP));
    assert_eq!(p.game().ammo.total(), 26);
}

#[test]
fn all_four_boxes_are_reachable_and_the_last_dry_click_points_to_melee() {
    let mut p = Play::new();
    p.enter();
    p.floor(Digit2, Scene::Second);
    p.walk(vec2(3.36, 5.42));
    p.key(KeyE);
    assert_eq!(p.game().ammo.reserve, 19);
    p.visit(3.36, Scene::Vacant);
    p.creep(vec2(-2.94, 5.47));
    p.key(KeyE);
    p.creep(vec2(0., 6.32));
    p.leave();
    p.floor(Digit3, Scene::Third);
    p.visit(3.36, Scene::Porter);
    p.walk(vec2(2.35, 2.45));
    p.key(KeyE);
    assert_eq!(p.game().ammo.reserve, 29);
    p.examine(3.46, 2.42, Fact::Alibi);
    p.leave();
    p.floor(Digit4, Scene::Fourth);
    p.visit(-3.36, Scene::Suite);
    p.walk(vec2(3.32, 5.07));
    assert!(p.game().ammo.boxes_left());
    p.key(KeyE);
    assert!(!p.game().ammo.boxes_left());
    assert_eq!(p.game().ammo.total(), 41);
    p.key(KeyQ);
    for _ in 0..41 {
        if p.game().ammo.loaded == 0 {
            p.key(KeyR);
            p.wait(75);
        }
        p.key(Space);
        p.wait(19);
    }
    assert_eq!(p.game().ammo.total(), 0);
    p.key(Space);
    assert_eq!(p.game().shots, 41);
    assert!(p.game().sound.contains(&game::Cue::Dry));
    assert!(p.game().message.contains("Press F"));
}

#[test]
fn the_warning_at_2b_sounds_once_and_creeping_still_requires_distance() {
    let mut p = Play::new();
    p.enter();
    p.floor(Digit2, Scene::Second);
    p.walk(vec2(1.53, 1.85));
    assert_eq!(p.game().sound_caption(), Some("One knock from inside 2B"));
    p.wait(110);
    p.walk(vec2(0., 1.85));
    p.walk(vec2(1.53, 1.85));
    assert_eq!(p.game().sound_caption(), None);
    p.visit(3.36, Scene::Vacant);
    p.creep(vec2(1.7, 3.98));
    assert_eq!(p.game().foe.noise, 0.);
    p.move_to(vec2(1.7, 3.39), true);
    assert!(p.game().creeping && p.game().threat());
    p.leave();
    p.visit(3.36, Scene::Vacant);
    p.walk(vec2(-3.23, 5.80));
    assert!(p.game().threat() && !p.game().running);
    assert_eq!(p.game().shots, 0);
}

#[test]
fn retry_restores_the_room_entry_load_and_its_unopened_box() {
    let mut p = Play::new();
    p.infected();
    let before = p.game().ammo;
    p.creep(vec2(-2.94, 5.47));
    p.key(KeyE);
    p.key(KeyQ);
    p.key(Space);
    assert_eq!(p.game().ammo.total(), 25);
    assert!(p.game().threat());
    p.wait(1200);
    assert_eq!(p.game().panel, Panel::Down);
    p.key(KeyE);
    assert_eq!(p.game().ammo, before);
    assert_eq!((p.game().reload, p.game().strike), (0., 0.));
    p.creep(vec2(-2.94, 5.47));
    p.key(KeyE);
    assert_eq!(p.game().ammo.reserve, 19);
}

#[test]
fn no_shooting_through_panels_and_no_right_click_latch() {
    let mut p = Play::new();
    p.key(Space);
    p.key(Tab);
    p.key(KeyR);
    assert!(p.game().bag.held.is_some());
    p.hold(2, Some(vec2(1000., 400.)));
    assert!(p.game().bag.held.is_none());
    p.frame(&[], Some(vec2(628., 345.)), true);
    p.wait(1);
    p.key(Tab);
    assert_eq!(p.game().shots, 0);
    assert_eq!(p.game().lens, 0.);
    p.key(KeyT);
    p.hold(1, None);
    assert_eq!(p.game().lens, 1.);
    p.mouse_frame(&[Tab, Space], None, true, true, Vec2::ZERO);
    assert_eq!(p.game().panel, Panel::Inventory);
    assert!(!p.game().aim_active());
    assert_eq!(p.game().shots, 0);
    assert!(p.cursor().visible);
    p.key(Tab);
    p.wait(1);
    assert!(!p.game().aiming && p.cursor().visible);
    p.key(KeyQ);
    assert_eq!(p.game().lens, 1.);
    p.hold(1, None);
    p.wait(1);
    assert_eq!(p.game().lens, 0.);
}

#[test]
fn regripping_mid_travel_and_turning_full_circle_preserves_position() {
    let mut p = Play::new();
    let down = vec2(733., 566.);
    p.hold(14, Some(down));
    assert_eq!(p.game().scene, Scene::Court);
    let pan = p.game().pan;
    let lens = p.game().lens;
    let here = p.game().player;
    p.wait(5);
    assert!(p.game().lens < lens);
    p.hold(5, Some(vec2(100., 10.)));
    assert!((p.game().lens - lens).abs() < 0.0001);
    assert_eq!(p.game().pan, pan);
    p.hold(20, None);
    let start = p.game().facing;
    for n in 0..72 {
        let turn = std::f32::consts::TAU / (72. * shot::TURN_PER_PIXEL);
        p.mouse_frame(&[], None, false, true, vec2(turn, 0.));
        assert!(p.game().reticle.is_finite());
        assert_eq!(p.game().lens, 1.);
        if n == 35 {
            assert!(p.game().facing.dot(start) < -0.999);
        }
    }
    assert_eq!(p.game().player, here);
    assert!(p.game().facing.dot(start) > 0.999);
    assert_eq!(p.game().shots, 0);
    assert_eq!(p.cursor().grab_mode, CursorGrabMode::Locked);
    p.mouse_frame(&[Tab], None, false, true, Vec2::ZERO);
    assert!(p.cursor().visible);
    p.key(Tab);
    assert!(p.cursor().visible && !p.game().aiming);
    assert_eq!(p.cursor().grab_mode, CursorGrabMode::None);
}

#[test]
fn survey_ignores_fire_and_leaves_the_pointer_available_for_the_hud() {
    let mut p = Play::new();
    p.infected();
    let facing = p.game().facing;
    let mouse = Some(p.aim_at_foe());
    p.frame(&[], mouse, true);
    assert_eq!(p.game().shots, 0);
    assert_eq!(p.game().foe.hp, FOE_HP);
    assert!(!p.game().threat());
    assert_eq!(p.game().facing, facing);
    assert!(!p.game().sound.contains(&game::Cue::Fire));
    p.key(Space);
    assert_eq!(p.game().shots, 0);
    assert_eq!(p.game().facing, facing);
    assert!(!p.game().threat());
    p.wait(40);
    assert!(!p.game().threat());
    p.frame(&[ShiftLeft, KeyW], None, false);
    assert!(p.game().threat());
    let facing = p.game().facing;
    p.frame(&[], Some(p.aim_at_foe()), true);
    p.key(Space);
    assert_eq!(p.game().shots, 0);
    assert_eq!(p.game().foe.hp, FOE_HP);
    assert_eq!(p.game().facing, facing);
    assert_eq!(p.game().cooldown, 0.);
    assert!(!p.game().aim_active());
    assert_eq!(p.game().panel, Panel::None);
    assert_eq!(p.cursor().grab_mode, CursorGrabMode::None);
    assert!(p.cursor().visible);
    p.frame(&[], Some(vec2(1360., 60.)), false);
    assert!(p.cursor().visible);
    p.frame(&[], Some(vec2(1360., 60.)), true);
    assert_eq!(p.game().panel, Panel::Inventory);
    assert_eq!(p.game().shots, 0);
    p.key(Tab);
    p.wait(1200);
    assert_eq!(p.game().panel, Panel::Down);
    p.key(Escape);
    assert_eq!(p.game().panel, Panel::Pause);
    p.key(Escape);
    assert_eq!(p.game().panel, Panel::Down);
    p.click(844., 506.);
    assert_eq!(p.game().panel, Panel::Pause);
    p.key(Escape);
    assert_eq!(p.game().panel, Panel::Down);
    p.click(583., 514.);
    assert_eq!(p.game().player, game::ENTRY);
    assert_eq!(p.game().foe.pos, Scene::Vacant.zombie().unwrap().1);
    assert!(p.game().armed() && !p.game().threat());
    assert_eq!(p.game().scene, Scene::Vacant);
}

#[test]
fn a_door_behind_the_shoulder_camera_does_not_interrupt_aim() {
    let mut p = Play::new();
    p.key(Space);
    p.walk(vec2(DOOR.x, 6.65));
    p.walk(DOOR + vec2(0., 1.));
    let start = shot::target(p.game(), DOOR + vec2(0., 3.)).0 * 3.;
    p.hold(27, Some(start));
    assert_eq!(p.game().nearby(), Some(game::Spot::Door));
    assert_eq!(p.game().visible_spot(), None);
    p.mouse_frame(&[KeyE], None, false, true, Vec2::ZERO);
    assert_eq!(p.game().scene, Scene::Court);
    assert_eq!(p.game().panel, Panel::None);
    assert!(p.game().aiming);
    let half_turn = std::f32::consts::PI / shot::TURN_PER_PIXEL;
    p.mouse_frame(&[], None, false, true, vec2(half_turn, 0.));
    assert_eq!(p.game().visible_spot(), Some(game::Spot::Door));
    p.mouse_frame(&[KeyE], None, false, true, Vec2::ZERO);
    assert_eq!(p.game().scene, Scene::Lobby);
    assert!(p.game().aiming);
}

#[test]
fn held_aim_survives_the_door_and_release_restores_the_original_pointer() {
    let mut p = Play::new();
    p.key(Space);
    p.walk(vec2(DOOR.x, 6.65));
    p.walk(DOOR + vec2(0., 1.));
    let start = shot::target(p.game(), DOOR).0 * 3.;
    p.hold(27, Some(start));
    let azimuth = p.game().pan;
    p.mouse_frame(&[KeyE], None, false, true, Vec2::ZERO);
    assert_eq!(p.game().scene, Scene::Lobby);
    assert_eq!(p.game().lens, 1.);
    assert!((p.game().pan - azimuth).abs() < 0.00001);
    assert_eq!(p.cursor().grab_mode, CursorGrabMode::Locked);
    p.frame(&[], None, false);
    let window = p.window();
    let restored = (window.cursor_position().unwrap() - window.size() * 0.5)
        / (window.size() / DISPLAY).min_element()
        + DISPLAY * 0.5;
    assert!(restored.distance(start) < 0.001);
    assert!(!p.game().aiming && p.game().lens < 1.);
    assert!(p.cursor().visible);
}

#[test]
fn footfalls_stay_in_the_level_and_follow_the_gait_at_every_frame_rate() {
    for scene in [Scene::Court, Scene::Lobby] {
        let (start, cue) = if scene == Scene::Court {
            (vec2(1.95, 6.5), game::Cue::Splash)
        } else {
            (game::ENTRY, game::Cue::Step)
        };
        let dir = Vec2::from_angle(-shot::yaw(scene == Scene::Court)).rotate(Vec2::NEG_Y);
        for fps in [30, 60, 120] {
            let mut g = Game::default();
            g.scene = scene;
            g.player = start;
            g.foe.hp = 0;
            let mut count = 0;
            for _ in 0..fps {
                g.tick(
                    &Input {
                        axis: Vec2::NEG_Y,
                        ..default()
                    },
                    1. / fps as f32,
                );
                if g.sound.contains(&cue) {
                    let mark = g.trail[0].unwrap();
                    let distance = (count as f32 + 0.5) / 1.16;
                    let side = if count % 2 == 0 { 0.12 } else { -0.12 };
                    let expected = start + dir * (distance + 0.18) + dir.perp() * side;
                    assert!(mark.at.distance(expected) < 0.001);
                    assert!((mark.time - distance / 3.04).abs() < 0.001);
                    count += 1;
                }
            }
            assert_eq!(count, 4);
            let last = g.trail[0].unwrap();
            for _ in 0..fps {
                g.tick(
                    &Input {
                        aim: true,
                        look: vec2(10., 0.),
                        ..default()
                    },
                    1. / fps as f32,
                );
                assert!(!g.sound.contains(&cue));
                assert_eq!(g.trail[0].unwrap().at, last.at);
            }
        }
    }
}

#[test]
fn complete_case_in_each_time_step_with_optional_encounters() {
    for (fps, instant) in [
        (30, false),
        (60, false),
        (120, false),
        (30, true),
        (60, true),
        (120, true),
    ] {
        let dt = 1. / fps as f32;
        let mut driver = playthrough::Driver::default();
        let mut g = Game::default();
        g.instant = instant;
        let mut marks = std::collections::HashSet::new();
        let mut visited = std::collections::HashSet::new();
        while !driver.done() {
            let (i, mark) = driver.next(&g, dt);
            if let Some(label) = mark {
                assert!(marks.insert(label));
            }
            let shots = g.shots;
            g.tick(&i, dt);
            if g.shots > shots {
                assert!(
                    i.aim && g.lens == 1.,
                    "early shot in the {:?} recording",
                    g.scene
                );
            }
            if g.field() {
                visited.insert(g.scene);
                if instant {
                    assert!(
                        g.lens == 0. || g.lens == 1.,
                        "partial camera move with instant cuts"
                    );
                }
                if matches!(g.scene, Scene::Third | Scene::Studio | Scene::Suite) {
                    assert!(
                        g.trail[0].is_none(),
                        "dry boots left a wet floor in {:?}",
                        g.scene
                    );
                }
                assert!(g.passable(g.player), "{:?} {:?}", g.scene, g.player);
                if g.threat() && !g.phased() {
                    assert!(g.passable(g.foe.pos), "{:?} {:?}", g.scene, g.foe.pos);
                }
            }
        }
        assert_eq!(marks.len(), 48, "{fps} FPS, instant {instant}");
        assert!(g.ammo.taken(building::Cache::Kells));
        assert_eq!(usize::from(g.ammo.total()) + g.shots, 26);
        assert_eq!(visited.len(), building::PLAYABLE.len());
        assert_eq!(g.scene, Scene::Report);
        assert_eq!(g.retries, 0);
        assert_eq!(g.file.count(), 10);
        assert!(g.file.ward() && g.won());
        assert_eq!(g.cleared(), 2);
        assert_eq!(g.file.theory, Theory::Supernatural);
        assert!(g.bag.has(Item::Strip) && g.health > 0);
        g.tick(
            &Input {
                accept: true,
                ..default()
            },
            dt,
        );
        assert_eq!(g.scene, Scene::Arrival);
        assert_eq!(g.instant, instant);
        assert_eq!(g.file.count(), 0);
        assert_eq!(g.cleared(), 0);
        assert!(g.boss.is_none());
        assert_eq!(g.ammo, combat::Ammo::default());
        assert_eq!(g.reload, 0.);
    }
}

#[test]
fn evidence_out_of_order_and_mistaken_theory_still_reach_the_finale() {
    let mut p = Play::new();
    p.enter();
    // Visit the suspect before gathering any evidence.
    p.floor(Digit4, Scene::Fourth);
    p.visit(-3.32, Scene::Suite);
    p.walk(vec2(-0.21, 3.54));
    p.key(KeyE);
    assert_eq!(p.game().panel, Panel::Talk(Talk::Vale));
    p.key(Digit1);
    assert_eq!(p.game().panel, Panel::Talk(Talk::Denial));
    p.key(KeyE);
    p.key(Space);
    assert!(p.game().boss.is_none());
    p.leave();
    p.examine(3.31, 1.77, Fact::Founder);
    p.floor(Digit3, Scene::Third);
    p.visit(-3.35, Scene::Studio);
    p.walk(vec2(3.11, 2.49));
    p.key(KeyE);
    assert_eq!(p.game().panel, Panel::None);
    p.walk(vec2(-3.22, 3.24));
    p.key(KeyE);
    p.click(487., 690.);
    p.key(KeyE);
    assert!(p.game().bag.has(Item::Tank));
    p.leave();
    p.floor(Digit2, Scene::Second);
    p.visit(-3.34, Scene::Crime);
    p.examine(3.22, 2.71, Fact::Roll);
    p.walk(vec2(1.42, 3.84));
    p.examine(-2.71, 3.75, Fact::Death);
    p.leave();
    p.floor(Digit1, Scene::Lobby);
    p.walk(vec2(-1.40, 3.65));
    p.walk(NELL + vec2(0., 1.68));
    p.key(KeyE);
    p.key(Digit1);
    p.key(KeyE);
    assert_eq!(p.game().file.count(), 5);
    // Drag film into the tank through a scaled, letterboxed native window.
    p.key(Tab);
    let at = |item| {
        let a = p
            .game()
            .bag
            .slots
            .iter()
            .find(|s| s.item == item)
            .unwrap()
            .at;
        (GRID + a * CELL + CELL / 2).as_vec2()
    };
    let film = at(Item::Film);
    let tank = at(Item::Tank);
    p.frame(&[], Some(film), true);
    p.frame(&[], Some(tank), true);
    p.frame(&[], Some(tank), false);
    assert!(p.game().bag.has(Item::Strip));
    p.key(Tab);
    p.walk(vec2(-1.45, 3.67));
    p.floor(Digit3, Scene::Third);
    p.visit(-3.31, Scene::Studio);
    p.walk(vec2(3.12, 2.47));
    p.key(KeyE);
    p.click(492., 601.);
    p.click(1106., 601.);
    assert_eq!(p.game().panel, Panel::Prints);
    assert_eq!(p.game().pinned, None);
    assert!(!p.game().file.ready());
    p.click(790., 601.);
    p.click(201., 601.);
    assert_eq!(p.game().panel, Panel::Compare);
    p.click(1241., 366.);
    assert_eq!(p.game().option, 2);
    assert!(!p.game().file.ready());
    p.click(1017., 316.);
    assert!(p.game().file.ready());
    assert_eq!(p.game().panel, Panel::Finding(Fact::Prints));
    p.key(KeyJ);
    assert_eq!(p.game().panel, Panel::File);
    p.click(257., 219.);
    p.click(809., 645.);
    assert_eq!(p.game().panel, Panel::Finding(Fact::Key));
    p.key(Escape);
    assert_eq!(p.game().panel, Panel::File);
    p.key(KeyJ);
    p.leave();
    p.floor(Digit4, Scene::Fourth);
    p.visit(-3.34, Scene::Suite);
    p.walk(vec2(-0.07, 3.64));
    p.key(KeyE);
    p.key(Digit2);
    assert_eq!(p.game().panel, Panel::Talk(Talk::Doubt));
    assert!(p.game().boss.is_none());
    p.key(KeyE);
    p.key(Digit1);
    p.key(Digit2);
    p.key(Digit2);
    assert_eq!(p.game().panel, Panel::None);
    assert!(p.game().boss.is_none());
    // The case can be filed as human. Vale reveals the mistake himself.
    p.key(KeyE);
    p.key(Digit1);
    p.key(Digit1);
    p.key(Digit1);
    let g = p.game();
    assert_eq!(g.file.theory, Theory::Human);
    assert!(g.file.challenged && !g.file.ward());
    assert_eq!(g.cleared(), 0);
    assert_eq!(g.foe.hp, 20);
    assert_eq!(g.file.count(), 6);
    assert!(g.nearby().is_none());
    let before = g.ammo;
    // The exit and mirror are locked during the fight, but the side
    // bench still offers one box, even after Vale begins his reveal.
    p.walk(vec2(3.41, 4.84));
    assert_eq!(
        p.game().nearby(),
        Some(game::Spot::Ammo(game::Cache::Suite))
    );
    p.key(KeyE);
    assert_eq!(p.game().ammo.reserve, before.reserve + 5);
    assert_eq!(p.game().nearby(), None);
    p.walk(vec2(-0.07, 3.64));
    p.key(KeyQ);
    for _ in 0..1700 {
        if p.game().health < MAX_HP {
            break;
        }
        p.key(Space);
    }
    assert_eq!(p.game().health, MAX_HP - 1);
    assert!(p.game().shots > 0);
    p.key(Tab);
    p.key(KeyU);
    assert_eq!(p.game().health, MAX_HP);
    assert!(!p.game().bag.has(Item::Tonic));
    p.key(Tab);
    // Firing as fast as possible without moving is no defence against the
    // cloak or its drain, even with the tonic.
    for _ in 0..1500 {
        if p.game().panel == Panel::Down {
            break;
        }
        p.key(Space);
    }
    assert_eq!(p.game().panel, Panel::Down);
    p.wait(25);
    p.key(KeyE);
    assert_eq!(p.game().retries, 1);
    assert_eq!(p.game().health, MAX_HP);
    assert!(p.game().bag.has(Item::Tonic));
    assert_eq!(p.game().ammo, before);
    assert_eq!(
        p.game().spots().collect::<Vec<_>>(),
        [game::Spot::Ammo(game::Cache::Suite)]
    );
    assert_eq!(p.game().file.count(), 6);
    assert_eq!(p.game().scene, Scene::Suite);
    assert_eq!(p.game().foe.hp, 20);
    // The same encounter can be finished entirely on the keyboard. Move
    // across the line or out of the seal and fire when the cape comes down.
    let mut move_keys = Vec::new();
    for _ in 0..1800 {
        if p.game().won() {
            break;
        }
        let g = p.game();
        let b = g.boss.unwrap();
        if b.exposed() != g.aiming {
            p.key(KeyQ);
            continue;
        }
        if matches!(b.phase, combat::Phase::Mark | combat::Phase::Seal) && b.elapsed < 0.1 {
            let center = vec2(0., 3.74) - g.player;
            let mut d = (b.target - b.start).perp().normalize_or(Vec2::X);
            move_keys.clear();
            if b.phase == combat::Phase::Seal {
                d = center.normalize_or(Vec2::Y);
                move_keys.push(ShiftLeft);
            } else if d.dot(center) < 0. {
                d = -d;
            }
            let v = Vec2::from_angle(shot::yaw(false)).rotate(d);
            if v.x.abs() > 0.38 {
                move_keys.push(if v.x > 0. { KeyD } else { KeyA });
            }
            if v.y.abs() > 0.38 {
                move_keys.push(if v.y > 0. { KeyS } else { KeyW });
            }
        }
        if matches!(b.phase, combat::Phase::Mark | combat::Phase::Seal)
            && (0.16..0.84).contains(&b.elapsed)
        {
            p.frame(&move_keys, None, false);
        } else if g.cooldown == 0. && b.exposed() {
            p.key(Space);
        } else {
            p.wait(1);
        }
    }
    p.wait(150);
    assert!(p.game().won());
    assert_eq!(p.game().scene, Scene::Report);
    assert_eq!(p.game().file.theory, Theory::Human);
    assert_eq!(p.game().undead_hp, [FOE_HP; 2]);
}

#[test]
fn floor_cutaway_is_aligned_clickable_and_never_moves_the_player_from_the_directory() {
    let mut p = Play::new();
    p.enter();
    p.walk(vec2(3.25, 1.83));
    let original = p.game().player;
    for (scene, expected) in [
        (Scene::Crime, Fact::Death),
        (Scene::Porter, Fact::Alibi),
        (Scene::Studio, Fact::Bath),
        (Scene::Suite, Fact::Mirror),
        (Scene::Vacant, Fact::Letter),
        (Scene::Basement, Fact::Ledger),
        (Scene::Fourth, Fact::Founder),
        (Scene::Lobby, Fact::Key),
    ] {
        p.key(KeyE);
        assert_eq!(p.game().panel, Panel::Directory);
        let button = shot::map_center(scene);
        let y = game::LIFT_Y + (4 - scene.level() as i32) * game::LIFT_STEP;
        assert!((button.y - y as f32 - 52.5).abs() < 4.);
        p.click(button.x, button.y);
        assert_eq!(p.game().panel, Panel::File);
        assert_eq!(p.game().option, expected as usize);
        p.key(KeyJ);
        assert_eq!(p.game().scene, Scene::Lobby);
        assert_eq!(p.game().player, original);
        assert_eq!(p.game().file.count(), 0);
    }
    p.walk(vec2(0., 1.83));
    for room in building::INTERIORS {
        p.key(KeyE);
        assert_eq!(p.game().panel, Panel::Lift);
        let v = shot::map_center(room);
        p.click(v.x, v.y);
        assert_eq!(p.game().scene, room.landing());
        assert_eq!(p.game().panel, Panel::None);
        p.wait(30);
    }
    assert_eq!(p.game().shots, 0);
}

#[test]
fn a_tracked_photo_lead_follows_the_ingredients_and_returns_to_the_main_case() {
    use building::Spot;
    let mut p = Play::new();
    p.enter();
    p.key(KeyJ);
    p.click(257., 219. + 4. * 47.);
    p.click(809., 645.);
    assert_eq!(p.game().file.tracking, Some(Fact::Prints));
    assert_eq!(p.game().lead().0, Scene::Crime);
    assert_eq!(p.game().goal(), Some(Spot::Lift));
    p.floor(Digit2, Scene::Second);
    assert_eq!(p.game().goal(), Some(Spot::RoomA));
    p.visit(-3.34, Scene::Crime);
    assert_eq!(p.game().goal(), Some(Spot::Camera));
    p.examine(3.22, 2.71, Fact::Roll);
    assert_eq!(p.game().goal(), Some(Spot::Exit));
    p.leave();
    p.floor(Digit3, Scene::Third);
    p.visit(-3.35, Scene::Studio);
    assert_eq!(p.game().goal(), Some(Spot::Witness));
    p.walk(vec2(-3.29, 3.24));
    p.key(KeyE);
    p.key(Digit1);
    p.key(KeyE);
    assert!(p.game().pair());
    assert_eq!(p.game().goal(), Some(Spot::Lightbox));
    p.walk(vec2(3.09, 2.45));
    p.key(KeyE);
    assert_eq!(p.game().panel, Panel::Inventory);
    p.key(KeyC);
    p.key(Tab);
    p.key(KeyE);
    p.key(KeyE);
    p.key(Digit3);
    p.key(KeyE);
    assert_eq!(p.game().panel, Panel::Compare);
    p.key(Escape);
    assert_eq!(p.game().file.tracking, Some(Fact::Prints));
    assert!(!p.game().file.has(Fact::Prints));
    p.key(KeyE);
    p.key(KeyE);
    p.key(Digit3);
    p.key(KeyE);
    p.key(Digit2);
    p.key(KeyE);
    assert_eq!(p.game().file.tracking, None);
    assert!(p.game().file.has(Fact::Prints));
    assert_eq!(p.game().lead().1, Spot::Superintendent);
    p.leave();
    p.key(KeyJ);
    p.click(257., 219. + 6. * 47.);
    p.key(KeyE);
    assert_eq!(p.game().goal(), Some(Spot::RoomB));
    p.key(KeyJ);
    p.key(KeyE);
    assert_eq!(p.game().file.tracking, None);
    assert_eq!(p.game().goal(), Some(Spot::Lift));
}

// The Kells are optional. A retreat preserves damage and a defeated
// resident stays at rest, even after an unrelated death or elevator ride.
#[test]
fn fleeing_either_zombie_does_not_reset_its_health_or_force_a_fight() {
    let mut p = Play::new();
    p.infected();
    assert_eq!(p.game().foe.hp, FOE_HP);
    p.mouse_frame(&[], Some(p.aim_at_foe()), true, true, Vec2::ZERO);
    assert_eq!(p.game().foe.hp, FOE_HP - 1);
    p.leave();
    assert_eq!(p.game().undead_hp, [FOE_HP - 1, FOE_HP]);
    assert_eq!(p.game().foe.hp, 0);
    p.floor(Digit0, Scene::Basement);
    p.mouse_frame(&[], Some(p.aim_at_foe()), true, true, Vec2::ZERO);
    assert_eq!(p.game().foe.hp, FOE_HP - 1);
    p.floor(Digit2, Scene::Second);
    assert_eq!(p.game().undead_hp, [FOE_HP - 1; 2]);
    assert_eq!((p.game().ammo.loaded, p.game().ammo.reserve), (5, 14));
    p.visit(3.36, Scene::Vacant);
    assert_eq!(p.game().foe.hp, FOE_HP - 1);
    p.wait(50);
    p.key(KeyQ);
    for _ in 1..FOE_HP {
        p.key(Space);
        p.wait(21);
    }
    p.key(KeyQ);
    assert_eq!(p.game().cleared(), 1);
    assert!(p.game().message_left > 0.);
    assert!(!p.game().message.contains("Vale"));
    p.examine(-3.48, 2.46, Fact::Letter);
    p.leave();
    p.floor(Digit0, Scene::Basement);
    assert_eq!(p.game().foe.hp, FOE_HP - 1);
    let arrival = p.game().ammo;
    p.key(KeyR);
    assert!(p.game().threat());
    assert_eq!(p.game().sound_caption(), Some("A low growl"));
    p.wait(1200);
    assert_eq!(p.game().panel, Panel::Down);
    p.key(Escape);
    p.key(KeyE);
    assert_eq!(p.game().retries, 1);
    assert_eq!(p.game().health, MAX_HP);
    assert_eq!(p.game().foe.hp, FOE_HP - 1);
    assert_eq!(p.game().ammo, arrival);
    assert!(p.game().file.has(Fact::Letter));
    p.floor(Digit2, Scene::Second);
    p.visit(3.36, Scene::Vacant);
    p.wait(120);
    assert_eq!(p.game().foe.hp, 0);
    assert_eq!(p.game().health, MAX_HP);
    assert!(!p.game().threat());
}

#[test]
fn optional_encounters_pause_and_restart_without_repeating_the_investigation() {
    let mut p = Play::new();
    p.infected();
    p.frame(&[ShiftLeft, KeyW], None, false);
    for _ in 0..480 {
        if p.game().foe.windup > 0. {
            break;
        }
        p.wait(1);
    }
    let armed = p.game().foe.windup;
    assert!(armed > 0.);
    let warning = p.game().sound_caption();
    assert_eq!(warning, Some("A sharp intake of breath"));
    for panel in [KeyJ, Tab, Escape] {
        p.key(panel);
        p.wait(120);
        assert_eq!(p.game().sound_caption(), None);
        p.key(panel);
        assert_eq!(p.game().panel, Panel::None);
        assert_eq!(p.game().sound_caption(), warning);
        assert_eq!(p.game().foe.windup, armed);
        assert_eq!(p.game().health, MAX_HP);
    }
    p.key(KeyF);
    assert!(p.game().sound.contains(&game::Cue::Strike));
    assert_eq!(p.game().foe.hp, FOE_HP);
    p.key(Tab);
    p.wait(90);
    assert_eq!(p.game().strike, combat::STRIKE_TIME);
    p.key(Tab);
    p.wait(10);
    assert_eq!(p.game().foe.windup, 0.);
    assert_ne!(p.game().sound_caption(), warning);
    assert_eq!(p.game().foe.hp, FOE_HP - 1);
    assert_eq!(p.game().ammo, combat::Ammo::default());
    assert_eq!(p.game().health, MAX_HP);
    p.wait(800);
    assert_eq!(p.game().panel, Panel::Down);
    p.key(KeyE);
    assert_eq!(p.game().scene, Scene::Vacant);
    assert_eq!(p.game().foe.hp, FOE_HP);
    assert!(!p.game().foe.alert);
    p.leave();
    assert_eq!(p.game().retries, 1);
    assert_eq!(p.game().cleared(), 0);
    assert!(p.game().boss.is_none());
}

#[test]
fn pause_sound_controls_respond_to_mouse_keyboard_and_restarts() {
    let mut p = Play::new();
    p.key(Enter);
    p.key(KeyV);
    assert!(p.game().captions && p.game().caption_time > 0.);
    p.key(Escape);
    assert_eq!(p.game().panel, Panel::Pause);
    let now = p.game().clock;
    let y = |i: i32| (game::PAUSE_Y + i * game::PAUSE_STEP + 18) as f32;
    p.click(714., y(4));
    assert_eq!(p.game().music, 0);
    p.key(ArrowRight);
    assert_eq!(p.game().music, 1);
    p.click(745. + 4. * 22., y(3));
    assert_eq!(p.game().effects, 5);
    p.click(530., y(2));
    assert!(p.game().muted);
    p.key(ArrowRight);
    assert!(!p.game().muted);
    p.key(KeyM);
    assert!(p.game().muted);
    assert_eq!(p.game().clock, now);
    p.click(674., y(6));
    assert_eq!(p.game().scene, Scene::Arrival);
    assert_eq!(p.game().music, 1);
    assert_eq!(p.game().effects, 5);
    assert!(p.game().muted && p.game().captions);
    assert_eq!(p.game().shots, 0);
}
