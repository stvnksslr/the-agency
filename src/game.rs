//! The case is driven entirely by player inputs. The native app and the offscreen
//! playthrough use the same clock, collisions, dialogue transitions and inventory.
use crate::bag::{Bag, COLS, Change, Item, ROWS};
use bevy::prelude::*;

use crate::arrival::HANDOFF;
pub use crate::building::{Scene, *};
use crate::{
    case::{FINDINGS, Fact, File, Talk, Theory},
    combat::{Ammo, Boss},
};

pub const MAX_HP: i32 = 3;
pub const FOE_HP: i32 = 4;
pub const TRAIL_LEN: usize = 6;
const WET_STEPS: u8 = 12;
pub const CELL: i32 = 105;
pub const GRID: IVec2 = ivec2(182, 249);
pub const ACTION: Vec2 = vec2(830., 525.);
pub const ACTION_W: f32 = 399.;
pub const OPTION_Y: f32 = 669.;
pub const PAUSE_Y: i32 = 268;
pub const PAUSE_STEP: i32 = 51;
pub const PAUSE_ROWS: usize = 8;
pub const MIX_X: i32 = 740;
pub const MIX_STEP: i32 = 22;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Panel {
    None,
    Talk(Talk),
    Inventory,
    Pause,
    Down,
    Lift,
    Directory,
    File,
    Finding(Fact),
    Prints,
    Compare,
}
pub const LIFT_Y: i32 = 150;
pub const LIFT_STEP: i32 = 105;
pub const FILE_Y: f32 = 204.;
pub const FRAMES_X: f32 = 154.;
pub const FRAMES_Y: f32 = 544.;
pub const PHOTO_X: [i32; 2] = [157, 741];
pub const PHOTO_Y: i32 = 193;
// Coordinates on the enlarged prints, shared by the focus brackets and
// pointer picking. Each print is 180 x 96 at three times magnification.
pub const DETAILS: [(i32, i32, i32, i32); 3] =
    [(19, 35, 170, 251), (203, 20, 169, 189), (378, 99, 153, 120)];
pub const DETAIL_Y: i32 = 608;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cue {
    Thunder,
    Motor,
    Unlatch,
    CarDoor,
    Radio,
    Advance,
    Develop,
    Pin,
    Select,
    Back,
    Cloth,
    Call,
    Claw,
    Windup,
    Mark,
    Seal,
    Burst,
    Scatter,
    Deflect,
    Record,
    Drop,
    Door,
    Knock,
    Step,
    Splash,
    Paper,
    Tap,
    Wrong,
    Open,
    Glass,
    Growl,
    Stir,
    Ammo,
    Reload,
    Dry,
    Strike,
    Fire,
    Hit,
    Hurt,
    Ash,
    Brooch,
    Lift,
    Shutter,
    Reveal,
    Rush,
    Ward,
    Bell,
    Lost,
    Heal,
}

#[derive(Default, Debug, Clone)]
pub struct Input {
    pub axis: Vec2,
    pub step: IVec2,
    pub run: bool,
    pub creep: bool,
    pub accept: bool,
    pub back: bool,
    pub bag: bool,
    pub journal: bool,
    pub space: bool,
    pub use_item: bool,
    pub combine: bool,
    pub turn: bool,
    pub reload: bool,
    pub strike: bool,
    pub toggle_view: bool,
    pub aim: bool,
    pub look: Vec2,
    pub choice: Option<usize>,
    pub click: bool,
    pub released: bool,
    pub secondary: bool,
    pub moved: bool,
    pub mouse: Option<Vec2>,
    pub mute: bool,
    pub reduced: bool,
    pub captions: bool,
    pub pause: bool,
}

