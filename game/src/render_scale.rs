//! The 3D view drawn at a share of the screen's pixels and scaled up smoothly, with the HUD drawn on top at the
//! screen's full sharpness. A Retina laptop has 4.7 million pixels; shadows, reflections, bloom and motion blur all
//! cost per pixel, so this is the biggest lever on the frame rate

use crate::menu::Settings;
use crate::MainCamera;
use bevy::camera::RenderTarget;
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use bevy::window::PrimaryWindow;

/// The 2D camera that puts the picture on the window, and carries the HUD
#[derive(Component)]
pub struct ViewCamera;

#[derive(Component)]
pub struct ViewImage;

/// The share of the screen's pixels each preset draws (per side). `MONZAIRE_SCALE` overrides, for measuring
pub fn share(settings: &Settings) -> f32 {
    if let Some(s) = std::env::var("MONZAIRE_SCALE").ok().and_then(|v| v.parse::<f32>().ok()) {
        return s.clamp(0.3, 1.0);
    }
    match settings.quality {
        3 => 0.8,
        2 => 0.7,
        1 => 0.6,
        _ => 0.5,
    }
}

/// Keeps the picture's size in step with the window and the preset
pub fn follow(
    mut commands: Commands,
    settings: Res<Settings>,
    window: Query<&Window, With<PrimaryWindow>>,
    main: Query<Entity, With<MainCamera>>,
    mut shown: Query<&mut ImageNode, With<ViewImage>>,
    view: Query<(), With<ViewCamera>>,
    mut images: ResMut<Assets<Image>>,
    mut last: Local<UVec2>,
) {
    let (Ok(window), Ok(cam)) = (window.single(), main.single()) else { return };
    let k = share(&settings);
    let size = UVec2::new(((window.physical_width() as f32 * k) as u32).max(64), ((window.physical_height() as f32 * k) as u32).max(64));
    if *last == size && !view.is_empty() {
        return;
    }
    *last = size;
    let image = images.add(Image::new_target_texture(size.x, size.y, TextureFormat::Bgra8UnormSrgb, None));
    commands.entity(cam).insert(RenderTarget::Image(image.clone().into()));
    if let Ok(mut node) = shown.single_mut() {
        node.image = image;
        return;
    }
    let view_cam = commands
        .spawn((crate::SessionEntity, ViewCamera, IsDefaultUiCamera, Camera2d, Msaa::Off, Camera { order: 1, clear_color: ClearColorConfig::Custom(Color::BLACK), ..default() }))
        .id();
    commands.spawn((
        crate::SessionEntity,
        ViewImage,
        UiTargetCamera(view_cam),
        ImageNode::new(image),
        Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() },
        GlobalZIndex(-1000),
    ));
}

