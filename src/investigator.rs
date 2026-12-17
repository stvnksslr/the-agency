//! The playable investigator. World facing, gait direction and camera azimuth
//! are independent so a turn, a strafe and a projection change keep the same
//! foot planted. All drawings register at the ear and the ground contact.
use crate::{game::Game, sidearm};
use agency_camera_study::{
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
    // The large coat includes its own strap and bag all the way down to
    // the hem. Keep only the moving legs from the walk drawing underneath.
    pose(g, view.pitch, view.yaw, g.facing, g.motion, g.lens >= CLOSE)
}

/// Draw the actor as viewed from the other side of the glass. Reverse the
/// yaw before flipping the drawing so the satchel and hands change sides.
pub fn reflection(g: &Game, view: &Rig) -> Plate {
    let mut p = pose(g, view.pitch, -view.yaw, -g.facing, -g.motion, false).ink;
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

// The magazine comes free after the catch clicks and seats at 0.76 s.
// Both camera drawings and the mirror use the simulation clock.
fn handling(g: &Game) -> (f32, f32) {
    let t = crate::combat::RELOAD_TIME - g.reload;
    let reload = smooth(t / 0.24) * smooth(g.reload / 0.29);
    let punch =
        smooth((crate::combat::STRIKE_TIME - g.strike) / 0.12) * smooth((g.strike - 0.52) / 0.4);
    (reload, punch)
}

fn magazine_travel(g: &Game) -> f32 {
    let t = crate::combat::RELOAD_TIME - g.reload;
    smooth((t - 0.07) / 0.29) * smooth((0.76 - t) / 0.31)
}

fn pose(g: &Game, pitch: f32, yaw: f32, facing: Vec2, velocity: Vec2, legs_only: bool) -> Survey {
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
    let swing = if g.walking {
        angle.sin() * if g.creeping { 0.62 } else { 1. }
    } else {
        0.
    };
    let rise = if g.walking { angle.cos() } else { 0. };
    let up = (rise.abs() * if g.running { 2. } else { 1. }).round() as i32;
    let (reload, punch) = handling(g);
    let armed =
        g.armed() && (g.aiming || g.flash > 0. || g.lens > 0.35 || g.reload > 0. || punch > 0.);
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
        side + (face.x * punch * 3.).round() as i32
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
    if legs_only {
        return Survey {
            ink: p,
            tip: IVec2::ZERO,
        };
    }
    // Bring the hands together as the camera moves in. The mirror keeps
    // this full-length drawing even when the player sees the close pose.
    let join = if armed {
        smooth((g.lens - 0.12) / (CLOSE - 0.12))
            .max(reload)
            .max(punch)
    } else {
        0.
    };
    let elevation = if join > 0. {
        witness::sightline(g, &Rig::at(1.)).1
    } else {
        0.
    };
    let kick = if g.flash > 0.06 { 2 } else { 0 };
    let together = vec2(
        chest as f32 + (14. + 5. * punch) * face.x + 7. * (-face.y).max(0.),
        (18 - up - kick) as f32 + (2. + 4. * punch) * face.y + 5. * elevation,
    )
    .lerp(
        vec2((chest + 7 * right + 4 * side) as f32, (22 - up) as f32),
        reload,
    );
    let arm = |d: i32| {
        let shoulder = ivec2(chest + d * if profile { 3 } else { 7 }, 18 - up);
        let sway = (motion.x * swing * d as f32 * if g.running { 8. } else { 6. }).round() as i32;
        let raised = d == right;
        let hand = if raised && armed {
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
        let drop = if raised { 0. } else { magazine_travel(g) * 7. };
        let hand = hand
            .as_vec2()
            .lerp(together + vec2(d as f32, drop), join)
            .round()
            .as_ivec2();
        (shoulder, hand, armed && raised)
    };
    let mut tip = ivec2(chest, 18);
    let draw_arm = |p: &mut Plate, d: i32, tip: &mut IVec2| {
        let (a, b, raised) = arm(d);
        sleeve(p, a, b, d == near || !profile);
        if raised {
            // Foreshorten the small drawing along the same projected
            // heading as the actor. This also registers the flash in a turn.
            let dx = side * (face.x.abs() * 6.5).max(3. * (1. - join)).round() as i32;
            let dy = (face.y * pitch.sin() * 6.5 + 2. * elevation * join)
                .lerp(-6., reload)
                .round() as i32
                - i32::from(g.flash > 0.06);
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
    let both_in_front = front && join > 0.5;
    if !both_in_front {
        draw_arm(&mut p, -near, &mut tip);
    }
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
    if !both_in_front {
        draw_arm(&mut p, near, &mut tip);
    }
    head(&mut p, c + side, EAR_Y - up, side, front, profile, blink(g));
    if both_in_front {
        draw_arm(&mut p, -right, &mut tip);
        draw_arm(&mut p, right, &mut tip);
    }
    Survey { ink: p, tip }
}

fn blink(g: &Game) -> bool {
    (g.clock + 1.5) % 4.7 < 0.10
}

mod witness;
pub use witness::Art;

// Screen-space registration of both sources on the depth-tested character card.
struct Frame {
    ear: Vec2,
    sole: Vec2,
    density: f32,
    sx: f32,
    sy: f32,
    phase: f32,
    crown: f32,
    close: Option<witness::Pose>,
}

// Switch the upper body as one piece at the first point where the
// portrait has enough pixels for a profile. Both directions use this cut.
const CLOSE: f32 = 0.54;
// Both shoulders are in shot partway through the move. Leave space to
// the left until the edge of the viewport itself crops the far sleeve.
const PIVOT: Vec2 = vec2(168., 86.);

pub fn canvas() -> Plate {
    Plate::new(336, 356, 0)
}

impl Frame {
    fn new(g: &Game, r: &Rig, feet: Vec3) -> Self {
        let head = feet + EAR - FOOT;
        let ear = r.project(head);
        let sole = r.project(feet);
        let density = r.density(head);
        Self {
            ear,
            sole,
            density,
            sx: density / (32. + 14. * smooth((g.lens - 0.15) / 0.43)),
            sy: (sole.y - ear.y) / (SOLE - EAR_Y) as f32,
            phase: g.lens,
            crown: 1. - 0.38 * smooth((g.lens - 0.17) / 0.41),
            close: (g.lens >= CLOSE).then(|| witness::Pose::new(g)),
        }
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
    shadow: f32,
    practical: Ink,
    sky: Ink,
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
        let distance = delta.length();
        let intensity = smooth(1. - distance / 5.3);
        let warm = (intensity * 8.).round() / 8.;
        let cool = if g.outdoor() {
            1. - 0.77 * warm
        } else {
            0.42 * (1. - warm)
        };
        let local = Vec2::from_angle(r.yaw).rotate(delta);
        let side = if local.x >= 0. { 1 } else { -1 };
        // At the shoulder the camera sees the unlit back of the coat.
        // A lamp behind the camera can still pick out the facing planes.
        let back = (local.y / distance.max(0.5)).max(0.);
        let shadow = smooth((g.lens - CLOSE) / 0.36) * (0.54 - 0.31 * intensity * back);
        let (practical, sky) = if g.lens < CLOSE {
            (0xffb85a, 0x79b7cf)
        } else {
            use crate::game::Scene::*;
            match g.scene {
                Studio => (0xff6a38, 0xd68795),
                Vacant => (0xffce80, 0x8dbea9),
                Basement => (0xa2dfd7, 0x77b6c6),
                Court => (0xffbb5b, 0x97ccf5),
                _ => (0xffb85a, 0x89b4d8),
            }
        };
        Self {
            warm,
            cool,
            side,
            shadow,
            practical,
            sky,
            flash: (g.flash / crate::combat::FLASH_TIME).powi(2),
        }
    }

    fn apply(&self, p: &mut Plate, start: IVec2, end: IVec2, frame: &Frame) {
        let scale = witness::DENSITY / frame.density;
        let flash_at = frame.close.as_ref().map_or(Vec2::ZERO, witness::Pose::tip);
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
                if frame.close.is_some() {
                    // Carry the practical's colour across the lit planes,
                    // leaving the deep side of the wool and hair in shadow.
                    let sheen = (value * 2.1 - 0.34).clamp(0., 0.72);
                    let facing = (0.5 + uv.x * self.side as f32 / 155.).clamp(0., 1.);
                    c = mix(c, self.sky, sheen * self.cool * (0.34 - 0.24 * facing));
                    c = mix(
                        c,
                        self.practical,
                        k * (0.12 * value + 0.35 * sheen * facing),
                    );
                    c = mix(c, 0x060914, self.shadow * (1. - 0.34 * sheen));
                } else {
                    c = mix(c, 0xffb562, k * value * 0.245);
                }
                if glancing {
                    c = mix(
                        c,
                        self.sky,
                        self.cool * upper * (1. - self.shadow) * if top { 0.54 } else { 0.30 },
                    );
                }
                if top || lit {
                    c = mix(c, self.practical, k * if top && lit { 0.82 } else { 0.49 });
                }
                if self.flash > 0. {
                    let near = if frame.close.is_some() {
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
    let tip = if let Some(close) = frame.close {
        close.tip() * frame.density / witness::DENSITY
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
    let walk = (frame.phase < 0.73).then(|| survey(g, r));
    let bust = frame.close.as_ref().map(|pose| (pose, pose.sleeve()));
    let scale = witness::DENSITY / frame.density;
    let mut image = canvas();
    let corner = frame.ear.round() - PIVOT;
    let start = (-corner).as_ivec2().max(IVec2::ZERO);
    let end = (ivec2(480, 270) - corner.as_ivec2()).min(ivec2(image.w, image.h));
    for y in start.y..end.y {
        for x in start.x..end.x {
            let xy = vec2(x as f32, y as f32) + 0.5 - PIVOT;
            let mut c = if let Some((pose, sleeve)) = &bust {
                pose.sample(art, sleeve, xy * scale)
            } else {
                0
            };
            if c == 0
                && let Some(pose) = &walk
            {
                c = frame.far(pose, xy);
            }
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
    fn near_shoulder_fills_the_lower_left_through_the_aim_arc() {
        let art = Art::default();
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
            g.turn_lean = (g.clock * 3.).sin();
            for height in [-112., 0., 83.] {
                g.aim_height = height;
                let rig = shot::rig(&g);
                let (ink, _) = card(&g, &rig, feet, &art);
                let corner = (Frame::new(&g, &rig, feet).ear.round() - PIVOT).as_ivec2();
                // The near sleeve exits at the bottom. A side-on elbow
                // exposes a triangular patch of floor under the forearm.
                for y in 224..270 {
                    let end = if y < 244 { 169 } else { 180 };
                    for x in 0..end {
                        assert_ne!(
                            ink.get(x - corner.x, y - corner.y),
                            0,
                            "background under shoulder at ({x},{y}), sample {n}, elevation {height}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn camera_travel_never_crops_a_sleeve_inside_the_viewport() {
        let art = Art::default();
        let mut g = Game::default();
        g.scene = Scene::Crime;
        g.player = MARK;
        g.aiming = true;
        g.walking = true;
        let feet = shot::point(g.player, 0., g.scene);
        for (height, lean) in [(-112., 1.), (0., 0.), (83., -1.)] {
            g.aim_height = height;
            g.turn_lean = lean;
            for step in 54..=100 {
                g.lens = step as f32 / 100.;
                g.stride = step as f32 * 0.14;
                let view = shot::rig(&g);
                let corner = (view.project(feet + EAR - FOOT).round() - PIVOT).as_ivec2();
                let (ink, _) = card(&g, &view, feet, &art);
                for x in [0, ink.w - 1] {
                    if (1..479).contains(&(corner.x + x)) {
                        assert!(
                            (0..ink.h).all(|y| ink.get(x, y) == 0),
                            "sleeve reaches edge {x} at lens {} elevation {height}",
                            g.lens
                        );
                    }
                }
                if corner.y > 0 {
                    assert!((0..ink.w).all(|x| ink.get(x, 0) == 0));
                }
            }
        }
    }

    #[test]
    fn witness_clears_the_reticle_at_every_focus_distance() {
        let art = Art::default();
        let mut g = Game::default();
        g.scene = Scene::Crime;
        g.player = MARK;
        g.foe.hp = 0;
        g.aiming = true;
        g.lens = 1.;
        let feet = shot::point(g.player, 0., g.scene);
        for distance in [1.45, 1.65, 1.9, 2.5, 3.15, 5., 9.] {
            g.aim_range = distance;
            for n in 0..=13 {
                g.aim_height = -112. + 15. * n as f32;
                for phase in 0..4 {
                    g.tick(
                        &crate::game::Input {
                            aim: true,
                            ..default()
                        },
                        0.,
                    );
                    assert!((17.0..=252.).contains(&g.reticle.y.round()));
                    g.walking = true;
                    g.turn_lean = [0., 1., 0., -1.][phase];
                    g.stride = phase as f32 / 2.;
                    g.clock = (phase * 17 + n) as f32 * 0.13;
                    g.flash = if phase == 2 {
                        crate::combat::FLASH_TIME
                    } else {
                        0.
                    };
                    let r = shot::rig(&g);
                    let corner = r.project(feet + EAR - FOOT).round() - PIVOT;
                    let center = g.reticle.round() - corner;
                    let (img, _) = card(&g, &r, feet, &art);
                    // Keep the whole column around the mark clear, even
                    // when the hand and the reticle are at different heights.
                    let right = img
                        .px
                        .chunks_exact(img.w as usize)
                        .filter_map(|row| row.iter().rposition(|&c| c != 0))
                        .max()
                        .expect("missing investigator") as i32;
                    assert!(right < img.w - 1, "clipped near card");
                    assert!(
                        center.x - right as f32 >= 36.,
                        "right edge {right} near reticle {center} at range {distance}, elevation {}, stance {phase}",
                        g.aim_height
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
                g.aiming = col == 9;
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
