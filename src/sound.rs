//! The Bevy audio source and the film exporter render the same stereo mix.
//! Control changes cross a small mailbox. Rendering never waits on the game.
mod ambience;
mod dsp;
mod fx;
mod score;

use crate::{
    game::{Cue, Game, Panel, Scene},
    shot,
};
use bevy::{
    audio::{AddAudioSource, ChannelCount, SampleRate, Source},
    prelude::*,
};
use std::{
    path::Path,
    sync::{Arc, Mutex},
    time::Duration,
};

const HZ: u32 = 48000;
const LIMIT: usize = 48;
const BLOCK: u64 = 128;

impl Cue {
    // These voices belong to animations that freeze behind a panel.
    // Their captions use the same clock. Music and room ambience continue.
    pub fn follows_animation(self) -> bool {
        use Cue::*;
        matches!(
            self,
            Motor
                | Unlatch
                | CarDoor
                | Reload
                | Strike
                | Windup
                | Mark
                | Seal
                | Scatter
                | Reveal
                | Rush
                | Burst
                | Ash
                | Brooch
        )
    }

    pub fn caption(self) -> Option<(&'static str, f32)> {
        use Cue::*;
        Some(match self {
            Motor => ("Rain on the quay  •  An engine approaches", 2.7),
            Unlatch => ("Driver’s door opens", 1.08),
            CarDoor => ("Car door shuts", 0.93),
            Radio => ("Radio crackles", 1.65),
            Thunder => ("Distant thunder", 2.45),
            Lift => ("Elevator bell", 1.4),
            Shutter => ("Camera shutter", 1.2),
            Glass => ("Glass rings", 1.65),
            Knock => ("One knock from inside 2B", 1.6),
            Stir => ("A ragged breath", 0.85),
            Reload => ("Magazine slides into place", crate::combat::RELOAD_TIME),
            Dry => ("An empty click", 0.72),
            Ammo => ("Loose cartridges rattle", 0.92),
            Growl => ("A low growl", 1.2),
            Windup => ("A sharp intake of breath", 0.73),
            Claw => ("Claws swipe", 0.62),
            Mark => ("A rising snarl", 0.93),
            Seal => ("Three rising chimes", 1.24),
            Rush => ("Wings rush past", 0.64),
            Burst => ("The seal erupts", 0.78),
            Scatter => ("Wings scatter", 1.1),
            Ward => ("Ward shatters", 1.2),
            Reveal => ("Wings unfurl", 1.36),
            Deflect => ("Shot deflected", 0.71),
            Ash => ("A hiss of falling ash", 1.46),
            Brooch => ("Silver clinks against the floor", 1.37),
            Heal => ("Two gentle chimes", 1.2),
            Lost => ("A low note falls away", 1.54),
            Bell => ("Distant bell", 2.46),
            Develop => ("Liquid swirls in the tank", 1.61),
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Surface {
    Tile,
    Wood,
    Carpet,
    Wet,
}

fn ground(g: &Game) -> Surface {
    if g.outdoor() {
        return Surface::Wet;
    }
    if crate::decor::rug(g.scene).is_some_and(|(p, r)| {
        ((g.player * 50.).round().as_ivec2() - p)
            .abs()
            .cmple(r)
            .all()
    }) {
        Surface::Carpet
    } else if matches!(g.scene, Scene::Lobby | Scene::Basement) {
        Surface::Tile
    } else {
        Surface::Wood
    }
}

#[derive(Clone, Copy)]
struct Perspective {
    scene: Scene,
    room: ambience::Room,
    music: score::Theme,
    mute: bool,
    gain: f32,
    score_gain: f32,
    duck: f32,
    paused: bool,
    hold: bool,
    down: bool,
    winding_up: bool,
    clock: f32,
    car: f32,
    enemy: f32,
}
impl Perspective {
    fn listen(g: &Game) -> Self {
        let right = shot::rig(g).transform.right().xz();
        let azimuth = |p: Vec2| (p - g.player).dot(right);
        let enemy = azimuth(if g.scene == Scene::Second {
            crate::game::B
        } else {
            g.foe_position()
        });
        let paused = matches!(g.panel, Panel::Pause | Panel::Down);
        Self {
            scene: g.scene,
            room: ambience::Room::new(g, right),
            music: score::Theme::new(g),
            mute: g.muted,
            gain: g.effects as f32 / 8.,
            score_gain: g.music as f32 / 8.,
            duck: if paused {
                0.23
            } else if g.panel != Panel::None {
                0.68
            } else {
                1.
            },
            paused,
            hold: g.panel != Panel::None && g.health > 0,
            down: g.health <= 0,
            winding_up: g.foe.windup > 0.,
            clock: g.clock,
            car: (g.car().x * 0.11).clamp(-0.54, 0.89),
            enemy: enemy / (1.42 + enemy.abs()),
        }
    }
}

#[derive(Clone, Copy)]
struct Trigger {
    cue: Cue,
    surface: Surface,
    side: f32,
    running: bool,
    creeping: bool,
    world: Scene,
    fast: bool,
}

#[derive(Asset, TypePath, Resource, Default, Clone)]
struct Radio(Arc<Mutex<Events>>);
#[derive(Default)]
struct Events {
    state: Option<Perspective>,
    queued: Vec<Trigger>,
}
impl Events {
    fn send(&mut self, g: &Game) {
        let state = Perspective::listen(g);
        if self.state.is_some_and(|p| p.clock > state.clock) || state.mute {
            self.queued.clear();
        }
        self.state = Some(state);
        if state.mute {
            return;
        }
        let material = ground(g);
        for &cue in &g.sound {
            if self.queued.len() >= LIMIT {
                break;
            }
            self.queued.push(Trigger {
                cue,
                surface: material,
                side: if (g.stride as u32).is_multiple_of(2) {
                    1.
                } else {
                    -1.
                },
                running: g.running,
                creeping: g.creeping,
                world: g.scene,
                fast: g.boss.is_some_and(|b| b.enraged),
            });
        }
    }
}

struct Signal {
    control: Radio,
    mixer: Mixer,
    right: Option<f32>,
}
impl Decodable for Radio {
    type Decoder = Signal;
    fn decoder(&self) -> Signal {
        Signal {
            control: self.clone(),
            mixer: Mixer::default(),
            right: None,
        }
    }
}
impl Iterator for Signal {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        if let Some(v) = self.right.take() {
            return Some(v);
        }
        if self.mixer.sample.is_multiple_of(BLOCK)
            && let Ok(mut state) = self.control.0.try_lock()
        {
            self.mixer.receive(&mut state);
        }
        let v = self.mixer.next();
        self.right = Some(v.y);
        Some(v.x)
    }
}
impl Source for Signal {
    fn current_span_len(&self) -> Option<usize> {
        None
    }
    fn sample_rate(&self) -> SampleRate {
        SampleRate::new(HZ).unwrap()
    }
    fn channels(&self) -> ChannelCount {
        ChannelCount::new(2).unwrap()
    }
    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

pub fn install(app: &mut App) {
    app.add_audio_source::<Radio>()
        .init_resource::<Radio>()
        .add_systems(
            Startup,
            |mut cmd: Commands, mut assets: ResMut<Assets<Radio>>, radio: Res<Radio>| {
                cmd.spawn(AudioPlayer(assets.add(radio.clone())));
            },
        )
        .add_systems(Update, send.in_set(crate::CaseSet::Draw));
}
fn send(g: Res<Game>, radio: Res<Radio>) {
    if g.is_changed()
        && let Ok(mut events) = radio.0.lock()
    {
        events.send(&g);
    }
}

struct Mixer {
    sample: u64,
    state: Option<Perspective>,
    seed: u32,
    voices: Vec<fx::Voice>,
    weather: ambience::Bed,
    score: score::Score,
    space: dsp::Space,
    master: dsp::Output,
    gain: f32,
    effects: dsp::Filter,
    music: dsp::Filter,
    duck: dsp::Filter,
    echo: dsp::Filter,
    focus: dsp::Filter,
}
impl Default for Mixer {
    fn default() -> Self {
        Self {
            sample: 0,
            state: None,
            seed: 86731,
            voices: Vec::with_capacity(LIMIT),
            weather: default(),
            score: default(),
            space: default(),
            master: default(),
            gain: 0.,
            effects: default(),
            music: default(),
            duck: default(),
            echo: default(),
            focus: default(),
        }
    }
}
impl Mixer {
    fn receive(&mut self, q: &mut Events) {
        let Some(p) = q.state else {
            return;
        };
        let reset = self.state.is_some_and(|last| {
            p.clock < last.clock || p.scene == Scene::Arrival && last.scene != Scene::Arrival
        });
        if reset {
            self.score.restart();
            self.seed = 86731;
        }
        self.state = Some(p);
        for voice in &mut self.voices {
            voice.update(&p, reset);
        }
        for event in q.queued.drain(..) {
            if self.voices.len() >= LIMIT {
                break;
            }
            self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let mut v = fx::Voice::new(event, self.seed);
            v.update(&p, false);
            self.voices.push(v);
        }
    }

    fn next(&mut self) -> Vec2 {
        self.sample += 1;
        let Some(p) = self.state else {
            return Vec2::ZERO;
        };
        self.gain = if p.mute {
            (self.gain - 1. / 576.).max(0.)
        } else {
            (self.gain + 1. / 1152.).min(1.)
        };
        let duck = self.duck.follow(p.duck, 0.00076);
        let effects = self.effects.follow(p.gain, 0.002);
        let music = self.music.follow(p.score_gain, 0.001);
        let echo = self.echo.follow(p.room.reflection, 0.00032);
        let mut dry = Vec2::ZERO;
        let mut send = Vec2::ZERO;
        let busy = self.voices.iter().any(fx::Voice::prominent);
        let focus = self.focus.follow(
            if busy { 0.76 } else { 1. },
            if busy { 0.003 } else { 0.00014 },
        );
        self.voices.retain_mut(|v| {
            let frame = v.next(duck);
            dry += frame;
            send += frame * v.reverb;
            v.alive()
        });
        let rain = self.weather.next(&p.room);
        let notes = self.score.next(p.music) * (music * focus * duck.sqrt() * 1.16);
        let room = self.space.next(
            send * effects + notes * 0.81 + rain * effects * 0.12 * duck,
            echo,
        );
        let mix = (dry + rain * duck * focus) * effects + notes + room;
        self.master.stage(mix * 1.21) * self.gain
    }
}

#[derive(Default)]
pub struct FilmAudio {
    mixer: Mixer,
    events: Events,
    bytes: Vec<u8>,
}
impl FilmAudio {
    #[cfg(test)]
    pub fn preroll(&mut self, g: &Game) {
        self.frame(g);
        self.bytes.clear();
    }

    pub fn frame(&mut self, g: &Game) {
        self.events.send(g);
        self.mixer.receive(&mut self.events);
        for _ in 0..HZ / 30 {
            for channel in self.mixer.next().to_array() {
                self.bytes
                    .extend(((channel * 32767.).round() as i16).to_le_bytes());
            }
        }
    }

    pub fn save(&self, path: &Path) {
        use std::io::{BufWriter, Write};
        let len = self.bytes.len() as u32;
        let mut b = b"RIFF".to_vec();
        b.extend((len + 36).to_le_bytes());
        b.extend(b"WAVEfmt ");
        b.extend(16u32.to_le_bytes());
        b.extend(1u16.to_le_bytes());
        b.extend(2u16.to_le_bytes());
        b.extend(HZ.to_le_bytes());
        b.extend((HZ * 4).to_le_bytes());
        b.extend(4u16.to_le_bytes());
        b.extend(16u16.to_le_bytes());
        b.extend(b"data");
        b.extend(len.to_le_bytes());
        let mut stream = BufWriter::new(std::fs::File::create(path).expect("Create WAV"));
        stream
            .write_all(&b)
            .and_then(|()| stream.write_all(&self.bytes))
            .and_then(|()| stream.flush())
            .expect("Write game audio");
    }
}

#[cfg(test)]
mod tests;
