//! The playable investigator. World facing, gait direction and camera azimuth
//! are independent so a turn, a strafe and a projection change keep the same
//! foot planted. All drawings register at the ear and the ground contact.
use crate::{game::Game, sidearm};
use agency_camera_study::{
    agent::AgentArt,
    ink::*,
    lens::{EAR, FOOT, Rig, smooth},
};
use bevy::prelude::*;

const HAIR: Ink = 0x100f1b;
const LOCK: Ink = 0x252233;
const RIM: Ink = 0x534259;
const SKIN: Ink = 0xb76b43;
const LIT: Ink = 0xe39758;
const UMBER: Ink = 0x76372a;
const NAVY: Ink = 0x0f2030;
const WOOL: Ink = 0x1d394b;
const FOLD: Ink = 0x2c5161;
const EDGE: Ink = 0x568093;
const SAFFRON: Ink = 0xe18429;
const X: i32 = 36;
const EAR_Y: i32 = 9;
const SOLE: i32 = 56;

fn boot(p: &mut Plate, x: i32, y: i32, toe: i32, near: bool) {
    let ox = x - 2 + toe.min(0) * 3;
    let w = 5 + toe.abs() * 3;
    p.rect(x - 2, y - 9, 5, 8, VOID);
    p.rect(ox, y - 4, w, 4, VOID);
    p.rect(x - 1, y - 8, 3, 6, 0x563331);
    p.line(x - 1, y - 8, x - 1, y - 4, 0x965537);
    p.line(x - 2, y - 7, x + 1, y - 7, 0x291c28);
    p.rect(
        ox + 1,
        y - 3,
        w - 2,
        2,
        if near { 0x8b4a30 } else { 0x58302b },
    );
    p.rect(ox + 1, y - 3, 3, 1, if near { 0xc07a48 } else { 0x8b5033 });
    p.dot(x - 1, y - 7, BRASS);
    p.dot(if toe < 0 { ox } else { ox + w - 1 }, y - 4, 0x281c22);
}

fn bag(p: &mut Plate, x: i32, y: i32, side: i32) {
    let x = x - 5;
    p.poly(
        VOID,
        &[
            (x, y),
            (x + 9, y - 1),
            (x + 11, y + 1),
            (x + 11, y + 9),
            (x + 8, y + 11),
            (x, y + 10),
        ],
    );
    p.rect(x + 1, y, 9, 9, 0x763e2b);
    p.rect(x + 2, y + 3, 7, 6, 0xb46837);
    p.rect(x + 1, y + 1, 9, 4, 0x653326);
    p.rect(x + 1, y, 8, 4, 0xd28b49);
    p.rect(x + 1, y, 6, 1, 0xf6c479);
    p.line(x + 2, y + 3, x + 8, y + 3, 0xf1af5e);
    p.line(x + 1, y + 5, x + 1, y + 8, 0xffc676);
    p.rect(x + 4 + side, y + 2, 2, 5, 0x633127);
    p.rect(x + 4 + side, y + 4, 2, 2, BRASS);
    p.dot(x + 4 + side, y + 4, BONE);
    p.line(x + 3, y + 8, x + 8, y + 8, 0x8a452b);
}

// Both hands swing from the shoulder. The bag strap is drawn independently,
// so the brass catch never changes hips when the actor turns.
fn sleeve(p: &mut Plate, shoulder: IVec2, hand: IVec2, near: bool) {
    let mid = (shoulder + hand) / 2 + ivec2(0, if hand.y - shoulder.y < 6 { 3 } else { 1 });
    for (w, color) in [(3, VOID), (2, if near { WOOL } else { NAVY })] {
        for (a, b) in [(shoulder, mid), (mid, hand - ivec2(0, 1))] {
            for i in 0..=10 {
                let at = a + (b - a) * i / 10;
                p.oval(at.x, at.y, w, w, color);
            }
        }
    }
    if near {
        p.line(shoulder.x - 2, shoulder.y, mid.x - 2, mid.y, FOLD);
        p.line(shoulder.x - 2, shoulder.y, shoulder.x, shoulder.y - 2, EDGE);
        p.line(mid.x - 2, mid.y + 1, mid.x, mid.y, FOLD);
        p.dot(mid.x - 2, mid.y, BRASS);
    }
    p.rect(hand.x - 2, hand.y - 2, 5, 2, VOID);
    p.rect(hand.x - 1, hand.y - 2, 3, 1, FOLD);
    p.dot(hand.x - 1, hand.y - 2, GOLD);
    p.rect(hand.x - 2, hand.y, 5, 4, VOID);
    p.rect(hand.x - 1, hand.y, 3, 3, UMBER);
    p.rect(hand.x - 1, hand.y, 2, 2, SKIN);
    p.dot(hand.x - 1, hand.y, LIT);
}

