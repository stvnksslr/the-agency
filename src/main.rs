#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
//! The Agency / Negative Space
mod architecture;
mod arrival;
mod art;
mod bag;
mod building;
mod case;
mod cast;
mod combat;
mod craft;
mod decor;
mod drape;
mod effects;
mod evidence;
mod figures;
mod forms;
mod game;
mod investigator;
mod light;
mod lot;
mod occlusion;
mod playthrough;
mod print;
mod review;
mod rooms;
mod sedan;
mod shot;
mod sidearm;
mod sound;
mod space;
mod stage;
mod ui;
mod weather;
use agency_camera_study::lens::{H, W};
#[cfg(any(test, not(target_arch = "wasm32")))]
use bevy::window::{Monitor, PrimaryMonitor};
use bevy::{
    app::{AppExit, PluginGroupBuilder, ScheduleRunnerPlugin},
    camera::{RenderTarget, visibility::RenderLayers},
    core_pipeline::tonemapping::{DebandDither, Tonemapping},
    input::mouse::AccumulatedMouseMotion,
    prelude::*,
    render::{RenderPlugin, render_resource::TextureFormat},
    window::{
        CursorGrabMode, CursorOptions, ExitCondition, MonitorSelection, PresentMode, PrimaryWindow,
        WindowMode, WindowResolution,
    },
    winit::WinitPlugin,
};
use game::{Game, Input};
use std::time::Duration;

pub const DISPLAY: Vec2 = vec2(1440., 810.);

#[derive(Resource)]
struct Output(Handle<Image>);
#[derive(Component)]
struct Presenter;

fn game_app() -> App {
    let mut app = App::new();
    app.init_resource::<Game>()
        .init_resource::<investigator::Art>()
        .insert_resource(ClearColor(Color::srgb_u8(5, 9, 15)));
    app
}

fn plugins() -> PluginGroupBuilder {
    // The sets share a small, fixed family of shaders. Compile on first use
    // so the opening camera cannot play over just the title and rain while
    // the more expensive 3D pipelines are still being built.
    DefaultPlugins
        .set(ImagePlugin::default_nearest())
        .set(RenderPlugin {
            synchronous_pipeline_compilation: true,
            ..default()
        })
}

fn offscreen(app: &mut App) {
    app.add_plugins(
        plugins()
            .set(WindowPlugin {
                primary_window: None,
                exit_condition: ExitCondition::DontExit,
                ..default()
            })
            .disable::<WinitPlugin>()
            .disable::<bevy::audio::AudioPlugin>(),
    )
    .add_plugins(ScheduleRunnerPlugin::run_loop(Duration::from_millis(6)));
}

fn main() -> AppExit {
    #[cfg(not(target_arch = "wasm32"))]
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    #[cfg(target_arch = "wasm32")]
    let args = Vec::<String>::new();
    let mut app = game_app();
    if let [what, path] = &args[..]
        && matches!(what.as_str(), "--review" | "--film" | "--arrival")
    {
        offscreen(&mut app);
        app.insert_resource(review::Review::new(path, what))
            .add_systems(Update, review::step.in_set(CaseSet::Think));
    } else if args.is_empty() || matches!(&args[..], [mode, _] if mode == "--window-check") {
        let check = !args.is_empty();
        let plugins = plugins();
        let plugins = if check {
            app.insert_resource(review::Review::new(&args[1], "--window-check"));
            app.insert_resource(bevy::winit::WinitSettings::continuous());
            plugins.set(bevy::audio::AudioPlugin {
                global_volume: bevy::audio::Volume::Linear(0.).into(),
                ..default()
            })
        } else {
            plugins
        };
        app.add_plugins(plugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "The Agency   /   Negative Space".into(),
                #[cfg(target_arch = "wasm32")]
                canvas: Some("#game".into()),
                fit_canvas_to_parent: cfg!(target_arch = "wasm32"),
                resolution: WindowResolution::new(1440, 810).with_scale_factor_override(1.),
                present_mode: if check {
                    PresentMode::AutoNoVsync
                } else {
                    PresentMode::AutoVsync
                },
                visible: !check,
                ..default()
            }),
            ..default()
        }))
        .add_systems(Update, present.in_set(CaseSet::Think));
        if check {
            app.add_systems(Update, review::step.in_set(CaseSet::Think));
        } else {
            #[cfg(not(target_arch = "wasm32"))]
            app.add_systems(Startup, fit_window);
            #[cfg(target_arch = "wasm32")]
            app.add_systems(PostStartup, browser_ready);
            app.add_systems(Update, play.in_set(CaseSet::Think));
        }
        sound::install(&mut app);
    } else {
        println!(
            "The Agency  /  Negative Space\nRun without arguments to play. WASD to walk, Shift to run, hold C to creep. Hold right mouse or toggle Q to aim, click or Space to fire while aiming, R to reload, F to strike up close. E to interact, J for case file, Tab for bag, Esc for menu, F11 for fullscreen. T for instant cuts, M for mute, V for sound captions. Adjust music and effects in the pause menu.\n--review DIR renders the case milestones. --window-check DIR uses a muted, hidden window. --film DIR exports every frame at 30 fps. --arrival DIR captures the first eight seconds with sound."
        );
        return if args == ["--help"] || args == ["-h"] {
            AppExit::Success
        } else {
            AppExit::error()
        };
    }
    run_stage(&mut app)
}

