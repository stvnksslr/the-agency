//! Encounters run on the same clock as walking. Pausing for evidence or the
//! field bag suspends the entire attack including its telegraph.
use crate::{case::Fact, game::*, shot};
use bevy::prelude::{Vec2, ivec2, vec2};
use std::collections::VecDeque;

pub const SHOT_TIME: f32 = 0.29;
pub const MAGAZINE: u8 = 7;
pub const RELOAD_TIME: f32 = 1.20;
pub const STRIKE_TIME: f32 = 1.04;
const CONTACT: f32 = STRIKE_TIME - 0.12;
const REACH: f32 = 1.45;
pub const FLASH_TIME: f32 = 0.13;
pub const FADE_TIME: f32 = 0.84;

pub const SEAL_RADIUS: f32 = 1.64;
pub const RUSH_RADIUS: f32 = 0.89;
pub const ASH_TIME: f32 = 1.9;

// Snapshot the boxes with the cartridges. A retry rolls back both sides of
// a pickup, while leaving a room normally keeps both sides of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ammo {
    pub loaded: u8,
    pub reserve: u8,
    boxes: u8,
}

impl Default for Ammo {
    fn default() -> Self {
        Self {
            loaded: MAGAZINE,
            reserve: 2 * MAGAZINE,
            boxes: 0,
        }
    }
}

impl Ammo {
    pub fn total(self) -> u8 {
        self.loaded + self.reserve
    }
    pub fn taken(self, cache: Cache) -> bool {
        self.boxes & (1 << cache as u8) != 0
    }
    pub fn boxes_left(self) -> bool {
        INTERIORS
            .iter()
            .flat_map(|scene| scene.spots())
            .any(|spot| matches!(spot, Spot::Ammo(cache) if !self.taken(*cache)))
    }
    pub fn take(&mut self, cache: Cache) {
        if !self.taken(cache) {
            self.boxes |= 1 << cache as u8;
            self.reserve += 5;
        }
    }
    fn fill(&mut self) {
        let transfer = (MAGAZINE - self.loaded).min(self.reserve);
        self.loaded += transfer;
        self.reserve -= transfer;
    }
}

pub(crate) fn rush_distance(from: Vec2, to: Vec2, player: Vec2) -> f32 {
    let d = to - from;
    let u = ((player - from).dot(d) / d.length_squared().max(1e-6)).clamp(0., 1.);
    (from + d * u).distance(player)
}
fn in_rush(from: Vec2, to: Vec2, player: Vec2) -> bool {
    rush_distance(from, to, player) < RUSH_RADIUS
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Reveal,
    Stalk,
    Mark,
    Rush,
    Recover,
    Scatter,
    Seal,
    Burst,
    Ash,
}

