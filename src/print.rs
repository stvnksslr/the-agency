//! Display-resolution lettering over the nearest-sampled scene.
//! Units are 1/1440 of the window width. Both rendering and mouse hit tests
//! use this coordinate system, including when the window is letterboxed.
use ab_glyph::{Font, FontRef, ScaleFont, point};
use agency_camera_study::ink::{Ink, Plate};
use bevy::prelude::*;
use std::collections::HashMap;

pub const W: i32 = 1440;
pub const H: i32 = 810;
pub const NIGHT: Ink = 0x091720;
pub const DEEP: Ink = 0x061018;
pub const CARD: Ink = 0x112832;
pub const LINE: Ink = 0x37505a;
pub const FAINT: Ink = 0x97b1b5;
pub const WHITE: Ink = 0xfff0d8;
pub const PAPER: Ink = 0xeae1cb;
pub const PEACH: Ink = 0xffa46c;
pub const CYAN: Ink = 0x94eddb;
pub const ROSE: Ink = 0xff7965;
pub const MONO: usize = 0;
pub const BOLD: usize = 1;
pub const SERIF: usize = 2;

struct Letter {
    advance: f32,
    offset: IVec2,
    dots: Vec<(i16, i16, u8)>,
}
#[derive(Resource)]
pub struct Type {
    fonts: [FontRef<'static>; 3],
    cache: HashMap<(usize, i32, char), Letter>,
}
impl Default for Type {
    fn default() -> Self {
        Self {
            fonts: [
                FontRef::try_from_slice(include_bytes!("../design/type/IBMPlexMono-Regular.ttf"))
                    .unwrap(),
                FontRef::try_from_slice(include_bytes!("../design/type/IBMPlexMono-SemiBold.ttf"))
                    .unwrap(),
                FontRef::try_from_slice(include_bytes!("../design/type/CrimsonText-Regular.ttf"))
                    .unwrap(),
            ],
            cache: HashMap::new(),
        }
    }
}
impl Type {
    fn letter(&mut self, kind: usize, size: i32, ch: char) -> &Letter {
        self.cache.entry((kind, size, ch)).or_insert_with(|| {
            let font = &self.fonts[kind];
            let scaled = font.as_scaled(size as f32);
            let id = font.glyph_id(ch);
            let g = id.with_scale_and_position(size as f32, point(0., scaled.ascent().round()));
            let mut dots = vec![];
            let mut offset = IVec2::ZERO;
            if let Some(out) = font.outline_glyph(g) {
                let b = out.px_bounds();
                offset = ivec2(b.min.x as i32, b.min.y as i32);
                out.draw(|x, y, v| {
                    if v > 0.01 {
                        dots.push((x as i16, y as i16, (v * 255.) as u8));
                    }
                });
            }
            Letter {
                advance: scaled.h_advance(id),
                offset,
                dots,
            }
        })
    }
    pub fn width(&self, kind: usize, size: i32, s: &str) -> i32 {
        let font = self.fonts[kind].as_scaled(size as f32);
        s.chars()
            .map(|c| font.h_advance(font.glyph_id(c)))
            .sum::<f32>()
            .round() as i32
    }
}
pub struct Sheet<'a> {
    pub fonts: &'a mut Type,
    pub bytes: &'a mut [u8],
}
fn rgba(c: Ink, a: u8) -> [u8; 4] {
    [(c >> 16) as u8, (c >> 8) as u8, c as u8, a]
}
fn plot(b: &mut [u8], x: i32, y: i32, c: Ink, a: u8) {
    if !(0..W).contains(&x) || !(0..H).contains(&y) {
        return;
    }
    let k = ((y * W + x) * 4) as usize;
    let d = &mut b[k..k + 4];
    let source = rgba(c, a);
    if a == 255 || d[3] == 0 {
        d.copy_from_slice(&source);
        return;
    }
    let rest = d[3] as u32 * (255 - a as u32) / 255;
    let alpha = a as u32 + rest;
    if alpha == 0 {
        return;
    }
    for j in 0..3 {
        d[j] = ((d[j] as u32 * rest + source[j] as u32 * a as u32) / alpha) as u8;
    }
    d[3] = alpha as u8;
}
impl Sheet<'_> {
    pub fn dim(&mut self, x: i32, y: i32, w: i32, h: i32, c: Ink, a: u8) {
        let x0 = x.max(0);
        let x1 = (x + w).min(W);
        if x0 >= x1 {
            return;
        }
        let pixel = rgba(c, a);
        for row in y.max(0)..(y + h).min(H) {
            let start = ((row * W + x0) * 4) as usize;
            let end = ((row * W + x1) * 4) as usize;
            for dest in self.bytes[start..end].as_chunks_mut::<4>().0 {
                dest.copy_from_slice(&pixel);
            }
        }
    }
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Ink) {
        self.dim(x, y, w, h, c, 255);
    }
    /// Fade over existing type as well as the game below it. Replacing
    /// the overlay rectangle here would hide every label for a whole cut.
    pub fn veil(&mut self, c: Ink, alpha: u8) {
        if alpha == 0 {
            return;
        }
        let cover = rgba(c, alpha);
        for d in self.bytes.as_chunks_mut::<4>().0 {
            if d[3] == 0 || alpha == 255 {
                *d = cover;
                continue;
            }
            let rest = d[3] as u32 * (255 - u32::from(alpha)) / 255;
            let a = u32::from(alpha) + rest;
            for i in 0..3 {
                d[i] = ((d[i] as u32 * rest + u32::from(cover[i]) * u32::from(alpha)) / a) as u8;
            }
            d[3] = a as u8;
        }
    }

    pub fn opacity(&mut self, amount: f32) {
        if amount >= 1. {
            return;
        }
        let scale = (amount.clamp(0., 1.) * 255.).round() as u16;
        for a in self.bytes.iter_mut().skip(3).step_by(4) {
            *a = ((u16::from(*a) * scale + 127) / 255) as u8;
        }
    }

    pub fn corners(&mut self, x: i32, y: i32, w: i32, h: i32, c: Ink) {
        for i in [0, 1] {
            let u = x + (w - 3) * i;
            for j in [0, 1] {
                let v = y + (h - 3) * j;
                self.rect(u - 14 * i, v, 17, 3, c);
                self.rect(u, v - 14 * j, 3, 17, c);
            }
        }
    }

    /// A common clipped brass rule, register marks and an offset shadow
    /// tie the field equipment and the case forms to the same visual family.
    pub fn card(&mut self, x: i32, y: i32, w: i32, h: i32) {
        self.dim(x + 8, y + h, w, 9, 0x020608, 181);
        self.dim(x + w, y + 10, 8, h - 10, 0x020608, 162);
        self.rect(x, y, w, h, NIGHT);
        self.border(x, y, w, h, LINE);
        self.rect(x, y, w, 4, PEACH);
        self.corners(x, y, w, h, PEACH);
    }

    pub fn border(&mut self, x: i32, y: i32, w: i32, h: i32, c: Ink) {
        self.rect(x, y, w, 2, c);
        self.rect(x, y + h - 2, w, 2, c);
        self.rect(x, y, 2, h, c);
        self.rect(x + w - 2, y, 2, h, c);
    }
    pub fn diamond(&mut self, x: i32, y: i32, r: i32, c: Ink) {
        for v in -r..=r {
            let dx = r - v.abs();
            self.rect(x - dx, y + v, 2 * dx + 1, 1, c);
        }
    }
    pub fn plate(&mut self, p: &Plate, x: i32, y: i32, z: i32, rotate: bool) {
        for j in 0..p.h {
            for i in 0..p.w {
                let c = p.get(i, j);
                if c == 0 {
                    continue;
                }
                let (a, b) = if rotate { (p.h - j - 1, i) } else { (i, j) };
                self.rect(x + a * z, y + b * z, z, z, c);
            }
        }
    }
    pub fn text(&mut self, kind: usize, px: i32, x: i32, y: i32, c: Ink, s: &str) -> i32 {
        let mut pen = 0_f32;
        for ch in s.chars() {
            let l = self.fonts.letter(kind, px, ch);
            let a = x + pen.round() as i32 + l.offset.x;
            let b = y + l.offset.y;
            for &(dx, dy, v) in &l.dots {
                plot(self.bytes, a + dx as i32, b + dy as i32, c, v);
            }
            pen += l.advance;
        }
        pen.round() as i32
    }
    pub fn center(&mut self, kind: usize, px: i32, x: i32, y: i32, c: Ink, s: &str) {
        self.text(kind, px, x - self.fonts.width(kind, px, s) / 2, y, c, s);
    }
    pub fn right(&mut self, kind: usize, px: i32, x: i32, y: i32, c: Ink, s: &str) {
        self.text(kind, px, x - self.fonts.width(kind, px, s), y, c, s);
    }
    #[allow(clippy::too_many_arguments)]
    pub fn wrap(
        &mut self,
        kind: usize,
        px: i32,
        x: i32,
        y: i32,
        width: i32,
        step: i32,
        c: Ink,
        s: &str,
    ) -> i32 {
        let mut row = String::new();
        let mut top = y;
        for word in s.split_whitespace() {
            let mut longer = row.clone();
            if !row.is_empty() {
                longer.push(' ');
            }
            longer.push_str(word);
            if !row.is_empty() && self.fonts.width(kind, px, &longer) > width {
                self.text(kind, px, x, top, c, &row);
                row = word.into();
                top += step;
            } else {
                row = longer;
            }
        }
        self.text(kind, px, x, top, c, &row);
        top + step
    }
    pub fn key(&mut self, x: i32, y: i32, s: &str, c: Ink) -> i32 {
        let width = self.fonts.width(BOLD, 21, s) + 22;
        self.rect(
            x,
            y + 3,
            width,
            30,
            agency_camera_study::ink::mix(c, DEEP, 0.43),
        );
        self.rect(x, y, width, 29, c);
        self.rect(
            x + 2,
            y + 1,
            width - 4,
            1,
            agency_camera_study::ink::mix(c, WHITE, 0.47),
        );
        self.center(BOLD, 21, x + width / 2, y + 4, DEEP, s);
        width
    }
    pub fn seal(&mut self, x: i32, y: i32, c: Ink) {
        for i in -14_i32..=14 {
            let dx = 21 - i.abs();
            for side in [-1, 1] {
                self.rect(x + dx * side, y + i, 3, 1, c);
            }
            let edge = (162. - (i * i) as f32).max(0.).sqrt() as i32;
            if edge > 0 {
                self.rect(x - edge, y + i, 2, 1, c);
                self.rect(x + edge, y + i, 2, 1, c);
            }
            let dot = (36. - (i * i) as f32).max(0.).sqrt() as i32;
            if dot > 0 {
                self.rect(x - dot + 1, y + i, dot * 2, 1, c);
            }
        }
        self.rect(x, y - 17, 2, 8, c);
        self.rect(x, y + 10, 2, 8, c);
    }
}
