use crate::{case, ink::*, lens::*, surfaces};
use bevy::prelude::*;
use std::collections::HashMap;
use std::f32::consts::FRAC_PI_2;

#[derive(Component)]
pub struct Actor(pub Handle<Image>);
#[derive(Component)]
pub struct Canopy(pub Handle<Image>, pub Plate);

/// All geometry and light painting are native to this exercise. The mirror is
/// a physical aperture into a shallow second set, not a second camera.
pub struct Set<'a, 'w, 's> {
    pub commands: &'a mut Commands<'w, 's>,
    pub meshes: &'a mut Assets<Mesh>,
    pub images: &'a mut Assets<Image>,
    pub materials: &'a mut Assets<StandardMaterial>,
    quad: Handle<Mesh>,
    cube: Handle<Mesh>,
    paints: HashMap<Ink, Handle<StandardMaterial>>,
    /// Optional parent for a section of the walkable set. The fixed study
    /// leaves the hierarchy flat.
    pub group: Option<Entity>,
}
impl<'a, 'w, 's> Set<'a, 'w, 's> {
    pub fn new(
        commands: &'a mut Commands<'w, 's>,
        meshes: &'a mut Assets<Mesh>,
        images: &'a mut Assets<Image>,
        materials: &'a mut Assets<StandardMaterial>,
    ) -> Self {
        let quad = meshes.add(Rectangle::default());
        let cube = meshes.add(Cuboid::default());
        Self {
            commands,
            meshes,
            images,
            materials,
            quad,
            cube,
            paints: HashMap::new(),
            group: None,
        }
    }
    pub fn paint(&mut self, c: Ink) -> Handle<StandardMaterial> {
        self.paints
            .entry(c)
            .or_insert_with(|| {
                self.materials.add(StandardMaterial {
                    base_color: Color::srgb_u8((c >> 16) as u8, (c >> 8) as u8, c as u8),
                    unlit: true,
                    ..default()
                })
            })
            .clone()
    }
    pub fn block(&mut self, pos: [f32; 3], sides: [f32; 3], c: Ink) {
        self.piece(pos, sides, c);
    }
    pub fn piece(&mut self, pos: [f32; 3], sides: [f32; 3], c: Ink) -> Entity {
        let paint = self.paint(c);
        let mut piece = self.commands.spawn((
            Mesh3d(self.cube.clone()),
            MeshMaterial3d(paint),
            Transform::from_translation(Vec3::from(pos)).with_scale(Vec3::from(sides)),
        ));
        if let Some(parent) = self.group {
            piece.insert(ChildOf(parent));
        }
        piece.id()
    }
    pub fn trim(&mut self, pos: [f32; 3], sides: [f32; 3], face: Ink, top: Ink) {
        self.block(pos, sides, face);
        let [x, y, z] = pos;
        let [w, h, d] = sides;
        self.block([x, y + h * 0.5, z], [w + 0.002, 0.012, d + 0.002], top);
        // Keep the shaded return clear of the face and just inside the cap.
        // Coplanar strips can flash when the renderer changes draw order.
        self.block(
            [x + w * 0.5, y, z],
            [0.005, h - 0.002, d + 0.001],
            mix(face, VOID, 0.56),
        );
    }
    pub fn panel(
        &mut self,
        p: Plate,
        pos: [f32; 3],
        size: [f32; 2],
        rotation: Quat,
    ) -> (Entity, Handle<Image>) {
        let img = self.images.add(p.image());
        let mat = self.materials.add(StandardMaterial {
            base_color_texture: Some(img.clone()),
            alpha_mode: AlphaMode::Mask(0.5),
            unlit: true,
            ..default()
        });
        let id = self
            .commands
            .spawn((
                Mesh3d(self.quad.clone()),
                MeshMaterial3d(mat),
                Transform {
                    translation: pos.into(),
                    rotation,
                    scale: Vec3::new(size[0], size[1], 1.),
                },
            ))
            .id();
        if let Some(parent) = self.group {
            self.commands.entity(id).insert(ChildOf(parent));
        }
        (id, img)
    }

    pub fn build(self) {
        self.build_hall(true);
    }

    pub fn build_hall(self, fixed_actor: bool) {
        self.build_room(fixed_actor, None);
    }

