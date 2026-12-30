//! The stylised look: every surface of the driving scene drawn with `toon.wesl` (flat bands of sun and shade over the
//! material's own colour and textures, instead of PBR with an environment map), and the picture inked by `ink.wesl`
//! (outlines from the depth buffer, and the colour grade) in one full-screen pass. Cheaper than what it replaces:
//! one light and one shadow lookup per pixel, no reflections, no bloom or motion blur, no depth prepass.

use bevy::core_pipeline::{schedule::Core3d, tonemapping::tonemapping, Core3dSystems, FullscreenShader};
use bevy::pbr::{ExtendedMaterial, MaterialExtension};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::render::{
    extract_component::{ComponentUniforms, DynamicUniformIndex, ExtractComponent, ExtractComponentPlugin, UniformComponentPlugin},
    render_resource::{
        binding_types::{sampler, texture_2d, texture_depth_2d, uniform_buffer},
        AsBindGroup, BindGroupEntries, BindGroupLayoutDescriptor, BindGroupLayoutEntries, CachedRenderPipelineId, ColorTargetState, ColorWrites, FragmentState, Operations,
        PipelineCache, RenderPassColorAttachment, RenderPassDescriptor, RenderPipelineDescriptor, Sampler, SamplerBindingType, SamplerDescriptor, ShaderStages, ShaderType,
        SpecializedRenderPipeline, SpecializedRenderPipelines, TextureFormat, TextureSampleType,
    },
    renderer::{RenderContext, RenderDevice, ViewQuery},
    view::{ExtractedView, ViewDepthStencilTexture, ViewTarget},
    Render, RenderApp, RenderStartup, RenderSystems,
};
use bevy::shader::ShaderRef;

/// The surface shader, on top of the standard material (whose colour, textures, alpha and shadow passes it keeps)
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
#[data(50, ToonUniform, binding_array(101))]
#[bindless(index_table(range(50..51), binding(100)))]
pub struct Toon {
    /// Reserved for per-material tuning; bindless needs the extension to carry some data
    pub params: Vec4,
}

#[derive(Clone, Default, ShaderType)]
pub struct ToonUniform {
    params: Vec4,
}

impl From<&Toon> for ToonUniform {
    fn from(t: &Toon) -> Self {
        ToonUniform { params: t.params }
    }
}

impl MaterialExtension for Toon {
    fn fragment_shader() -> ShaderRef {
        "embedded://monzaire/toon.wesl".into()
    }
}

pub type ToonMaterial = ExtendedMaterial<StandardMaterial, Toon>;

/// Keeps a mesh on the standard material (things that change their own material, like the wheel's buttons)
#[derive(Component)]
pub struct KeepPbr;

/// Each standard material already turned, so a car or circuit sharing one gets the same
#[derive(Resource, Default)]
pub struct Turned(pub HashMap<AssetId<StandardMaterial>, Handle<ToonMaterial>>);

/// The ink pass's settings, on the driving camera
#[derive(Component, ExtractComponent, Clone, Copy, ShaderType)]
#[extract_app(RenderApp)]
pub struct Ink {
    /// near plane, line width in pixels, fade start (m), fade end (m)
    pub a: Vec4,
    /// line colour as a multiplier, strength
    pub color: Vec4,
    /// saturation, contrast, crease threshold, silhouette threshold
    pub grade: Vec4,
}

impl Default for Ink {
    fn default() -> Self {
        Self { a: Vec4::new(0.1, 1.0, 140.0, 520.0), color: Vec4::new(0.08, 0.07, 0.12, 0.9), grade: Vec4::new(1.12, 0.18, 0.02, 0.06) }
    }
}

pub struct ToonPlugin;

