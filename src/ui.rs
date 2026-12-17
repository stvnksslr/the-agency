//! Agency forms, conversation choices, inventory and in-world prompts.
use crate::{
    art,
    bag::{COLS, Item, ROWS, Slot},
    case::{Fact, Speaker, Talk},
    combat::{MAGAZINE, RELOAD_TIME, SHOT_TIME, STRIKE_TIME},
    evidence, forms,
    game::{self, CELL, GRID, Game, Panel, Scene, Spot},
    print::*,
    shot,
};
use agency_camera_study::ink::{Ink, Plate, hash};
use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::RenderLayers,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

#[derive(Resource)]
struct Overlay(Handle<Image>);

pub fn install(app: &mut App) {
    app.init_resource::<Type>()
        .add_systems(Startup, setup)
        .add_systems(Update, render.in_set(crate::CaseSet::Draw));
}

fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let mut im = Image::new_fill(
        Extent3d {
            width: W as u32,
            height: H as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &[0, 0, 0, 0],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    im.sampler = bevy::image::ImageSampler::linear();
    let image = images.add(im);
    commands.insert_resource(Overlay(image.clone()));
    commands.spawn((
        Sprite::from_image(image),
        Transform::from_xyz(0., 0., 2.),
        RenderLayers::layer(1),
    ));
}

fn render(
    g: Res<Game>,
    overlay: Res<Overlay>,
    mut images: ResMut<Assets<Image>>,
    mut fonts: ResMut<Type>,
) {
    let mut sheet = images.get_mut(&overlay.0).expect("interface sheet");
    let buf = sheet.data.as_mut().unwrap();
    buf.fill(0);
    let mut s = Sheet {
        fonts: &mut fonts,
        bytes: buf,
    };
    if g.critical() && g.panel == Panel::None {
        let pulse = if g.instant {
            0.
        } else {
            (g.clock * 7.48).sin()
        };
        for i in 0..26 {
            let strength = (1. - i as f32 / 26.).powi(2);
            let a = ((108. + 20. * pulse) * strength) as u8;
            for x in [i * 6, W - (i + 1) * 6] {
                s.dim(x, 78, 6, H - 156, 0x610e23, a);
                for j in 0..26 {
                    let corner = strength + (1. - strength) * (1. - j as f32 / 26.).powi(2);
                    for y in [j * 3, H - (j + 1) * 3] {
                        s.dim(x, y, 6, 3, 0x610e23, ((108. + 20. * pulse) * corner) as u8);
                    }
                }
            }
            for y in [i * 3, H - (i + 1) * 3] {
                s.dim(156, y, W - 312, 3, 0x610e23, a);
            }
        }
    }
    if g.aim_active() || (g.flash > 0. && g.field() && !g.map_open()) {
        combat(&mut s, &g);
    }
    match g.panel {
        Panel::File => forms::file(&mut s, &g),
        Panel::Finding(f) => forms::finding(&mut s, &g, f),
        Panel::Lift | Panel::Directory => forms::lift(&mut s, &g),
        Panel::Prints => forms::prints(&mut s, &g),
        Panel::Compare => forms::compare(&mut s, &g),
        Panel::Inventory => inventory(&mut s, &g),
        Panel::Down => forms::report(&mut s, &g),
        Panel::Pause => pause(&mut s, &g),
        Panel::Talk(t) => dialogue(&mut s, &g, t),
        Panel::None => match g.scene {
            Scene::Arrival => opening(&mut s, &g),
            Scene::Report => forms::report(&mut s, &g),
            _ => field(&mut s, &g),
        },
    }
    caption(&mut s, &g);
    if !g.instant && g.panel != Panel::None && g.panel_age < 0.13 {
        s.opacity(0.74 + 0.26 * agency_camera_study::lens::smooth(g.panel_age / 0.13));
    }
    if g.shock > 0. && g.panel == Panel::None {
        for n in 0..12 {
            let a = ((1. - n as f32 / 12.) * g.shock * 520.) as u8;
            for x in [n * 3, W - 3 - n * 3] {
                s.dim(x, 0, 3, H, 0xbd3028, a);
            }
            for y in [n * 3, H - 3 - n * 3] {
                s.dim(0, y, W, 3, 0xbd3028, a);
            }
        }
    }
    if g.fade > 0. {
        s.veil(
            DEEP,
            (agency_camera_study::lens::smooth(g.fade / 0.415) * 222.) as u8,
        );
    }
}
fn opening(s: &mut Sheet, g: &Game) {
    use agency_camera_study::lens::smooth;
    let out = smooth((g.age - 1.31) / (crate::arrival::STREET - 1.31));
    let intro = smooth(g.age / 0.39);
    let bar = ((1.
        - crate::arrival::ease(g.age, crate::arrival::SHUT, crate::arrival::HANDOFF - 0.09))
        * 60.)
        .round() as i32;
    if out < 1. {
        // Keep the far edge of the title translucent. The lower stroke
        // picks up the same warm brass as the sign above the front door.
        let x = 55 - ((1. - intro) * 14.) as i32;
        let y = bar + 32;
        for i in 0..143 {
            let k = 1. - smooth((i as f32 - 86.) / 57.);
            s.dim(i * 5, bar, 5, 132, DEEP, (k * 233.) as u8);
            for j in 0..24 {
                let a = k * (1. - smooth(j as f32 / 24.));
                s.dim(i * 5, bar + 132 + j * 5, 5, 5, DEEP, (a * 233.) as u8);
            }
        }
        s.seal(x + 22, y + 18, PEACH);
        s.text(BOLD, 23, x + 63, y + 5, PEACH, "THE AGENCY");
        s.rect(x + 211, y + 20, 68, 2, PEACH);
        s.text(BOLD, 21, x + 301, y + 7, PAPER, "CASE 01");
        s.text(SERIF, 96, x + 3, y + 44, DEEP, "Negative Space");
        s.text(SERIF, 96, x, y + 40, WHITE, "Negative Space");
        s.rect(x + 3, y + 139, (430. * intro) as i32, 2, 0xc67848);
        s.diamond(x + 6 + (430. * intro) as i32, y + 140, 5, PEACH);
        s.opacity((0.81 + 0.19 * intro) * (1. - out));
    }
    s.rect(0, 0, W, bar, DEEP);
    s.rect(0, H - bar, W, bar, DEEP);
    let end = crate::arrival::ease(g.age, 5.30, crate::arrival::SHUT);
    if end < 1. {
        let fade = |c| agency_camera_study::ink::mix(c, DEEP, end);
        s.text(BOLD, 22, 52, H - 44, fade(PAPER), "BRACKEN HOUSE");
        s.text(
            MONO,
            21,
            251,
            H - 43,
            fade(FAINT),
            "OCT 1998   /   00:38   /   RAIN",
        );
        s.right(
            BOLD,
            21,
            W - 50,
            H - 43,
            fade(PAPER),
            "HOLD RMB   Aim       SPACE   Skip arrival",
        );
    }
}

fn caption(s: &mut Sheet, g: &Game) {
    if !g.captions || g.panel == Panel::Pause || g.map_open() {
        return;
    }
    let Some(words) = g.sound_caption() else {
        return;
    };
    let width = s.fonts.width(BOLD, 22, words) + 58;
    let (x, y) = match (g.panel, g.scene) {
        (Panel::None, Scene::Arrival) => (W - 53 - width, H - 142),
        (Panel::None, Scene::Report) => ((W - width) / 2, 6),
        (Panel::None, _) => (35, 144),
        (Panel::Finding(_) | Panel::Down, _) => ((W - width) / 2, 44),
        _ => ((W - width) / 2, 14),
    };
    s.dim(x, y, width, 41, DEEP, 232);
    for (n, h) in [6, 14, 21, 11, 6].into_iter().enumerate() {
        s.rect(x + 12 + n as i32 * 4, y + 21 - h / 2, 2, h, CYAN);
    }
    s.text(BOLD, 22, x + 43, y + 9, WHITE, words);
}

fn health(s: &mut Sheet, g: &Game, x: i32, y: i32) {
    for n in 0..game::MAX_HP {
        let px = x + n * 33;
        let c = if n >= g.health {
            LINE
        } else if g.critical() {
            ROSE
        } else {
            PEACH
        };
        s.diamond(px, y, 13, c);
        s.diamond(px, y, 9, NIGHT);
        if n < g.health {
            s.diamond(px, y, 6, c);
        }
    }
}
fn field(s: &mut Sheet, g: &Game) {
    let danger = g.threat();
    let aiming = g.aim_active();
    let title = g.objective();
    let area = g.scene.location();
    let width = (s.fonts.width(SERIF, 38, title) + 57)
        .max(s.fonts.width(BOLD, 19, area) + 48)
        .max(299);
    if let Some(b) = g.boss {
        let w = 412;
        s.dim(35, 29, w, 90, DEEP, 237);
        s.rect(35, 29, 3, 90, ROSE);
        s.text(BOLD, 20, 57, 43, ROSE, "ADRIAN VALE");
        s.right(MONO, 18, 429, 45, WHITE, "LESSER VAMPIRE");
        let slice = (w - 44) as f32 / b.maximum as f32;
        for n in 0..b.maximum {
            s.rect(
                57 + (n as f32 * slice) as i32,
                81,
                slice as i32 - 2,
                12,
                if n >= g.foe.hp {
                    LINE
                } else if !b.exposed() {
                    FAINT
                } else {
                    ROSE
                },
            );
        }
        let caption =
            if b.phase == crate::combat::Phase::Reveal && g.player.distance(g.foe.pos) < 2.7 {
                "Step back • give yourself room"
            } else {
                b.warning(g)
            };
        let ww = s.fonts.width(BOLD, 21, caption) + 44;
        let bg = if matches!(
            b.phase,
            crate::combat::Phase::Mark | crate::combat::Phase::Seal | crate::combat::Phase::Rush
        ) {
            0x691e2f
        } else {
            NIGHT
        };
        s.dim(720 - ww / 2, 34, ww, 54, bg, 247);
        s.center(BOLD, 21, 720, 50, WHITE, caption);
        // The floor around the agent is below the close camera. Give the
        // same dodge feedback in both views, including mid-transition.
        if let Some(at_risk) = b.danger_at(g.player) {
            let (label, color) = if at_risk {
                ("IN RANGE", ROSE)
            } else {
                ("CLEAR", CYAN)
            };
            s.dim(641, 90, 158, 39, DEEP, 236);
            s.center(BOLD, 18, 720, 99, color, label);
            s.rect(641, 126, (158. * b.fraction()) as i32, 3, color);
        }
        if b.phase == crate::combat::Phase::Reveal {
            s.dim(440, 614, 560, 66, DEEP, 241);
            s.text(BOLD, 20, 473, 636, ROSE, "VALE");
            s.text(
                SERIF,
                33,
                549,
                625,
                WHITE,
                "“Mara saw what I am. I killed her for it.”",
            );
        }
        if b.ward && !g.won() {
            s.dim(955, 93, 151, 39, NIGHT, 239);
            s.center(BOLD, 17, 1030, 105, CYAN, "WARD ACTIVE");
        }
    } else if !g.aiming && !danger {
        s.dim(35, 29, width, 96, DEEP, 233);
        s.rect(35, 29, 3, 96, PEACH);
        s.text(BOLD, 19, 57, 43, PEACH, area);
        s.text(SERIF, 38, 56, 68, WHITE, title);
    } else if danger {
        s.dim(35, 29, 313, 72, DEEP, 241);
        s.rect(35, 29, 3, 72, ROSE);
        let which = if g.scene == Scene::Basement {
            "LEW KELLS"
        } else {
            "KIT KELLS"
        };
        s.text(BOLD, 20, 57, 42, ROSE, which);
        s.right(MONO, 18, 327, 44, WHITE, "ZOMBIE");
        for n in 0..game::FOE_HP {
            s.rect(
                57 + 68 * n,
                75,
                64,
                7,
                if n < g.foe.hp { ROSE } else { LINE },
            );
        }
        if g.foe.windup > 0. {
            s.dim(539, 43, 362, 47, 0x60242b, 245);
            s.center(BOLD, 22, 720, 56, WHITE, "Lunge • step aside");
        }
    }
    if g.won() {
        return;
    }
    if g.foe.hp > 0 && !g.foe.alert {
        let color = if g.foe.noise >= 0.8 {
            ROSE
        } else if g.foe.noise >= 0.4 {
            PEACH
        } else {
            CYAN
        };
        s.dim(520, 34, 400, 70, DEEP, 236);
        s.text(BOLD, 20, 541, 46, color, "NOISE");
        s.right(
            MONO,
            20,
            899,
            46,
            WHITE,
            if g.creeping {
                "Creeping • keep clear"
            } else if g.foe.noise >= 0.4 {
                "Stop or hold C"
            } else {
                "Hold C to creep"
            },
        );
        s.rect(542, 81, 356, 6, LINE);
        s.rect(542, 81, (g.foe.noise * 356.) as i32, 6, color);
    }
    s.dim(1000, 29, 405, 63, DEEP, 232);
    health(s, g, 1026, 61);
    for x in [1119, 1277] {
        s.rect(x, 41, 1, 38, LINE);
    }
    s.key(1137, 45, "J", PAPER);
    s.text(
        BOLD,
        19,
        1184,
        51,
        WHITE,
        &format!("File {}/10", g.file.count()),
    );
    s.key(1293, 45, "TAB", PAPER);
    s.text(BOLD, 20, 1355, 51, WHITE, "Bag");
    if g.muted || g.instant {
        let l = match (g.muted, g.instant) {
            (true, true) => "MUTED   /   CUTS",
            (true, false) => "MUTED",
            _ => "CUTS",
        };
        s.right(BOLD, 18, 1394, 101, WHITE, l);
    }
    if g.lens < 0.10 && !g.aiming {
        let view = shot::rig(g);
        for spot in g.spots() {
            let v = view.project(shot::point(spot.at(), spot.height(), g.scene)) * 3.;
            let is_goal = g.goal() == Some(spot);
            let x = (v.x.round() as i32).clamp(39, W - 39);
            let mut y = (v.y.round() as i32).clamp(62, H - 114);
            if x < width + 52 && y < 144 {
                y = 144;
            }
            if x > 960 && y < 117 {
                y = 117;
            }
            if matches!(spot, Spot::Ammo(_)) {
                s.dim(x - 21, y - 18, 42, 36, DEEP, 234);
                s.corners(x - 21, y - 18, 42, 36, CYAN);
                for i in -1..=1 {
                    cartridge(s, x + i * 9, y, PEACH);
                }
            } else if is_goal {
                if !g.instant {
                    y += (g.clock * 3.).sin().mul_add(3., 0.) as i32;
                }
                s.diamond(x, y, 18, DEEP);
                s.diamond(x, y, 14, PEACH);
                s.diamond(x, y, 10, DEEP);
                s.diamond(x, y, 5, WHITE);
                s.rect(x - 2, y + 19, 4, 7, PEACH);
            } else {
                let known = g.known(spot);
                s.diamond(x, y, 10, DEEP);
                s.diamond(x, y, 7, if known { LINE } else { PAPER });
                s.diamond(x, y, 4, DEEP);
                if known {
                    s.diamond(x, y, 2, CYAN);
                }
            }
        }
    }
    let glass = !g.file.has(Fact::Mirror) && g.on_rug();
    let prompt = if glass && g.can_test_glass() {
        Some(("E", "Record the mirror"))
    } else if let Some(spot) = g.visible_spot() {
        Some(("E", spot.label(g.scene)))
    } else if glass && !g.aiming {
        Some(("Q", "Test the mirror"))
    } else if g.pair() && !aiming && !danger {
        Some(("TAB", "Develop the film"))
    } else {
        None
    };
    if let Some((key, label)) = prompt {
        prompt_box(s, key, label);
    }
    if g.message_left > 0.
        && !g
            .boss
            .is_some_and(|b| b.phase == crate::combat::Phase::Reveal)
    {
        toast(s, g.message, 632);
    } else if glass && g.can_test_glass() {
        toast(s, "The lamp is in the mirror. Vale is missing.", 632);
    } else if glass && !g.aiming {
        toast(
            s,
            "Stand on the rug. Aim at the glass to test Vale’s story.",
            632,
        );
    } else if glass && g.lens == 1. && g.facing.y < -0.58 {
        toast(s, "Step back and left until both lamps are visible.", 632);
    } else if g.scene == Scene::Court && g.hint_timer > 0. && !aiming {
        toast(
            s,
            "Dispatch  /  Mara Reed found dead in 2A. Determine the cause.",
            632,
        );
    }
    if aiming || g.foe.hp > 0 || g.reload > 0. || g.ammo.loaded < MAGAZINE || g.ammo_hint > 0. {
        ammunition(s, g);
    } else if g.hint_timer > 0. || g.outdoor() {
        s.dim(35, 718, 345, 57, DEEP, 225);
        s.text(BOLD, 22, 53, 735, WHITE, "WASD   Walk     SHIFT   Run");
    }
    let opening = g.foe.hp > 0 && g.boss.is_none_or(|b| b.exposed());
    let strike = opening && g.reload == 0. && g.strike == 0. && g.cooldown == 0. && g.in_reach();
    if aiming {
        s.dim(1051, 710, 354, 65, DEEP, 219);
        let (action, ink) = if g.reload > 0. {
            ("WASD   Move while reloading", PEACH)
        } else if g.strike > 0. {
            ("WASD   Keep moving", PEACH)
        } else if g.ammo.loaded > 0 {
            ("LMB / SPACE   Fire", WHITE)
        } else if g.ammo.reserve > 0 {
            ("R / Trigger   Reload", PEACH)
        } else if strike {
            ("F   Strike now", CYAN)
        } else if opening {
            ("F   Strike up close", PEACH)
        } else {
            ("No rounds left", ROSE)
        };
        s.text(BOLD, 21, 1071, 718, ink, action);
        if strike && g.ammo.total() > 0 {
            s.right(BOLD, 20, 1388, 719, CYAN, "F  Strike");
        }
        s.text(
            MONO,
            20,
            1071,
            745,
            PAPER,
            if g.latched {
                "Q   Return to Survey"
            } else {
                "Release RMB   Survey"
            },
        );
    } else {
        s.dim(986, 718, 419, 57, DEEP, 225);
        if strike {
            s.text(BOLD, 20, 1004, 736, CYAN, "F   Strike now");
            s.right(BOLD, 20, 1240, 736, WHITE, "Q   Aim");
        } else if opening && g.ammo.total() == 0 && g.strike == 0. {
            s.text(BOLD, 20, 1004, 736, PEACH, "F   Strike up close");
        } else {
            s.text(BOLD, 20, 1004, 736, WHITE, "HOLD RMB / TAP Q   Aim");
        }
        s.rect(1258, 731, 1, 31, LINE);
        s.center(MONO, 20, 1330, 736, PAPER, "ESC Menu");
    }
}

fn cartridge(s: &mut Sheet, x: i32, y: i32, ink: Ink) {
    s.rect(x - 1, y - 9, 3, 2, ink);
    s.rect(x - 2, y - 7, 5, 4, ink);
    s.rect(x - 3, y - 2, 7, 9, ink);
    s.rect(x - 3, y + 8, 7, 2, ink);
}

fn ammunition(s: &mut Sheet, g: &Game) {
    let loaded = g.ammo.loaded;
    let color = if loaded <= 2 { ROSE } else { PAPER };
    s.dim(35, 691, 353, 84, DEEP, 237);
    s.plate(&crate::sidearm::icon(), 51, 708, 1, false);
    s.rect(130, 706, 1, 50, LINE);
    s.text(BOLD, 31, 148, 695, color, &format!("{loaded:02}"));
    s.text(MONO, 19, 192, 704, FAINT, "LOADED");
    for i in 0..MAGAZINE {
        cartridge(
            s,
            153 + i32::from(i) * 14,
            744,
            if i < loaded { color } else { LINE },
        );
    }
    s.text(
        BOLD,
        31,
        270,
        695,
        if g.ammo.reserve == 0 { ROSE } else { PAPER },
        &format!("{:02}", g.ammo.reserve),
    );
    s.text(MONO, 19, 313, 704, FAINT, "SPARE");
    let (action, ink, progress) = if g.reload > 0. {
        ("Reloading", PEACH, 1. - g.reload / RELOAD_TIME)
    } else if g.strike > 0. {
        ("Strike", PEACH, 1. - g.strike / STRIKE_TIME)
    } else if g.ammo.total() == 0 {
        ("Empty", ROSE, 0.)
    } else {
        let label = if g.ammo.reserve == 0 {
            "Last mag"
        } else if loaded == MAGAZINE {
            "Ready"
        } else {
            "R  Reload"
        };
        let ink = if loaded == 0 {
            ROSE
        } else if loaded == MAGAZINE {
            FAINT
        } else {
            CYAN
        };
        (label, ink, 1. - g.cooldown / SHOT_TIME)
    };
    s.text(BOLD, 21, 270, 733, ink, action);
    s.rect(35, 770, 353, 5, LINE);
    s.rect(35, 770, (353. * progress) as i32, 5, ink);
}
fn toast(s: &mut Sheet, label: &str, y: i32) {
    let w = s.fonts.width(BOLD, 22, label) + 55;
    s.dim((W - w) / 2, y, w, 53, DEEP, 237);
    s.center(BOLD, 22, W / 2, y + 15, CYAN, label);
}
fn prompt_box(s: &mut Sheet, key: &str, label: &str) {
    let w = s.fonts.width(BOLD, 24, label) + s.fonts.width(BOLD, 21, key) + 79;
    let x = (W - w) / 2;
    s.dim(x, 710, w, 65, NIGHT, 248);
    s.rect(x, 710, w, 2, PEACH);
    let k = s.key(x + 17, 728, key, PEACH);
    s.text(BOLD, 24, x + 32 + k, 731, WHITE, label);
}

fn combat(s: &mut Sheet, g: &Game) {
    let mut fx = Plate::new(480, 270, 0);
    let view = shot::rig(g);
    let aim = g.reticle.round().as_ivec2();
    if g.flash > 0. {
        let from = crate::investigator::flash_origin(g, &view);
        let impact = if g.last_hit {
            shot::target(g, g.foe_position()).0.round().as_ivec2()
        } else {
            g.impact.round().as_ivec2()
        };
        let t = 1. - g.flash / crate::combat::FLASH_TIME;
        if t < 0.55 {
            let length = if g.lens > 0.6 { 17. } else { 8. };
            let axis = (g.impact - from.as_vec2()).normalize_or(Vec2::X);
            let distance = from.as_vec2().distance(g.impact);
            let end = from + (axis * distance.min(length * 1.5)).as_ivec2();
            fx.line(from.x, from.y, end.x, end.y, 0xffd383);
            for n in 0..9 {
                let ray = axis.rotate(Vec2::from_angle(n as f32 * std::f32::consts::TAU / 9.));
                let scale = if n == 0 {
                    1.
                } else if n % 2 == 0 {
                    0.65
                } else {
                    0.31
                };
                let offset = ray * length * (1. - t) * scale;
                let tip = from + offset.as_ivec2();
                fx.line(from.x, from.y, tip.x, tip.y, 0xffaa50);
                let core = from + (offset * 0.69).as_ivec2();
                fx.line(from.x, from.y, core.x, core.y, 0xfff5c5);
            }
            let rad = if g.lens > 0.7 { 4 } else { 2 };
            fx.oval(from.x, from.y, rad, rad, 0xfff6dd);
        }
        let color = if g.last_hit { CYAN } else { 0xffc883 };
        for n in 0..if g.last_hit { 13 } else { 6 } {
            let v = Vec2::from_angle(n as f32 * 2.4);
            let dist = (t + 0.09) * (hash(n, 28) % 18 + 6) as f32;
            let a = impact + (v * dist).as_ivec2();
            let b = impact + (v * (dist + 4. * (1. - t))).as_ivec2();
            fx.line(a.x, a.y, b.x, b.y, color);
        }
    }
    if g.aim_active() {
        let gap = 5 + (g.flash * 42.) as i32;
        let color = if g.reload > 0. || g.strike > 0. {
            PEACH
        } else if g.ammo.loaded == 0 {
            FAINT
        } else if g.on_target(g.reticle) {
            CYAN
        } else if g.over_foe(g.reticle) {
            ROSE
        } else {
            WHITE
        };
        for dir in [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y] {
            let a = aim + dir * gap;
            let b = a + dir * 5;
            let m = a.min(b) - 1;
            let size = (a - b).abs() + 3;
            fx.rect(m.x, m.y, size.x, size.y, NIGHT);
            fx.line(a.x, a.y, b.x, b.y, color);
            if g.last_hit && g.flash > 0. {
                let diagonal = dir + ivec2(dir.y, -dir.x);
                let start = aim + diagonal * 3;
                let end = aim + diagonal * 6;
                fx.line(start.x, start.y, end.x, end.y, CYAN);
            }
        }
        fx.rect(aim.x - 1, aim.y - 1, 3, 3, NIGHT);
        fx.dot(aim.x, aim.y, WHITE);
        if g.reload > 0. {
            let y = aim.y + 13;
            fx.rect(aim.x - 13, y, 27, 4, NIGHT);
            fx.rect(
                aim.x - 12,
                y + 1,
                (25. * (1. - g.reload / RELOAD_TIME)) as i32,
                2,
                PEACH,
            );
        }
    }
    if g.aim_active() && g.threat() {
        let pos = shot::target(g, g.foe_position()).0;
        if !(154.0..471.).contains(&pos.x) {
            let d = (g.foe.pos - g.player).normalize_or_zero();
            let side = if Vec2::from_angle(view.yaw).rotate(d).x > 0. {
                1
            } else {
                -1
            };
            let x = 240 + side * 222;
            for n in 0..3 {
                let a = x - side * n;
                for j in [-1, 1] {
                    fx.line(a, 135, a - side * 6, 135 + 7 * j, ROSE);
                }
            }
        }
    }
    s.plate(&fx, 0, 0, 3, false);
}
fn item_art(item: Item) -> Plate {
    match item {
        Item::Sidearm => crate::sidearm::icon(),
        Item::Tonic => art::tonic(),
        Item::Strip => evidence::strip(),
        Item::Film => evidence::film(),
        Item::Tank => evidence::tank(),
    }
}
fn item_box(s: &mut Sheet, slot: Slot, c: Ink, bg: Ink) {
    let top = GRID + slot.at * CELL;
    let size = slot.shape() * CELL;
    let (x, y) = (top.x + 5, top.y + 5);
    s.rect(x, y, size.x - 10, size.y - 10, bg);
    s.border(x, y, size.x - 10, size.y - 10, c);
    let pic = item_art(slot.item);
    let (w, h) = if slot.turned {
        (pic.h, pic.w)
    } else {
        (pic.w, pic.h)
    };
    let z = ((size.x - 26) / w).min((size.y - 27) / h).max(1);
    s.plate(
        &pic,
        top.x + (size.x - w * z) / 2,
        top.y + (size.y - h * z) / 2,
        z,
        slot.turned,
    );
}
fn inventory(s: &mut Sheet, g: &Game) {
    s.dim(0, 0, W, H, DEEP, 179);
    s.card(102, 73, 1236, 663);
    s.seal(179, 135, PEACH);
    s.text(SERIF, 61, 222, 104, WHITE, "Field bag");
    s.text(MONO, 21, 574, 127, FAINT, "SIDEARM");
    s.text(
        BOLD,
        21,
        683,
        127,
        if g.ammo.loaded == 0 { ROSE } else { PAPER },
        &format!(
            "{:02} LOADED  /  {:02} SPARE",
            g.ammo.loaded, g.ammo.reserve
        ),
    );
    s.right(MONO, 21, 1094, 127, FAINT, "AGENT HEALTH");
    health(s, g, 1136, 137);
    s.rect(154, 187, 1133, 1, LINE);
    s.text(BOLD, 19, 183, 211, FAINT, "CONTENTS");
    s.right(
        MONO,
        19,
        706,
        211,
        PEACH,
        &format!("{} / {}  SLOTS", g.bag.used(), COLS * ROWS),
    );
    for row in 0..ROWS {
        for col in 0..COLS {
            let p = GRID + ivec2(col, row) * CELL;
            s.rect(p.x + 2, p.y + 2, CELL - 4, CELL - 4, 0x142832);
            s.rect(p.x + CELL / 2 - 4, p.y + CELL / 2, 9, 1, LINE);
            s.rect(p.x + CELL / 2, p.y + CELL / 2 - 4, 1, 9, LINE);
        }
    }
    let selected = g.bag.selected();
    let held = g.bag.held;
    for &slot in &g.bag.slots {
        if held.is_some_and(|v| v.item == slot.item) {
            continue;
        }
        let on = selected == Some(slot);
        let (edge, bg) = if on {
            (PEACH, 0x50382f)
        } else {
            (LINE, 0x203943)
        };
        item_box(s, slot, edge, bg);
    }
    if let Some(moving) = held {
        let can_merge = moving.item.component()
            && g.bag
                .at(moving.at)
                .is_some_and(|s| s.item.component() && s.item != moving.item);
        let (edge, bg) = if can_merge || g.bag.fits(moving) {
            (CYAN, 0x1d4b4b)
        } else {
            (ROSE, 0x552d2f)
        };
        item_box(s, moving, edge, bg);
    } else {
        let origin = GRID + g.bag.cell * CELL;
        s.border(origin.x, origin.y, CELL, CELL, PEACH);
        s.rect(origin.x - 1, origin.y - 1, 16, 5, WHITE);
        s.rect(origin.x - 1, origin.y - 1, 5, 16, WHITE);
    }
    s.rect(771, 220, 1, 365, LINE);
    if let Some(slot) = selected {
        let item = slot.item;
        let category = match item {
            Item::Sidearm => "EQUIPPED",
            Item::Tonic => "RESTORATIVE",
            _ => "CASE 01   /   EVIDENCE",
        };
        s.text(
            BOLD,
            19,
            830,
            227,
            CYAN,
            if held.is_some() {
                "MOVING ITEM"
            } else {
                category
            },
        );
        s.text(SERIF, 47, 828, 265, WHITE, item.title());
        let bottom = s.wrap(MONO, 22, 830, 341, 411, 32, PAPER, item.description());
        debug_assert!(
            bottom <= game::ACTION.y as i32,
            "Description overlaps {item:?} action"
        );
        let action = if item.component() && g.pair() {
            "C    Develop film"
        } else if item.component() {
            "Find the other item"
        } else if item == Item::Tonic {
            "U    Drink tonic"
        } else if item == Item::Strip {
            "U    Use at lightbox"
        } else if g.reload > 0. {
            "Reload paused"
        } else {
            "Equipped"
        };
        let color = if item.component() && g.pair() {
            PEACH
        } else {
            PAPER
        };
        let a = game::ACTION.as_ivec2();
        s.rect(a.x, a.y, game::ACTION_W as i32, 54, color);
        s.center(
            BOLD,
            22,
            a.x + (game::ACTION_W as i32) / 2,
            a.y + 16,
            NIGHT,
            action,
        );
    } else {
        s.text(SERIF, 42, 830, 290, PAPER, "Empty space");
        s.wrap(
            MONO,
            22,
            830,
            357,
            400,
            33,
            FAINT,
            "Select an item to examine it. Drag to move or combine evidence.",
        );
    }
    let message = if g.message_left > 0. {
        g.message
    } else if held.is_some() {
        "Choose a space. Esc cancels the move."
    } else if g.pair() {
        "Drop the film on the tank, or press C to develop it."
    } else {
        "Select an item with the arrow keys or drag it with the mouse."
    };
    s.center(MONO, 21, 720, 607, CYAN, message);
    s.rect(154, 655, 1133, 1, LINE);
    s.text(
        BOLD,
        19,
        181,
        680,
        PAPER,
        "ARROWS   Select      E   Pick / place      R   Turn      U   Use",
    );
    s.right(BOLD, 19, 1258, 680, PEACH, "TAB   Close");
}

fn dialogue(s: &mut Sheet, g: &Game, t: Talk) {
    let line = g.dialogue(t);
    let blink = |period: f32| (g.panel_age + 0.54) % period < 0.124;
    let (portrait, name, role) = match line.speaker {
        Speaker::Nell => (
            crate::figures::portrait(!g.file.has(crate::case::Fact::Key), false, blink(3.95)),
            "Nell Ward",
            "SUPERINTENDENT",
        ),
        Speaker::Luz => (
            crate::cast::portrait(true, false, blink(4.52)),
            "Luz Ortega",
            "PHOTOGRAPHER   /   3A",
        ),
        Speaker::Vale => (
            crate::cast::adrian(false, blink(6.47)),
            "Adrian Vale",
            "OWNER   /   4A",
        ),
        Speaker::Agent => (
            crate::cast::portrait(false, false, blink(4.7)),
            "Your assessment",
            match t {
                Talk::Suspect | Talk::Doubt => "01   /   SUSPECT",
                Talk::Cause => "02   /   CAUSE",
                _ => "03   /   FINAL DECISION",
            },
        ),
    };
    s.dim(0, 0, W, H, DEEP, 67);
    s.card(86, 448, 1268, 318);
    s.plate(&portrait, 111, 478, 3, false);
    s.border(110, 477, 242, 263, LINE);
    s.corners(110, 477, 242, 263, PEACH);
    s.text(SERIF, 47, 379, 472, WHITE, name);
    s.right(BOLD, 19, 1267, 490, PEACH, role);
    s.rect(380, 528, 887, 1, LINE);
    let bottom = s.wrap(SERIF, 35, 380, 539, 893, 37, WHITE, line.words);
    debug_assert!(bottom <= game::OPTION_Y as i32, "{t:?} overlaps replies");
    if let Some(choices) = line.options {
        for (n, l) in choices.iter().enumerate() {
            let on = g.option == n;
            let x = 380 + n as i32 * 431;
            let y = game::OPTION_Y as i32;
            let (bg, fg) = if on { (PAPER, DEEP) } else { (CARD, PAPER) };
            s.rect(x, y, 417, 55, bg);
            if on {
                s.rect(x, y, 5, 55, PEACH);
            }
            s.text(
                BOLD,
                22,
                x + 15,
                y + 16,
                if on { 0x952d22 } else { PEACH },
                &(n + 1).to_string(),
            );
            let width = s.text(BOLD, 22, x + 45, y + 16, fg, l);
            debug_assert!(width <= 360, "{t:?} reply does not fit");
        }
    } else {
        let act = line.action;
        let w = s.key(380, 681, "E", PEACH);
        s.text(BOLD, 22, 397 + w, 685, WHITE, act);
    }
    if t == Talk::Confront {
        let total = g.ammo.total();
        let low = i32::from(total) < g.vale_health();
        let hint = if low && !g.ammo.boxes_left() {
            "No boxes left • strike up close with F"
        } else if low {
            "Ammo low • search for more or strike up close with F"
        } else {
            "R   Reload     F   Strike up close"
        };
        s.text(
            MONO,
            18,
            380,
            735,
            if low { ROSE } else { FAINT },
            &format!("{total:02} ROUNDS    {hint}"),
        );
    }
    s.right(MONO, 18, 1315, 735, FAINT, "ESC   Back");
}

fn pause(s: &mut Sheet, g: &Game) {
    s.dim(0, 0, W, H, DEEP, 201);
    s.card(339, 48, 762, 716);
    s.seal(407, 105, PEACH);
    s.text(BOLD, 21, 451, 92, PEACH, "THE AGENCY   /   CASE 01");
    s.right(MONO, 20, 1058, 93, FAINT, "00:38   /   RAIN");
    s.rect(381, 148, 678, 1, LINE);
    s.text(
        SERIF,
        64,
        381,
        165,
        WHITE,
        if g.health <= 0 {
            "Case interrupted"
        } else {
            "Case paused"
        },
    );
    s.right(
        BOLD,
        20,
        1058,
        195,
        CYAN,
        &format!("{:02} / 10 FINDINGS", g.file.count()),
    );
    let choices = [
        (
            if g.health <= 0 {
                "Retry encounter"
            } else {
                "Resume"
            },
            "E",
        ),
        (
            "Camera",
            if g.instant {
                "Instant cuts   T"
            } else {
                "Smooth moves   T"
            },
        ),
        ("Sound", if g.muted { "Muted   M" } else { "On   M" }),
        ("Effects and ambience", ""),
        ("Music", ""),
        (
            "Sound captions",
            if g.captions { "On   V" } else { "Off   V" },
        ),
        ("Restart case", ""),
        ("Quit", ""),
    ];
    for (i, (name, value)) in choices.into_iter().enumerate() {
        let y = game::PAUSE_Y + i as i32 * game::PAUSE_STEP;
        let active = g.option == i;
        let (bg, fg, ink) = if active {
            (PAPER, NIGHT, 0x8d351f)
        } else {
            (CARD, WHITE, if i == 2 && g.muted { ROSE } else { PEACH })
        };
        s.rect(381, y, 678, 47, bg);
        if active {
            s.rect(381, y, 6, 47, PEACH);
            s.diamond(405, y + 23, 5, ink);
        }
        s.text(BOLD, 23, 425, y + 12, fg, name);
        if matches!(i, 3 | 4) {
            let level = if i == 3 { g.effects } else { g.music };
            s.text(BOLD, 23, game::MIX_X - 27, y + 12, ink, "–");
            for j in 0..10 {
                let c = if j < i32::from(level) {
                    ink
                } else if active {
                    0xbfb59f
                } else {
                    LINE
                };
                s.rect(
                    game::MIX_X + j * game::MIX_STEP,
                    y + 14,
                    game::MIX_STEP - 4,
                    19,
                    c,
                );
            }
            s.right(BOLD, 22, 1035, y + 13, fg, &format!("{}%", level * 10));
        } else {
            s.right(BOLD, 21, 1035, y + 13, ink, value);
        }
    }
    s.rect(381, 693, 678, 1, LINE);
    s.text(MONO, 20, 381, 711, FAINT, "Arrows   Select / adjust");
    s.right(BOLD, 20, 1058, 711, PAPER, "E   Confirm     ESC   Back");
}

// Run the actual text layout (including its bounds checks) with the embedded
// fonts. Several leads and replies change when discoveries arrive out of order.
#[cfg(test)]
#[test]
fn case_text_fits_in_either_order_and_with_both_assessments() {
    use crate::case::{FINDINGS, Theory};
    use Talk::*;
    let mut s = Sheet {
        fonts: &mut Type::default(),
        bytes: &mut vec![0; (W * H * 4) as usize],
    };
    let mut g = Game::default();
    for (n, _) in FINDINGS.iter().enumerate() {
        g.option = n;
        forms::file(&mut s, &g);
    }
    g.option = 0;
    forms::prints(&mut s, &g);
    for t in [
        Nell, Key, Knock, Luz, Tank, Visits, Vale, Denial, Suspect, Doubt, Cause,
    ] {
        dialogue(&mut s, &g, t);
    }
    g.file.add(Fact::Roll);
    dialogue(&mut s, &g, Luz);
    for item in [Item::Sidearm, Item::Tonic, Item::Film, Item::Tank] {
        g.bag.add(item);
        g.bag.select(item);
        assert_eq!(g.bag.selected().unwrap().item, item);
        inventory(&mut s, &g);
    }
    g.bag.join();
    assert_eq!(g.bag.selected().unwrap().item, Item::Strip);
    inventory(&mut s, &g);
    g.file.theory = Theory::Human;
    dialogue(&mut s, &g, Confront);
    g.file.theory = Theory::Supernatural;
    dialogue(&mut s, &g, Confront);
    for f in FINDINGS.into_iter().rev() {
        g.file.add(f);
        g.option = f as usize;
        forms::file(&mut s, &g);
        forms::finding(&mut s, &g, f);
    }
    g.file.asked_luz = true;
    g.file.heard_knock = true;
    for f in [Fact::Key, Fact::Bath, Fact::Mirror, Fact::Founder] {
        g.option = f as usize;
        forms::file(&mut s, &g);
        forms::finding(&mut s, &g, f);
    }
    g.option = 0;
    forms::prints(&mut s, &g);
    for theory in [Theory::Human, Theory::Supernatural] {
        g.file.theory = theory;
        for questioned in [true, false] {
            g.file.challenged = questioned;
            forms::report(&mut s, &g);
        }
    }
    for t in [Luz, Tank, Visits, Denial, Confront] {
        dialogue(&mut s, &g, t);
    }
}