    pub fn build_room(mut self, fixed_actor: bool, walls: Option<[Entity; 3]>) {
        let front = Quat::IDENTITY;
        let left = Quat::from_rotation_y(FRAC_PI_2);
        let flat = Quat::from_rotation_x(-FRAC_PI_2);
        self.panel(
            surfaces::floor_with_shadow(false, fixed_actor),
            [0., 0., 4.5],
            [12., 9.],
            flat,
        );
        self.group = walls.map(|w| w[1]);
        self.panel(surfaces::masonry(true), [-5.44, 2., 4.5], [12., 4.], left);
        self.group = walls.map(|w| w[0]);
        self.panel(surfaces::masonry(false), [0., 2., 0.], [12., 4.], front);
        self.block([0., 6.50, -0.15], [28., 5.05, 0.08], 0x070c12);
        self.block([0., 4.01, 0.], [12., 0.11, 0.24], 0x23212a);
        self.block([0., 3.83, 0.075], [12., 0.08, 0.15], 0x45322b);
        self.block([0., 3.77, 0.09], [12., 0.026, 0.2], 0x997144);
        for x in [-5.34, -2.51, 2.89, 5.27] {
            self.trim([x, 1.92, 0.07], [0.205, 3.8, 0.22], 0x605047, 0x9a7453);
            self.trim([x, 0.7, 0.096], [0.22, 1.4, 0.24], TEAL, BRASS);
            self.trim([x, 0.102, 0.13], [0.31, 0.205, 0.29], 0x141e28, 0x494040);
            for (y, w, c) in [
                (3.5, 0.27, 0x51362a),
                (3.56, 0.34, 0x755238),
                (3.64, 0.39, 0x47332c),
            ] {
                self.trim([x, y, 0.13], [w, 0.067, 0.28], c, BRASS);
            }
        }
        self.group = walls.map(|w| w[1]);
        for z in [1.15, 3.53, 5.91, 8.29] {
            self.panel(
                surfaces::window(false),
                [-5.421, 2.245, z],
                [2.08, 3.23],
                left,
            );
            self.trim([-5.32, 0.674, z], [0.28, 0.09, 2.24], 0x332f2c, 0x73523d);
            for dz in [-1.055, 1.055] {
                self.block([-5.361, 2.01, z + dz], [0.13, 3.09, 0.075], 0x131c22);
                self.block([-5.284, 1.98, z + dz], [0.018, 3.05, 0.021], 0x9e7242);
                self.trim([-5.35, 0.89, z + dz], [0.19, 0.26, 0.15], 0x332424, BRASS);
            }
        }
        // Recessed, dark reflected hall, with real parallax past the frame.
        self.group = walls.map(|w| w[0]);
        self.panel(surfaces::floor(true), [0., 0., -4.5], [12., 9.], flat);
        self.block([0., 2., -4.28], [18., 5., 0.12], 0x09151e);
        self.block([-4.22, 2., -2.1], [0.1, 4.2, 4.2], 0x0a1621);
        for x in [-3.41, -1.5, 0.41, 2.32, 4.23] {
            self.panel(surfaces::window(true), [x, 2., -4.2], [1.7, 3.15], front);
        }
        for z in [-1.1, -3.16] {
            self.panel(surfaces::window(true), [-4.15, 1.98, z], [1.82, 3.18], left);
        }
        for x in [-1.425, 2.575] {
            self.trim([x, 1.772, 0.065], [0.102, 2.72, 0.136], 0x744323, GOLD);
            self.block([x - 0.021, 1.77, 0.138], [0.02, 2.68, 0.012], 0xd1974b);
            self.block([x + 0.054, 1.77, 0.136], [0.023, 2.67, 0.018], 0x3c2824);
        }
        for y in [0.448, 3.087] {
            self.trim([0.575, y, 0.078], [4.10, 0.10, 0.14], 0x714124, 0xf2ae4c);
            self.block([0.575, y + 0.021, 0.154], [4.07, 0.018, 0.014], 0xcd8241);
            for x in [-1.42, 2.57] {
                self.trim([x, y, 0.134], [0.145, 0.145, 0.084], 0x4a2a20, BRASS);
                self.trim([x, y, 0.182], [0.068, 0.072, 0.02], BRASS, GOLD);
            }
        }
        let ghost = case::reflection();
        let (id, img) = self.panel(
            Plate::new(ghost.w, ghost.h, 0),
            [1.09, 1.85, -0.92],
            [2.03, 1.81],
            front,
        );
        self.commands.entity(id).insert(Canopy(img, ghost));
        if walls.is_none() {
            self.panel(
                case::stand(),
                [ANCHOR.x, 0.727, ANCHOR.z],
                [0.465, 1.45],
                front,
            );
        }
        // A single clock drawn onto a cutout, held away from the wall.
        self.trim([-2.293, 2.70, 0.1], [0.075, 0.46, 0.13], 0x6d4827, BRASS);
        self.trim([-2.08, 2.779, 0.135], [0.49, 0.04, 0.07], 0x794424, GOLD);
        self.block([-2.046, 2.697, 0.156], [0.045, 0.32, 0.05], 0x765027);
        self.panel(case::clock(), [-2.052, 2.349, 0.208], [0.63, 0.63], front);
        self.group = walls.map(|w| w[2]);
        self.booth();
        self.group = None;
        self.bench(3.99, 0.51, 2.32);
        self.bench(-2.34, 7.18, 2.88);
        // Foreground rail. Do not enclose the player with high geometry.
        for x in [-4.57, -3.02, -1.47, 0.08] {
            self.trim([x, 0.504, 6.89], [0.08, 1.01, 0.08], 0x172028, 0xc38536);
            self.trim([x, 0.10, 6.89], [0.20, 0.2, 0.18], 0x291e20, 0x714125);
            self.trim([x, 0.972, 6.89], [0.134, 0.09, 0.134], 0x784422, BRASS);
            let mat = self.paint(0xc0782a);
            self.commands.spawn((
                Mesh3d(self.meshes.add(Sphere::new(0.094))),
                MeshMaterial3d(mat),
                Transform::from_xyz(x, 1.112, 6.89),
            ));
        }
        for j in 0..31 {
            self.block(
                [-4.54 + j as f32 * 0.15, 0.48, 6.89],
                [0.024, 0.79, 0.024],
                0x0d1620,
            );
        }
        for y in [0.82, 0.24] {
            self.trim([-2.24, y, 6.89], [4.65, 0.052, 0.07], 0x141b21, 0x925830);
        }
        let (id, img) = self.panel(Plate::new(256, 400, 0), FOOT.into(), [1., 1.], front);
        self.commands.entity(id).insert(Actor(img));
    }