fn run_stage(app: &mut App) -> AppExit {
    occlusion::install(app);
    weather::install(app);
    light::install(app);
    effects::install(app);
    ui::install(app);
    app.configure_sets(Update, (CaseSet::Think, CaseSet::Draw).chain())
        .add_systems(Startup, (setup, stage::setup))
        .add_systems(
            Update,
            (
                stage::apply,
                rooms::supplies,
                architecture::reveal,
                sedan::move_car,
                sedan::driver::perform,
            )
                .in_set(CaseSet::Draw),
        )
        .run()
}
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum CaseSet {
    Think,
    Draw,
}

fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    g: Res<Game>,
    window: Query<(), With<PrimaryWindow>>,
) {
    let mut world = Image::new_target_texture(W, H, TextureFormat::Rgba8UnormSrgb, None);
    world.sampler = bevy::image::ImageSampler::nearest();
    let surface = images.add(world);
    let r = shot::rig(&g);
    commands.spawn((
        stage::WorldCamera,
        Camera3d::default(),
        Camera {
            order: -2,
            ..default()
        },
        Projection::custom(r.lens),
        r.transform,
        RenderTarget::Image(surface.clone().into()),
        Msaa::Off,
        Tonemapping::None,
        DebandDither::Disabled,
    ));
    commands.spawn((
        Sprite {
            image: surface,
            custom_size: Some(DISPLAY),
            ..default()
        },
        Transform::default(),
        RenderLayers::layer(1),
    ));
    let target = if window.is_empty() {
        let composed = images.add(Image::new_target_texture(
            1440,
            810,
            TextureFormat::Rgba8UnormSrgb,
            None,
        ));
        commands.insert_resource(Output(composed.clone()));
        RenderTarget::Image(composed.into())
    } else {
        RenderTarget::default()
    };
    commands.spawn((
        Presenter,
        Camera2d,
        Msaa::Off,
        RenderLayers::layer(1),
        Tonemapping::None,
        DebandDither::Disabled,
        target,
    ));
}

#[cfg(target_arch = "wasm32")]
fn browser_ready() {
    // Keep the cover up while Bevy prepares the renderer and builds the sets.
    let ready = web_sys::Event::new("agency-ready").unwrap();
    web_sys::window().unwrap().dispatch_event(&ready).unwrap();
}

#[cfg(any(test, not(target_arch = "wasm32")))]
fn fit_window(
    mut window: Single<&mut Window, With<PrimaryWindow>>,
    monitor: Option<Single<&Monitor, With<PrimaryMonitor>>>,
) {
    // Use a whole multiple of the world pixels where possible, with room
    // for the title bar and taskbar. Leave later user resizing alone.
    let Some(monitor) = monitor else { return };
    let margins = (vec2(32., 108.) * monitor.scale_factor as f32).as_uvec2();
    let usable = monitor.physical_size().saturating_sub(margins);
    let units = (usable / uvec2(16, 9)).min_element();
    let scale = match units {
        90.. => 90,
        60.. => 60,
        _ => units.max(1),
    };
    window
        .resolution
        .set_physical_resolution(scale * 16, scale * 9);
    window.position.center(MonitorSelection::Primary);
}

fn present(
    window: Single<&Window, With<PrimaryWindow>>,
    mut out: Single<&mut Projection, With<Presenter>>,
) {
    if let Projection::Orthographic(lens) = &mut **out {
        lens.scale = 1. / (window.size() / DISPLAY).min_element().max(0.05);
    }
}