fn head(p: &mut Plate, x: i32, y: i32, side: i32, front: bool, profile: bool, blink: bool) {
    let bun_x = x - if side == 0 {
        4
    } else if profile {
        side * 6
    } else {
        side * 5
    };
    let bun = |p: &mut Plate| {
        p.oval(bun_x, y + 1, 4, 4, HAIR);
        p.oval(bun_x - 1, y, 3, 3, LOCK);
        p.oval(bun_x, y + 1, 3, 2, HAIR);
        p.dot(bun_x - 3, y - 1, BRASS);
        p.dot(bun_x - 4, y, GOLD);
        p.dot(bun_x - 4, y + 1, BRASS);
        p.rect(bun_x - 1, y - 2, 5, 2, 0x683823);
        p.rect(bun_x - 1, y - 2, 5, 1, GOLD);
        p.dot(bun_x, y - 2, BONE);
    };
    if front || profile {
        bun(p);
    }
    p.oval(x, y - 2, 6, 6, HAIR);
    p.oval(x, y - 3, 5, 4, LOCK);
    p.oval(x + 1, y - 2, 5, 4, HAIR);
    p.line(x - 5, y - 4, x - 2, y - 7, RIM);
    p.line(x - 1, y - 7, x + 2, y - 7, RIM);
    p.line(x - 5, y - 5, x - 3, y - 7, BRASS);
    p.line(x - 2, y - 8, x, y - 8, GOLD);
    p.dot(x + 1, y - 8, 0xf5c47b);
    p.line(x + 3, y - 6, x + 5, y - 4, 0x403548);
    p.line(x, y - 6, x - 3, y - 3, 0x353244);
    p.line(x + 4, y - 4, x + 1, y, LOCK);
    let dir = if side == 0 { 1 } else { side };
    if front {
        let a = x + side * 2;
        p.oval(a, y, 5, 5, HAIR);
        p.oval(a, y, 4, 4, UMBER);
        p.oval(a, y - 1, 4, 4, SKIN);
        p.oval(a - 1, y - 1, 3, 3, LIT);
        p.line(a - 3, y - 3, a - 1, y - 4, 0xffbf7d);
        p.line(a - 4, y - 3, a, y - 5, HAIR);
        p.line(a, y - 5, a + 4, y - 3, HAIR);
        p.line(a - 4, y - 4, a - 4, y - 2, HAIR);
        for edge in [-1, 1] {
            if side == edge {
                continue;
            }
            let e = a + 4 * edge;
            p.line(e, y - 1, e, y + 1, SKIN);
            p.dot(e, y + 2, GOLD);
        }
        for d in [-1, 1] {
            let b = a + 2 * d + side;
            p.line(b - 1, y - 2, b, y - 2, UMBER);
            p.dot(b, y, HAIR);
            p.dot(b - dir, y, if blink { HAIR } else { 0xf4c281 });
            if !blink {
                p.dot(b, y - 1, 0x5d2d29);
            }
        }
        p.dot(a + side, y + 1, 0xffbc74);
        p.line(a - 1 + side, y + 2, a + 1 + side, y + 2, 0x85332a);
        p.dot(a, y + 3, 0xcf7b48);
    } else if profile {
        let a = x + 4 * dir;
        p.rect(a - 2, y - 3, 4, 6, UMBER);
        p.rect(a - 1, y - 3, 3, 5, SKIN);
        p.line(a + dir, y - 3, a + dir, y + 2, LIT);
        p.dot(a + dir, y - 1, HAIR);
        p.dot(a + dir * 2, y, LIT);
        p.dot(a + dir, y + 1, UMBER);
        p.line(a - dir * 2, y + 3, a, y + 3, UMBER);
        p.line(a - dir * 2, y - 3, a + dir, y - 4, LOCK);
        p.line(a - dir * 2, y - 2, a - dir * 3, y + 1, HAIR);
        p.line(a - 4 * dir, y - 1, a - 4 * dir, y + 1, SKIN);
        p.dot(a - dir * 4, y + 2, GOLD);
    } else {
        p.line(x + dir * 5, y - 1, x + dir * 5, y + 2, UMBER);
        p.dot(x + dir * 5, y, SKIN);
        p.dot(x + dir * 5, y + 2, GOLD);
        if side != 0 {
            p.line(x + dir * 6, y - 1, x + dir * 6, y + 1, SKIN);
            p.dot(x + dir * 7, y, LIT);
        }
        p.line(x + dir * 4, y - 3, x, y + 1, LOCK);
        bun(p);
    }
}

struct Survey {
    ink: Plate,
    tip: IVec2,
}

fn survey(g: &Game, view: &Rig) -> Survey {
    pose(g, view.pitch, view.yaw, g.facing, g.motion)
}

/// Draw the actor as viewed from the other side of the glass. Reverse the
/// yaw before flipping the drawing so the satchel and hands change sides.
pub fn reflection(g: &Game, view: &Rig) -> Plate {
    let mut p = pose(g, view.pitch, -view.yaw, -g.facing, -g.motion).ink;
    for row in p.px.chunks_mut(p.w as usize) {
        row.reverse();
        for c in row {
            if *c != 0 {
                *c = mix(*c, 0x263848, 0.30);
            }
        }
    }
    p
}