    fn booth(&mut self) {
        self.panel(
            surfaces::counter(),
            [-3.941, 2.041, 0.033],
            [2.62, 2.97],
            Quat::IDENTITY,
        );
        self.trim([-3.93, 0.47, 0.52], [2.72, 0.94, 0.74], 0x321e21, 0x765039);
        for i in 0..4 {
            let x = -4.923 + 0.657 * (i as f32);
            self.trim([x, 0.522, 0.90], [0.604, 0.7, 0.058], 0x603321, 0x9c5c37);
            self.trim([x, 0.515, 0.932], [0.52, 0.62, 0.027], 0x271b20, 0x4c3029);
            self.trim(
                [x, 0.515, 0.954],
                [0.463, 0.55, 0.02],
                if i == 2 { 0x573125 } else { 0x402324 },
                0x66402b,
            );
        }
        self.trim(
            [-3.93, 0.942, 0.571],
            [2.848, 0.115, 0.993],
            0x663625,
            0xc07b36,
        );
        self.trim(
            [-3.93, 0.102, 0.613],
            [2.8, 0.15, 0.885],
            0x1d1721,
            0x825137,
        );
        self.block([-3.98, 1.01, 0.64], [1.025, 0.014, 0.84], 0xe79840);
        for x in [-5.24, -4.59, -3.34, -2.64] {
            self.trim([x, 1.788, 0.615], [0.054, 1.566, 0.054], 0x7d4a25, 0xd89242);
            self.block([x - 0.017, 1.788, 0.646], [0.017, 1.5, 0.012], 0xdda043);
            for y in [1.09, 2.215, 2.56] {
                self.trim([x, y, 0.61], [0.14, 0.116, 0.14], 0x44231e, BRASS);
            }
        }
        self.block([-3.965, 2.245, 0.525], [0.039, 0.31, 0.039], 0x693c22);
        for (y, w, c) in [
            (2.11, 0.26, 0x482628),
            (2.065, 0.39, BRASS),
            (2.00, 0.235, BONE),
            (1.95, 0.12, 0xfff0ae),
        ] {
            self.trim([-3.965, y, 0.525], [w, 0.065, w], c, 0xfcba52);
        }
        for (y, w, c) in [
            (1.04, 0.26, 0x39211f),
            (1.094, 0.19, BRASS),
            (1.15, 0.04, GOLD),
        ] {
            self.trim([-3.624, y, 0.87], [w, 0.06, w], c, GOLD);
        }
    }
    fn bench(&mut self, x: f32, z: f32, w: f32) {
        for i in 0..5 {
            let y = 0.56 + 0.115 * i as f32;
            self.trim(
                [x, y, z - 0.228 - i as f32 * 0.020],
                [w, 0.098, 0.064],
                if i % 2 == 0 { 0x61372b } else { 0x522e29 },
                0x97613f,
            );
        }
        for i in 0..4 {
            self.trim(
                [x, 0.45, z - 0.18 + i as f32 * 0.126],
                [w, 0.089, 0.118],
                0x382029,
                0x885133,
            );
        }
        for side in [-1., 1.] {
            let sx = x + (w * 0.5 - 0.13) * side;
            self.trim([sx, 0.505, z - 0.265], [0.065, 1., 0.079], 0x251922, BRASS);
            self.trim([sx, 0.32, z + 0.202], [0.071, 0.64, 0.071], 0x392321, BRASS);
            self.trim([sx, 0.681, z], [0.089, 0.067, 0.546], 0x8c522b, 0xe8a04c);
        }
    }
}
