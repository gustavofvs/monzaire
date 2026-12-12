//! The 3D scene behind the menu: the car on a turntable in a dark studio, lit like a launch, and a glowing 3D map of
//! the chosen circuit floating beside it. The camera glides between shots as you move through the menu.

use crate::car_visual::Livery;
use crate::menu::{AppState, Menu, MenuCamera, Screen, Settings};
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::light::CascadeShadowConfigBuilder;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::asset::RenderAssetUsages;
use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use bevy::gltf::GltfMaterialName;
use serde_json::Value;

/// Where the circuit map floats
const MAP_AT: Vec3 = Vec3::new(70.0, 0.0, 0.0);
/// Its size across (m)
const MAP_SIZE: f32 = 26.0;

#[derive(Component)]
struct Showroom;

#[derive(Component)]
struct Turntable;

#[derive(Component)]
struct ShowCar;

#[derive(Component)]
struct MapRibbon;

#[derive(Component)]
struct EmptyPlinth;

/// What is on show and where the camera is going
#[derive(Resource, Default)]
struct Stage {
    car: String,
    track: String,
    painted: bool,
    eye: Vec3,
    look: Vec3,
    started: bool,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Stage>()
        .add_systems(OnEnter(AppState::Menu), spawn)
        .add_systems(OnExit(AppState::Menu), despawn)
        .add_systems(Update, (show_car, show_map, paint, turn, glide).run_if(in_state(AppState::Menu)));
}