fn pose(g: &Game, pitch: f32, yaw: f32, facing: Vec2, velocity: Vec2) -> Survey {
    let mut p = Plate::new(72, 60, 0);
    let rotate = Vec2::from_angle(yaw);
    let face = rotate.rotate(facing);
    let motion = rotate.rotate(velocity);
    let turn_threshold = if g.lens > 0.2 { 0.095 } else { 0.36 };
    let side = if face.x.abs() < turn_threshold {
        0
    } else {
        face.x.signum() as i32
    };
    let front = face.y > 0.38;
    let profile = face.y.abs() <= 0.38;
    let angle = (g.stride * 4.).round() * std::f32::consts::FRAC_PI_4;
    let swing = if g.walking { angle.sin() } else { 0. };
    let rise = if g.walking { angle.cos() } else { 0. };
    let up = (rise.abs() * if g.running { 2. } else { 1. }).round() as i32;
    let armed = g.armed() && (g.aiming || g.ready > 0. || g.lens > 0.35 || g.threat());
    let width = if profile {
        1
    } else if side != 0 {
        3
    } else {
        4
    };
    let right = if front { -1 } else { 1 };
    let near = if side < 0 { -right } else { right };
    let hip = if front { 1 } else { -1 };
    let lean = if armed {
        side
    } else {
        (motion.x * if g.running { 2.6 } else { 1.3 }).round() as i32
    };
    let chest = X + lean;
    let mut feet = [(0, 0, 0); 2];
    for (idx, d) in [-1, 1].into_iter().enumerate() {
        let a = swing * d as f32;
        let gap = if armed { 1 } else { 0 };
        let strafe = armed && face.dot(motion).abs() < 0.65;
        let reach = if strafe {
            4.
        } else if g.running {
            13.
        } else {
            10.
        };
        let x = X + d * (width + gap) + (motion.x * a * reach).round() as i32;
        let y = SOLE + (motion.y * a * 3.).round() as i32
            - ((d as f32 * rise).max(0.) * 3.).round() as i32;
        feet[idx] = (x, y, d);
    }
    feet.sort_by_key(|&(_, y, _)| y);
    for (x, y, d) in feet {
        let bend = (rise * d as f32).max(0.);
        let knee =
            X + d * width + (x - X - d * width) / 2 + side + (motion.x * bend * 3.).round() as i32;
        let lit = d == near || !profile;
        p.poly(
            VOID,
            &[
                (X + d * width - 4, 33),
                (X + d * width + 4, 33),
                (knee + 3, 43),
                (x + 2, y - 4),
                (x - 2, y - 4),
                (knee - 3, 44),
            ],
        );
        p.line(
            knee - 1,
            40,
            x - 1,
            y - 6,
            if lit { 0x544052 } else { 0x28283b },
        );
        p.line(knee, 41, x, y - 5, 0x332d3c);
        p.line(
            knee - 2,
            42,
            knee,
            43,
            if lit { 0x75535b } else { 0x3c3346 },
        );
        p.line(knee + 1, 42, x + 1, y - 7, 0x241e2a);
        boot(&mut p, x, y, side, lit);
    }
    let arm = |d: i32| {
        let shoulder = ivec2(chest + d * if profile { 3 } else { 7 }, 18 - up);
        let sway = (motion.x * swing * d as f32 * if g.running { 8. } else { 6. }).round() as i32;
        let raised = d == right;
        let hand = if raised && armed {
            let kick = if g.flash > 0.06 { 2 } else { 0 };
            ivec2(
                chest
                    + if side != 0 {
                        side * if profile { 16 } else { 12 }
                    } else {
                        d * 9
                    },
                if front {
                    23
                } else if profile {
                    18
                } else {
                    15
                } - up
                    - kick,
            )
        } else {
            let reach = (motion.y * swing * d as f32 * 2.8).round() as i32;
            ivec2(
                chest + d * if profile { 2 } else { 9 } - sway,
                30 - up - reach - sway.abs() / 3 - if g.running { 3 } else { 0 },
            )
        };
        (shoulder, hand, armed && raised)
    };
    let mut tip = ivec2(chest, 18);
    let draw_arm = |p: &mut Plate, d: i32, tip: &mut IVec2| {
        let (a, b, raised) = arm(d);
        sleeve(p, a, b, d == near || !profile);
        if raised {
            // Foreshorten the small drawing along the same projected
            // heading as the actor. This also registers the flash in a turn.
            let dx = side * ((face.x.abs() * 6.5).round() as i32).max(3);
            let dy = (face.y * pitch.sin() * 6.5).round() as i32 - i32::from(g.flash > 0.06);
            let (x, y) = sidearm::small(p, b.x, b.y, dx, dy);
            *tip = ivec2(x, y);
        }
    };
    let satchel = |p: &mut Plate| {
        bag(
            p,
            X + hip * if profile { 3 } else { 8 } + (swing * 1.4) as i32,
            30 - up + (rise * 0.95).round() as i32,
            side,
        )
    };
    if profile && side > 0 {
        satchel(&mut p);
    }
    draw_arm(&mut p, -near, &mut tip);
    let a = if profile {
        6
    } else if side != 0 {
        8
    } else {
        9
    };
    let hem = if profile { 8 } else { 11 };
    let tail =
        (swing * 2.).round() as i32 - (motion.x * if g.running { 4. } else { 2. }).round() as i32;
    let h = 42 - up;
    let c = chest;
    p.poly(
        VOID,
        &[
            (c - a, 19 - up),
            (c - 5, 13 - up),
            (c + 5, 13 - up),
            (c + a, 18 - up),
            (X + a - 2, 28),
            (X + hem + tail, h),
            (X + 4, h + 2),
            (X, h - 1),
            (X - 5, h + 2),
            (X - hem + tail, h),
            (X - a + 2, 28),
        ],
    );
    p.poly(
        WOOL,
        &[
            (c - a + 1, 18 - up),
            (c - 4, 14 - up),
            (c + 4, 14 - up),
            (c + a - 1, 18 - up),
            (X + a - 3, 27),
            (X + hem - 2 + tail, h - 1),
            (X + 4, h),
            (X, h - 3),
            (X - 6, h),
            (X - hem + 2 + tail, h - 1),
            (X - a + 3, 27),
        ],
    );
    p.poly(
        NAVY,
        &[
            (c + 1, 20 - up),
            (c + a - 2, 18 - up),
            (X + a - 3, 27),
            (X + hem - 2 + tail, h - 1),
            (X + 4, h),
            (X + 2, 32),
            (X, h - 4),
            (X - 3, h),
            (X - 1, 29),
        ],
    );
    p.poly(
        FOLD,
        &[
            (c - a + 1, 18 - up),
            (c - 3, 15 - up),
            (c + 3, 17 - up),
            (c - 3, 20 - up),
            (X - a + 3, 24),
        ],
    );
    p.poly(
        FOLD,
        &[
            (X - a + 3, 30),
            (X - 3, 29),
            (X - 5 + tail, h - 2),
            (X - hem + 2 + tail, h - 1),
        ],
    );
    p.line(c - a, 19 - up, c - 4, 14 - up, EDGE);
    p.line(X - a + 2, 31, X - hem + 1 + tail, h - 2, EDGE);
    p.line(X + 2, 31, X + 4 + tail, h - 2, 0x335062);
    p.line(X + 4 + tail, h, X + hem - 2 + tail, h - 1, FOLD);
    p.line(X - hem + 3 + tail, h - 2, X - 5 + tail, h - 2, 0x376478);
    p.line(c - a, 19 - up, c - 6, 16 - up, 0x94a09a);
    p.rect(X - a + 2, 26 - up, 2 * a - 4, 3, VOID);
    p.line(X - a + 3, 26 - up, X + a - 4, 26 - up, 0x5b4240);
    if front {
        p.poly(
            NAVY,
            &[(c - 5, 14 - up), (c + 5, 14 - up), (c + side * 2, 23 - up)],
        );
        p.line(c - 5, 16 - up, c + side * 2, 22 - up, EDGE);
        p.line(c + 5, 16 - up, c + side * 2, 22 - up, FOLD);
        p.line(c + 3, 16 - up, c + side * 2, 19 - up, 0x7d7973);
        p.rect(c + 3, 21 - up, 3, 3, 0x543527);
        p.rect(c + 3, 21 - up, 2, 2, BRASS);
        p.dot(c + 3, 21 - up, BONE);
        for y in [23, 31, 36] {
            p.dot(c + side * 2 + 1, y - up, GOLD);
        }
        p.rect(c + side * 2 - 2, 26 - up, 4, 2, BRASS);
        p.rect(c + side * 2 - 1, 26 - up, 2, 1, VOID);
        p.line(c + side * 2, 29 - up, X + tail, h - 3, VOID);
    } else {
        p.line(c - a + 2, 19 - up, c, 21 - up, NAVY);
        p.line(c, 21 - up, c + a - 1, 18 - up, VOID);
        p.dot(c, 20 - up, EDGE);
    }
    p.oval(c, 13 - up, 6, 3, UMBER);
    p.line(c - 4, 15 - up, c + 4, 15 - up, 0xc06429);
    p.line(c - 5, 13 - up, c + 5, 13 - up, SAFFRON);
    p.line(c - 5, 14 - up, c + 4, 14 - up, SAFFRON);
    p.line(c + 4, 14 - up, c + 6, 15 - up, 0xae4924);
    p.dot(c - 4, 13 - up, BONE);
    p.line(c - 3, 14 - up, c + 1, 13 - up, GOLD);
    p.line(c - 7, 16 - up, c - 3, 17 - up, EDGE);
    p.line(c - 6, 16 - up, c + 4, 17 - up, NAVY);
    p.line(c + 4, 17 - up, c + 6, 15 - up, FOLD);
    // An asymmetric cross-body strap, with a buckle and stitched edge.
    let a = ivec2(c - hip * if profile { 3 } else { 6 }, 16 - up);
    let b = ivec2(
        X + hip * if profile { 3 } else { 8 } + (swing * 1.4) as i32,
        32 - up,
    );
    p.line(a.x + 1, a.y, b.x + 1, b.y, 0x623824);
    p.line(a.x, a.y, b.x, b.y, 0xc0864e);
    p.line(a.x - 1, a.y, b.x - 1, b.y, 0xffc977);
    let buckle = a + (b - a) * 2 / 5;
    p.rect(buckle.x - 1, buckle.y - 1, 3, 3, 0x744527);
    p.rect(buckle.x - 1, buckle.y - 1, 2, 2, GOLD);
    p.dot(buckle.x - 1, buckle.y - 1, BONE);
    if !profile || side < 0 {
        satchel(&mut p);
    }
    draw_arm(&mut p, near, &mut tip);
    head(&mut p, c + side, EAR_Y - up, side, front, profile, blink(g));
    Survey { ink: p, tip }
}