impl Plugin for ToonPlugin {
    fn build(&self, app: &mut App) {
        bevy::asset::embedded_asset!(app, "toon.wesl");
        bevy::asset::embedded_asset!(app, "ink.wesl");
        app.add_plugins(MaterialPlugin::<ToonMaterial>::default())
            .add_plugins((ExtractComponentPlugin::<Ink>::default(), UniformComponentPlugin::<Ink>::default()))
            .init_resource::<Turned>()
            // After the car's rig, which finds the paint by its standard material, and before the frame is drawn
            .add_systems(Update, turn.after(crate::car_model::rig).run_if(in_state(crate::menu::AppState::Driving)))
            .add_systems(PostUpdate, (follow_changes, ink_follow).run_if(in_state(crate::menu::AppState::Driving)));
        let Some(render_app) = app.get_sub_app_mut(RenderApp) else { return };
        render_app
            .init_resource::<SpecializedRenderPipelines<InkPipeline>>()
            .add_systems(RenderStartup, init_pipeline)
            .add_systems(Render, prepare_pipelines.in_set(RenderSystems::Prepare))
            .add_systems(Core3d, ink_pass.in_set(Core3dSystems::PostProcess).before(tonemapping));
    }
}

/// Whether a standard material should stay as it is: unlit things (streaks, markers) and additive or multiplied
/// overlays already look the way they are meant to
fn keep(m: &StandardMaterial) -> bool {
    m.unlit || matches!(m.alpha_mode, AlphaMode::Add | AlphaMode::Multiply | AlphaMode::Premultiplied)
}

/// New meshes in the scene (the circuit, the cars, the tyres) move onto the stylised material. A material not loaded
/// yet is tried again next frame
#[allow(clippy::too_many_arguments)]
fn turn(
    mut commands: Commands,
    added: Query<Entity, (Added<MeshMaterial3d<StandardMaterial>>, Without<KeepPbr>)>,
    mats: Query<&MeshMaterial3d<StandardMaterial>>,
    names: Query<&Name>,
    parents: Query<&ChildOf>,
    standard: Res<Assets<StandardMaterial>>,
    mut toon: ResMut<Assets<ToonMaterial>>,
    mut turned: ResMut<Turned>,
    mut waiting: Local<Vec<Entity>>,
) {
    if !crate::graphics::toon() {
        return;
    }
    let mut todo = std::mem::take(&mut *waiting);
    todo.extend(added.iter());
    for e in todo {
        let Ok(m) = mats.get(e) else { continue };
        // The steering wheel keeps its own: its screen and buttons light up through the standard material
        if parents.iter_ancestors(e).any(|a| names.get(a).is_ok_and(|n| n.as_str() == "STEER" || n.as_str() == "STEER_BASE")) {
            continue;
        }
        let id = m.0.id();
        let handle = match turned.0.get(&id) {
            Some(h) => h.clone(),
            None => {
                let Some(base) = standard.get(id) else {
                    waiting.push(e);
                    continue;
                };
                if keep(base) {
                    continue;
                }
                let h = toon.add(ToonMaterial { base: base.clone(), extension: Toon::default() });
                turned.0.insert(id, h.clone());
                h
            }
        };
        commands.entity(e).remove::<MeshMaterial3d<StandardMaterial>>().insert(MeshMaterial3d(handle));
    }
}

/// A standard material changed after it was turned (a livery, a lamp): the stylised copy follows
fn follow_changes(mut events: MessageReader<AssetEvent<StandardMaterial>>, standard: Res<Assets<StandardMaterial>>, mut toon: ResMut<Assets<ToonMaterial>>, turned: Res<Turned>) {
    for ev in events.read() {
        if let AssetEvent::Modified { id } = ev {
            if let (Some(h), Some(base)) = (turned.0.get(id), standard.get(*id)) {
                if let Some(mut t) = toon.get_mut(h) {
                    t.base = base.clone();
                }
            }
        }
    }
}

/// The ink follows the camera: its near plane (for reading distances out of the depth), and lines about a pixel
/// and a half wide on the screen whatever share of it the 3D view is drawn at
fn ink_follow(mut cams: Query<(&mut Ink, &Projection, &Camera)>) {
    for (mut ink, proj, cam) in &mut cams {
        let near = match proj {
            Projection::Perspective(p) => p.near,
            _ => 0.1,
        };
        let h = cam.physical_target_size().map_or(1000, |s| s.y);
        let width = if h >= 1100 { 2.0 } else { 1.0 };
        if ink.a.x != near || ink.a.y != width {
            ink.a.x = near;
            ink.a.y = width;
        }
    }
}

