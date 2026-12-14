//! One optical axis throughout the move. Interpolate the width of the frustum at
//! each depth, holding the case object's plane invariant under the lens change.
use bevy::{
    camera::{CameraProjection, SubCameraView},
    prelude::*,
};
pub const W: u32 = 480;
pub const H: u32 = 270;
pub const ANCHOR: Vec3 = Vec3::new(0.35, 0.91, 0.92);
pub const FOOT: Vec3 = Vec3::new(-0.235, 0., 4.02);
pub const EAR: Vec3 = Vec3::new(FOOT.x, 1.59, FOOT.z);
pub const TRAVEL: f32 = 0.40;
const NEAR: f32 = 0.04;
const FAR: f32 = 34.;

#[derive(Clone, Debug)]
pub struct Lens {
    pub span: f32, // half-height at the focus plane
    pub distance: f32,
    pub convergence: f32,
    pub center: Vec2, // NDC
    aspect: f32,
}
impl Lens {
    /// The w divisor is 1 on the case plane at every setting.
    pub fn divisor(&self, depth: f32) -> f32 {
        1. + self.convergence * (depth / self.distance - 1.)
    }
}
impl CameraProjection for Lens {
    fn get_clip_from_view(&self) -> Mat4 {
        let slope = -self.convergence / self.distance;
        let intercept = 1. - self.convergence;
        let z = self.divisor(NEAR) / (FAR - NEAR);
        let offset = self.center;
        // View space looks along -Z. Reverse depth goes from 1 (near) to 0 (far).
        Mat4::from_cols(
            Vec4::X / (self.span * self.aspect),
            Vec4::Y / self.span,
            Vec4::new(offset.x * slope, offset.y * slope, z, slope),
            Vec4::new(
                offset.x * intercept,
                offset.y * intercept,
                FAR * z,
                intercept,
            ),
        )
    }
    fn get_clip_from_view_for_sub(&self, sub: &SubCameraView) -> Mat4 {
        let ratio = sub.full_size.as_vec2() / sub.size.as_vec2();
        let bias = (ratio - 1. - 2. * sub.offset / sub.size.as_vec2()) * Vec2::new(1., -1.);
        Mat4::from_scale_rotation_translation(ratio.extend(1.), Quat::IDENTITY, bias.extend(0.))
            * self.get_clip_from_view()
    }
    fn update(&mut self, width: f32, height: f32) {
        self.aspect = width / height;
    }
    fn far(&self) -> f32 {
        FAR
    }
    fn get_frustum_corners(&self, near: f32, far: f32) -> [Vec3A; 8] {
        std::array::from_fn(|i| {
            let z = if i < 4 { near } else { far };
            let xy = Vec2::new(
                if i % 4 < 2 { 1. } else { -1. },
                if matches!(i % 4, 0 | 3) { -1. } else { 1. },
            );
            let v = (xy - self.center) * self.span * self.divisor(-z) * Vec2::new(self.aspect, 1.);
            Vec3A::new(v.x, v.y, z)
        })
    }
}

pub struct Rig {
    pub transform: Transform,
    pub lens: Lens,
    pub yaw: f32,
    pub pitch: f32,
}
pub fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
/// Coverage of the near drawing from 220 to 288 ms.
pub fn figure_mix(t: f32) -> f32 {
    smooth((t - 0.55) / 0.17)
}
/// Coverage of the reflection from 292 to 360 ms.
pub fn canopy_mix(t: f32) -> f32 {
    smooth((t - 0.73) / 0.17)
}
impl Rig {
    pub fn at(phase: f32) -> Self {
        let q = smooth(phase);
        let r = 1. - q;
        let yaw = (-3.5 + 29.5 * r.powf(1.5)).to_radians();
        let pitch = (11. + 23. * r.powf(2.4)).to_radians();
        let distance = 3.90 + 9.1 * r.powf(2.45);
        let dir = Vec3::new(
            yaw.sin() * pitch.cos(),
            pitch.sin(),
            yaw.cos() * pitch.cos(),
        );
        let transform =
            Transform::from_translation(ANCHOR + distance * dir).looking_at(ANCHOR, Vec3::Y);
        let lens = Lens {
            span: 3.35 * (1.497f32 / 3.35).powf(q),
            distance,
            convergence: 1. - r.powf(1.7),
            center: Vec2::new(2. * (0.646 - 0.057 * q) - 1., 1. - 2. * (0.485 + 0.117 * q)),
            aspect: W as f32 / H as f32,
        };
        Self {
            transform,
            lens,
            yaw,
            pitch,
        }
    }
    pub fn project(&self, p: Vec3) -> Vec2 {
        let v = self.transform.rotation.inverse() * (p - self.transform.translation);
        let q = self.lens.get_clip_from_view().project_point3(v);
        (Vec2::new(q.x, -q.y) + 1.) * Vec2::new(W as f32, H as f32) * 0.5
    }
    pub fn density(&self, p: Vec3) -> f32 {
        let depth = (p - self.transform.translation).dot(*self.transform.forward());
        H as f32 / (2. * self.lens.span * self.lens.divisor(depth))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reveal_follows_the_drawing_change() {
        for ms in 0..=400 {
            let t = ms as f32 / 400.;
            assert!(figure_mix(t) >= 1. || canopy_mix(t) == 0.);
        }
        assert_eq!(figure_mix(0.), 0.);
        assert_eq!(canopy_mix(1.), 1.);
        for q in 0..=16 {
            let coverage = q as f32 / 16.;
            let changed = (0..16)
                .filter(|n| crate::ink::threshold(n % 4, n / 4) < coverage)
                .count();
            assert_eq!(changed, q);
        }
    }
    #[test]
    fn continuous_anchor_and_reverse_depth() {
        let mut last = Rig::at(0.).project(ANCHOR);
        for i in 0..=240 {
            let r = Rig::at(i as f32 / 240.);
            let p = r.project(ANCHOR);
            assert!(
                p.distance(last) < 0.31
                    && (282.6..310.2).contains(&p.x)
                    && (130.8..162.7).contains(&p.y)
            );
            let m = r.lens.get_clip_from_view();
            for (depth, z) in [(NEAR, 1.), (FAR, 0.)] {
                assert!((m.project_point3(Vec3::NEG_Z * depth).z - z).abs() < 0.0001);
            }
            assert!((r.lens.divisor(r.lens.distance) - 1.).abs() < 0.00001);
            for corner in r.lens.get_frustum_corners(-NEAR, -FAR) {
                let q = m.project_point3(corner.into());
                assert!((q.x.abs() - 1.).abs() < 0.0001 && (q.y.abs() - 1.).abs() < 0.0001);
            }
            last = p;
        }
    }
    #[test]
    fn distinct_optics_and_clear_subject() {
        let start = Rig::at(0.);
        assert_eq!(start.lens.divisor(1.), start.lens.divisor(12.));
        let end = Rig::at(1.);
        assert!((end.lens.divisor(4.) / end.lens.divisor(2.) - 2.).abs() < 0.0001);
        assert!((end.project(EAR).x - 84.).abs() < 2.);
        for i in 0..=120 {
            let rig = Rig::at(i as f32 / 120.);
            let head = rig.project(EAR);
            assert!(head.x + 0.21 * rig.density(EAR) < rig.project(ANCHOR).x - 26.);
            assert!(rig.project(Vec3::new(-2.052, 2.349, 0.208)).x < rig.project(ANCHOR).x);
        }
    }
}