fn blink(g: &Game) -> bool {
    (g.clock + 1.5) % 4.7 < 0.10
}

#[derive(Resource)]
pub struct Art {
    close: Plate,
    hand: Plate,
}

impl Default for Art {
    fn default() -> Self {
        let mut close = AgentArt::default().close;
        refine(&mut close);
        Self {
            close,
            hand: sidearm::hand(),
        }
    }
}

fn refine(p: &mut Plate) {
    // Broken bands of cool reflected light describe the sweep into the bun.
    // The few warm edges belong to the same scarf, clasp and hoop as Survey.
    for (a, b, c, d, ink) in [
        (48, 52, 55, 36, 0x484054),
        (55, 36, 70, 23, 0x574962),
        (58, 44, 64, 36, 0x353344),
        (70, 23, 83, 18, 0x4a4255),
        (72, 32, 85, 24, 0x423a50),
        (95, 16, 111, 17, 0x393142),
        (115, 17, 125, 21, 0x423746),
        (84, 44, 98, 31, 0x363145),
        (98, 31, 111, 25, 0x393145),
        (99, 40, 106, 34, 0x252434),
        (87, 60, 84, 68, 0x2c293c),
        (115, 59, 127, 47, 0x342f42),
        (127, 47, 130, 36, 0x393245),
        (123, 61, 134, 52, 0x3c3246),
        (130, 27, 142, 36, 0x413548),
        (142, 36, 149, 48, 0x30293d),
        (113, 79, 126, 67, 0x332c3b),
        (105, 91, 116, 81, 0x1b1729),
        (94, 101, 109, 92, 0x2a2030),
        (147, 58, 143, 67, 0x302639),
        (40, 82, 55, 76, 0x443b50),
        (31, 89, 38, 80, 0x433949),
        (31, 97, 36, 105, 0x322c42),
        (38, 108, 44, 111, 0x282033),
        (56, 112, 68, 101, 0x373045),
        (68, 101, 71, 91, 0x262335),
        (42, 93, 46, 86, 0x30293e),
        (74, 77, 80, 86, 0x302c3d),
        (76, 103, 72, 111, 0x292234),
    ] {
        p.line(a, b, c, d, ink);
    }
    p.line(66, 21, 81, 15, 0x76553f);
    p.line(49, 35, 56, 28, 0xffd082);
    p.line(44, 49, 46, 42, BRASS);
    p.line(33, 75, 40, 71, 0xb7783a);
    p.line(25, 95, 26, 100, 0x955634);
    p.line(44, 70, 54, 67, 0x915029);
    p.rect(56, 66, 11, 1, 0xffe893);
    p.rect(57, 69, 12, 1, 0x9e552a);
    p.dot(72, 67, BONE);
    p.line(82, 78, 96, 64, 0x272034);
    p.line(139, 61, 134, 78, HAIR);
    p.line(137, 66, 139, 83, HAIR);
    p.line(139, 83, 135, 90, HAIR);
    // Temple, eyelashes, jaw and reflected amber beneath the ear.
    p.poly(
        0x8f492e,
        &[
            (135, 79),
            (144, 71),
            (149, 71),
            (148, 84),
            (146, 91),
            (141, 97),
            (136, 96),
        ],
    );
    p.poly(
        0xca7645,
        &[
            (140, 84),
            (146, 75),
            (148, 75),
            (146, 86),
            (150, 92),
            (145, 94),
            (143, 102),
            (136, 108),
        ],
    );
    p.line(143, 82, 148, 79, 0x4a2528);
    p.line(145, 84, 150, 83, 0x341c24);
    p.dot(147, 85, 0xffca84);
    p.line(148, 89, 150, 92, 0xef9d55);
    p.line(143, 99, 146, 98, 0x723127);
    p.line(142, 101, 144, 101, 0xdd8247);
    p.line(138, 108, 142, 104, 0xe0884b);
    p.line(132, 109, 136, 106, 0xb96839);
    p.line(121, 80, 124, 75, 0xffb563);
    p.line(125, 77, 130, 78, 0x7a3728);
    p.line(125, 83, 126, 88, 0x8c452c);
    p.line(123, 84, 125, 90, 0xde874d);
    p.oval(127, 96, 4, 5, 0x421f22);
    p.oval(127, 95, 3, 5, 0xd4833a);
    p.oval(127, 95, 2, 4, GOLD);
    p.oval(127, 95, 1, 3, 0x692d22);
    p.line(125, 93, 125, 96, BONE);
    p.line(127, 99, 129, 98, 0xffefb6);
    p.poly(
        0x653028,
        &[(92, 112), (101, 105), (98, 119), (110, 126), (94, 125)],
    );
    p.line(118, 128, 129, 117, 0x914627);
    p.line(49, 129, 67, 134, 0xffdc89);
    p.line(78, 134, 95, 133, 0xf49e38);
    p.line(95, 133, 116, 137, 0xf9ac48);
    p.line(53, 142, 73, 138, 0xb45224);
    p.line(76, 138, 97, 140, 0xbc5924);
    p.line(117, 144, 136, 152, 0x743326);
    p.line(116, 141, 126, 142, 0xf4a041);
    p.poly(
        0xffc960,
        &[(47, 128), (73, 133), (58, 133), (50, 131), (39, 141)],
    );
    p.line(35, 142, 42, 134, 0xffd984);
    // A dark fold continues under the projecting storm flap. The original
    // study cropped this side above the bridge pose, leaving a triangular
    // gap when our camera travels farther in.
    p.poly(VOID, &[(14, 172), (44, 173), (20, 212), (6, 224), (8, 189)]);
    p.poly(
        NAVY,
        &[(16, 173), (40, 174), (23, 201), (7, 219), (10, 189)],
    );
    p.poly(0x254557, &[(14, 176), (28, 176), (20, 183), (11, 196)]);
    p.poly(0x182e41, &[(9, 201), (23, 184), (32, 181), (8, 211)]);
    p.line(10, 193, 15, 182, 0x477280);
    p.line(9, 204, 22, 185, 0x2f5062);
    p.line(15, 173, 36, 174, 0x152131);
    p.line(28, 186, 35, 174, 0x476878);
    p.line(11, 212, 19, 200, 0x567b87);
    // Folded storm collar, seams, shoulder panel and saddle stitching.
    for (x, y, dx, dy, c) in [
        (15, 179, 38, 157, 0x688290),
        (40, 157, 52, 153, 0x61909a),
        (63, 154, 115, 158, 0x4b6f7b),
        (116, 158, 143, 161, 0x36576a),
        (37, 193, 79, 185, 0x2d505f),
        (82, 185, 109, 178, 0x355765),
        (110, 178, 138, 178, 0x2b4b59),
        (39, 197, 85, 188, 0x0e1c29),
        (24, 205, 65, 203, 0x091b29),
        (66, 204, 107, 192, 0x091b29),
        (24, 209, 70, 205, 0x345765),
        (71, 205, 109, 194, 0x345765),
        (28, 219, 44, 215, 0x375963),
        (74, 236, 117, 209, 0x304f60),
        (112, 209, 137, 199, 0x3f6070),
        (123, 241, 146, 216, 0xf8cc83),
    ] {
        p.line(x, y, dx, dy, c);
    }
    for n in 0..22 {
        let x = 28 + 4 * n;
        let y = if n < 11 { 204 - n / 3 } else { 200 - (n - 11) };
        p.rect(x, y, 2, 1, 0x47717c);
    }
    for n in 0..38 {
        let x = 128 - 2 * n;
        let y = 256 + 4 * n;
        p.line(x, y, x - 1, y + 1, 0x805232);
        p.line(x - 18, y, x - 19, y + 1, 0xffda91);
    }
    p.poly(0x41302a, &[(95, 281), (133, 298), (116, 332), (79, 315)]);
    p.poly(0xbc7737, &[(96, 284), (130, 299), (115, 329), (82, 314)]);
    p.poly(0xf1bc66, &[(97, 285), (129, 299), (126, 304), (92, 290)]);
    p.poly(0x604032, &[(99, 292), (123, 303), (113, 322), (90, 311)]);
    p.poly(0xc6945c, &[(100, 294), (121, 303), (111, 320), (92, 311)]);
    p.line(96, 286, 84, 312, BONE);
    p.line(108, 301, 103, 314, 0x67412f);
    p.line(109, 301, 104, 314, GOLD);
    p.line(110, 301, 106, 308, BONE);
}