fn spawn(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>, mut stage: ResMut<Stage>) {
    *stage = Stage::default();
    commands.insert_resource(ClearColor(Color::srgb(0.004, 0.004, 0.006)));
    commands.spawn((
        Showroom,
        MenuCamera,
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection { fov: 32f32.to_radians(), far: 600.0, ..default() }),
        Tonemapping::AgX,
        Bloom { intensity: 0.22, ..Bloom::NATURAL },
        DistanceFog { color: Color::srgb(0.004, 0.004, 0.006), falloff: FogFalloff::Linear { start: 30.0, end: 140.0 }, ..default() },
        Transform::from_xyz(5.5, 1.4, 5.5).looking_at(Vec3::new(0.0, 0.5, 0.0), Vec3::Y),
    ));
    // A black, glossy studio floor that mirrors the lights
    commands.spawn((
        Showroom,
        Mesh3d(meshes.add(Plane3d::default().mesh().size(400.0, 400.0))),
        MeshMaterial3d(materials.add(StandardMaterial { base_color: Color::srgb(0.012, 0.012, 0.014), perceptual_roughness: 0.18, reflectance: 0.7, ..default() })),
    ));
    // The turntable, ringed in the accent red
    commands
        .spawn((
            Showroom,
            Turntable,
            Mesh3d(meshes.add(Cylinder::new(3.4, 0.06))),
            MeshMaterial3d(materials.add(StandardMaterial { base_color: Color::srgb(0.035, 0.035, 0.04), metallic: 0.6, perceptual_roughness: 0.3, ..default() })),
            Transform::from_xyz(0.0, 0.03, 0.0),
        ));
    commands.spawn((
        Showroom,
        Mesh3d(meshes.add(Torus::new(3.38, 3.46))),
        MeshMaterial3d(materials.add(StandardMaterial { base_color: Color::BLACK, emissive: LinearRgba::rgb(9.0, 0.6, 0.35), ..default() })),
        Transform::from_xyz(0.0, 0.065, 0.0),
    ));
    // Light bars on the far walls, the studio's only décor
    let bar = materials.add(StandardMaterial { base_color: Color::BLACK, emissive: LinearRgba::rgb(2.2, 2.2, 2.4), ..default() });
    let red = materials.add(StandardMaterial { base_color: Color::BLACK, emissive: LinearRgba::rgb(5.0, 0.3, 0.2), ..default() });
    for k in 0..9 {
        let a = -1.3 + k as f32 * 0.32;
        let p = Vec3::new(a.sin() * 26.0, 3.2, -a.cos() * 26.0);
        commands.spawn((
            Showroom,
            Mesh3d(meshes.add(Cuboid::new(0.12, 5.5, 0.12))),
            MeshMaterial3d(if k == 4 { red.clone() } else { bar.clone() }),
            Transform::from_translation(p),
        ));
    }
    commands.spawn((
        Showroom,
        Mesh3d(meshes.add(Cuboid::new(16.0, 0.05, 0.6))),
        MeshMaterial3d(bar.clone()),
        Transform::from_xyz(0.0, 7.5, 0.0),
    ));
    // The key light high in front, a cool fill, and red rim lights behind the car
    commands.spawn((
        Showroom,
        SpotLight { intensity: 9_000_000.0, range: 40.0, outer_angle: 0.62, inner_angle: 0.3, shadow_maps_enabled: true, color: Color::srgb(1.0, 0.97, 0.92), ..default() },
        Transform::from_xyz(3.0, 9.0, 5.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        Showroom,
        SpotLight { intensity: 2_500_000.0, range: 40.0, outer_angle: 0.8, color: Color::srgb(0.75, 0.82, 1.0), ..default() },
        Transform::from_xyz(-7.0, 4.0, 4.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    for x in [-5.0, 5.0] {
        commands.spawn((
            Showroom,
            SpotLight { intensity: 4_000_000.0, range: 40.0, outer_angle: 0.55, color: Color::srgb(1.0, 0.2, 0.12), ..default() },
            Transform::from_xyz(x, 2.2, -6.5).looking_at(Vec3::new(0.0, 0.4, 0.0), Vec3::Y),
        ));
    }
    // Moonlight over the map
    commands.spawn((
        Showroom,
        DirectionalLight { illuminance: 600.0, shadow_maps_enabled: false, color: Color::srgb(0.7, 0.78, 1.0), ..default() },
        Transform::from_rotation(Quat::from_euler(EulerRot::YXZ, 0.6, -1.0, 0.0)),
        CascadeShadowConfigBuilder::default().build(),
    ));
    commands.insert_resource(GlobalAmbientLight { color: Color::srgb(0.6, 0.65, 0.8), brightness: 60.0, ..default() });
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
    table: Query<Entity, With<Turntable>>,
    old: Query<Entity, Or<(With<ShowCar>, With<EmptyPlinth>)>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let want = wanted_car(&menu, &settings);
    if want == stage.car {
        return;
    }
    let Ok(table) = table.single() else { return };
    for e in &old {
        commands.entity(e).despawn();
    }
    stage.car = want.clone();
    stage.painted = false;
    if crate::car_model::cars_dir().join(&want).join("car.glb").exists() {
        let scene = assets.load(GltfAssetLabel::Scene(0).from_asset(format!("user://{want}/car.glb")));
        commands.entity(table).with_children(|c| {
            c.spawn((ShowCar, WorldAssetRoot(scene), Transform::from_xyz(0.0, 0.03, 0.0)));
        });
    } else {
        // No model yet: a softly lit cover in its place
        commands.entity(table).with_children(|c| {
            c.spawn((
                EmptyPlinth,
                Mesh3d(meshes.add(Capsule3d::new(0.55, 3.2))),
                MeshMaterial3d(materials.add(StandardMaterial { base_color: Color::srgb(0.08, 0.08, 0.09), perceptual_roughness: 0.55, ..default() })),
                Transform::from_xyz(0.0, 0.42, 0.0).with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)).with_scale(Vec3::new(1.5, 1.0, 0.55)),
            ));
        });
    }
}

/// The livery on the car's paint, as on track
fn paint(mut stage: ResMut<Stage>, livery: Res<Livery>, cars: Query<(), With<ShowCar>>, mats: Query<(&GltfMaterialName, &MeshMaterial3d<StandardMaterial>)>, mut materials: ResMut<Assets<StandardMaterial>>) {
    if stage.painted || cars.is_empty() {
        return;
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
            mat.clearcoat = 1.0;
            mat.clearcoat_perceptual_roughness = 0.05;
            stage.painted = true;
        }
    }
}

fn turn(time: Res<Time>, menu: Res<Menu>, mut table: Query<&mut Transform, With<Turntable>>) {
    let rate = if matches!(menu.screen, Screen::Car) { 0.0 } else { 0.12 };
    for mut t in &mut table {
        if rate == 0.0 {
            // The car list stops the turn on the car's three-quarter view
            let want = Quat::from_rotation_y(-0.55);
            t.rotation = t.rotation.slerp(want, 1.0 - (-time.delta_secs() * 2.5).exp());
        } else {
            t.rotate_y(rate * time.delta_secs());
        }
    }
}

