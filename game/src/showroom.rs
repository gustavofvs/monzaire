//! The 3D scene behind the menu, in the game's toon look: the car on a slowly turning turntable
//! on a night stage: a dark floor with a faint grid, a volt light ring, light panels standing round the back.
//! Everything is drawn with the toon material and inked by the depth outlines, like the driving scene.

use crate::car_visual::Livery;
use crate::menu::{AppState, Menu, MenuCamera, Screen, Settings};
use crate::toon::{Ink, Toon, ToonMaterial};
use bevy::anti_alias::fxaa::Fxaa;
use bevy::asset::RenderAssetUsages;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::gltf::GltfMaterialName;
use bevy::light::{CascadeShadowConfigBuilder, DirectionalLightShadowMap, GeneratedEnvironmentMapLight};
use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages, TextureViewDescriptor, TextureViewDimension};
use bevy::render::view::Msaa;
use serde_json::Value;

#[derive(Component)]
struct Showroom;

#[derive(Component)]
struct Turntable;

#[derive(Component)]
struct ShowCar;

#[derive(Component)]
struct EmptyPlinth;

/// What is on show and where the camera is going
#[derive(Resource, Default)]
struct Stage {
    car: String,
    painted: bool,
    eye: Vec3,
    look: Vec3,
    started: bool,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Stage>()
        .add_systems(OnEnter(AppState::Menu), spawn)
        .add_systems(OnExit(AppState::Menu), despawn)
        .add_systems(Update, (show_car, paint, toonify, turn, glide).chain().run_if(in_state(AppState::Menu)));
}

fn mat(materials: &mut Assets<StandardMaterial>, c: Color) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial { base_color: c, perceptual_roughness: 0.35, reflectance: 0.45, ..default() })
}

/// Studio softbox cubemap for crisp automotive clearcoat & glass reflections in the showroom
fn studio_env(images: &mut Assets<Image>) -> Handle<Image> {
    let n = 128u32;
    let mut data = Vec::with_capacity((n * n * 6 * 4) as usize);
    for face in 0..6 {
        for y in 0..n {
            for x in 0..n {
                let u = 2.0 * (x as f32 + 0.5) / n as f32 - 1.0;
                let v = 2.0 * (y as f32 + 0.5) / n as f32 - 1.0;
                let d = match face {
                    0 => Vec3::new(1.0, -v, -u),
                    1 => Vec3::new(-1.0, -v, u),
                    2 => Vec3::new(u, 1.0, v),
                    3 => Vec3::new(u, -1.0, -v),
                    4 => Vec3::new(u, -v, 1.0),
                    _ => Vec3::new(-u, -v, -1.0),
                }
                .normalize();
                let mut c = if d.y >= 0.0 {
                    Vec3::new(0.05, 0.06, 0.09).lerp(Vec3::new(0.14, 0.16, 0.22), d.y.powf(0.6))
                } else {
                    Vec3::new(0.05, 0.06, 0.08).lerp(Vec3::new(0.02, 0.02, 0.03), (-d.y).min(1.0))
                };
                // Overhead studio softbox strips (carve crisp specular bands across hood, roof & glass)
                if d.y > 0.42 {
                    let sx = (d.x / d.y).abs();
                    let sz = (d.z / d.y).abs();
                    if (sx < 0.22 || (sx > 0.58 && sx < 0.85)) && sz < 1.15 {
                        c += Vec3::new(0.95, 0.97, 1.0) * 0.95;
                    }
                }
                // Warm front-right & cool left rim light panels along the horizon
                if d.y > 0.04 && d.y < 0.38 {
                    let az = d.x.atan2(d.z);
                    let panel = ((az * 6.0).cos() - 0.72).max(0.0) / 0.28;
                    let tint = if d.x > 0.0 { Vec3::new(1.0, 0.95, 0.86) } else { Vec3::new(0.75, 0.88, 1.0) };
                    c += tint * (panel * 0.65);
                }
                // Subtle volt studio accent strip at horizon
                if d.y.abs() < 0.035 {
                    c += Vec3::new(0.32, 0.40, 0.02) * (1.0 - d.y.abs() / 0.035);
                }
                for k in 0..3 {
                    data.push((c[k].clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0) as u8);
                }
                data.push(255);
            }
        }
    }
    let mut img = Image::new(Extent3d { width: n, height: n, depth_or_array_layers: 6 }, TextureDimension::D2, data, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD);
    img.texture_view_descriptor = Some(TextureViewDescriptor { dimension: Some(TextureViewDimension::Cube), ..default() });
    images.add(img)
}