// Screen-space registration of both sources on the depth-tested character card.
struct Frame {
    ear: Vec2,
    sole: Vec2,
    density: f32,
    sx: f32,
    sy: f32,
    phase: f32,
    crown: f32,
    blink: bool,
    eye_light: bool,
    bob: Vec2,
    arm: Vec2,
    turn: Vec2,
}

const HINGE: Vec2 = vec2(74., 67.);
const ARM_SCALE: f32 = 0.92;
const PIVOT: Vec2 = vec2(90., 86.);
impl Frame {
    fn new(g: &Game, r: &Rig, feet: Vec3) -> Self {
        let head = feet + EAR - FOOT;
        let ear = r.project(head);
        let sole = r.project(feet);
        let density = r.density(head);
        let phase = std::f32::consts::PI * g.stride;
        let (sway, bounce) = if g.walking {
            (phase.sin() * 2.4, phase.cos().abs() * -3.6)
        } else {
            (g.clock * 1.4).sin_cos()
        };
        let kick = (g.flash / crate::combat::FLASH_TIME).powi(2);
        let bob = vec2(sway.round(), bounce.round() - kick * 1.5);
        let elevation = (g.reticle.y - 144.).clamp(-112., 88.);
        let arm = vec2(
            93. - kick * 3.,
            66. + elevation * 0.24 + (g.clock * 2.1).sin() - kick * 4.,
        );
        let turn = Vec2::from_angle(elevation * 0.0032 - kick * 0.13);
        Self {
            ear,
            sole,
            density,
            sx: density / (32. + 14. * smooth((g.lens - 0.15) / 0.43)),
            sy: (sole.y - ear.y) / (SOLE - EAR_Y) as f32,
            phase: g.lens,
            crown: 1. - 0.38 * smooth((g.lens - 0.17) / 0.41),
            bob,
            arm,
            turn,
            blink: blink(g),
            eye_light: g.flash > 0.08,
        }
    }