/// The circuit as a glowing ribbon, from its samples
fn show_map(mut commands: Commands, menu: Res<Menu>, settings: Res<Settings>, mut stage: ResMut<Stage>, old: Query<Entity, With<MapRibbon>>, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    let want = menu.previewed_track().unwrap_or_else(|| settings.track.clone());
    if want == stage.track {
        return;
    }
    stage.track = want.clone();
    for e in &old {
        commands.entity(e).despawn();
    }
    let Some(points) = centreline(&want) else { return };
    let (min, max) = points.iter().fold((Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)), |(a, b), p| (a.min(*p), b.max(*p)));
    let centre = (min + max) / 2.0;
    let scale = MAP_SIZE / (max - min).max_element().max(1.0);
    let pts: Vec<Vec2> = points.iter().map(|p| (*p - centre) * scale).collect();
    let ribbon = |half: f32, y: f32| -> Mesh {
        let n = pts.len();
        let mut pos = Vec::with_capacity(n * 2);
        for i in 0..n {
            let d = (pts[(i + 1) % n] - pts[(i + n - 1) % n]).normalize_or_zero();
            let side = Vec2::new(-d.y, d.x) * half;
            for s in [-1.0, 1.0] {
                let p = pts[i] + side * s;
                pos.push([p.x, y, p.y]);
            }
        }
        let mut idx = Vec::new();
        for i in 0..n as u32 {
            let j = (i + 1) % n as u32;
            idx.extend_from_slice(&[2 * i, 2 * j, 2 * i + 1, 2 * i + 1, 2 * j, 2 * j + 1]);
        }
        let normals = vec![[0.0, 1.0, 0.0]; pos.len()];
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
            .with_inserted_indices(Indices::U32(idx))
    };
    let glow = materials.add(StandardMaterial { base_color: Color::srgb(1.0, 1.0, 1.0), emissive: LinearRgba::rgb(3.0, 3.1, 3.4), double_sided: true, cull_mode: None, unlit: true, ..default() });
    let halo = materials.add(StandardMaterial { base_color: Color::srgba(1.0, 0.15, 0.1, 0.25), emissive: LinearRgba::rgb(1.2, 0.08, 0.05), alpha_mode: AlphaMode::Add, double_sided: true, cull_mode: None, unlit: true, ..default() });
    commands.spawn((Showroom, MapRibbon, Mesh3d(meshes.add(ribbon(0.09, 0.4))), MeshMaterial3d(glow), Transform::from_translation(MAP_AT)));
    commands.spawn((Showroom, MapRibbon, Mesh3d(meshes.add(ribbon(0.45, 0.38))), MeshMaterial3d(halo), Transform::from_translation(MAP_AT)));
    // The start line
    let p = pts[0];
    commands.spawn((
        Showroom,
        MapRibbon,
        Mesh3d(meshes.add(Sphere::new(0.32))),
        MeshMaterial3d(materials.add(StandardMaterial { base_color: Color::BLACK, emissive: LinearRgba::rgb(12.0, 0.8, 0.5), ..default() })),
        Transform::from_translation(MAP_AT + Vec3::new(p.x, 0.45, p.y)),
    ));
    // A faint grid under it
    commands.spawn((
        Showroom,
        MapRibbon,
        Mesh3d(meshes.add(Plane3d::default().mesh().size(MAP_SIZE * 1.35, MAP_SIZE * 1.35))),
        MeshMaterial3d(materials.add(StandardMaterial { base_color: Color::srgba(0.4, 0.45, 0.6, 0.06), alpha_mode: AlphaMode::Blend, unlit: true, ..default() })),
        Transform::from_translation(MAP_AT + Vec3::Y * 0.02),
    ));
}

/// The circuit's line seen from above (x, z), from its samples; the built-in circuit has none on disk
fn centreline(id: &str) -> Option<Vec<Vec2>> {
    let text = std::fs::read_to_string(crate::track_model::tracks_dir().join(id).join("track_data.json")).ok()?;
    let v: Value = serde_json::from_str(&text).ok()?;
    let pts: Vec<Vec2> = v["samples"].as_array()?.iter().filter_map(|s| Some(Vec2::new(s["p"][0].as_f64()? as f32, s["p"][2].as_f64()? as f32))).collect();
    (pts.len() > 8).then_some(pts)
}

/// Each screen has its shot; the camera glides to it
fn glide(time: Res<Time>, menu: Res<Menu>, mut stage: ResMut<Stage>, mut cam: Query<&mut Transform, With<MenuCamera>>) {
    let t = time.elapsed_secs();
    let (eye, look) = match menu.screen {
        // Low and wide, the car to the left of the menu
        Screen::Main => (Vec3::new(-0.4, 1.9, 9.6), Vec3::new(-1.7, -0.25, 0.0)),
        // Close on the car, room on the right for its sheet
        Screen::Car => (Vec3::new(2.2, 1.1, 7.4), Vec3::new(2.4, 0.5, 0.0)),
        // Above the map
        Screen::Track => (MAP_AT + Vec3::new(-8.0, 46.0, 40.0), MAP_AT + Vec3::new(-9.0, 0.0, 11.0)),
        // Behind the car, high, out of the way of the panel
        _ => (Vec3::new(-6.5, 3.4, -7.0), Vec3::new(0.0, 0.3, 0.0)),
    };
    // A slow breath in the shot
    let eye = eye + Vec3::new((t * 0.21).sin() * 0.25, (t * 0.17).sin() * 0.08, 0.0);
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