#[allow(clippy::too_many_arguments)]
fn play(
    mut window: Single<&mut Window, With<PrimaryWindow>>,
    mut cursor: Single<&mut CursorOptions, With<PrimaryWindow>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    time: Res<Time>,
    mut g: ResMut<Game>,
    mut quit: MessageWriter<AppExit>,
    mut previous: Local<Option<Vec2>>,
    mut active: Local<bool>,
    mut origin: Local<Option<Vec2>>,
) {
    use KeyCode::*;
    if window.focused && keys.just_pressed(F11) {
        window.mode = match window.mode {
            WindowMode::Windowed => WindowMode::BorderlessFullscreen(MonitorSelection::Current),
            _ => WindowMode::Windowed,
        };
    }
    let factor = (window.size() / DISPLAY).min_element().max(0.05);
    let to_display = |p: Vec2| {
        let v = (p - window.size() * 0.5) / factor + DISPLAY * 0.5;
        (v.cmpge(Vec2::ZERO).all() && v.cmplt(DISPLAY).all()).then_some(v)
    };
    let locked = cursor.grab_mode == CursorGrabMode::Locked;
    let pos = if locked {
        *origin
    } else {
        window.cursor_position()
    }
    .and_then(to_display);
    let moved = pos != *previous;
    *previous = pos;
    let pause = *active && !window.focused;
    *active = window.focused;
    if !window.focused && !pause {
        return;
    }
    if pause {
        mouse.reset_all();
    }
    let looking = g.aim_active() && locked;
    let d = |a, b| i32::from(keys.pressed(a) || !looking && keys.pressed(b));
    let j = |a, b| i32::from(keys.any_just_pressed([a, b]));
    let arrows = ivec2(
        i32::from(keys.pressed(ArrowRight)) - i32::from(keys.pressed(ArrowLeft)),
        i32::from(keys.pressed(ArrowDown)) - i32::from(keys.pressed(ArrowUp)),
    )
    .as_vec2();
    let controls = Input {
        axis: ivec2(
            d(KeyD, ArrowRight) - d(KeyA, ArrowLeft),
            d(KeyS, ArrowDown) - d(KeyW, ArrowUp),
        )
        .as_vec2(),
        step: ivec2(
            j(KeyD, ArrowRight) - j(KeyA, ArrowLeft),
            j(KeyS, ArrowDown) - j(KeyW, ArrowUp),
        ),
        run: keys.any_pressed([ShiftLeft, ShiftRight]),
        creep: keys.pressed(KeyC),
        accept: keys.any_just_pressed([KeyE, Enter, NumpadEnter]),
        space: keys.just_pressed(Space),
        back: keys.just_pressed(Escape),
        choice: [Digit1, Digit2, Digit3, Digit4, Digit0]
            .iter()
            .position(|k| keys.just_pressed(*k)),
        journal: keys.just_pressed(KeyJ),
        bag: keys.any_just_pressed([Tab, KeyI]),
        use_item: keys.just_pressed(KeyU),
        turn: keys.just_pressed(KeyR),
        reload: keys.just_pressed(KeyR),
        strike: keys.just_pressed(KeyF),
        combine: keys.just_pressed(KeyC),
        toggle_view: keys.just_pressed(KeyQ),
        aim: mouse.pressed(MouseButton::Right),
        look: if looking {
            motion.delta + arrows * time.delta_secs().min(0.05) * 650.
        } else {
            Vec2::ZERO
        },
        mute: keys.just_pressed(KeyM),
        captions: keys.just_pressed(KeyV),
        reduced: keys.just_pressed(KeyT),
        mouse: pos,
        moved,
        click: (looking || pos.is_some()) && mouse.just_pressed(MouseButton::Left),
        released: mouse.just_released(MouseButton::Left),
        secondary: mouse.just_pressed(MouseButton::Right),
        pause,
    };
    g.tick(&controls, time.delta_secs());
    let capture = window.focused && g.aim_active();
    if capture && !locked {
        *origin = window.cursor_position();
        cursor.grab_mode = CursorGrabMode::Locked;
    } else if !capture && locked {
        cursor.grab_mode = CursorGrabMode::None;
        // Browsers restore the cursor on unlock and disallow pointer warping.
        if !cfg!(target_arch = "wasm32")
            && let Some(start) = origin.take()
            && window.focused
        {
            window.set_cursor_position(Some(start));
        }
    }
    // A change to CursorOptions also asks the browser for pointer lock.
    let visible = !capture;
    if cursor.visible != visible {
        cursor.visible = visible;
    }
    if g.quit {
        #[cfg(target_arch = "wasm32")]
        web_sys::window().unwrap().location().reload().unwrap();
        quit.write(AppExit::Success);
    }
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod visual_tests;
