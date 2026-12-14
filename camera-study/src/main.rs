//! The Agency / Lost Property. A fixed-position camera and art-direction proof.
use agency_camera_study::{agent, case, hall, ink, lens};

use agent::AgentArt;
use bevy::{
    app::{AppExit, ScheduleRunnerPlugin},
    camera::{RenderTarget, visibility::RenderLayers},
    core_pipeline::tonemapping::{DebandDither, Tonemapping},
    prelude::*,
    render::{
        render_resource::TextureFormat,
        view::window::screenshot::{Screenshot, ScreenshotCaptured},
    },
    window::{ExitCondition, PrimaryWindow, WindowResolution},
    winit::WinitPlugin,
};
use lens::*;
use std::{
    path::{Path, PathBuf},
    time::Duration,
};

const FRAMES: u32 = 24;
#[derive(Resource, Default)]
struct Study {
    phase: f32,
    target: bool,
    instant: bool,
    step_mode: bool,
    suppress: bool,
    filed: bool,
}
impl Study {
    fn advance(&mut self, delta: f32) {
        if self.step_mode {
            return;
        }
        let dir = if self.target { 1. } else { -1. };
        let d = if self.instant { 1. } else { delta / TRAVEL };
        // Repeated f32 frame deltas can miss the end by a fraction of a
        // microsecond. Resolve that residue before testing the record input.
        let next = self.phase + d * dir;
        self.phase = if next >= 1. - 1e-6 {
            1.
        } else if next <= 1e-6 {
            0.
        } else {
            next
        };
    }
    fn record(&mut self) {
        if self.phase >= 1. && !self.suppress {
            self.filed = true;
        }
    }
}

#[derive(Resource)]
struct Capture {
    path: PathBuf,
    queue: Vec<u32>,
    delay: u32,
    pending: bool,
}
#[derive(Resource)]
struct Canvas(Handle<Image>);
#[derive(Component)]
struct WorldCamera;
#[derive(Component)]
struct Output;

fn main() -> AppExit {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if args
        .first()
        .is_some_and(|arg| arg == "--help" || arg == "-h")
    {
        println!(
            "The Agency   /   Lost Property\nSpace swaps views. Hold the right mouse button to inspect.\n1, 2 and 3 select Survey, Approach or Witness. Left and Right step. T toggles reduced motion. V hides the anomaly.\nEnter records a settled observation. R resets. Esc quits.\n--export DIR renders the whole pull and the control. --sample DIR renders keyframes."
        );
        return AppExit::Success;
    }
    let mut app = App::new();
    app.init_resource::<Study>()
        .init_resource::<AgentArt>()
        .insert_resource(ClearColor(Color::srgb_u8(7, 12, 18)));
    let plugins = DefaultPlugins.set(ImagePlugin::default_nearest());
    if let [mode, folder] = &args[..]
        && (mode == "--export" || mode == "--sample")
    {
        let path = PathBuf::from(folder);
        std::fs::create_dir_all(&path).expect("Create the requested capture directory");
        export_art(&path);
        let mut queue = if mode == "--sample" {
            vec![0, 6, 12, 15, 17, 19, 21, 24, 25]
        } else {
            (0..=FRAMES + 1).collect()
        };
        queue.reverse();
        app.insert_resource(Capture {
            path,
            queue,
            delay: 110,
            pending: false,
        })
        .add_plugins(
            plugins
                .set(WindowPlugin {
                    primary_window: None,
                    exit_condition: ExitCondition::DontExit,
                    ..default()
                })
                .disable::<WinitPlugin>(),
        )
        .add_plugins(ScheduleRunnerPlugin::run_loop(Duration::from_millis(12)))
        .add_systems(Update, (export_frame, apply_view).chain());
    } else if args.is_empty() {
        app.add_plugins(plugins.set(WindowPlugin {
            primary_window: Some(Window {
                resolution: WindowResolution::new(W * 3, H * 3).with_scale_factor_override(1.),
                title: "The Agency  /  Lost Property".into(),
                ..default()
            }),
            ..default()
        }))
        .add_systems(Update, (control, apply_view, present).chain());
    } else {
        eprintln!("Use --help for the study controls and export options.");
        return AppExit::error();
    }
    app.add_systems(Startup, setup).run()
}

