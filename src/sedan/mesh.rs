//! Paint adjoining facets in a shared mesh. One body, one swinging door,
//! one mesh per wheel. Colors along an edge can break for a chrome line
//! without an extra sheet laid over the paint.
use agency_camera_study::{hall::Set, ink::*};
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

#[derive(Default)]
pub(super) struct Skin {
    points: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    triangles: Vec<u32>,
}

pub(super) fn linear(c: Ink, opacity: f32) -> [f32; 4] {
    let c = Color::srgb_u8((c >> 16) as u8, (c >> 8) as u8, c as u8).to_linear();
    [c.red, c.green, c.blue, opacity]
}

impl Skin {
    #[cfg(test)]
    pub fn bounds(&self) -> impl Iterator<Item = (Vec3, Vec3)> + '_ {
        self.points.as_chunks::<4>().0.iter().map(|quad| {
            let points = quad.iter().copied().map(Vec3::from);
            (
                points.clone().reduce(Vec3::min).unwrap(),
                points.reduce(Vec3::max).unwrap(),
            )
        })
    }
    pub fn face(&mut self, corners: [Vec3; 4], color: Ink) {
        self.rgba(corners, [linear(color, 1.); 4])
    }
    pub fn shade(&mut self, corners: [Vec3; 4], colors: [Ink; 4]) {
        self.rgba(corners, colors.map(|c| linear(c, 1.)))
    }
    pub fn rgba(&mut self, corners: [Vec3; 4], colors: [[f32; 4]; 4]) {
        let n = self.points.len() as u32;
        self.points.extend(corners.map(|v| v.to_array()));
        self.colors.extend(colors);
        self.triangles.extend([n, n + 1, n + 2, n + 2, n + 3, n]);
    }
    pub fn block(&mut self, center: Vec3, size: Vec3, base: Ink) {
        let [x, y, z] = [Vec3::X, Vec3::Y, Vec3::Z].map(|d| d * size * 0.5);
        for (dir, a, b, color) in [
            (x, y, z, shade(base, -9)),
            (-x, y, z, shade(base, 5)),
            (y, x, z, shade(base, 16)),
            (-y, x, z, mix(base, VOID, 0.55)),
            (z, x, y, base),
            (-z, x, y, base),
        ] {
            let p = center + dir;
            self.face([p - a - b, p + a - b, p + a + b, p - a + b], color);
        }
    }

    /// A narrow extruded strip, with a rim visible at grazing angles.
    pub fn bead(&mut self, a: Vec3, b: Vec3, r: f32, ink: Ink) {
        let axis = (b - a).normalize_or_zero();
        if axis == Vec3::ZERO {
            return;
        }
        let right = axis.any_orthonormal_vector() * r;
        let up = axis.cross(right);
        let rim = |n: f32| {
            let (s, c) = (n * std::f32::consts::FRAC_PI_3).sin_cos();
            right * c + up * s
        };
        for k in 0..6 {
            let u = rim(k as f32);
            let v = rim((k + 1) as f32);
            let light = ((u.y + v.y) * 7. / r) as i32;
            self.face([a + u, b + u, b + v, a + v], shade(ink, light));
            self.face([a + u, a + v, a, a], ink);
            self.face([b + u, b + v, b, b], ink);
        }
    }

    /// Project the shared four-pixel ink pattern only for the final part
    /// of the camera move. Everything else uses a single opaque texel.
    pub fn screen_mesh(self, project: Option<impl Fn(Vec3) -> Vec2>) -> Mesh {
        let uv = if let Some(project) = project {
            self.points
                .iter()
                .map(|pt| (project(Vec3::from(*pt)) / 4.).to_array())
                .collect()
        } else {
            vec![[0.125, 0.125]; self.points.len()]
        };
        self.mesh()
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
    }

    pub fn mesh(self) -> Mesh {
        let len = self.points.len();
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.points)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0., 1., 0.]; len])
        .with_inserted_indices(Indices::U32(self.triangles))
    }

    pub fn attach(self, s: &mut Set, alpha: AlphaMode) -> Entity {
        let mat = s.materials.add(StandardMaterial {
            unlit: true,
            cull_mode: None,
            alpha_mode: alpha,
            ..default()
        });
        let mut entity = s.commands.spawn((
            Mesh3d(s.meshes.add(self.mesh())),
            MeshMaterial3d(mat),
            Transform::default(),
            ChildOf(s.group.expect("sedan assembly")),
        ));
        if alpha == AlphaMode::Opaque {
            entity.insert(crate::light::Exposure(0.48));
        }
        entity.id()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        arrival,
        game::PARKED,
        lot,
        sedan::{body, cabin},
    };

    // Look through the near side along +Z. A stationary sheet of paint
    // or glass in the aperture would also occlude the driver on the way out.
    fn covered(s: &Skin, p: Vec2, near: f32) -> bool {
        s.triangles.as_chunks::<3>().0.iter().any(|tri| {
            let vertex = |i: usize| Vec3::from(s.points[tri[i] as usize]);
            let a = vertex(0);
            let b = vertex(1) - a;
            let c = vertex(2) - a;
            let det = b.xy().perp_dot(c.xy());
            if det.abs() < 1e-7 {
                return false;
            }
            let delta = p - a.xy();
            let u = delta.perp_dot(c.xy()) / det;
            let v = b.xy().perp_dot(delta) / det;
            u >= 0. && v >= 0. && u + v <= 1. && (near..1.01).contains(&(a.z + u * b.z + v * c.z))
        })
    }

    #[test]
    fn only_the_hinged_assembly_fills_the_aperture() {
        let mut shell = Skin::default();
        let mut glass = Skin::default();
        body::coachwork(&mut shell);
        body::finish(&mut shell);
        cabin::build(&mut shell, &mut glass);
        let mut door = Skin::default();
        let mut pane = Skin::default();
        cabin::front_door(&mut door, &mut pane, 1.);
        let mut open = Skin::default();
        for mesh in [&door, &pane] {
            for quad in mesh.points.as_chunks::<4>().0 {
                let swung = quad.map(|p| arrival::door_point(arrival::OPEN, Vec3::from(p)));
                open.face(swung, VOID);
            }
        }
        for (y, left, near) in [
            (0.411, -0.918, 0.799),
            (0.634, -0.888, 0.799),
            (0.821, -0.862, 0.796),
            (1.052, -0.697, 0.752),
            (1.246, -0.484, 0.705),
            (1.339, -0.354, 0.686),
        ] {
            for i in 0..=10 {
                let p = vec2(left + (0.052 - left) * i as f32 / 10., y);
                assert!(
                    !covered(&shell, p, near) && !covered(&glass, p, near),
                    "fixed panel at {p:?}"
                );
                assert!(
                    covered(if y > 0.91 { &pane } else { &door }, p, near),
                    "hole at {p:?}"
                );
                // Inspect the opening through the thickness of the body.
                if p.x > arrival::HINGE.x + 0.285 {
                    assert!(!covered(&open, p, near), "opening blocked at {p:?}");
                }
            }
        }
    }

    #[test]
    fn closed_car_and_mirrors_fit_the_bridge() {
        let mut shell = Skin::default();
        let mut glass = Skin::default();
        body::coachwork(&mut shell);
        body::finish(&mut shell);
        cabin::build(&mut shell, &mut glass);
        cabin::front_door(&mut shell, &mut glass, 1.);
        let start = PARKED.x + arrival::remaining(0.);
        for [x, _, z] in shell.points.into_iter().chain(glass.points) {
            assert!(start + x < lot::PORTAL);
            assert!(z.abs() + 0.19 < lot::BRIDGE_HALF);
        }
    }
}
