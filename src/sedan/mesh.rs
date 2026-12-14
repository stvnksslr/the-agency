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