    // The head, hand and shoulder need detail as soon as they exceed the
    // walk sprite's native size. Keep the skirt, satchel and legs registered
    // to the soles until the camera has passed them.
    fn coverage(&self, dy: f32) -> f32 {
        let row = 72. + dy * 504. / self.density;
        let start = 0.515 + 0.142 * smooth((row - 193.) / 270.);
        smooth((self.phase - start) / 0.068)
    }
    fn near(&self, art: &Art, xy: Vec2) -> Ink {
        let at = xy * (504. / self.density) - self.bob;
        let h = (at.y + 72.).floor() as i32;
        let u = (at.x + 102.).floor() as i32;
        if (145..149).contains(&u) && (84..86).contains(&h) {
            if self.blink {
                return if h == 85 { 0x8f492e } else { 0xca7645 };
            }
            if self.eye_light && h == 85 && u == 147 {
                return 0xfff7db;
            }
        }
        let body = art.close.get(u, h.min(art.close.h - 1));
        if body != 0 {
            return body;
        }
        let uv = vec2(self.turn.x, -self.turn.y).rotate(at - self.arm) / ARM_SCALE + HINGE;
        art.hand.get(uv.x.floor() as i32, uv.y.floor() as i32)
    }
    fn far(&self, pose: &Survey, xy: Vec2) -> Ink {
        let shift = (self.sole.x - self.ear.x) * (xy.y / (self.sole.y - self.ear.y)).clamp(0., 1.);
        let u = (X as f32 + 0.5 + (xy.x - shift) / self.sx).floor() as i32;
        let scale = if xy.y < 0. {
            self.sy * self.crown
        } else {
            self.sy
        };
        let v = (EAR_Y as f32 + xy.y / scale).floor() as i32;
        pose.ink.get(u, v)
    }
}