fn spawn(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>, mut images: ResMut<Assets<Image>>, mut stage: ResMut<Stage>) {
    *stage = Stage::default();
    let is_toon = crate::graphics::toon();
    // A night automotive studio: glossy turntable, crisp studio reflections, soft bloom on headlights & volt ring
    let night = Color::srgb(0.014, 0.017, 0.028);
    commands.insert_resource(ClearColor(night));
    let env_map = studio_env(&mut images);
    if is_toon {
        commands.spawn((
            Showroom,
            MenuCamera,
            Camera3d { depth_texture_usages: (TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING).into(), ..default() },
            Camera { clear_color: ClearColorConfig::Custom(night), ..default() },
            Projection::Perspective(PerspectiveProjection { fov: 30f32.to_radians(), near: 0.1, far: 400.0, ..default() }),
            Tonemapping::None,
            Msaa::Off,
            Ink { a: Vec4::new(0.1, 1.6, 30.0, 90.0), ..default() },
            DistanceFog { color: night, falloff: FogFalloff::Linear { start: 18.0, end: 68.0 }, ..default() },
            Transform::from_xyz(5.5, 1.4, 8.5).looking_at(Vec3::new(0.0, 0.6, 0.0), Vec3::Y),
        ));
    } else {
        commands.spawn((
            Showroom,
            MenuCamera,
            Camera3d::default(),
            Camera { clear_color: ClearColorConfig::Custom(night), ..default() },
            Projection::Perspective(PerspectiveProjection { fov: 30f32.to_radians(), near: 0.1, far: 400.0, ..default() }),
            Tonemapping::TonyMcMapface,
            crate::graphics::grade(),
            Msaa::Off,
            Fxaa::default(),
            GeneratedEnvironmentMapLight { environment_map: env_map, intensity: 820.0, ..default() },
            DistanceFog { color: night, falloff: FogFalloff::Linear { start: 18.0, end: 68.0 }, ..default() },
            Transform::from_xyz(5.5, 1.4, 8.5).looking_at(Vec3::new(0.0, 0.6, 0.0), Vec3::Y),
        ));
    }
    // The menu's text, drawn last over the scene
    commands.spawn((Showroom, IsDefaultUiCamera, Camera2d, Msaa::Off, Camera { order: 2, clear_color: ClearColorConfig::None, ..default() }));
    // Three-point automotive studio lighting: overhead warm key, cool rim edge light, front-quarter fill
    commands.spawn((
        Showroom,
        DirectionalLight { illuminance: if is_toon { 11_000.0 } else { 14_500.0 }, shadow_maps_enabled: true, color: Color::srgb(1.0, 0.96, 0.90), ..default() },
        Transform::from_xyz(4.5, 9.5, 6.5).looking_at(Vec3::ZERO, Vec3::Y),
        CascadeShadowConfigBuilder { num_cascades: 1, first_cascade_far_bound: 20.0, maximum_distance: 30.0, ..default() }.build(),
    ));
    if !is_toon {
        commands.spawn((
            Showroom,
            DirectionalLight { illuminance: 8_500.0, shadow_maps_enabled: false, color: Color::srgb(0.74, 0.86, 1.0), ..default() },
            Transform::from_xyz(-6.0, 5.0, -7.0).looking_at(Vec3::ZERO, Vec3::Y),
        ));
        commands.spawn((
            Showroom,
            PointLight { intensity: 70_000.0, range: 18.0, radius: 1.2, shadow_maps_enabled: false, color: Color::srgb(1.0, 0.96, 0.90), ..default() },
            Transform::from_xyz(3.2, 1.6, 5.5),
        ));
    }
    commands.insert_resource(DirectionalLightShadowMap { size: 2048 });
    commands.insert_resource(GlobalAmbientLight { color: Color::srgb(0.65, 0.74, 1.0), brightness: if is_toon { 500.0 } else { 150.0 }, ..default() });

    let glow = |m: &mut Assets<StandardMaterial>, c: Color| m.add(StandardMaterial { base_color: c, unlit: true, ..default() });
    // The floor: dark obsidian studio asphalt, a faint grid painted on it
    commands.spawn((Showroom, Mesh3d(meshes.add(Plane3d::default().mesh().size(400.0, 400.0))), MeshMaterial3d(materials.add(StandardMaterial { base_color: Color::srgb(0.015, 0.018, 0.024), perceptual_roughness: 0.44, reflectance: 0.35, ..default() }))));
    let grid = glow(&mut materials, Color::srgb(0.09, 0.11, 0.15));
    let along = meshes.add(Cuboid::new(0.03, 0.005, 80.0));
    let across = meshes.add(Cuboid::new(80.0, 0.005, 0.03));
    for k in -12..=12 {
        let x = k as f32 * 3.0;
        commands.spawn((Showroom, Mesh3d(along.clone()), MeshMaterial3d(grid.clone()), Transform::from_xyz(x, 0.003, -20.0)));
        commands.spawn((Showroom, Mesh3d(across.clone()), MeshMaterial3d(grid.clone()), Transform::from_xyz(0.0, 0.003, -x)));
    }

    // The turntable: a dark disc ringed with a volt light and a fainter white one
    let volt = glow(&mut materials, Color::srgb(0.8, 1.0, 0.0));
    commands.spawn((Showroom, Mesh3d(meshes.add(Cylinder::new(3.6, 0.12).mesh().resolution(96))), MeshMaterial3d(mat(&mut materials, Color::srgb(0.035, 0.040, 0.050))), Transform::from_xyz(0.0, 0.06, 0.0)));
    commands.spawn((Showroom, Mesh3d(meshes.add(Torus::new(3.58, 3.66).mesh().major_resolution(128).minor_resolution(6))), MeshMaterial3d(volt.clone()), Transform::from_xyz(0.0, 0.12, 0.0)));
    commands.spawn((Showroom, Mesh3d(meshes.add(Torus::new(4.3, 4.34).mesh().major_resolution(128).minor_resolution(6))), MeshMaterial3d(glow(&mut materials, Color::srgb(0.35, 0.40, 0.48))), Transform::from_xyz(0.0, 0.01, 0.0)));
    // The turning part: marks round its edge, so the turn is seen
    commands.spawn((Showroom, Turntable, Transform::from_xyz(0.0, 0.12, 0.0).with_rotation(Quat::from_rotation_y(-0.55)), Visibility::default())).with_children(|t| {
        let tick = meshes.add(Cuboid::new(0.06, 0.01, 0.35));
        let white = glow(&mut materials, Color::srgb(0.55, 0.58, 0.64));
        for i in 0..48 {
            let a = i as f32 / 48.0 * std::f32::consts::TAU;
            let m = if i % 12 == 0 { volt.clone() } else { white.clone() };
            t.spawn((Mesh3d(tick.clone()), MeshMaterial3d(m), Transform::from_xyz(a.sin() * 3.25, 0.005, a.cos() * 3.25).with_rotation(Quat::from_rotation_y(a))));
        }
    });

    // Light panels standing in an arc behind, like a studio's; a few in volt
    let panel = meshes.add(Cuboid::new(0.16, 4.2, 0.16));
    let white = glow(&mut materials, Color::srgb(0.78, 0.82, 0.9));
    let dim = glow(&mut materials, Color::srgb(0.28, 0.31, 0.38));
    for i in 0..15 {
        let a = (i as f32 / 14.0 - 0.5) * 1.9;
        let r = 24.0;
        let m = match i % 6 {
            0 => volt.clone(),
            3 => white.clone(),
            _ => dim.clone(),
        };
        commands.spawn((Showroom, Mesh3d(panel.clone()), MeshMaterial3d(m), Transform::from_xyz(a.sin() * r, 2.1, -a.cos() * r)));
    }
}