fn export_art(path: &Path) {
    let art = AgentArt::default();
    for (name, p) in [
        ("agent", art.survey),
        ("shoulder", art.close),
        ("clock", case::clock()),
        ("closed", case::stand()),
        ("open", case::reflection()),
    ] {
        image::save_buffer(
            path.join(format!("{name}.png")),
            &p.bytes(),
            p.w as u32,
            p.h as u32,
            image::ColorType::Rgba8,
        )
        .expect("Write sprite PNG");
    }
    let mut rows = String::from(
        "frame,ms,phase,yaw_deg,pitch_deg,convergence,distance_m,span_m,anchor_x,anchor_y,head_x,head_y,close_mix,canopy\n",
    );
    for i in 0..=FRAMES {
        let t = i as f32 / FRAMES as f32;
        let r = Rig::at(t);
        let a = r.project(ANCHOR);
        let head = r.project(EAR);
        rows += &format!(
            "{i},{:.1},{t:.5},{:.2},{:.2},{:.4},{:.3},{:.3},{:.2},{:.2},{:.2},{:.2},{:.4},{:.4}\n",
            1000. * t * TRAVEL,
            r.yaw.to_degrees(),
            r.pitch.to_degrees(),
            r.lens.convergence,
            r.lens.distance,
            2. * r.lens.span,
            a.x,
            a.y,
            head.x,
            head.y,
            figure_mix(t),
            canopy_mix(t)
        );
    }
    std::fs::write(path.join("camera.csv"), rows).expect("Write camera measurements");
}

fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut meshes: ResMut<Assets<Mesh>>,
    export: Option<Res<Capture>>,
) {
    let mut target = Image::new_target_texture(W, H, TextureFormat::Rgba8UnormSrgb, None);
    target.sampler = bevy::image::ImageSampler::nearest();
    let canvas = images.add(target);
    commands.insert_resource(Canvas(canvas.clone()));
    let rig = Rig::at(0.);
    commands.spawn((
        WorldCamera,
        Camera3d::default(),
        Camera {
            order: -1,
            clear_color: ClearColorConfig::Custom(Color::srgb_u8(7, 12, 18)),
            ..default()
        },
        Projection::custom(rig.lens),
        rig.transform,
        RenderTarget::Image(canvas.clone().into()),
        Tonemapping::None,
        DebandDither::Disabled,
        Msaa::Off,
    ));
    hall::Set::new(&mut commands, &mut meshes, &mut images, &mut materials).build();
    if export.is_none() {
        commands.spawn((
            Sprite::from_image(canvas),
            Transform::default(),
            RenderLayers::layer(1),
        ));
        commands.spawn((Camera2d, Output, Msaa::Off, RenderLayers::layer(1)));
    }
}

fn control(
    mut state: ResMut<Study>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    time: Res<Time>,
    mut quit: MessageWriter<AppExit>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        quit.write(AppExit::Success);
    }
    if keys.just_pressed(KeyCode::KeyR) {
        *state = Study::default();
    }
    if keys.just_pressed(KeyCode::KeyT) {
        state.instant = !state.instant;
    }
    if keys.just_pressed(KeyCode::KeyV) {
        state.suppress = !state.suppress;
    }
    if keys.just_pressed(KeyCode::Space) {
        state.target = if state.step_mode {
            state.phase < 1.
        } else {
            !state.target
        };
        state.step_mode = false;
    }
    if mouse.just_pressed(MouseButton::Right) || mouse.just_released(MouseButton::Right) {
        state.target = mouse.pressed(MouseButton::Right);
        state.step_mode = false;
    }
    for (key, phase) in [
        (KeyCode::Digit1, 0.),
        (KeyCode::Digit2, 0.5),
        (KeyCode::Digit3, 1.),
    ] {
        if keys.just_pressed(key) {
            state.step_mode = true;
            state.phase = phase;
        }
    }
    for (key, sign) in [(KeyCode::ArrowLeft, -1.), (KeyCode::ArrowRight, 1.)] {
        if keys.just_pressed(key) {
            state.step_mode = true;
            state.phase =
                (((state.phase * FRAMES as f32).round() + sign) / FRAMES as f32).clamp(0., 1.);
        }
    }
    state.advance(time.delta_secs());
    if keys.just_pressed(KeyCode::Enter) {
        state.record();
    }
}

#[allow(clippy::type_complexity)]
fn apply_view(
    state: Res<Study>,
    mut camera: Single<
        (&mut Transform, &mut Projection),
        (With<WorldCamera>, Without<hall::Actor>),
    >,
    mut actor: Single<(&hall::Actor, &mut Transform), Without<WorldCamera>>,
    glass: Single<&hall::Canopy>,
    art: Res<AgentArt>,
    mut images: ResMut<Assets<Image>>,
    mut previous: Local<Option<(f32, bool)>>,
) {
    let key = (state.phase, state.suppress);
    if *previous == Some(key) {
        return;
    }
    *previous = Some(key);
    let t = state.phase;
    let r = Rig::at(t);
    let (sprite, tr) = art.card(&r, t);
    *actor.1 = tr;
    images.get_mut(&actor.0.0).unwrap().data = Some(sprite.bytes());
    let mut mask = glass.1.clone();
    let visible = if state.suppress { 0. } else { canopy_mix(t) };
    for y in 0..mask.h {
        for x in 0..mask.w {
            if ink::threshold(x, y) >= visible {
                mask.dot(x, y, 0);
            }
        }
    }
    images.get_mut(&glass.0).unwrap().data = Some(mask.bytes());
    *camera.0 = r.transform;
    *camera.1 = Projection::custom(r.lens);
}