// Sample the practical lights once per pose. The same stepped colors fall
// across the walk cycle and the shoulder drawing. Keep silhouette highlights
// one world pixel wide, even at the end of the move.
struct Lighting {
    warm: f32,
    cool: f32,
    side: i32,
    flash: f32,
}

impl Lighting {
    fn at(g: &Game, r: &Rig) -> Self {
        let lights = g.scene.lighting();
        let delta = lights
            .map(|p| p - g.player)
            .into_iter()
            .min_by(|a, b| a.length_squared().total_cmp(&b.length_squared()))
            .unwrap();
        let intensity = smooth(1. - delta.length() / 5.3);
        let warm = (intensity * 8.).round() / 8.;
        let cool = if g.outdoor() {
            1. - 0.77 * warm
        } else {
            0.42 * (1. - warm)
        };
        let side = if Vec2::from_angle(r.yaw).rotate(delta).x >= 0. {
            1
        } else {
            -1
        };
        Self {
            warm,
            cool,
            side,
            flash: (g.flash / crate::combat::FLASH_TIME).powi(2),
        }
    }

    fn apply(&self, p: &mut Plate, start: IVec2, end: IVec2, frame: &Frame) {
        let scale = 504. / frame.density;
        let flash_at = frame.arm
            + frame.bob
            + frame
                .turn
                .rotate(vec2(sidearm::TIP.0 as f32, sidearm::TIP.1 as f32) - HINGE)
                * ARM_SCALE;
        for y in start.y..end.y {
            for x in start.x..end.x {
                let mut c = p.get(x, y);
                if c == 0 {
                    continue;
                }
                let uv = (vec2(x as f32, y as f32) - PIVOT) * scale;
                let top = p.get(x, y - 1) == 0;
                let lit = p.get(x + self.side, y) == 0;
                let right = p.get(x + 1, y) == 0;
                let glancing = top || p.get(x - self.side, y - 1) == 0;
                let upper = if uv.y < 18. {
                    1.
                } else if uv.y < 170. {
                    0.77
                } else {
                    0.44
                };
                let value = (((c >> 16) & 255) + ((c >> 8) & 255) + (c & 255)) as f32 / 765.;
                let k = self.warm * upper;
                c = mix(c, 0x39759d, self.cool * (0.032 + 0.107 * value));
                c = mix(c, 0xffb562, k * value * 0.245);
                if glancing {
                    c = mix(
                        c,
                        0x79b7cf,
                        self.cool * upper * if top { 0.54 } else { 0.30 },
                    );
                }
                if top || lit {
                    c = mix(c, 0xffb85a, k * if top && lit { 0.82 } else { 0.49 });
                }
                if self.flash > 0. {
                    let near = if frame.phase > 0.54 {
                        ((1. - uv.distance(flash_at) / 199.).clamp(0., 1.) * 6.).round() / 6.
                    } else if uv.y < 190. {
                        0.62
                    } else {
                        0.12
                    };
                    let edge = if top || right { 0.62 } else { 0. };
                    c = mix(
                        c,
                        0xffd280,
                        self.flash * near * (value * 0.8 + 0.035 + edge),
                    );
                }
                p.dot(x, y, c);
            }
        }
    }
}

pub fn flash_origin(g: &Game, r: &Rig) -> IVec2 {
    let frame = Frame::new(g, r, crate::shot::point(g.player, 0., g.scene));
    let tip = if frame.coverage(0.) >= 0.5 {
        let (x, y) = sidearm::TIP;
        let hand = frame.turn.rotate(vec2(x as f32, y as f32) - HINGE) * ARM_SCALE + frame.arm;
        (hand + frame.bob) * frame.density / 504.
    } else {
        let delta = (survey(g, r).tip - ivec2(X, EAR_Y)).as_vec2();
        let dy = (delta.y + 0.5) * frame.sy * if delta.y < 0. { frame.crown } else { 1. };
        let shift =
            (frame.sole.x - frame.ear.x) * (dy / (frame.sole.y - frame.ear.y)).clamp(0., 1.);
        vec2(delta.x * frame.sx + shift, dy)
    };
    (frame.ear.round() + tip.round()).as_ivec2()
}

