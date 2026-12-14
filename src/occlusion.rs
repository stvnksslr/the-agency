//! Keep the investigator legible behind the car, signs and railings. Render a
//! second pass of the same pose only where another surface won the depth test.
use crate::{CaseSet, game::Game, stage};
use agency_camera_study::hall::Actor;
use bevy::{
    mesh::MeshVertexBufferLayoutRef,
    pbr::{ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline},
    prelude::*,
    render::render_resource::{
        AsBindGroup, CompareFunction, RenderPipelineDescriptor, SpecializedMeshPipelineError,
    },
};

#[derive(Asset, Reflect, AsBindGroup, Clone, Debug)]
struct Occluded {}

impl MaterialExtension for Occluded {
    fn specialize(
        _: &MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        // The stage uses reverse Z. The actor's own pixels have equal depth.
        let depth = descriptor.depth_stencil.as_mut().unwrap();
        depth.depth_compare = Some(CompareFunction::Less);
        depth.depth_write_enabled = Some(false);
        Ok(())
    }
}

type Silhouette = ExtendedMaterial<StandardMaterial, Occluded>;

#[derive(Component)]
struct Outline(Handle<Image>);

pub fn install(app: &mut App) {
    app.add_plugins(MaterialPlugin::<Silhouette>::default())
        .add_systems(Startup, setup.after(stage::setup))
        .add_systems(Update, trace.in_set(CaseSet::Draw).after(stage::apply));
}

fn setup(
    mut commands: Commands,
    actor: Single<(Entity, &Actor, &Mesh3d)>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<Silhouette>>,
) {
    let (entity, body, quad) = *actor;
    let texture = images.get(&body.0).unwrap().clone();
    let ink = images.add(texture);
    let material = materials.add(Silhouette {
        base: StandardMaterial {
            base_color_texture: Some(ink.clone()),
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            ..default()
        },
        extension: Occluded {},
    });
    commands.spawn((
        ChildOf(entity),
        quad.clone(),
        MeshMaterial3d(material),
        Outline(ink),
    ));
}

fn trace(
    g: Res<Game>,
    actor: Single<&Actor>,
    outline: Single<(&Outline, &mut Visibility)>,
    mut images: ResMut<Assets<Image>>,
) {
    let (ink, mut visible) = outline.into_inner();
    if !g.field() || g.lens >= 0.7 || g.map_open() {
        *visible = Visibility::Hidden;
        return;
    }
    *visible = Visibility::Inherited;
    let mut dst = images.get_mut(&ink.0).unwrap().data.take().unwrap();
    dst.fill(0);
    let body = images.get(&actor.0).unwrap();
    let src = body.data.as_deref().unwrap();
    let stride = body.width() as usize * 4;
    // A one-pixel ochre edge and a broken hatch keep the foreground prop
    // readable. The hatch is in pose space so it moves with the coat.
    for (i, alpha) in src.iter().enumerate().skip(3).step_by(4) {
        if *alpha == 0 {
            continue;
        }
        let x = i % stride / 4;
        let y = i / stride;
        let edge = x == 0
            || x + 1 == stride / 4
            || y == 0
            || i + stride >= src.len()
            || [i - 4, i + 4, i - stride, i + stride]
                .iter()
                .any(|&j| src[j] == 0);
        let color = if edge {
            [255, 195, 109, 201]
        } else if (x + y).is_multiple_of(4) {
            [220, 165, 98, 38]
        } else {
            // Let the scarf, bag and boots show faintly through the hatch.
            [src[i - 3], src[i - 2], src[i - 1], 90]
        };
        dst[i - 3..=i].copy_from_slice(&color);
    }
    images.get_mut(&ink.0).unwrap().data = Some(dst);
}