#[derive(Debug, Clone, Copy)]
pub struct Boss {
    pub phase: Phase,
    pub maximum: i32,
    pub elapsed: f32,
    pub duration: f32,
    pub start: Vec2,
    pub target: Vec2,
    pub ward: bool,
    pub enraged: bool,
    pub seals: bool,
    struck: bool,
}
impl Boss {
    // The cape opens for a strike. The agent can still move, aim and
    // fire, but has to wait for the folds to settle before a hit counts.
    pub fn exposed(&self) -> bool {
        matches!(self.phase, Phase::Stalk | Phase::Recover)
    }
    pub fn danger_at(&self, player: Vec2) -> Option<bool> {
        match self.phase {
            Phase::Mark => Some(in_rush(self.start, self.target, player)),
            Phase::Seal => Some(self.target.distance(player) < SEAL_RADIUS),
            _ => None,
        }
    }
    pub fn fraction(&self) -> f32 {
        (self.elapsed / self.duration).min(1.)
    }
    fn switch(&mut self, phase: Phase, duration: f32) {
        self.phase = phase;
        self.elapsed = 0.;
        self.duration = duration;
    }
    pub fn warning(&self, g: &Game) -> &'static str {
        let aiming = g.aim_active();
        match self.phase {
            Phase::Reveal if !aiming || g.ammo.loaded == 0 => "Dodge • watch for the cloak to fold",
            Phase::Reveal => "Dodge • fire when the cloak folds",
            Phase::Mark | Phase::Rush => "Rush • step out of the red path",
            Phase::Scatter => "Mist • wait for him to reform",
            Phase::Seal | Phase::Burst => "Blood seal • leave the circle",
            Phase::Recover | Phase::Stalk if g.strike > 0. => "Recovering • keep moving",
            Phase::Recover | Phase::Stalk if g.ammo.total() == 0 => {
                "Exposed • strike up close with F"
            }
            Phase::Recover | Phase::Stalk if g.reload > 0. => "Reloading • keep moving",
            Phase::Recover | Phase::Stalk if g.ammo.loaded == 0 => "Empty • press R to reload",
            Phase::Recover if !aiming => "Exposed • aim at Vale",
            Phase::Recover => "Exposed • fire now",
            Phase::Stalk if !aiming => "Keep moving • aim at Vale",
            Phase::Stalk => "Keep moving • fire at Vale",
            Phase::Ash => "Vale falls to ash",
        }
    }
}
impl Game {
    pub fn cleared(&self) -> usize {
        self.undead_hp.iter().filter(|hp| **hp == 0).count()
    }
    pub fn vale_health(&self) -> i32 {
        20 - self.cleared() as i32 * 2
    }
    pub fn begin_boss(&mut self) {
        let maximum = self.vale_health();
        self.boss = Some(Boss {
            maximum,
            elapsed: 0.,
            duration: 2.75,
            phase: Phase::Reveal,
            start: VALE,
            target: self.player,
            enraged: false,
            ward: self.file.ward(),
            seals: false,
            struck: false,
        });
        self.foe = Foe {
            pos: VALE,
            hp: maximum,
            alert: true,
            ..Default::default()
        };
        self.message_left = 0.;
        self.panel = Panel::None;
        self.checkpoint();
        self.sound.push(Cue::Reveal);
    }
    pub fn phased(&self) -> bool {
        self.boss
            .is_some_and(|b| matches!(b.phase, Phase::Reveal | Phase::Scatter | Phase::Ash))
    }
    fn damage(&mut self) {
        if let Some(b) = &mut self.boss
            && b.ward
        {
            b.ward = false;
            self.sound.push(Cue::Ward);
            self.note("The mirror ward broke the blow.");
            return;
        }
        self.health -= 1;
        self.shock = 0.44;
        self.sound.push(Cue::Hurt);
        if let Some(b) = self.boss
            && self.foe.hp < b.maximum
        {
            self.foe.hp += 1;
            self.note("Vale feeds and recovers one point.");
        }
        if self.health <= 0 {
            self.panel = Panel::Down;
            self.age = 0.;
            self.sound.push(Cue::Lost);
        }
    }

    pub fn threat(&self) -> bool {
        self.field() && self.foe.hp > 0 && self.foe.alert
    }
    pub fn critical(&self) -> bool {
        self.health == 1 && self.field() && !self.won()
    }

    pub fn foe_position(&self) -> Vec2 {
        let reach = 0.20 * (self.foe.swing * 9.24).sin().max(0.);
        self.foe.pos + (self.player - self.foe.pos).normalize_or_zero() * reach
    }

    // Walk directly whenever possible. Only look for a detour when a prop
    // interrupts the path. Skip intermediate cells with a clear line between them.
    fn pursuit(&self) -> Vec2 {
        let from = self.foe.pos;
        if self.clear_path(from, self.player) {
            return self.player;
        }
        const WIDTH: usize = 55;
        const COUNT: usize = WIDTH * 33;
        let cell = |p: Vec2| {
            let q = (p * 4.).round().as_ivec2() + ivec2(27, 0);
            q.y as usize * WIDTH + q.x as usize
        };
        let world = |n: usize| vec2((n % WIDTH) as f32 - 27., (n / WIDTH) as f32) * 0.25;
        let first = cell(from);
        let mut parent = [usize::MAX; COUNT];
        parent[first] = first;
        let mut queue = VecDeque::from([first]);
        while let Some(n) = queue.pop_front() {
            let p = if n == first { from } else { world(n) };
            if p.distance(self.player) < 0.35 && self.clear_path(p, self.player) {
                let mut at = n;
                while at != first && !self.clear_path(from, world(at)) {
                    at = parent[at];
                }
                return world(at);
            }
            for next in [n.wrapping_sub(WIDTH), n + WIDTH, n.wrapping_sub(1), n + 1] {
                if next < COUNT
                    && parent[next] == usize::MAX
                    && world(n).distance(world(next)) < 0.26
                    && self.passable(world(next))
                    && self.clear_path(p, world(next))
                {
                    parent[next] = n;
                    queue.push_back(next);
                }
            }
        }
        from
    }

