//! A full case, driven only by buttons, eight-way movement and pointer input.
//! The review renderer, time-step tests and packaged game share this route.
use crate::{
    building::*,
    combat::Phase,
    game::{Game, Input, Panel},
    shot,
};
use bevy::prelude::{Vec2, vec2};

#[derive(Clone, Copy, Debug)]
enum Action {
    Go(f32, f32),
    Creep(f32, f32),
    Wait(f32),
    Press,
    Choice(usize),
    File,
    Bag,
    Develop,
    Mark(&'static str),
    Aim(f32),
    Reload,
    Record,
    Fight,
}

const RUN: &[Action] = {
    use Action::*;
    &[
        Wait(0.64),
        Mark("01-house"),
        Wait(4.18),
        Mark("02-arrival"),
        Wait(3.11),
        Mark("03-court"),
        Go(1.82, 6.72),
        Aim(0.91),
        Mark("03b-street"),
        Aim(1.18),
        Wait(0.56),
        Go(1.95, 1.81),
        Wait(0.38),
        Press,
        Wait(0.78),
        Mark("04-lobby"),
        Go(-3.33, 3.57),
        Press,
        Wait(0.24),
        Mark("05-nell"),
        Wait(4.2),
        Choice(1),
        Wait(4.1),
        Press,
        Wait(0.85),
        File,
        Wait(0.36),
        Mark("06-file"),
        Wait(2.75),
        File,
        Go(-1.43, 3.57),
        Go(0., 1.87),
        Press,
        Wait(0.5),
        Mark("07-elevator"),
        Wait(3.13),
        Choice(1),
        Wait(0.75),
        Mark("08-second"),
        Go(-3.39, 1.81),
        Press,
        Wait(1.),
        Mark("09-crime"),
        Go(-2.94, 3.77),
        Wait(0.55),
        Press,
        Wait(0.54),
        Mark("10-exam"),
        Wait(4.48),
        Press,
        Go(1.42, 3.82),
        Go(3.21, 2.72),
        Press,
        Wait(4.5),
        Press,
        Go(0., 6.32),
        Press,
        Wait(0.58),
        Go(3.29, 1.88),
        Press,
        Wait(0.58),
        Mark("11-kells"),
        Creep(-2.94, 5.47),
        Mark("11b-cartridges"),
        Press,
        Wait(0.66),
        Fight,
        Aim(0.35),
        Reload,
        Aim(0.57),
        Mark("13b-reload"),
        Aim(0.85),
        Wait(0.5),
        Go(-3.51, 2.48),
        Press,
        Wait(0.54),
        Mark("14-letter"),
        Wait(4.14),
        Press,
        Go(0., 6.32),
        Press,
        Wait(0.42),
        Go(0., 1.97),
        Press,
        Wait(0.73),
        Choice(2),
        Wait(0.68),
        Mark("15-third"),
        Go(-3.35, 1.74),
        Press,
        Wait(0.70),
        Mark("16-darkroom"),
        Go(-3.33, 3.26),
        Press,
        Wait(0.63),
        Mark("17-luz"),
        Wait(3.4),
        Choice(1),
        Wait(4.8),
        Press,
        Wait(0.64),
        Bag,
        Wait(0.69),
        Mark("18-bag"),
        Wait(1.92),
        Develop,
        Wait(0.67),
        Mark("19-negatives"),
        Wait(1.65),
        Bag,
        Go(3.02, 2.49),
        Press,
        Wait(0.76),
        Mark("20-lightbox"),
        Wait(4.2),
        Press,
        Choice(1),
        Wait(1.36),
        Choice(2),
        Wait(0.6),
        Mark("21-visitors"),
        Wait(3.15),
        Press,
        Wait(0.73),
        Mark("21b-detail"),
        Wait(2.28),
        Choice(0),
        Wait(3.51),
        Choice(1),
        Wait(0.6),
        Mark("22-print"),
        Wait(4.54),
        Press,
        Go(0., 6.32),
        Press,
        Wait(0.42),
        Go(3.41, 1.86),
        Press,
        Wait(0.80),
        Mark("23-porter"),
        Go(3.43, 2.46),
        Press,
        Wait(4.53),
        Press,
        Go(0., 6.32),
        Press,
        Wait(0.48),
        Go(0., 1.89),
        Press,
        Wait(0.96),
        Choice(4),
        Wait(0.65),
        Mark("24-laundry"),
        Fight,
        Wait(1.1),
        Go(3.77, 2.31),
        Press,
        Wait(0.43),
        Mark("26-ledger"),
        Wait(4.63),
        Press,
        Go(0., 1.87),
        Press,
        Wait(1.08),
        Choice(3),
        Wait(0.69),
        Mark("27-fourth"),
        Go(3.32, 1.89),
        Press,
        Wait(0.5),
        Mark("28-founder"),
        Wait(4.68),
        Press,
        Go(-3.33, 1.94),
        Press,
        Wait(0.74),
        Mark("29-suite"),
        Go(0., 4.82),
        Aim(0.22),
        Mark("30-transition"),
        Aim(0.74),
        Mark("31-mirror"),
        Aim(2.10),
        Record,
        Wait(0.59),
        Mark("32-test"),
        Wait(4.13),
        Press,
        Wait(0.56),
        Go(-0.1, 3.49),
        File,
        Wait(1.55),
        File,
        Press,
        Wait(0.65),
        Mark("32b-denial"),
        Wait(4.3),
        Press,
        Wait(0.61),
        Mark("33-suspect"),
        Wait(3.),
        Choice(0),
        Wait(0.66),
        Mark("34-cause"),
        Wait(3.21),
        Choice(1),
        Wait(0.66),
        Mark("35-confront"),
        Wait(4.15),
        Choice(0),
        Fight,
        Wait(0.8),
        Mark("41-ash"),
        Wait(2.17),
        Mark("42-report"),
        Wait(5.1),
    ]
};
#[derive(Default)]
pub struct Driver {
    part: usize,
    time: f32,
    since_shot: f32,
    phase: Option<Phase>,
    dodge: Vec2,
    shown: u32,
    pub frames: usize,
}
pub(crate) fn direction(g: &Game, delta: Vec2) -> Vec2 {
    let camera = Vec2::from_angle(shot::rig(g).yaw).rotate(delta);
    let step = std::f32::consts::FRAC_PI_4;
    Vec2::from_angle((camera.to_angle() / step).round() * step)
}
impl Driver {
    pub fn done(&self) -> bool {
        self.part >= RUN.len()
    }
    fn once(&mut self, bit: u32, name: &'static str) -> Option<&'static str> {
        let new = self.shown & (1 << bit) == 0;
        self.shown |= 1 << bit;
        new.then_some(name)
    }
    fn combat(&mut self, g: &Game, i: &mut Input, dt: f32) -> Option<&'static str> {
        let mut label = None;
        self.since_shot += dt;
        i.mouse = Some(shot::target(g, g.foe_position()).0 * 3.);
        if let Some(b) = g.boss {
            if self.phase != Some(b.phase) {
                self.phase = Some(b.phase);
                if b.phase == Phase::Mark {
                    let mut across = (b.target - b.start).perp().normalize_or(Vec2::X);
                    if across.dot(vec2(0., 3.9) - g.player) < 0. {
                        across = -across;
                    }
                    self.dodge = across;
                } else if b.phase == Phase::Seal {
                    let center = vec2(0., 3.94) - g.player;
                    self.dodge = if center.length() > 1. {
                        center
                    } else {
                        Vec2::X
                    };
                }
            }
            if matches!(b.phase, Phase::Mark | Phase::Seal) && (0.24..0.90).contains(&b.elapsed) {
                // Keep moving across the mark as the view pulls back.
                i.axis = direction(g, self.dodge);
                i.run = b.phase == Phase::Seal;
            }
            label = match b.phase {
                Phase::Reveal if b.fraction() > 0.24 && b.fraction() <= 0.36 => {
                    self.once(8, "35b-change")
                }
                Phase::Reveal if b.fraction() > 0.84 => self.once(0, "36-reveal"),
                Phase::Mark if b.fraction() > 0.53 => self.once(1, "37-rush"),
                Phase::Scatter if b.fraction() > 0.40 => self.once(2, "38-mist"),
                Phase::Seal if b.fraction() > 0.55 => self.once(3, "39-seal"),
                _ if g.foe.hp <= 4 => self.once(4, "40-duel"),
                _ => None,
            };
            if b.phase == Phase::Reveal && b.elapsed < 0.76 {
                i.axis = Vec2::Y;
            }
            i.aim = b.exposed() || b.phase == Phase::Reveal && b.fraction() >= 0.36;
        } else {
            i.aim = true;
            if g.scene == Scene::Vacant && self.time > 0.58 {
                label = self.once(5, "12-witness");
            }
            if g.flash > 0. && g.last_hit && g.foe.hp == 2 {
                label = if g.scene == Scene::Vacant {
                    self.once(6, "13-shot")
                } else {
                    self.once(7, "25-zombie")
                };
            }
        }
        let interval = if g.boss.is_some() { 0.58 } else { 0.51 };
        i.reload = g.reload == 0.
            && g.ammo.reserve > 0
            && (g.ammo.loaded == 0 || (!i.aim && g.ammo.loaded <= 3));
        // Let the recording show the shoulder view before each shot.
        if i.aim
            && g.aim_active()
            && g.reload == 0.
            && !i.reload
            && g.lens == 1.
            && self.time > 0.69
            && self.since_shot > interval
            && g.on_target(g.reticle)
        {
            i.click = true;
            self.since_shot = 0.;
        }
        label
    }
    pub fn next(&mut self, g: &Game, dt: f32) -> (Input, Option<&'static str>) {
        use Action::*;
        self.frames += 1;
        self.time += dt;
        let action = RUN[self.part];
        assert!(
            self.time < 50. && g.panel != Panel::Down,
            "Stuck at step {} {action:?}, scene {:?}, panel {:?}, player {:?}, foe {:?}, case {}",
            self.part,
            g.scene,
            g.panel,
            g.player,
            g.foe,
            g.file.count()
        );
        let mut i = Input::default();
        let mut label = None;
        let done = match action {
            Go(x, z) | Creep(x, z) => {
                let d = vec2(x, z) - g.player;
                if d.length() <= 0.117 {
                    true
                } else {
                    i.creep = matches!(action, Creep(..));
                    i.axis = direction(g, d);
                    false
                }
            }
            Wait(t) => self.time >= t,
            Press => {
                i.accept = true;
                true
            }
            Choice(n) => {
                i.choice = Some(n);
                true
            }
            File => {
                i.journal = true;
                true
            }
            Bag => {
                i.bag = true;
                true
            }
            Develop => {
                i.combine = true;
                true
            }
            Mark(name) => {
                label = Some(name);
                i.aim = g.aiming;
                i.creep = g.creeping;
                true
            }
            Reload => {
                i.aim = true;
                i.reload = true;
                true
            }
            Aim(t) => {
                i.aim = true;
                if g.scene == Scene::Court {
                    i.mouse = Some(shot::rig(g).project(shot::point(DOOR, 1.17, g.scene)) * 3.);
                }
                self.time >= t
            }
            Record => {
                i.aim = true;
                i.accept = true;
                true
            }
            Fight => {
                if g.foe.hp > 0 {
                    label = self.combat(g, &mut i, dt);
                    false
                } else {
                    true
                }
            }
        };
        if done {
            self.part += 1;
            self.time = 0.;
            self.since_shot = 0.;
        }
        (i, label)
    }
}
