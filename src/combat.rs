//! Encounters run on the same clock as walking. Pausing for evidence or the
//! field bag suspends the entire attack including its telegraph.
use crate::{case::Fact, game::*, shot};
use bevy::prelude::{Vec2, ivec2, vec2};
use std::collections::VecDeque;

pub const SHOT_TIME: f32 = 0.29;
pub const FLASH_TIME: f32 = 0.13;
pub const FADE_TIME: f32 = 0.84;

pub const SEAL_RADIUS: f32 = 1.64;
pub const RUSH_RADIUS: f32 = 0.89;
pub const ASH_TIME: f32 = 1.9;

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
    pub fn warning(&self) -> &'static str {
        match self.phase {
            Phase::Reveal => "Dodge • fire when the cloak folds",
            Phase::Mark | Phase::Rush => "Rush • step out of the red path",
            Phase::Scatter => "Mist • wait for him to reform",
            Phase::Seal | Phase::Burst => "Blood seal • leave the circle",
            Phase::Recover => "Exposed • fire now",
            Phase::Stalk => "Keep moving • fire at Vale",
            Phase::Ash => "Vale falls to ash",
        }
    }
}
impl Game {
    pub fn cleared(&self) -> usize {
        self.undead_hp.iter().filter(|hp| **hp == 0).count()
    }
    pub fn begin_boss(&mut self) {
        let maximum = 20 - self.cleared() as i32 * 2;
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
        self.tonic_checkpoint = self.bag.has(crate::bag::Item::Tonic);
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

    fn shoot(&mut self) {
        self.shots += 1;
        if self.boss.is_none() {
            self.message_left = 0.;
        }
        self.ready = 0.56;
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
            if fired || self.age >= 0.87 {
                self.foe.alert = true;
                self.sound.push(Cue::Growl);
            } else {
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
        self.ready = (self.ready - dt).max(0.);
        self.foe.dissolve = (self.foe.dissolve - dt).max(0.);
        if self.foe.hp == 0 {
            self.foe.hit = (self.foe.hit - dt).max(0.);
        }
        let target = self.foe_position();
        let view = shot::rig(self);
        self.reticle = if self.aiming {
            let p = self.player + self.facing * self.aim_range;
            let at = view.project(shot::point(p, 1.17, self.scene));
            at + Vec2::Y * self.aim_height
        } else if let Some(pixel) = i.mouse.filter(|_| !i.space) {
            if self.lens == 0. && !i.hud_button() && (i.click || self.show_reticle()) {
                let offset = if self.over_foe(pixel / 3.) {
                    target - self.player
                } else {
                    self.cursor_offset(pixel / 3.)
                };
                if offset.length_squared() > 0.05 {
                    self.facing = offset.normalize_or(self.facing);
                }
            }
            pixel / 3.
        } else {
            let to = target - self.player;
            if i.space
                && self.foe.hp > 0
                && (self.foe.alert || self.facing.dot(to.normalize_or_zero()) > 0.66)
            {
                self.facing = to.normalize_or(self.facing);
                shot::target(self, target).0
            } else {
                view.project(shot::point(
                    self.player + self.facing * 2.8,
                    1.17,
                    self.scene,
                ))
            }
        }
        .clamp(vec2(2., 2.), vec2(477., 267.));
        let fired = self.armed() && (i.click || i.space) && self.cooldown == 0.;
        if fired {
            self.shoot();
        }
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