    pub fn over_foe(&self, pixel: Vec2) -> bool {
        if !self.field() || self.foe.hp == 0 {
            return false;
        }
        let (center, half) = shot::target(self, self.foe_position());
        let offset = (pixel - center).abs() / half.max(Vec2::ONE);
        half.x > 0. && offset.y <= 1. && offset.x <= if offset.y > 0.77 { 0.66 } else { 1. }
    }

    pub fn on_target(&self, pixel: Vec2) -> bool {
        self.boss.is_none_or(|b| b.exposed())
            && self.over_foe(pixel)
            && self.line_of_sight(self.foe_position())
    }

    pub fn in_reach(&self) -> bool {
        let delta = self.foe.pos - self.player;
        self.foe.hp > 0
            && delta.length() < REACH
            && (!self.aiming || self.facing.dot(delta.normalize_or_zero()) > 0.3)
            && self.clear_path(self.player, self.foe.pos)
    }

    // Keep the camera and feet live throughout both actions. The magazine
    // changes only at the latch, and the blow lands on contact, not key-down.
    fn weapon(&mut self, i: &Input, dt: f32) -> bool {
        if self.reload > 0. {
            self.reload = (self.reload - dt).max(0.);
            if self.reload == 0. {
                self.ammo.fill();
                self.ammo_hint = 1.8;
            }
        }
        if self.strike > 0. {
            let before = self.strike;
            self.strike = (self.strike - dt).max(0.);
            if before > CONTACT && self.strike <= CONTACT && self.in_reach() {
                if self.boss.is_none_or(|b| b.exposed()) {
                    self.hit_foe();
                } else if !self.phased() {
                    self.sound.push(Cue::Deflect);
                }
            }
        }
        if !self.armed() || self.reload > 0. || self.strike > 0. {
            return false;
        }
        let trigger = self.aim_active() && (i.click || i.space);
        if i.reload || (trigger && self.ammo.loaded == 0) {
            self.ammo_hint = 1.8;
            if self.ammo.loaded == MAGAZINE {
                self.note("Magazine full.");
            } else if self.ammo.reserve > 0 {
                self.reload = RELOAD_TIME;
                self.sound.push(Cue::Reload);
            } else if self.ammo.loaded > 0 {
                self.note("No spare rounds.");
            } else {
                self.sound.push(Cue::Dry);
                self.note(if self.boss.is_some() {
                    "Out of ammo. Strike up close with F when the cloak folds."
                } else if self.foe.hp > 0 {
                    "Out of ammo. Get close and press F to strike."
                } else if self.ammo.boxes_left() {
                    "Out of ammo. Search for boxes marked with cartridges."
                } else {
                    "No ammo left. Press F to strike in close combat."
                });
            }
        } else if self.cooldown == 0. {
            if i.strike && self.foe.hp > 0 {
                if !self.aiming {
                    self.facing = (self.foe.pos - self.player).normalize_or(self.facing);
                }
                self.strike = STRIKE_TIME;
                self.sound.push(Cue::Strike);
            } else if trigger {
                self.shoot();
                return true;
            }
        }
        false
    }

    fn shoot(&mut self) {
        self.ammo.loaded -= 1;
        self.shots += 1;
        if self.boss.is_none() {
            self.message_left = 0.;
        }
        self.sound.push(Cue::Fire);
        self.flash = FLASH_TIME;
        self.cooldown = SHOT_TIME;
        self.impact = self.reticle;
        self.last_hit = self.on_target(self.reticle);
        if !self.last_hit {
            if self.boss.is_some_and(|b| !b.exposed())
                && !self.phased()
                && self.over_foe(self.reticle)
            {
                self.sound.push(Cue::Deflect);
            }
            if self.boss.is_some()
                && !self.phased()
                && self.over_foe(self.reticle)
                && self.message_left == 0.
            {
                self.note(if self.boss.is_some_and(|b| !b.exposed()) {
                    "His cloak stops the shot. Watch for an opening."
                } else {
                    "The lamp is in the way. Move to one side."
                });
                self.message_left = 1.2;
            }
            return;
        }
        self.hit_foe();
    }