impl Input {
    pub fn confirm(&self) -> bool {
        self.accept || self.space || self.click
    }
    pub fn inside(&self, origin: Vec2, size: Vec2) -> bool {
        self.mouse
            .is_some_and(|p| p.cmpge(origin).all() && p.cmplt(origin + size).all())
    }
    fn bag_button(&self) -> bool {
        self.inside(vec2(1278., 29.), vec2(127., 63.))
    }
    fn file_button(&self) -> bool {
        self.inside(vec2(1120., 29.), vec2(149., 63.))
    }
    pub fn lift_hit(&self) -> Option<usize> {
        self.room_hit()
            .map(|scene| 4 - scene.level() as usize)
            .or_else(|| {
                (0..5).find(|i| {
                    self.inside(
                        vec2(1013., (LIFT_Y + *i as i32 * LIFT_STEP + 3) as f32),
                        vec2(387., 98.),
                    )
                })
            })
    }
    fn room_hit(&self) -> Option<Scene> {
        INTERIORS.into_iter().find(|&room| {
            let p = crate::shot::map_center(room);
            self.inside(p - vec2(143., 52.5), vec2(286., 105.))
        })
    }
    pub fn file_hit(&self) -> Option<usize> {
        (0..FINDINGS.len())
            .find(|i| self.inside(vec2(133., FILE_Y + *i as f32 * 47.), vec2(490., 43.)))
    }
    pub fn frame_hit(&self) -> Option<usize> {
        (0..4).find(|i| {
            self.inside(
                vec2(FRAMES_X + *i as f32 * 284., FRAMES_Y),
                vec2(274., 122.),
            )
        })
    }
    fn detail_hit(&self) -> Option<usize> {
        DETAILS.iter().enumerate().position(|(n, &(x, y, w, h))| {
            self.inside(
                vec2((157 + n as i32 * 380) as f32, DETAIL_Y as f32),
                vec2(365., 58.),
            ) || PHOTO_X.iter().any(|&left| {
                self.inside(
                    vec2((left + x) as f32, (PHOTO_Y + y) as f32),
                    vec2(w as f32, h as f32),
                )
            })
        })
    }
    fn menu_button(&self) -> bool {
        self.inside(vec2(1258., 718.), vec2(147., 57.))
    }
    pub fn grid_cell(&self) -> Option<IVec2> {
        self.mouse
            .map(|p| ((p - GRID.as_vec2()) / CELL as f32).floor().as_ivec2())
            .filter(|q| q.cmpge(IVec2::ZERO).all() && q.cmplt(ivec2(COLS, ROWS)).all())
    }
    pub fn option_hit(&self) -> Option<usize> {
        (0..2).find(|i| self.inside(vec2(380. + *i as f32 * 431., OPTION_Y), vec2(417., 55.)))
    }
    pub fn pause_hit(&self) -> Option<usize> {
        (0..PAUSE_ROWS).find(|i| {
            self.inside(
                vec2(381., (PAUSE_Y + *i as i32 * PAUSE_STEP) as f32),
                vec2(678., 47.),
            )
        })
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Foe {
    pub pos: Vec2,
    pub hp: i32,
    pub alert: bool,
    pub noise: f32,
    pub dissolve: f32,
    pub hit: f32,
    pub windup: f32,
    pub step: f32,
    pub swing: f32,
}
impl Default for Foe {
    fn default() -> Self {
        Self {
            pos: Vec2::ZERO,
            hp: 0,
            alert: false,
            noise: 0.,
            dissolve: 0.,
            hit: 0.,
            windup: 0.,
            step: 0.,
            swing: 0.,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Footfall {
    pub at: Vec2,
    pub heading: Vec2,
    pub time: f32,
    pub wet: f32,
}

#[derive(Resource, Clone)]
pub struct Game {
    pub scene: Scene,
    pub panel: Panel,
    pub age: f32,
    pub clock: f32,
    pub player: Vec2,
    pub facing: Vec2,
    pub motion: Vec2,
    pub walking: bool,
    pub running: bool,
    pub creeping: bool,
    pub stride: f32,
    pub trail: [Option<Footfall>; TRAIL_LEN],
    damp_steps: u8,
    pub health: i32,
    pub file: File,
    pub(crate) reading_file: bool,
    pub pinned: Option<usize>,
    pub undead_hp: [i32; 2],
    knocked: bool,
    pub boss: Option<Boss>,
    tonic_checkpoint: bool,
    ammo_checkpoint: Ammo,
    pub option: usize,
    pub bag: Bag,
    pub foe: Foe,
    pub ammo: Ammo,
    pub ammo_hint: f32,
    pub reload: f32,
    pub strike: f32,
    pub shots: usize,
    pub retries: usize,
    pub shock: f32,
    pub flash: f32,
    pub cooldown: f32,
    pub last_hit: bool,
    pub reticle: Vec2,
    pub impact: Vec2,
    pub aiming: bool,
    pub latched: bool,
    pub aim_height: f32,
    pub aim_range: f32,
    pub turn_lean: f32,
    pub lens: f32,
    pub pan: f32,
    pub fade: f32,
    pub message: &'static str,
    pub message_left: f32,
    pub sound: Vec<Cue>,
    pub muted: bool,
    pub music: u8,
    pub effects: u8,
    pub captions: bool,
    pub caption: &'static str,
    pub caption_time: f32,
    animation_caption: Option<(&'static str, f32)>,
    pub panel_age: f32,
    pub instant: bool,
    pub quit: bool,
    pub hint_timer: f32,
    drag_origin: Option<IVec2>,
    pressed_at: Option<Vec2>,
}

impl Default for Game {
    fn default() -> Self {
        Self {
            scene: Scene::Arrival,
            panel: Panel::None,
            age: 0.,
            clock: 0.,
            player: EXIT,
            facing: Vec2::NEG_Y,
            motion: Vec2::ZERO,
            walking: false,
            running: false,
            creeping: false,
            stride: 0.,
            trail: [None; TRAIL_LEN],
            damp_steps: WET_STEPS,
            health: MAX_HP,
            file: File::default(),
            reading_file: false,
            pinned: None,
            undead_hp: [FOE_HP; 2],
            knocked: false,
            boss: None,
            tonic_checkpoint: true,
            ammo_checkpoint: Ammo::default(),
            option: 0,
            bag: Bag::default(),
            foe: Foe::default(),
            ammo: Ammo::default(),
            ammo_hint: 0.,
            reload: 0.,
            strike: 0.,
            shots: 0,
            retries: 0,
            shock: 0.,
            flash: 0.,
            cooldown: 0.,
            last_hit: false,
            reticle: vec2(240., 135.),
            impact: Vec2::ZERO,
            aiming: false,
            latched: false,
            aim_height: 0.,
            aim_range: 3.15,
            turn_lean: 0.,
            lens: 0.,
            pan: 0.,
            fade: 0.,
            message: "",
            message_left: 0.,
            sound: vec![],
            muted: false,
            music: 8,
            effects: 8,
            captions: false,
            caption: "",
            caption_time: 0.,
            animation_caption: None,
            panel_age: 0.,
            instant: false,
            quit: false,
            hint_timer: 0.,
            drag_origin: None,
            pressed_at: None,
        }
    }
}

impl Game {
    pub fn outdoor(&self) -> bool {
        self.scene.outside()
    }
    pub fn map_open(&self) -> bool {
        matches!(self.panel, Panel::Lift | Panel::Directory)
    }
    pub fn field(&self) -> bool {
        !matches!(self.scene, Scene::Arrival | Scene::Report)
    }
    pub fn armed(&self) -> bool {
        self.field() && !self.won() && self.bag.has(Item::Sidearm)
    }
    // The camera can still be over the shoulder after aim is released.
    pub fn aim_active(&self) -> bool {
        self.aiming && self.armed() && self.panel == Panel::None
    }

    pub fn won(&self) -> bool {
        self.boss.is_some() && self.foe.hp == 0
    }
    pub fn spots(&self) -> impl Iterator<Item = Spot> + '_ {
        self.scene
            .spots()
            .iter()
            .copied()
            .filter(|spot| match spot {
                Spot::Ammo(cache) => !self.ammo.taken(*cache),
                _ => self.boss.is_none(),
            })
    }
    pub fn nearby(&self) -> Option<Spot> {
        self.spots()
            .filter(|spot| spot.at().distance(self.player) < spot.reach())
            .min_by(|a, b| {
                a.at()
                    .distance_squared(self.player)
                    .total_cmp(&b.at().distance_squared(self.player))
            })
    }
    pub fn note(&mut self, text: &'static str) {
        self.message = text;
        self.message_left = 2.8;
    }
    fn to(&mut self, scene: Scene) {
        self.scene = scene;
        self.panel = Panel::None;
        self.age = 0.;
        self.message_left = 0.;
        self.walking = false;
        self.option = 0;
    }
    fn restart(&mut self) {
        let (muted, instant) = (self.muted, self.instant);
        let (effects, music, captions) = (self.effects, self.music, self.captions);
        *self = Self::default();
        self.muted = muted;
        self.effects = effects;
        self.music = music;
        self.captions = captions;
        self.instant = instant;
    }
    fn reset_field(&mut self) {
        self.foe = Foe::default();
        if let Some((index, pos)) = self.scene.zombie() {
            self.foe = Foe {
                hp: self.undead_hp[index],
                pos,
                ..default()
            };
        }
        // A held aim keeps both its azimuth and any partial lens travel.
        if !self.aiming {
            self.pan = 0.;
            self.lens = 0.;
            self.latched = false;
            self.aim_height = 0.;
        }
        self.turn_lean = 0.;
        self.walking = false;
        self.running = false;
        self.creeping = false;
        self.stride = 0.;
        self.trail.fill(None);
        if self.outdoor() {
            self.damp_steps = WET_STEPS;
        }
        self.motion = Vec2::ZERO;
        self.shock = 0.;
        self.cooldown = 0.;
        self.strike = 0.;
        self.flash = 0.;
        self.last_hit = false;
        self.message_left = 0.;
        self.checkpoint();
    }
    pub(crate) fn checkpoint(&mut self) {
        self.tonic_checkpoint = self.bag.has(Item::Tonic);
        self.ammo_checkpoint = self.ammo;
    }
    fn enter(&mut self, scene: Scene) {
        use crate::building::Scene::*;
        let old = self.scene;
        if let Some((index, _)) = old.zombie() {
            self.undead_hp[index] = self.foe.hp;
        }
        self.to(scene);
        self.player = match (old, scene) {
            (_, Court) => DOOR + vec2(0., 1.13),
            (Court, Lobby) => ENTRY,
            (Vacant | Porter, _) => B + vec2(0., 1.55),
            (Crime | Studio | Suite, _) => A + vec2(0., 1.55),
            _ if scene == scene.landing() => LIFT + vec2(0., 1.62),
            _ => ENTRY,
        };
        if !self.aiming {
            self.facing = if self.player.y < 3. {
                Vec2::Y
            } else {
                Vec2::NEG_Y
            };
        }
        self.reset_field();
        let lift = old == old.landing() && scene == scene.landing();
        self.fade = if lift { 0.43 } else { 0.32 };
        self.hint_timer = 4.5;
        self.sound.push(if lift { Cue::Lift } else { Cue::Door });
    }
    fn retry(&mut self) {
        self.retries += 1;
        self.panel = Panel::None;
        self.health = MAX_HP;
        self.ammo = self.ammo_checkpoint;
        self.reload = 0.;
        self.aiming = false;
        self.age = 0.;
        if self.tonic_checkpoint {
            self.bag.add(Item::Tonic);
        }
        self.player = if self.scene == Scene::Basement {
            LIFT + vec2(0., 1.62)
        } else {
            ENTRY
        };
        self.facing = if self.scene == Scene::Basement {
            Vec2::Y
        } else {
            Vec2::NEG_Y
        };
        self.reset_field();
        if self.boss.is_some() {
            self.begin_boss();
        }
        self.fade = 0.32;
    }
    fn arrive(&mut self) {
        self.to(Scene::Court);
        self.sound.push(Cue::Radio);
        self.player = EXIT;
        self.reset_field();
        self.hint_timer = 7.;
        self.facing = (DOOR - EXIT).normalize();
    }
    fn talk(&mut self, t: Talk) {
        self.panel = Panel::Talk(t);
        self.sound.push(Cue::Tap);
        self.message_left = 0.;
        self.option = 0;
    }
    fn finding(&mut self, f: Fact) {
        let new = self.file.add(f);
        self.reading_file = self.panel == Panel::File;
        self.panel = Panel::Finding(f);
        self.option = f as usize;
        self.message_left = 0.;
        self.sound.push(if new { Cue::Record } else { Cue::Paper });
    }
    fn open_file(&mut self) {
        self.panel = Panel::File;
        self.message_left = 0.;
        let target = self.lead();
        self.option = self
            .file
            .tracking
            .map(|f| f as usize)
            .or_else(|| {
                FINDINGS
                    .iter()
                    .position(|f| !self.file.has(*f) && f.entry().spot == target.1)
            })
            .or_else(|| FINDINGS.iter().position(|f| !self.file.has(*f)))
            .unwrap_or(0);
        self.sound.push(Cue::Paper);
    }
    fn interact(&mut self) {
        use Spot::*;
        if self.can_test_glass() && !self.file.has(Fact::Mirror) {
            self.sound.push(Cue::Glass);
            self.finding(Fact::Mirror);
            return;
        }
        let Some(spot) = self.visible_spot() else {
            if self.boss.is_some() {
                return;
            }
            if self.scene == Scene::Suite && self.aiming && !self.file.has(Fact::Mirror) {
                self.note("Face the glass from the rug. Frame Vale and the lamp.");
            } else if self.nearby().is_some() {
                self.note("Turn toward what you want to examine.");
            } else {
                self.note("Move closer. Press J to review the case.");
            }
            return;
        };
        if let Some(room) = self.scene.destination(spot) {
            self.enter(room);
            return;
        }
        if !self.aiming {
            self.facing = (spot.at() - self.player).normalize_or(self.facing);
        }
        match spot {
            Lift | Directory => {
                self.panel = if spot == Lift {
                    Panel::Lift
                } else {
                    Panel::Directory
                };
                let floor = self.scene.level();
                let next = self.lead().0.level();
                self.option = 4 - if next == floor && floor < 4 && spot == Lift {
                    floor + 1
                } else {
                    next
                } as usize;
                self.sound
                    .push(if spot == Lift { Cue::Call } else { Cue::Paper });
            }
            Car => {
                self.sound.push(Cue::Radio);
                self.note("Dispatch • Mara Reed, 2A. Meet Nell Ward in the lobby.");
            }
            Superintendent => self.talk(Talk::Nell),
            Exam => self.finding(Fact::Death),
            Camera => {
                if !self.file.has(Fact::Roll) {
                    self.bag.add(Item::Film);
                    self.sound.push(Cue::Shutter);
                }
                self.finding(Fact::Roll);
            }
            Letter => self.finding(Fact::Letter),
            Witness => self.talk(Talk::Luz),
            Lightbox if self.bag.has(Item::Strip) => self.open_prints(),
            Lightbox if self.pair() => self.open_inventory(),
            Lightbox if !self.file.has(Fact::Roll) => {
                self.note("I need the film from the camera in 2A.")
            }
            Lightbox => self.note("Ask Luz for a developing tank."),
            Timecard => self.finding(Fact::Alibi),
            Portrait => self.finding(Fact::Founder),
            Vale => self.talk(if self.file.ready() {
                if self.file.heard_denial {
                    Talk::Suspect
                } else {
                    Talk::Denial
                }
            } else {
                Talk::Vale
            }),
            Ledger => self.finding(Fact::Ledger),
            Ammo(cache) => {
                self.ammo.take(cache);
                self.ammo_hint = 3.;
                self.sound.push(Cue::Ammo);
                self.note("Found 5 rounds for the sidearm.");
            }
            Door | RoomA | RoomB | Exit => unreachable!("A door must have a destination"),
        }
    }
    fn conversation(&mut self, t: Talk, i: &Input) {
        if i.back || i.click && i.inside(vec2(1140., 725.), vec2(195., 37.)) {
            self.panel = Panel::None;
            return;
        }
        if self.dialogue(t).options.is_some() {
            if i.step != IVec2::ZERO {
                self.option = 1 - self.option;
                self.sound.push(Cue::Tap);
            }
            if (i.moved || i.click)
                && let Some(n) = i.option_hit()
            {
                self.option = n;
            }
            let key = i.choice.filter(|n| *n < 2);
            if let Some(n) = key {
                self.option = n;
            }
            if !(i.accept || i.space || key.is_some() || i.click && i.option_hit().is_some()) {
                return;
            }
        } else if !i.confirm() {
            return;
        }
        use Talk::*;
        let first = self.option == 0;
        self.panel = Panel::None;
        match t {
            Nell => self.talk(if first { Key } else { Knock }),
            Key | Knock => {
                self.file.heard_knock |= t == Knock;
                self.file.add(Fact::Key);
                self.sound.push(Cue::Record);
                self.note("Statement logged. Press J to review the case.");
            }
            Luz => self.talk(if first { Tank } else { Visits }),
            Tank | Visits => {
                self.file.asked_luz |= t == Visits;
                if self.file.add(Fact::Bath) {
                    self.bag.add(Item::Tank);
                    self.sound.push(Cue::Open);
                }
                self.note(if self.pair() {
                    "Open the bag and press C to develop Mara’s film."
                } else if self.bag.has(Item::Strip) {
                    "The negatives are ready for the lightbox."
                } else {
                    "Find Mara’s camera in 2A."
                });
            }
            Vale if first => self.talk(Denial),
            Denial => {
                self.file.heard_denial = true;
                if self.file.ready() {
                    self.talk(Suspect);
                }
            }
            Suspect if first => self.talk(Cause),
            Suspect => {
                self.file.challenged = true;
                self.talk(Doubt);
            }
            Doubt => self.talk(Suspect),
            Cause => {
                self.file.theory = if first {
                    Theory::Human
                } else {
                    Theory::Supernatural
                };
                self.talk(Confront);
            }
            Confront if first && self.file.ready() && self.scene == Scene::Suite => {
                self.begin_boss()
            }
            _ => {}
        }
    }
    fn elevator(&mut self, i: &Input) {
        if i.back || i.click && i.inside(vec2(1232., 54.), vec2(179., 63.)) {
            self.panel = Panel::None;
            return;
        }
        self.option = (self.option as i32 + i.step.y).rem_euclid(5) as usize;
        if (i.moved || i.click)
            && let Some(row) = i.lift_hit()
        {
            self.option = row;
        }
        if let Some(n) = i.choice {
            self.option = if n == 4 { 4 } else { 3 - n };
        }
        if i.accept || i.space || i.choice.is_some() || i.click && i.lift_hit().is_some() {
            let to = FLOORS[self.option];
            if self.panel == Panel::Directory {
                let room = i.click.then(|| i.room_hit()).flatten();
                // The lobby directory lets you look up a room in the file
                // without calling the car. Prefer unfinished business.
                let first = FINDINGS
                    .into_iter()
                    .filter(|f| f.entry().room.level() == to.level())
                    .min_by_key(|f| (room.is_some_and(|r| f.entry().room != r), self.file.has(*f)));
                self.open_file();
                if let Some(fact) = first {
                    self.option = fact as usize;
                }
            } else if self.scene == to {
                self.panel = Panel::None;
            } else {
                self.enter(to);
            }
        }
    }
    fn journal(&mut self, i: &Input) {
        if i.journal || i.back || i.click && i.inside(vec2(1164., 95.), vec2(153., 62.)) {
            self.panel = Panel::None;
            return;
        }
        let before = self.option;
        self.option =
            (self.option as i32 + i.step.y + i.step.x).rem_euclid(FINDINGS.len() as i32) as usize;
        if i.click
            && let Some(row) = i.file_hit()
        {
            self.option = row;
        }
        if self.option != before {
            self.sound.push(Cue::Tap);
        }
        if i.accept || i.space || i.click && i.inside(vec2(684., 617.), vec2(526., 56.)) {
            let f = FINDINGS[self.option];
            if self.file.has(f) {
                self.finding(f);
            } else if self.boss.is_none() {
                self.file.tracking = if self.file.tracking == Some(f) {
                    None
                } else {
                    Some(f)
                };
                self.panel = Panel::None;
                self.sound.push(Cue::Paper);
            }
        }
    }
    fn open_prints(&mut self) {
        self.panel = Panel::Prints;
        self.option = 0;
        self.pinned = None;
        self.message_left = 0.;
        self.sound.push(Cue::Advance);
    }
    fn prints(&mut self, i: &Input) {
        if i.back || i.click && i.inside(vec2(1164., 89.), vec2(150., 62.)) {
            self.panel = Panel::None;
            self.message_left = 0.;
            return;
        }
        let before = self.option;
        self.option = (self.option as i32 + i.step.x + i.step.y).rem_euclid(4) as usize;
        if let Some(n) = i.choice.filter(|n| *n < 4) {
            self.option = n;
        }
        if i.click
            && let Some(n) = i.frame_hit()
        {
            self.option = n;
        }
        if before != self.option {
            self.sound.push(Cue::Tap);
        }
        if i.accept
            || i.space
            || i.click && (i.frame_hit().is_some() || i.inside(vec2(939., 677.), vec2(331., 53.)))
        {
            let n = self.option;
            match self.pinned {
                None => {
                    self.pinned = Some(n);
                    self.message_left = 0.;
                    self.sound.push(Cue::Pin);
                }
                Some(k) if n == k => {
                    self.sound.push(Cue::Back);
                    self.pinned = None;
                    self.message_left = 0.;
                }
                Some(k) if matches!((n, k), (0, 2) | (2, 0)) => {
                    // Always lay them out in time order, even if the second
                    // visitor was the first frame pinned.
                    self.panel = Panel::Compare;
                    self.option = 0;
                    self.pinned = None;
                    self.message_left = 0.;
                    self.sound.push(Cue::Advance);
                }
                Some(_) => {
                    self.pinned = None;
                    self.sound.push(Cue::Wrong);
                    self.note("One frame is empty. Pin the two visitors.");
                }
            }
        }
    }
    fn compare(&mut self, i: &Input) {
        if i.back || i.click && i.inside(vec2(1164., 89.), vec2(150., 62.)) {
            self.panel = Panel::None;
            self.message_left = 0.;
            return;
        }
        let before = self.option;
        self.option = (self.option as i32 + i.step.x + i.step.y).rem_euclid(3) as usize;
        let hit = i.detail_hit();
        if (i.moved || i.click)
            && let Some(n) = hit
        {
            self.option = n;
        }
        let key = i.choice.filter(|n| *n < 3);
        if let Some(n) = key {
            self.option = n;
        }
        if i.accept || i.space || key.is_some() || i.click && hit.is_some() {
            if self.option == 1 {
                self.sound.push(Cue::Glass);
                self.finding(Fact::Prints);
            } else {
                self.sound.push(Cue::Paper);
                self.note(if self.option == 0 {
                    "A silver moth on his coat. It could help identify him. What else?"
                } else {
                    "The same lamp burns in both frames. Even its reflection is clear."
                });
                self.message_left = 5.;
            }
        } else if before != self.option {
            self.sound.push(Cue::Tap);
        }
    }
    fn open_inventory(&mut self) {
        self.panel = Panel::Inventory;
        self.bag.cancel();
        if self.pair() {
            self.bag.select(Item::Film);
        }
        if self.bag.has(Item::Strip) {
            self.bag.select(Item::Strip);
        }
        if self.foe.alert && self.health < MAX_HP {
            self.bag.select(Item::Tonic);
        }
        self.drag_origin = None;
        self.pressed_at = None;
        self.message_left = 0.;
        self.sound.push(Cue::Open);
    }
    fn change(&mut self, result: Change) {
        match result {
            Change::Combined => {
                self.sound.push(Cue::Develop);
                self.note("Film developed. Inspect it on the 3A lightbox.");
            }
            Change::Blocked => {
                self.sound.push(Cue::Wrong);
                self.note("No room there. Move the item or cancel.");
            }
            Change::Nothing => {}
            Change::Placed | Change::Picked => {
                self.sound.push(Cue::Drop);
                self.message_left = 0.;
            }
        }
    }
    fn use_selected(&mut self) {
        match self.bag.selected().map(|s| s.item) {
            Some(Item::Film | Item::Tank) if self.pair() => {
                let result = self.bag.join();
                self.change(result);
            }
            Some(Item::Film | Item::Tank) => self.note("Find the film in 2A and the tank in 3A."),
            Some(Item::Tonic) if self.health < MAX_HP => {
                self.bag.remove(Item::Tonic);
                self.health = (self.health + 2).min(MAX_HP);
                self.sound.push(Cue::Heal);
                self.note("Health restored.");
            }
            Some(Item::Tonic) => self.note("You’re already at full health."),
            Some(Item::Sidearm) => self.note("Equipped. Close the bag and press R to reload."),
            Some(Item::Strip) if self.nearby() == Some(Spot::Lightbox) => {
                self.bag.cancel();
                self.panel = Panel::None;
                self.interact();
            }
            Some(Item::Strip) => self.note("Take the negatives to the lightbox in 3A."),
            None => self.note("Select an item first."),
        }
    }
    fn inventory(&mut self, i: &Input) {
        if i.bag || i.back && self.bag.held.is_none() {
            self.panel = Panel::None;
            self.bag.cancel();
            self.drag_origin = None;
            self.pressed_at = None;
            self.message_left = 0.;
            self.sound.push(Cue::Tap);
            return;
        }
        if i.back || i.secondary {
            self.bag.cancel();
            self.drag_origin = None;
            self.pressed_at = None;
            self.message_left = 0.;
            return;
        }
        if i.step != IVec2::ZERO {
            self.bag.point(self.bag.cell + i.step);
            self.sound.push(Cue::Tap);
        }
        if i.combine {
            if self.pair() {
                let result = self.bag.join();
                self.change(result);
            } else {
                self.note("You need film from 2A and a tank from 3A.");
            }
            self.drag_origin = None;
            return;
        }
        if i.use_item || i.click && i.inside(ACTION, vec2(ACTION_W, 54.)) {
            self.use_selected();
            return;
        }
        if i.turn {
            self.bag.rotate();
            self.sound.push(Cue::Tap);
        }
        let cell = i.grid_cell();
        if self.bag.held.is_some()
            && (i.moved || i.released || i.click)
            && let Some(c) = cell
        {
            let grab = self.drag_origin.unwrap_or(IVec2::ZERO);
            self.bag.point(c - grab);
        }
        if i.click
            && let Some(c) = cell
        {
            if self.bag.held.is_none() {
                self.bag.point(c);
                if let Some(slot) = self.bag.at(c) {
                    self.drag_origin = Some(c - slot.at);
                    self.pressed_at = i.mouse;
                }
            } else {
                self.drag_origin = None;
                self.pressed_at = None;
            }
            let r = self.bag.toggle();
            self.change(r);
        }
        if i.released
            && let Some(start) = self.pressed_at.take()
        {
            if i.mouse.is_none_or(|p| p.distance(start) > 7.) && self.bag.held.is_some() {
                if cell.is_some() {
                    let result = self.bag.toggle();
                    self.change(result);
                    if result == Change::Blocked {
                        self.bag.cancel();
                    }
                } else {
                    self.bag.cancel();
                }
            }
            self.drag_origin = None;
        }
        if i.accept || i.space {
            let r = self.bag.toggle();
            self.change(r);
        }
    }
    fn pause_menu(&mut self, i: &Input) {
        if i.back {
            self.panel = if self.health <= 0 {
                Panel::Down
            } else {
                Panel::None
            };
            return;
        }
        let delta = i.step.y;
        self.option = (self.option as i32 + delta).rem_euclid(PAUSE_ROWS as i32) as usize;
        if (i.moved || i.click)
            && let Some(n) = i.pause_hit()
        {
            self.option = n;
        }
        let confirm = i.accept || i.space || i.click && i.pause_hit().is_some();
        if matches!(self.option, 3 | 4) && (confirm || i.step.x != 0) {
            let level = if self.option == 3 {
                &mut self.effects
            } else {
                &mut self.music
            };
            *level = if let Some(x) = i
                .mouse
                .map(|p| p.x as i32)
                .filter(|x| i.click && *x >= MIX_X - 39)
            {
                ((x - MIX_X).div_euclid(MIX_STEP) + 1).clamp(0, 10) as u8
            } else if i.step.x != 0 {
                (i32::from(*level) + i.step.x).clamp(0, 10) as u8
            } else {
                (*level + 1) % 11
            };
            self.sound.push(Cue::Tap);
        } else if confirm || i.step.x != 0 && matches!(self.option, 1 | 2 | 5) {
            match self.option {
                0 if self.health <= 0 => self.retry(),
                0 => self.panel = Panel::None,
                1 => self.instant = !self.instant,
                2 => self.muted = !self.muted,
                5 => self.captions = !self.captions,
                6 => self.restart(),
                _ => self.quit = true,
            }
            if self.panel == Panel::Pause {
                self.sound.push(Cue::Select);
            }
        }
    }
    fn walk(&mut self, i: &Input, dt: f32) {
        let view = crate::shot::rig(self);
        let dir = Vec2::from_angle(-view.yaw).rotate(i.axis.normalize_or_zero());
        self.creeping = i.creep;
        let speed = if self.creeping {
            1.52
        } else if self.aiming {
            2.32
        } else if i.run {
            4.85
        } else {
            3.04
        };
        let previous = self.player;
        let delta = dir * dt * speed;
        for step in [Vec2::X * delta.x, Vec2::Y * delta.y] {
            let p = self.player + step;
            if self.passable(p)
                && self.clear_path(self.player, p)
                && (self.foe.hp == 0
                    || self.phased()
                    || p.distance(self.foe.pos) >= 0.59
                    || p.distance(self.foe.pos) > self.player.distance(self.foe.pos))
            {
                self.player = p;
            }
        }
        let travel = self.player.distance(previous);
        self.walking = travel > 0.00001;
        self.running = self.walking && i.run && !self.aiming && !self.creeping;
        self.motion = (self.player - previous).normalize_or_zero();
        if self.walking {
            // A single warning from the boarded flat, before the door prompt.
            if self.scene == Scene::Second
                && !self.knocked
                && self.undead_hp[0] > 0
                && self.player.distance(B) < 3.25
            {
                self.knocked = true;
                self.sound.push(Cue::Knock);
            }
            if !self.aiming && self.flash == 0. && self.strike == 0. {
                self.facing = self.motion;
            }
            let old = self.stride;
            // The sole comes down on the extremes of the eight poses.
            // Running lengthens the step, aiming shortens it.
            self.stride += travel
                * if self.running {
                    0.97
                } else if self.aiming || self.creeping {
                    1.38
                } else {
                    1.16
                };
            let plant = (old - 0.5).floor() + 1.5;
            if self.stride >= plant {
                self.sound.push(if self.outdoor() {
                    Cue::Splash
                } else {
                    Cue::Step
                });
                // Interpolate to foot contact rather than the end of the
                // simulation tick. Once planted the mark stays in the level.
                let t = (plant - old) / (self.stride - old);
                let foot = if (plant as u32).is_multiple_of(2) {
                    1.
                } else {
                    -1.
                };
                let base = previous.lerp(self.player, t);
                let at = base + self.motion * 0.18 + self.motion.perp() * (foot * 0.12);
                // Crossing a threshold resets the stride animation. Only
                // walking back into the rain soaks the soles again.
                let wet = if self.outdoor() {
                    1.
                } else {
                    let damp = (f32::from(self.damp_steps) - 0.5) / f32::from(WET_STEPS);
                    self.damp_steps = self.damp_steps.saturating_sub(1);
                    damp
                };
                if wet > 0. {
                    self.trail.rotate_right(1);
                    self.trail[0] = Some(Footfall {
                        at: if self.passable(at) { at } else { base },
                        heading: self.motion,
                        time: self.clock - (1. - t) * dt,
                        wet,
                    });
                }
            }
        }
    }

    fn field_tick(&mut self, i: &Input, dt: f32) {
        if self.won() {
            let elapsed = self.foe.dissolve;
            self.foe.dissolve += dt;
            if elapsed < crate::effects::LANDING && self.foe.dissolve >= crate::effects::LANDING {
                self.sound.push(Cue::Brooch);
            }
            self.foe.hit = (self.foe.hit - dt).max(0.);
            self.lens = (self.lens - self.camera_step(dt)).max(0.);
            if let Some(b) = &mut self.boss {
                b.elapsed = self.foe.dissolve;
            }
            if self.foe.dissolve >= crate::combat::ASH_TIME {
                self.to(Scene::Report);
                self.sound.push(Cue::Bell);
            }
            return;
        }
        self.update_view(i, dt);
        self.walk(i, dt);
        self.update_combat(i, dt);
        if i.accept && self.panel == Panel::None {
            self.interact();
        }
    }

    pub fn sound_caption(&self) -> Option<&'static str> {
        if self.panel == Panel::None
            && let Some((words, until)) = self.animation_caption
            && self.clock < until
        {
            return Some(words);
        }
        (self.caption_time > 0.).then_some(self.caption)
    }

    pub fn tick(&mut self, raw: &Input, dt: f32) {
        // Actor controls must respond on this frame. Handle presentation
        // after the transition, including early returns from modal inputs.
        let caption_change = self.captions;
        let old = (self.panel, self.option, self.aiming, self.scene);
        self.advance(raw, dt);
        self.panel_age = if self.panel == old.0 {
            self.panel_age + dt
        } else {
            0.
        };
        if self.sound.is_empty() {
            if self.panel != old.0 {
                self.sound.push(if self.panel == Panel::None {
                    Cue::Back
                } else {
                    Cue::Select
                });
            } else if self.panel != Panel::None && self.option != old.1 {
                self.sound.push(Cue::Tap);
            } else if self.field() && old.2 != self.aiming && self.panel == Panel::None {
                self.sound.push(Cue::Cloth);
            } else if raw.reduced || raw.mute || raw.captions {
                self.sound.push(Cue::Select);
            }
        }
        if self.panel == Panel::None || self.panel == old.0 && self.panel != Panel::Pause {
            self.caption_time = (self.caption_time - dt).max(0.);
        }
        let interrupted = self.boss.is_none() && self.sound.contains(&Cue::Hit);
        if old.3 != self.scene || self.health <= 0 || interrupted {
            self.animation_caption = None;
        }
        if old.3 != self.scene || self.captions != caption_change {
            self.caption_time = 2.04;
            self.caption = match self.scene {
                Scene::Arrival | Scene::Court => "Rain on the quay",
                Scene::Report => "A bell fades over the rain",
                Scene::Studio => "Rain behind the curtains",
                Scene::Basement => "Hissing pipes and dripping water",
                Scene::Vacant => "Rain on the boarded window",
                Scene::Porter | Scene::Lobby => "Rain on glass  •  A clock ticks",
                _ => "Rain on glass",
            };
        }
        for cue in &self.sound {
            if let Some((words, time)) = cue.caption() {
                if cue.follows_animation() {
                    if *cue == Cue::Reload
                        && self
                            .animation_caption
                            .is_some_and(|(_, end)| self.clock < end)
                    {
                        // The reload has its own meter. Keep a dodge warning visible.
                        continue;
                    }
                    self.animation_caption = Some((words, self.clock + time));
                    // Don't let an older room description reappear after a
                    // warning, or overwrite a cue from the inventory.
                    self.caption_time = 0.;
                } else {
                    if matches!(cue, Cue::Growl | Cue::Claw | Cue::Ward | Cue::Lost) {
                        self.animation_caption = None;
                    }
                    self.caption = words;
                    self.caption_time = time;
                }
            }
        }
    }

    fn advance(&mut self, raw: &Input, dt: f32) {
        // Display prompts and keyboard shortcuts dispatch the same input.
        let mut pressed = raw.clone();
        if pressed.click && !pressed.pause {
            match self.panel {
                Panel::None
                    if self.field()
                        && !self.aiming
                        && !pressed.aim
                        && !pressed.toggle_view
                        && (pressed.bag_button() || pressed.file_button()) =>
                {
                    pressed.click = false;
                    pressed.bag = pressed.bag_button();
                    pressed.journal = pressed.file_button();
                }
                Panel::None
                    if self.field()
                        && !self.aiming
                        && !pressed.aim
                        && !pressed.toggle_view
                        && pressed.menu_button() =>
                {
                    pressed.click = false;
                    pressed.back = true;
                }
                Panel::None
                    if self.scene == Scene::Report
                        && pressed.inside(vec2(718., 651.), vec2(319., 52.)) =>
                {
                    pressed.click = false;
                    pressed.back = true;
                }
                Panel::Down if pressed.inside(vec2(733., 487.), vec2(238., 53.)) => {
                    pressed.click = false;
                    pressed.back = true;
                }
                Panel::Talk(_) if pressed.inside(vec2(1140., 725.), vec2(195., 37.)) => {
                    pressed.click = false;
                    pressed.back = true;
                }
                Panel::Inventory if pressed.inside(vec2(1035., 659.), vec2(260., 55.)) => {
                    pressed.click = false;
                    pressed.bag = true;
                }
                _ => {}
            }
        }
        let i = &pressed;
        self.sound.clear();
        // A modal freezes the pose. Still observe a release, so dismissing
        // the modal cannot briefly recapture the pointer on a stale hold.
        if self.panel != Panel::None && !i.aim && !self.latched {
            self.aiming = false;
        }
        let dt = dt.clamp(0., 0.05);
        if i.mute {
            self.muted = !self.muted;
        }
        if i.captions {
            self.captions = !self.captions;
        }
        if i.reduced {
            self.instant = !self.instant;
        }
        self.message_left = (self.message_left - dt).max(0.);
        if i.pause && self.panel == Panel::None && self.scene != Scene::Report {
            self.panel = Panel::Pause;
            self.option = 0;
            return;
        }
        match self.panel {
            Panel::Talk(t) => {
                self.conversation(t, i);
                return;
            }
            Panel::Lift | Panel::Directory => return self.elevator(i),
            Panel::File => return self.journal(i),
            Panel::Prints => return self.prints(i),
            Panel::Compare => return self.compare(i),
            Panel::Finding(f) => {
                if i.journal {
                    self.panel = Panel::File;
                    self.option = f as usize;
                } else if i.confirm() || i.back {
                    self.panel = if self.reading_file {
                        Panel::File
                    } else {
                        Panel::None
                    };
                    self.sound.push(Cue::Tap);
                }
                return;
            }
            Panel::Inventory => {
                self.inventory(i);
                return;
            }
            Panel::Pause => {
                self.pause_menu(i);
                return;
            }
            Panel::Down => {
                self.age += dt;
                if self.age > 0.35 && i.confirm() {
                    self.retry();
                } else if i.back {
                    self.panel = Panel::Pause;
                    self.option = 0;
                }
                return;
            }
            Panel::None => {}
        }
        if i.back {
            self.panel = Panel::Pause;
            self.option = 0;
            return;
        }
        if i.journal && self.field() && !self.won() {
            self.open_file();
            return;
        }
        if i.bag && self.field() && !self.won() {
            self.open_inventory();
            return;
        }
        let prev_age = self.age;
        if crate::weather::thunder(self.clock, self.clock + dt) && self.scene != Scene::Report {
            self.sound.push(Cue::Thunder);
        }
        self.clock += dt;
        self.age += dt;
        self.walking = false;
        self.shock = (self.shock - dt).max(0.);
        self.flash = (self.flash - dt).max(0.);
        self.cooldown = (self.cooldown - dt).max(0.);
        self.fade = (self.fade - dt).max(0.);
        self.hint_timer = (self.hint_timer - dt).max(0.);
        self.ammo_hint = (self.ammo_hint - dt).max(0.);
        match self.scene {
            Scene::Arrival => {
                if self.age >= HANDOFF || i.confirm() || i.aim || i.toggle_view || self.instant {
                    self.arrive();
                    if i.aim || i.toggle_view {
                        self.field_tick(i, dt);
                    }
                } else {
                    self.arrival(prev_age);
                }
            }
            Scene::Report => {
                if i.confirm() && self.age > 0.60 {
                    self.restart();
                }
            }
            _ => self.field_tick(i, dt),
        }
    }
}