fn present(
    state: Res<Study>,
    mut window: Single<&mut Window, With<PrimaryWindow>>,
    mut out: Single<&mut Projection, With<Output>>,
) {
    let f =
        (window.physical_width() as f32 / W as f32).min(window.physical_height() as f32 / H as f32);
    if let Projection::Orthographic(lens) = &mut **out {
        lens.scale = 1. / if f >= 1. { f.floor() } else { f.max(0.05) };
    }
    let mode = if state.phase == 0. {
        "Survey"
    } else if state.phase == 1. {
        "Witness"
    } else {
        "Approach"
    };
    let title = format!(
        "The Agency   /   {}   {:02}/24    ·    Space  Swap    1–3  Views    ← →  Step    T  {}    V  Glass {}    Enter  {}    R  Reset",
        mode,
        (state.phase * 24.).round(),
        if state.instant { "Cut" } else { "Move" },
        if state.suppress { "off" } else { "on" },
        if state.filed { "Filed" } else { "Record" }
    );
    if window.title != title {
        window.title = title;
    }
}

fn export_frame(
    mut commands: Commands,
    mut cap: ResMut<Capture>,
    canvas: Res<Canvas>,
    mut state: ResMut<Study>,
    mut exit: MessageWriter<AppExit>,
) {
    if cap.pending {
        return;
    }
    let Some(&i) = cap.queue.last() else {
        exit.write(AppExit::Success);
        return;
    };
    state.phase = (i.min(FRAMES) as f32) / FRAMES as f32;
    state.suppress = i > FRAMES;
    if cap.delay > 0 {
        cap.delay -= 1;
        return;
    }
    cap.queue.pop();
    cap.pending = true;
    let path = cap.path.join(if state.suppress {
        "control.png".to_string()
    } else {
        format!("view-{i:02}.png")
    });
    commands.spawn(Screenshot::image(canvas.0.clone())).observe(
        move |shot: On<ScreenshotCaptured>, mut cap: ResMut<Capture>| {
            let frame = shot
                .image
                .clone()
                .try_into_dynamic()
                .expect("Read the study texture")
                .to_rgb8();
            assert!(
                frame.pixels().any(|p| p[0] > 190 && p[1] > 100),
                "No lit surface was captured"
            );
            frame.save(&path).expect("Save study frame");
            cap.pending = false;
            cap.delay = 3;
        },
    );
}

#[cfg(test)]
mod playback {
    use super::*;
    #[test]
    fn motion_takes_four_tenths_and_returns_to_the_same_pose() {
        for hz in [30, 60, 120] {
            let count = hz * 2 / 5;
            let dt = 1.0 / hz as f32;
            for stop in [1, count / 2, count - 1, count] {
                let mut s = Study {
                    target: true,
                    ..default()
                };
                for _ in 0..stop {
                    s.advance(dt);
                }
                s.record();
                assert_eq!(s.filed, stop == count, "stop {stop} at {hz} fps");
                s.target = false;
                for _ in 0..stop {
                    s.advance(dt);
                }
                assert_eq!(s.phase, 0., "return from {stop} at {hz} fps");
            }
        }
    }

    #[test]
    fn controls_let_the_player_inspect_and_compare() {
        let mut app = App::new();
        app.init_resource::<Study>()
            .init_resource::<Time>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .add_systems(Update, control);
        let press = |app: &mut App, key| {
            let mut input = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            input.reset_all();
            input.press(key);
            app.update();
        };
        press(&mut app, KeyCode::Digit2);
        assert_eq!(app.world().resource::<Study>().phase, 0.5);
        press(&mut app, KeyCode::ArrowLeft);
        assert_eq!(app.world().resource::<Study>().phase, 11. / 24.);
        press(&mut app, KeyCode::KeyT);
        press(&mut app, KeyCode::Space);
        assert_eq!(app.world().resource::<Study>().phase, 1.);
        press(&mut app, KeyCode::KeyV);
        press(&mut app, KeyCode::Enter);
        assert!(!app.world().resource::<Study>().filed);
        press(&mut app, KeyCode::KeyV);
        press(&mut app, KeyCode::Enter);
        assert!(app.world().resource::<Study>().filed);
        press(&mut app, KeyCode::KeyR);
        assert_eq!(app.world().resource::<Study>().phase, 0.);
        assert!(!app.world().resource::<Study>().filed);
    }
    #[test]
    fn release_retraces_without_recording() {
        let mut s = Study {
            target: true,
            ..default()
        };
        s.advance(0.2);
        assert_eq!(s.phase, 0.5);
        s.record();
        assert!(!s.filed);
        s.target = false;
        s.advance(0.2);
        assert_eq!(s.phase, 0.);
        s.target = true;
        s.instant = true;
        s.advance(0.);
        assert_eq!(s.phase, 1.);
        s.suppress = true;
        s.record();
        assert!(!s.filed);
        s.suppress = false;
        s.record();
        assert!(s.filed);
        s.target = false;
        s.advance(0.);
        assert!(s.filed);
    }
}