fn despawn(mut commands: Commands, all: Query<Entity, With<Showroom>>) {
    for e in &all {
        commands.entity(e).despawn();
    }
    // The session's sky and light
    commands.insert_resource(ClearColor(Color::srgb(0.52, 0.7, 0.92)));
    commands.insert_resource(GlobalAmbientLight { color: Color::srgb(0.75, 0.82, 1.0), brightness: 900.0, ..default() });
}

/// The car on show: the one focused in the car list, else the chosen one
fn wanted_car(menu: &Menu, settings: &Settings) -> String {
    menu.previewed_car().unwrap_or_else(|| settings.car.clone())
}

#[allow(clippy::too_many_arguments)]
fn show_car(
    mut commands: Commands,
    menu: Res<Menu>,
    settings: Res<Settings>,
    assets: Res<AssetServer>,
    mut stage: ResMut<Stage>,
    mut table: Query<(Entity, &mut Transform), With<Turntable>>,
    old: Query<Entity, Or<(With<ShowCar>, With<EmptyPlinth>)>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    livery: Res<Livery>,
) {
    let want = wanted_car(&menu, &settings);
    if want == stage.car {
        return;
    }
    let Ok((table, mut table_tr)) = table.single_mut() else { return };
    // Reset to hero front-3/4 angle so headlights, grille & side profile greet the player immediately
    table_tr.rotation = Quat::from_rotation_y(-0.55);
    for e in &old {
        commands.entity(e).despawn();
    }
    stage.car = want.clone();
    stage.painted = false;
    if let Some((dir, source)) = crate::paths::find_car_model_dir(&want) {
        let scene = assets.load(GltfAssetLabel::Scene(0).from_asset(format!("{source}://{want}/car.glb")));
        commands.entity(table).with_children(|c| {
            c.spawn((ShowCar, WorldAssetRoot(scene), Transform::from_xyz(0.0, 0.0, 0.0)));
        });
        let _ = dir;
    } else {
        // No GLB yet: show the game's detailed procedural car on the turntable
        let show = crate::car_visual::spawn_showroom_car(&mut commands, &mut meshes, &mut materials, &livery, &want);
        commands.entity(show).insert(EmptyPlinth);
        commands.entity(table).add_child(show);
        stage.painted = true;
    }
}