    fn hit_foe(&mut self) {
        self.foe.hp -= 1;
        self.foe.hit = 0.24;
        if self.boss.is_none() {
            self.foe.windup = 0.;
            self.foe.swing = 0.;
        }
        self.sound.push(Cue::Hit);
        if self.foe.hp == 0 {
            self.foe.alert = false;
            self.sound.push(Cue::Ash);
            if let Some(b) = &mut self.boss {
                b.switch(Phase::Ash, ASH_TIME);
                self.foe.dissolve = 0.;
                self.aiming = false;
                self.latched = false;
            } else {
                self.foe.dissolve = FADE_TIME;
                if let Some((index, _)) = self.scene.zombie() {
                    self.undead_hp[index] = 0;
                }
                self.note(
                    if self.file.has(Fact::Letter) || self.file.has(Fact::Ledger) {
                        "A bond breaks. Vale’s hold on the dead weakens."
                    } else {
                        "The silver moth crumbles. Somewhere upstairs, a man cries out."
                    },
                );
            }
        }
    }

    fn zombie(&mut self, fired: bool, dt: f32) {
        let delta = self.player - self.foe.pos;
        let distance = delta.length();
        if !self.foe.alert {
            // Stillness and soft steps let the room settle. Metal, running
            // and getting within arm's reach wake the dead immediately.
            let previous = self.foe.noise;
            self.foe.noise =
                if fired || self.running || self.reload > 0. || self.strike > 0. || distance < 1.56
                {
                    1.
                } else if self.walking && !self.creeping {
                    (previous + dt).min(1.)
                } else {
                    (previous - 0.65 * dt).max(0.)
                };
            if self.foe.noise >= 1. {
                self.foe.alert = true;
                self.sound.push(Cue::Growl);
            } else {
                if previous < 0.4 && self.foe.noise >= 0.4 {
                    self.sound.push(Cue::Stir);
                }
                return;
            }
        }
        self.foe.swing = (self.foe.swing - dt).max(0.);
        self.foe.hit = (self.foe.hit - dt).max(0.);
        if self.foe.hit > 0. || self.foe.swing > 0. {
            let away = self.foe.pos - delta.normalize_or_zero() * dt * 1.35;
            if self.passable(away) && self.clear_path(self.foe.pos, away) {
                self.foe.pos = away;
            }
            return;
        }
        if self.foe.windup > 0. {
            self.foe.windup = (self.foe.windup - dt).max(0.);
            if self.foe.windup == 0. {
                self.foe.swing = 0.34;
                self.sound.push(Cue::Claw);
                if distance < 1.41 && self.clear_path(self.foe.pos, self.player) {
                    self.damage();
                }
            }
        } else if distance < 1.04 && self.clear_path(self.foe.pos, self.player) {
            self.foe.windup = 0.73;
            self.sound.push(Cue::Windup);
        } else {
            let to = self.pursuit() - self.foe.pos;
            let speed = 0.86 + 0.10 * (FOE_HP - self.foe.hp) as f32;
            let step = to.normalize_or_zero() * (speed * dt).min(to.length());
            if self.passable(self.foe.pos + step) {
                self.foe.pos += step;
                self.foe.step += step.length() * 2.18;
            }
        }
    }

    // Telegraph a fixed line to the player's *current* position. A sidestep
    // works even when the player is still moving during camera travel.
    fn mark_rush(&mut self, b: &mut Boss) {
        b.start = self.foe.pos;
        let dir = (self.player - b.start).normalize_or(Vec2::Y);
        let reach = b.start.distance(self.player) + 0.73;
        b.target = b.start;
        for i in 1..=(reach * 20.).ceil() as i32 {
            let probe = b.start + dir * i as f32 * 0.05;
            if !self.passable(probe) || !self.clear_path(b.start, probe) {
                break;
            }
            b.target = probe;
        }
        b.struck = false;
        b.switch(Phase::Mark, if b.enraged { 0.84 } else { 1.04 });
        self.sound.push(Cue::Mark);
    }