// ---- The ink pass (render world) ----

#[derive(Resource)]
struct InkPipeline {
    layout: BindGroupLayoutDescriptor,
    sampler: Sampler,
    shader: Handle<Shader>,
    fullscreen: FullscreenShader,
}

impl SpecializedRenderPipeline for InkPipeline {
    type Key = TextureFormat;

    fn specialize(&self, format: Self::Key) -> RenderPipelineDescriptor {
        RenderPipelineDescriptor {
            label: Some("monzaire_ink".into()),
            layout: vec![self.layout.clone()],
            vertex: self.fullscreen.to_vertex_state(),
            fragment: Some(FragmentState {
                shader: self.shader.clone(),
                targets: vec![Some(ColorTargetState { format, blend: None, write_mask: ColorWrites::ALL })],
                ..default()
            }),
            ..default()
        }
    }
}

fn init_pipeline(mut commands: Commands, device: Res<RenderDevice>, assets: Res<AssetServer>, fullscreen: Res<FullscreenShader>) {
    let layout = BindGroupLayoutDescriptor::new(
        "monzaire_ink_layout",
        &BindGroupLayoutEntries::sequential(
            ShaderStages::FRAGMENT,
            (texture_2d(TextureSampleType::Float { filterable: true }), sampler(SamplerBindingType::Filtering), texture_depth_2d(), uniform_buffer::<Ink>(true)),
        ),
    );
    commands.insert_resource(InkPipeline {
        layout,
        sampler: device.create_sampler(&SamplerDescriptor::default()),
        shader: assets.load("embedded://monzaire/ink.wesl"),
        fullscreen: fullscreen.clone(),
    });
}

#[derive(Component)]
struct InkPipelineId(CachedRenderPipelineId);

fn prepare_pipelines(mut commands: Commands, cache: Res<PipelineCache>, mut pipelines: ResMut<SpecializedRenderPipelines<InkPipeline>>, pipeline: Option<Res<InkPipeline>>, views: Query<(Entity, &ExtractedView), With<Ink>>) {
    let Some(pipeline) = pipeline else { return };
    for (e, view) in &views {
        let id = pipelines.specialize(&cache, &pipeline, view.target_format);
        commands.entity(e).insert(InkPipelineId(id));
    }
}

fn ink_pass(
    view: ViewQuery<(&ViewTarget, &ViewDepthStencilTexture, &DynamicUniformIndex<Ink>, &InkPipelineId)>,
    cache: Res<PipelineCache>,
    pipeline: Res<InkPipeline>,
    uniforms: Res<ComponentUniforms<Ink>>,
    mut ctx: RenderContext,
) {
    let (target, depth, index, id) = view.into_inner();
    let Some(render_pipeline) = cache.get_render_pipeline(id.0) else { return };
    let Some(binding) = uniforms.uniforms().binding() else { return };
    let Some(depth_view) = depth.attachment.depth_stencil_views().depth_only_view() else { return };
    let post = target.post_process_write();
    let bind_group = ctx.render_device().create_bind_group(
        "monzaire_ink",
        &cache.get_bind_group_layout(&pipeline.layout),
        &BindGroupEntries::sequential((post.source, &pipeline.sampler, depth_view, binding)),
    );
    let mut pass = ctx.command_encoder().begin_render_pass(&RenderPassDescriptor {
        label: Some("monzaire_ink"),
        color_attachments: &[Some(RenderPassColorAttachment { view: post.destination, depth_slice: None, resolve_target: None, ops: Operations::default() })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    pass.set_pipeline(render_pipeline);
    pass.set_bind_group(0, &bind_group, &[index.index()]);
    pass.draw(0..3, 0..1);
}
