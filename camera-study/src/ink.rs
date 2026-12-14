//! Small integer brush for the hand-authored plates. Zero is clear.
//! Pixels are composed in display sRGB, baked once, and sampled nearest.
use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
pub type Ink = u32;
pub const VOID: Ink = 0x080f18;
pub const TEAL: Ink = 0x16323b;
pub const HARBOR: Ink = 0x345766;
pub const BRASS: Ink = 0xb27637;
pub const GOLD: Ink = 0xf3b654;
pub const BONE: Ink = 0xffe2a2;
pub const RUST: Ink = 0x51292a;
pub const VERMILION: Ink = 0xee342b;
pub const RED: Ink = 0xa11927;
pub const COAL: Ink = 0x180f19;
pub const TILE: Ink = 0x203e3e;

pub fn hash(x: i32, y: i32) -> i32 {
    let n = (x as u32).wrapping_mul(73428767) ^ (y as u32).wrapping_mul(912931);
    let n = (n ^ (n >> 13)).wrapping_mul(0x9e3779b9);
    ((n ^ (n >> 11)) & 0x7fffffff) as i32
}
pub fn mix(a: Ink, b: Ink, f: f32) -> Ink {
    let mut out = 0;
    let t = f.clamp(0., 1.);
    for i in [0, 8, 16] {
        let p = ((a >> i) & 255u32) as f32;
        let q = ((b >> i) & 255u32) as f32;
        out |= ((p + (q - p) * t).round() as Ink) << i;
    }
    out
}
pub fn shade(c: Ink, delta: i32) -> Ink {
    let mut out = 0;
    for i in [0, 8, 16] {
        out |= ((((c >> i) & 255u32) as i32 + delta).clamp(1, 255) as Ink) << i;
    }
    out
}
pub fn threshold(x: i32, y: i32) -> f32 {
    let b = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];
    (b[(y & 3) as usize][(x & 3) as usize] as f32 + 0.5) / 16.
}
#[derive(Clone)]
pub struct Plate {
    pub w: i32,
    pub h: i32,
    pub px: Vec<Ink>,
}
impl Plate {
    pub fn new(w: i32, h: i32, c: Ink) -> Self {
        Self {
            w,
            h,
            px: vec![c; (w * h) as usize],
        }
    }
    pub fn get(&self, x: i32, y: i32) -> Ink {
        if x < 0 || x >= self.w || y < 0 || y >= self.h {
            return 0;
        }
        self.px[(y * self.w + x) as usize]
    }
    pub fn dot(&mut self, x: i32, y: i32, c: Ink) {
        if x >= 0 && x < self.w && y >= 0 && y < self.h {
            self.px[(y * self.w + x) as usize] = c
        }
    }
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Ink) {
        for v in y.max(0)..(y + h).min(self.h) {
            for u in x.max(0)..(x + w).min(self.w) {
                self.dot(u, v, c)
            }
        }
    }
    pub fn line(&mut self, x: i32, y: i32, x2: i32, y2: i32, c: Ink) {
        let n = (x2 - x).abs().max((y2 - y).abs()).max(1);
        for i in 0..=n {
            let t = i as f32 / n as f32;
            self.dot(
                x + ((x2 - x) as f32 * t).round() as i32,
                y + ((y2 - y) as f32 * t).round() as i32,
                c,
            )
        }
    }
    pub fn oval(&mut self, x: i32, y: i32, rx: i32, ry: i32, c: Ink) {
        for v in -ry..=ry {
            let d = (rx as f32 * (1. - (v as f32 / ry.max(1) as f32).powi(2)).max(0.).sqrt())
                .round() as i32;
            self.rect(x - d, y + v, 2 * d + 1, 1, c);
        }
    }
    pub fn poly(&mut self, c: Ink, verts: &[(i32, i32)]) {
        let top = verts.iter().map(|p| p.1).min().unwrap_or(0);
        let end = verts.iter().map(|p| p.1).max().unwrap_or(0);
        let mut xs = Vec::with_capacity(verts.len());
        for y in top..end {
            xs.clear();
            let mut a = *verts.last().unwrap();
            for &b in verts {
                if (a.1 > y) != (b.1 > y) {
                    let t = (y as f32 + 0.5 - a.1 as f32) / (b.1 - a.1) as f32;
                    xs.push((a.0 as f32 + (b.0 - a.0) as f32 * t).round() as i32);
                }
                a = b;
            }
            xs.sort_unstable();
            for v in xs.as_chunks::<2>().0 {
                self.rect(v[0], y, v[1] - v[0], 1, c)
            }
        }
    }
    pub fn bytes(&self) -> Vec<u8> {
        self.px
            .iter()
            .flat_map(|p| {
                [
                    (*p >> 16) as u8,
                    (*p >> 8) as u8,
                    *p as u8,
                    if *p == 0 { 0 } else { 255 },
                ]
            })
            .collect()
    }
    pub fn image(&self) -> Image {
        let mut out = Image::new(
            Extent3d {
                width: self.w as u32,
                height: self.h as u32,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            self.bytes(),
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::default(),
        );
        out.sampler = bevy::image::ImageSampler::nearest();
        out
    }
}