    fn vampire(&mut self, dt: f32) {
        use Phase::*;
        let mut b = self.boss.unwrap();
        b.elapsed += dt;
        self.foe.hit = (self.foe.hit - dt).max(0.);
        let previous = self.foe.pos;
        let mut hit = false;
        if self.foe.hp * 2 <= b.maximum && !b.enraged && matches!(b.phase, Stalk | Recover) {
            b.enraged = true;
            b.seals = true;
            b.start = previous;
            b.target = [
                vec2(-2.54, 2.08),
                vec2(2.5, 2.2),
                vec2(-2.52, 5.68),
                vec2(2.5, 5.62),
            ]
            .into_iter()
            .max_by(|a, b| {
                a.distance_squared(self.player)
                    .total_cmp(&b.distance_squared(self.player))
            })
            .unwrap();
            b.switch(Scatter, 1.12);
            self.sound.push(Cue::Scatter);
        }
        let end = b.elapsed >= b.duration;
        match b.phase {
            Reveal if end => b.switch(Stalk, 0.94),
            Stalk => {
                let to = self.pursuit() - previous;
                let step = to.normalize_or_zero() * (1.72 * dt).min(to.length());
                if self.player.distance(previous) > 1.75
                    && self.passable(previous + step)
                    && self.clear_path(previous, previous + step)
                {
                    self.foe.pos += step;
                }
                if end || self.player.distance(self.foe.pos) < 1.79 {
                    if b.seals {
                        b.target = self.player;
                        b.switch(Seal, 1.24);
                        self.sound.push(Cue::Seal);
                    } else {
                        self.mark_rush(&mut b);
                    }
                }
            }
            Mark if end => {
                b.switch(Rush, (b.start.distance(b.target) / 11.4).max(0.20));
                self.sound.push(Cue::Rush);
            }
            Rush => {
                self.foe.pos = b.start.lerp(b.target, b.fraction());
                // Swept segment, including the frame when the attack ends.
                hit = !b.struck && in_rush(previous, self.foe.pos, self.player);
                b.struck |= hit;
                if end {
                    b.seals = b.enraged;
                    b.switch(Recover, 1.31);
                }
            }
            Scatter => {
                self.foe.pos = b
                    .start
                    .lerp(b.target, agency_camera_study::lens::smooth(b.fraction()));
                if end {
                    b.switch(Stalk, 0.57);
                }
            }
            Seal if end => {
                hit = b.target.distance(self.player) < SEAL_RADIUS;
                b.switch(Burst, 0.34);
                self.sound.push(Cue::Burst);
            }
            Burst if end => {
                b.seals = false;
                b.switch(Recover, 0.94);
            }
            Recover if end => b.switch(Stalk, 0.87),
            _ => {}
        }
        self.foe.step += previous.distance(self.foe.pos) * 2.18;
        self.boss = Some(b);
        if hit {
            self.damage();
        }
    }