/// The livery on the car's paint, as on track
fn paint(mut stage: ResMut<Stage>, livery: Res<Livery>, cars: Query<(), With<ShowCar>>, mats: Query<(&GltfMaterialName, &MeshMaterial3d<StandardMaterial>)>, mut materials: ResMut<Assets<StandardMaterial>>) {
    if stage.painted || cars.is_empty() {
        return;
    }
    let finish = crate::car_model::finish_of(&stage.car);
    let mut touched = false;
    for (name, m) in &mats {
        if let Some(mut mat) = materials.get_mut(&m.0) {
            touched |= crate::car_model::finish_material(&name.0, &finish, &mut mat);
        }
    }
    if touched {
        stage.painted = true;
    }
    for (name, m) in &mats {
        let colour = match name.0.as_str() {
            "EXT_PAINT_PRIMARY" => livery.primary,
            "EXT_PAINT_SECONDARY" => livery.secondary,
            "EXT_PAINT_ACCENT" => livery.accent,
            _ => continue,
        };
        if let Some(mut mat) = materials.get_mut(&m.0) {
            mat.base_color = colour;
            mat.metallic = 0.3;
            mat.perceptual_roughness = 0.25;
            stage.painted = true;
        }
    }
}

/// Everything in the scene moves onto the toon material once painted (lamps and overlays stay as they are)
fn toonify(
    mut commands: Commands,
    added: Query<Entity, Added<MeshMaterial3d<StandardMaterial>>>,
    mats: Query<&MeshMaterial3d<StandardMaterial>>,
    standard: Res<Assets<StandardMaterial>>,
    mut toon: ResMut<Assets<ToonMaterial>>,
    mut turned: Local<HashMap<AssetId<StandardMaterial>, Handle<ToonMaterial>>>,
    mut waiting: Local<Vec<Entity>>,
) {
    if !crate::graphics::toon() {
        return;
    }
    let mut todo = std::mem::take(&mut *waiting);
    todo.extend(added.iter());
    for e in todo {
        let Ok(m) = mats.get(e) else { continue };
        let id = m.0.id();
        let handle = match turned.get(&id) {
            Some(h) => h.clone(),
            None => {
                let Some(base) = standard.get(id) else {
                    waiting.push(e);
                    continue;
                };
                if base.unlit || matches!(base.alpha_mode, AlphaMode::Add | AlphaMode::Multiply | AlphaMode::Premultiplied) {
                    continue;
                }
                let h = toon.add(ToonMaterial { base: base.clone(), extension: Toon::default() });
                turned.insert(id, h.clone());
                h
            }
        };
        commands.entity(e).remove::<MeshMaterial3d<StandardMaterial>>().insert(MeshMaterial3d(handle));
    }
}