pub fn card(g: &Game, r: &Rig, feet: Vec3, art: &Art) -> (Plate, Transform) {
    let frame = Frame::new(g, r, feet);
    let pose = (frame.phase < 0.73).then(|| survey(g, r));
    let mut image = Plate::new(256, 400, 0);
    let corner = frame.ear.round() - PIVOT;
    let start = (-corner).as_ivec2().max(IVec2::ZERO);
    let end = (ivec2(480, 270) - corner.as_ivec2()).min(ivec2(image.w, image.h));
    for y in start.y..end.y {
        let coverage = frame.coverage(y as f32 + 0.5 - PIVOT.y);
        for x in start.x..end.x {
            let raw = vec2(x as f32, y as f32);
            let xy = raw + 0.5 - PIVOT;
            let pixel = (corner + raw).as_ivec2();
            let c = if let Some(pose) = &pose
                && threshold(pixel.x, pixel.y) >= coverage
            {
                frame.far(pose, xy)
            } else {
                frame.near(art, xy)
            };
            if c != 0 {
                image.dot(x, y, c);
            }
        }
    }
    Lighting::at(g, r).apply(&mut image, start, end, &frame);
    let size = vec2(image.w as f32, image.h as f32);
    let center = corner + size * 0.5 - frame.ear;
    // At the shoulder the player's sleeve is in the foreground. Move the
    // card along the projection rays to clear geometry behind the agent.
    // Preserve the raster position and size as the depth changes.
    let head = feet + EAR - FOOT;
    let local = r.transform.rotation.inverse() * (head - r.transform.translation);
    let depth = (-local.z).lerp(0.047, smooth((g.lens - 0.4) / 0.30));
    let factor = r.lens.divisor(depth) / r.lens.divisor(-local.z);
    let offset = (local.truncate() + center * vec2(1., -1.) / frame.density) * factor;
    let tr = Transform {
        translation: r.transform.translation + r.transform.rotation * offset.extend(-depth),
        rotation: r.transform.rotation,
        scale: (size * (factor / frame.density)).extend(1.),
    };
    (image, tr)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        game::{ENTRY as MARK, Scene},
        shot,
    };

    #[test]
    fn near_coat_stays_solid_under_the_storm_flap() {
        let art = Art::default();
        for y in 173..=224 {
            for x in 15..=146 {
                assert_ne!(art.close.get(x, y), 0, "coat gap at ({x},{y})");
            }
        }
        let mut g = Game::default();
        g.scene = Scene::Lobby;
        g.player = MARK;
        g.aiming = true;
        g.lens = 1.;
        let feet = shot::point(g.player, 0., g.scene);
        for n in 0..16 {
            g.walking = n >= 8;
            g.stride = n as f32 / 4.;
            g.clock = n as f32 * 0.39;
            let rig = shot::rig(&g);
            let (ink, _) = card(&g, &rig, feet, &art);
            let corner = (Frame::new(&g, &rig, feet).ear.round() - PIVOT).as_ivec2();
            for y in 224..270 {
                for x in 0..114 {
                    assert_ne!(
                        ink.get(x - corner.x, y - corner.y),
                        0,
                        "background showing under shoulder at ({x},{y}) on {n}"
                    );
                }
            }
        }
    }

    #[test]
    fn flash_tracks_the_hand_in_every_direction_and_through_camera_travel() {
        let art = Art::default();
        let mut g = Game::default();
        g.scene = Scene::Crime;
        g.player = MARK;
        g.foe.hp = 0;
        g.aiming = true;
        g.flash = crate::combat::FLASH_TIME;
        let feet = shot::point(g.player, 0., g.scene);
        for i in 0..8 {
            g.pan = (i as f32 - 4.) * std::f32::consts::FRAC_PI_4;
            g.facing = Vec2::from_angle(shot::shoulder() - g.pan).rotate(Vec2::NEG_Y);
            for sample in 0..=24 {
                g.lens = sample as f32 / 24.;
                let view = shot::rig(&g);
                let (ink, _) = card(&g, &view, feet, &art);
                let corner = Frame::new(&g, &view, feet).ear.round() - PIVOT;
                let tip = flash_origin(&g, &view) - corner.as_ivec2();
                assert!(
                    (-2..=2).any(|dy| (-2..=2).any(|dx| ink.get(tip.x + dx, tip.y + dy) != 0)),
                    "Detached flash at direction {i} and frame {sample}"
                );
            }
        }
    }

    #[test]
    #[ignore = "draw all directional sprites, walking and with the sidearm raised"]
    fn investigator_contact_sheet() {
        let mut page = Plate::new(72 * 10, 64 * 8, 0x5b666d);
        for row in 0..8 {
            for col in 0..10 {
                let mut g = Game::default();
                g.scene = Scene::Crime;
                g.player = MARK;
                g.foe.hp = 0;
                g.clock = 1.;
                g.facing =
                    Vec2::from_angle(row as f32 * std::f32::consts::FRAC_PI_4 - shot::yaw(false))
                        .rotate(Vec2::NEG_Y);
                g.motion = g.facing;
                g.walking = (1..=8).contains(&col);
                g.stride = (col - 1) as f32 / 4.;
                g.ready = if col == 9 { 0.3 } else { 0. };
                let pose = survey(&g, &shot::rig(&g));
                let x = 72 * col;
                let y = 64 * row;
                if (row + col) % 2 == 1 {
                    page.rect(x, y, 72, 64, 0x48565f);
                }
                page.oval(x + X, y + SOLE, 14, 4, 0x192732);
                crate::art::stamp(&mut page, &pose.ink, x, y);
            }
        }
        let mut enlarged = Plate::new(page.w * 3, page.h * 3, 0);
        for y in 0..page.h {
            for x in 0..page.w {
                enlarged.rect(x * 3, y * 3, 3, 3, page.get(x, y));
            }
        }
        std::fs::create_dir_all("captures/angles").unwrap();
        enlarged
            .image()
            .try_into_dynamic()
            .unwrap()
            .save("captures/angles/investigator.png")
            .unwrap();
    }
}