    pub fn update_combat(&mut self, i: &Input, dt: f32) {
        self.foe.dissolve = (self.foe.dissolve - dt).max(0.);
        if self.foe.hp == 0 {
            self.foe.hit = (self.foe.hit - dt).max(0.);
        }
        let aiming = self.aim_active();
        if aiming {
            let p = self.player + self.facing * self.aim_range;
            let at = shot::rig(self).project(shot::point(p, 1.17, self.scene));
            self.reticle = (at + Vec2::Y * self.aim_height).clamp(vec2(2., 2.), vec2(477., 267.));
        }
        let fired = self.weapon(i, dt);
        if self.foe.hp > 0 {
            if self.boss.is_some() {
                self.vampire(dt);
            } else {
                self.zombie(fired, dt);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::case::{Fact, Theory};

    fn encounter(ward: bool) -> Game {
        let mut g = Game::default();
        g.scene = Scene::Suite;
        g.player = ENTRY;
        if ward {
            g.file.add(Fact::Mirror);
            g.file.theory = Theory::Supernatural;
        }
        g.begin_boss();
        g
    }

    #[test]
    fn the_mirror_absorbs_one_blow_and_prevents_the_drain() {
        let mut g = encounter(true);
        g.foe.hp -= 3;
        let hurt = g.foe.hp;
        g.damage();
        assert_eq!(g.health, MAX_HP);
        assert_eq!(g.foe.hp, hurt);
        assert!(!g.boss.unwrap().ward);
        g.damage();
        assert_eq!(g.health, MAX_HP - 1);
        assert_eq!(g.foe.hp, hurt + 1);
    }

    #[test]
    fn a_partial_magazine_keeps_its_rounds_and_only_the_last_click_is_dry() {
        for fps in [20, 30, 60, 120] {
            let dt = 1. / fps as f32;
            let mut g = Game::default();
            g.scene = Scene::Lobby;
            g.player = ENTRY;
            let fire = Input {
                aim: true,
                space: true,
                ..Default::default()
            };
            let reload = Input {
                reload: true,
                ..Default::default()
            };
            g.tick(&reload, dt);
            assert_eq!(g.reload, 0.);
            for _ in 0..3 {
                g.tick(&fire, dt);
                assert!(g.sound.contains(&Cue::Fire) && !g.last_hit);
                g.tick(&fire, dt);
                assert!(!g.sound.contains(&Cue::Fire));
                for _ in 0..fps / 3 {
                    g.tick(&Input::default(), dt);
                }
            }
            assert_eq!((g.ammo.loaded, g.ammo.reserve), (4, 14));
            g.tick(&reload, dt);
            assert!(g.sound.contains(&Cue::Reload));
            let mut ticks = 0;
            while g.reload > 0. {
                assert_eq!((g.ammo.loaded, g.ammo.reserve), (4, 14));
                let finishing = g.reload <= dt + 1e-5;
                g.tick(if finishing { &reload } else { &fire }, dt);
                assert_eq!(g.shots, 3);
                ticks += 1;
                assert!(ticks < fps * 2);
            }
            assert!((ticks as f32 * dt - RELOAD_TIME).abs() <= dt + 1e-5);
            assert_eq!((g.ammo.loaded, g.ammo.reserve), (7, 11));
            // Empty trigger starts a reload. A short final load must never
            // conjure a full magazine or fire a queued shot.
            for n in 0..18 {
                if g.ammo.loaded == 0 {
                    g.tick(&fire, dt);
                    assert!(g.sound.contains(&Cue::Reload));
                    assert!(!g.sound.contains(&Cue::Fire));
                    for _ in 0..fps * 2 {
                        g.tick(&Input::default(), dt);
                    }
                    assert_eq!(g.ammo.loaded, if n == 7 { 7 } else { 4 });
                }
                g.tick(&fire, dt);
                assert_eq!(g.ammo.total(), 17 - n);
                for _ in 0..fps / 3 {
                    g.tick(&Input::default(), dt);
                }
            }
            for i in [fire, reload] {
                g.tick(&i, dt);
                assert!(g.sound.contains(&Cue::Dry));
                assert!(!g.sound.contains(&Cue::Fire));
                assert_eq!((g.ammo.total(), g.shots), (0, 21));
                assert_eq!((g.reload, g.flash, g.cooldown), (0., 0., 0.));
            }
        }
    }

    #[test]
    fn a_strike_checks_range_furniture_and_the_cloak_at_contact() {
        let mut g = encounter(false);
        g.foe.pos = vec2(0.88, LAMP.y);
        g.player = vec2(2.2, LAMP.y);
        let swing = |g: &mut Game| {
            g.tick(
                &Input {
                    strike: true,
                    ..Default::default()
                },
                0.05,
            );
            for _ in 0..22 {
                g.tick(&Input::default(), 0.05);
            }
            assert_eq!(g.shots, 0);
        };
        g.boss.as_mut().unwrap().switch(Phase::Recover, 5.);
        swing(&mut g);
        assert_eq!(g.foe.hp, 20);
        g.player = g.foe.pos + Vec2::Y * 1.6;
        swing(&mut g);
        assert_eq!(g.foe.hp, 20);
        g.player = g.foe.pos + Vec2::Y;
        g.boss.as_mut().unwrap().switch(Phase::Mark, 2.);
        swing(&mut g);
        assert_eq!(g.foe.hp, 20);
        g.boss.as_mut().unwrap().switch(Phase::Recover, 2.);
        swing(&mut g);
        assert_eq!(g.foe.hp, 19);
    }

    #[test]
    fn even_an_empty_sidearm_can_finish_the_unweakened_finale() {
        // No ammo, pickups, ward or tonic. Step across each rush, get clear
        // of the seal, then close the gap during recovery. Use field inputs
        // throughout, including the walk back to Vale after he scatters.
        for fps in [20, 30, 60, 120] {
            let mut g = encounter(false);
            g.ammo.loaded = 0;
            g.ammo.reserve = 0;
            let mut dodge = Vec2::ZERO;
            for _ in 0..fps * 120 {
                if g.panel == Panel::Down || g.scene == Scene::Report {
                    break;
                }
                let b = g.boss.unwrap();
                let center = vec2(-1., 4.) - g.player;
                let toward = g.foe.pos - g.player;
                let mut i = Input::default();
                let walk = match b.phase {
                    Phase::Mark | Phase::Seal => {
                        if b.elapsed == 0. {
                            dodge = if b.phase == Phase::Seal {
                                center.normalize_or(Vec2::Y)
                            } else {
                                let across = (b.target - b.start).perp().normalize_or(Vec2::X);
                                if across.dot(center) >= 0. {
                                    across
                                } else {
                                    -across
                                }
                            };
                        }
                        if b.elapsed >= 0.2 && b.danger_at(g.player) == Some(true) {
                            dodge
                        } else {
                            Vec2::ZERO
                        }
                    }
                    Phase::Recover | Phase::Stalk if g.in_reach() => {
                        i.strike = g.strike == 0.;
                        Vec2::ZERO
                    }
                    Phase::Recover | Phase::Stalk => toward,
                    _ => Vec2::ZERO,
                };
                if walk != Vec2::ZERO {
                    i.axis = crate::playthrough::direction(&g, walk);
                }
                g.tick(&i, 1. / fps as f32);
            }
            assert_eq!(
                g.scene,
                Scene::Report,
                "{fps} fps, {:?}, {:?}, {:?}",
                g.panel,
                g.player,
                g.foe
            );
            assert_eq!((g.shots, g.ammo.total()), (0, 0));
        }
    }

    #[test]
    fn only_openings_allow_damage_including_close_view_and_partial_lens_travel() {
        use Phase::*;
        for phase in [Reveal, Stalk, Mark, Rush, Recover, Scatter, Seal, Burst] {
            let mut g = encounter(false);
            g.boss.as_mut().unwrap().switch(phase, 1.);
            let original = g.foe.hp;
            let aim = Input {
                aim: true,
                ..Default::default()
            };
            for _ in 0..25 {
                g.update_view(&aim, 1. / 60.);
                let pos = shot::target(&g, g.foe_position()).0;
                assert!(g.over_foe(pos));
                assert_eq!(g.on_target(pos), matches!(phase, Stalk | Recover));
            }
            g.update_combat(&Input { space: true, ..aim }, 1. / 60.);
            let hit = matches!(phase, Stalk | Recover);
            assert_eq!(g.foe.hp, original - i32::from(hit), "{phase:?}");
            assert_eq!(g.shots, 1);
            assert_eq!(g.ammo.loaded, MAGAZINE - 1);
        }
    }

    #[test]
    fn danger_text_tracks_damage_and_the_attack_stops_at_the_lamp() {
        use Phase::*;
        for fps in [20, 30, 60, 120] {
            for offset in [0., 0.88, 0.91, 1.60, 1.66, 1.94] {
                for phase in [Mark, Seal] {
                    let mut g = encounter(false);
                    g.foe.pos = vec2(-0.5, 1.52);
                    g.player = vec2(-0.5 + offset, 4.4);
                    let mut b = g.boss.unwrap();
                    b.start = g.foe.pos;
                    b.target = vec2(-0.5, 4.4);
                    b.switch(phase, 0.62);
                    g.boss = Some(b);
                    let hit = b.danger_at(g.player).unwrap();
                    for _ in 0..fps * 2 {
                        g.vampire(1. / fps as f32);
                        if g.boss.unwrap().phase == Recover {
                            break;
                        }
                    }
                    assert_eq!(
                        g.health,
                        MAX_HP - i32::from(hit),
                        "{phase:?} {fps} {offset}"
                    );
                }
            }
        }
        let mut g = encounter(false);
        g.foe.pos = vec2(-0.28, LAMP.y);
        g.player = vec2(3.07, LAMP.y);
        let mut b = g.boss.unwrap();
        g.mark_rush(&mut b);
        assert!(b.target.x < LAMP.x && g.passable(b.target));
        assert_eq!(b.danger_at(g.player), Some(false));
        assert!(!g.line_of_sight(g.foe.pos));
    }
}