/// The turntable never stops: slowly round, a little quicker in the garage
fn turn(time: Res<Time>, menu: Res<Menu>, mut table: Query<&mut Transform, With<Turntable>>) {
    let speed = if matches!(menu.screen, Screen::Car) { 0.32 } else { 0.16 };
    for mut t in &mut table {
        t.rotate_y(speed * time.delta_secs());
    }
}


/// The circuit's line seen from above (x, z), from its samples; the built-in circuit has none on disk
pub fn centreline(id: &str) -> Option<(Vec<Vec2>, Vec<f32>, Vec<usize>, Vec<f32>)> {
    let dir = crate::paths::find_track_dir(id)?;
    let text = std::fs::read_to_string(dir.join("track_data.json")).ok()?;
    let v: Value = serde_json::from_str(&text).ok()?;
    let samples = v["samples"].as_array()?;
    let mut pts = Vec::new();
    let mut hs = Vec::new();
    let mut secs = Vec::new();
    let mut ws = Vec::new();
    for s in samples {
        ws.push(s["w"].as_f64().unwrap_or(12.0) as f32);
        let p = &s["p"];
        pts.push(Vec2::new(p[0].as_f64()? as f32, p[2].as_f64()? as f32));
        hs.push(p[1].as_f64().unwrap_or(0.0) as f32);
        secs.push((s["sec"].as_u64().unwrap_or(1).max(1) - 1).min(2) as usize);
    }
    (pts.len() > 8).then_some((pts, hs, secs, ws))
}

/// Each screen has its shot, framing the car in the space the panels leave; the camera glides to it
fn glide(time: Res<Time>, menu: Res<Menu>, mut stage: ResMut<Stage>, mut cam: Query<&mut Transform, With<MenuCamera>>) {
    let t = time.elapsed_secs();
    let (eye, look) = match menu.screen {
        // Between the buttons on the left and the cards on the right
        Screen::Main => (Vec3::new(5.4, 1.5, 10.6), Vec3::new(0.3, 0.75, 0.0)),
        // Up and to the left of the info panel, above the cards
        Screen::Car | Screen::Track | Screen::Career => (Vec3::new(5.4, 1.5, 14.0), Vec3::new(2.4, -0.6, 0.0)),
        Screen::Race => (Vec3::new(-3.2, 1.5, 9.6), Vec3::new(-2.9, 0.4, 0.0)),
        // Small, between the title and the settings
        _ => (Vec3::new(-1.0, 2.6, 15.0), Vec3::new(3.2, -0.9, 0.0)),
    };
    // Never still: the camera swings slowly round the car and breathes in and out
    let eye = Quat::from_rotation_y((t * 0.11).sin() * 0.32) * eye;
    let eye = eye * (1.0 + (t * 0.23).sin() * 0.04) + Vec3::new(0.0, (t * 0.17).sin() * 0.12, 0.0);
    if !stage.started {
        stage.started = true;
        stage.eye = eye + Vec3::new(-4.0, 1.5, 6.0);
        stage.look = look;
    }
    let k = 1.0 - (-time.delta_secs() * 2.6).exp();
    stage.eye = stage.eye.lerp(eye, k);
    stage.look = stage.look.lerp(look, k);
    for mut tr in &mut cam {
        *tr = Transform::from_translation(stage.eye).looking_at(stage.look, Vec3::Y);
    }
}
