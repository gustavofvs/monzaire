//! The 3D scene behind the menu: the car on a turntable in a dark studio, lit like a launch, and a glowing 3D map of
//! the chosen circuit floating beside it. The camera glides between shots as you move through the menu.

use crate::car_visual::Livery;
use crate::menu::{AppState, Menu, MenuCamera, Screen, Settings};
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::asset::RenderAssetUsages;
use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::prelude::*;
use bevy::gltf::GltfMaterialName;
use serde_json::Value;
use bevy::camera::visibility::RenderLayers;
use bevy::camera::Viewport;
use bevy::window::PrimaryWindow;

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

/// The camera that draws only the map (render layer 1), into the right part of the window
#[derive(Component)]
struct MapCamera;

/// The map's render layer: only the map camera sees it, so a circuit model's wide terrain never spills under the text
const MAP_LAYER: usize = 1;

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
        .add_systems(Update, (show_car, show_map, hide_physics, map_layer, paint, turn, glide).run_if(in_state(AppState::Menu)));
}

fn spawn(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>, mut images: ResMut<Assets<Image>>, mut stage: ResMut<Stage>) {
    let sky = crate::graphics::sky(&mut images);
    *stage = Stage::default();
    // A black studio caged in white light tubes: the floor is dark glass that mirrors the car and the tubes
    let air = Color::srgb(0.008, 0.009, 0.014);
    commands.insert_resource(ClearColor(air));
    commands.spawn((
        Showroom,
        MenuCamera,
        Camera3d::default(),
        Camera { clear_color: ClearColorConfig::Custom(air), ..default() },
        // A dim sky in the paint: the clear coat still has something to reflect besides the tubes
        bevy::light::GeneratedEnvironmentMapLight { environment_map: sky, intensity: 45.0, ..default() },
        Projection::Perspective(PerspectiveProjection { fov: 30f32.to_radians(), far: 600.0, ..default() }),
        Tonemapping::TonyMcMapface,
        // Every camera drawing to the window shares one HDR picture: the menu's text and the map draw over the glow
        bevy::camera::Hdr,
        bevy::camera::Exposure { ev100: 7.6 },
        // Only what burns past white blooms: the tubes and the ring, never the paint
        bevy::post_process::bloom::Bloom { intensity: 0.22, low_frequency_boost: 0.6, prefilter: bevy::post_process::bloom::BloomPrefilter { threshold: 1.6, threshold_softness: 0.3 }, ..bevy::post_process::bloom::Bloom::NATURAL },
        DistanceFog { color: air, falloff: FogFalloff::Linear { start: 30.0, end: 90.0 }, ..default() },
        Transform::from_xyz(5.5, 1.4, 5.5).looking_at(Vec3::new(0.0, 0.5, 0.0), Vec3::Y),
    ));
    // The menu's text, drawn last over both 3D views
    commands.spawn((Showroom, IsDefaultUiCamera, Camera2d, bevy::camera::Hdr, Camera { order: 2, clear_color: ClearColorConfig::None, ..default() }));
    commands.spawn((
        Showroom,
        MapCamera,
        Camera3d::default(),
        Camera { order: 1, is_active: false, clear_color: ClearColorConfig::Custom(air), ..default() },
        Projection::Perspective(PerspectiveProjection { fov: 30f32.to_radians(), far: 600.0, ..default() }),
        Tonemapping::TonyMcMapface,
        bevy::camera::Hdr,
        bevy::camera::Exposure::INDOOR,
        DistanceFog { color: air, falloff: FogFalloff::Linear { start: 70.0, end: 140.0 }, ..default() },
        RenderLayers::layer(MAP_LAYER),
        Transform::from_translation(MAP_AT + Vec3::new(0.0, 45.0, 18.0)).looking_at(MAP_AT, Vec3::Y),
    ));
    // Matte black: it takes the car's shadow and a faint pool of light, nothing else
    commands.spawn((
        Showroom,
        Mesh3d(meshes.add(Plane3d::default().mesh().size(600.0, 600.0))),
        MeshMaterial3d(materials.add(StandardMaterial { base_color: Color::srgb(0.012, 0.012, 0.014), perceptual_roughness: 1.0, reflectance: 0.02, ..default() })),
    ));
    // The turntable: no plinth, only a ring of light on the floor round the car
    commands.spawn((Showroom, Turntable, Transform::from_xyz(0.0, 0.0, 0.0).with_rotation(Quat::from_rotation_y(-0.55)), Visibility::default()));
    // Light that ignores the camera's exposure: the tubes burn the same white whatever the room's brightness
    let lamp = |c: LinearRgba| StandardMaterial { base_color: Color::BLACK, emissive: c, emissive_exposure_weight: 0.0, perceptual_roughness: 1.0, reflectance: 0.0, ..default() };
    let tube = materials.add(lamp(LinearRgba::rgb(12.0, 12.3, 13.0)));
    let ring = materials.add(lamp(LinearRgba::rgb(0.8, 3.6, 7.0)));
    commands.spawn((Showroom, Mesh3d(meshes.add(Torus::new(3.5, 3.53).mesh().major_resolution(160).minor_resolution(8))), MeshMaterial3d(ring), Transform::from_xyz(0.0, 0.01, 0.0)));
    // The cage: straight tubes leaning every way round the car, each mirrored under the glass
    let rod = meshes.add(Cylinder::new(0.035, 1.0));
    for (a, b) in tubes() {
        let mid = (a + b) / 2.0;
        let d = b - a;
        commands.spawn((
            Showroom,
            Mesh3d(rod.clone()),
            MeshMaterial3d(tube.clone()),
            Transform::from_translation(mid).with_rotation(Quat::from_rotation_arc(Vec3::Y, d.normalize())).with_scale(Vec3::new(1.0, d.length(), 1.0)),
        ));
    }
    // A studio on the car: a big soft key from above in front, a dim fill, and two cold rims behind that draw its outline
    // against the black
    let spot = |p: Vec3, i: f32, angle: f32, c: Color| (Showroom, SpotLight { intensity: i, range: 40.0, radius: 1.5, outer_angle: angle, inner_angle: angle * 0.4, color: c, shadow_maps_enabled: true, ..default() }, Transform::from_translation(p).looking_at(Vec3::new(0.0, 0.5, 0.0), Vec3::Y));
    commands.spawn(spot(Vec3::new(2.5, 7.5, 6.0), 2_200_000.0, 0.6, Color::srgb(1.0, 0.98, 0.95)));
    commands.spawn(spot(Vec3::new(-7.0, 2.5, 3.0), 500_000.0, 0.6, Color::srgb(0.9, 0.95, 1.0)));
    commands.spawn(spot(Vec3::new(-5.0, 2.2, -7.0), 1_800_000.0, 0.45, Color::srgb(0.75, 0.88, 1.0)));
    commands.spawn(spot(Vec3::new(6.0, 2.0, -6.5), 1_500_000.0, 0.45, Color::srgb(0.8, 0.9, 1.0)));
    commands.spawn((
        Showroom,
        DirectionalLight { illuminance: 400.0, shadow_maps_enabled: false, color: Color::srgb(0.9, 0.94, 1.0), ..default() },
        RenderLayers::from_layers(&[0, MAP_LAYER]),
        Transform::from_rotation(Quat::from_euler(EulerRot::YXZ, 0.7, -1.25, 0.0)),
    ));
    commands.insert_resource(GlobalAmbientLight { color: Color::srgb(0.7, 0.75, 0.9), brightness: 30.0, ..default() });
}

/// The light tubes' ends: a fixed, hand-placed tangle that frames the car from every shot
fn tubes() -> Vec<(Vec3, Vec3)> {
    let v = Vec3::new;
    vec![
        // A tall broken frame behind the car
        (v(-9.0, 0.0, -8.0), v(-6.0, 7.5, -10.0)),
        (v(-6.0, 7.5, -10.0), v(3.0, 8.5, -11.0)),
        (v(3.0, 8.5, -11.0), v(9.5, 0.0, -9.0)),
        (v(-3.0, 0.0, -12.0), v(1.0, 5.5, -13.0)),
        (v(5.0, 0.0, -13.5), v(-1.0, 3.2, -14.0)),
        // Far on each side, leaning
        (v(-13.0, 0.0, -3.0), v(-10.0, 6.0, -6.0)),
        (v(-15.0, 2.5, 2.0), v(-12.0, 0.0, -2.0)),
        (v(13.0, 0.0, -4.0), v(11.0, 6.5, -7.5)),
        (v(15.0, 3.5, 1.0), v(12.5, 0.0, -1.5)),
        // A long one across the black ceiling
        (v(-10.0, 9.0, -6.0), v(10.0, 9.5, -3.0)),
    ]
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
            c.spawn((ShowCar, WorldAssetRoot(scene), Transform::from_xyz(0.0, 0.0, 0.0)));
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
            mat.clearcoat = 1.0;
            mat.clearcoat_perceptual_roughness = 0.05;
            stage.painted = true;
        }
    }
}

fn turn(time: Res<Time>, menu: Res<Menu>, mut table: Query<&mut Transform, With<Turntable>>) {
    // The car screen turns the car slowly; elsewhere it rests on its three-quarter view
    let spin = matches!(menu.screen, Screen::Car);
    for mut t in &mut table {
        if spin {
            t.rotate_y(0.18 * time.delta_secs());
        } else {
            let want = Quat::from_rotation_y(-0.55);
            t.rotation = t.rotation.slerp(want, 1.0 - (-time.delta_secs() * 2.0).exp());
        }
    }
}

/// The circuit's own model (an imported one), shrunk onto the floor: its physics-only nodes are hidden as they load
#[allow(clippy::type_complexity)]
fn hide_physics(mut commands: Commands, nodes: Query<(Entity, &Name, Option<&bevy::gltf::GltfExtras>), Added<Name>>) {
    for (e, name, extras) in &nodes {
        let n = name.as_str();
        let marked = extras.is_some_and(|x| {
            serde_json::from_str::<Value>(&x.value).map(|v| v["hidden"].as_bool() == Some(true) || v["collider"].is_string()).unwrap_or(false)
        });
        if n.starts_with("Track_Collider_") || n.starts_with("Track_Surface_") || marked {
            commands.entity(e).insert(Visibility::Hidden);
        }
    }
}

/// Everything of the map (its pieces and the circuit model's meshes as they load) goes on the map's layer
fn map_layer(mut commands: Commands, added: Query<Entity, (Added<Mesh3d>, Without<RenderLayers>)>, parents: Query<&ChildOf>, maps: Query<(), With<MapRibbon>>) {
    for e in &added {
        let mut at = e;
        loop {
            if maps.contains(at) {
                commands.entity(e).insert(RenderLayers::layer(MAP_LAYER));
                break;
            }
            match parents.get(at) {
                Ok(p) => at = p.parent(),
                Err(_) => break,
            }
        }
    }
}

/// The circuit on show: its real model in miniature with the sectors painted over the road; the built-in circuit,
/// which has no model, as a white scale ribbon
#[allow(clippy::too_many_arguments)]
fn show_map(mut commands: Commands, menu: Res<Menu>, settings: Res<Settings>, assets: Res<AssetServer>, mut stage: ResMut<Stage>, old: Query<Entity, With<MapRibbon>>, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    let want = menu.previewed_track().unwrap_or_else(|| settings.track.clone());
    if want == stage.track {
        return;
    }
    stage.track = want.clone();
    for e in &old {
        commands.entity(e).despawn();
    }
    let Some((points, heights, sectors, widths)) = centreline(&want) else { return };
    let (min, max) = points.iter().fold((Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)), |(a, b), p| (a.min(*p), b.max(*p)));
    let centre = (min + max) / 2.0;
    let scale = MAP_SIZE / (max - min).max_element().max(1.0);
    let pts: Vec<Vec2> = points.iter().map(|p| (*p - centre) * scale).collect();
    if crate::track_model::tracks_dir().join(&want).join("track.glb").exists() {
        real_map(&mut commands, &assets, &want, &pts, &heights, &widths, &sectors, centre, scale, &mut meshes, &mut materials);
        return;
    }
    // The circuit as a white scale model standing on the floor, its top painted by sector
    let n = pts.len();
    let ys: Vec<f32> = heights.iter().map(|h| 0.3 + (h - heights.iter().cloned().fold(f32::MAX, f32::min)) * scale * 4.0).collect();
    let side = |i: usize| {
        let d = (pts[(i + 1) % n] - pts[(i + n - 1) % n]).normalize_or_zero();
        Vec2::new(-d.y, d.x)
    };
    let half = 0.32;
    // The body: the top and both walls down to the floor
    let mut pos = Vec::new();
    let mut nor = Vec::new();
    let mut idx: Vec<u32> = Vec::new();
    for i in 0..n {
        let sd = side(i);
        let (l, r) = (pts[i] + sd * half, pts[i] - sd * half);
        let y = ys[i];
        pos.extend_from_slice(&[[l.x, y, l.y], [r.x, y, r.y], [l.x, 0.0, l.y], [l.x, y, l.y], [r.x, 0.0, r.y], [r.x, y, r.y]]);
        nor.extend_from_slice(&[[0.0, 1.0, 0.0], [0.0, 1.0, 0.0], [sd.x, 0.0, sd.y], [sd.x, 0.0, sd.y], [-sd.x, 0.0, -sd.y], [-sd.x, 0.0, -sd.y]]);
    }
    for i in 0..n as u32 {
        let (a, b) = (i * 6, ((i + 1) % n as u32) * 6);
        for (p, q) in [(0, 1), (2, 3), (4, 5)] {
            idx.extend_from_slice(&[a + p, b + p, a + q, a + q, b + p, b + q]);
        }
    }
    let body = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, nor)
        .with_inserted_indices(Indices::U32(idx));
    let white = materials.add(StandardMaterial { base_color: Color::srgb(0.97, 0.97, 0.98), perceptual_roughness: 0.6, double_sided: true, cull_mode: None, ..default() });
    commands.spawn((Showroom, MapRibbon, Mesh3d(meshes.add(body)), MeshMaterial3d(white), Transform::from_translation(MAP_AT)));
    // The painted line on top, one piece per sector
    for k in 0..3usize {
        let range: Vec<usize> = (0..=n).map(|i| i % n).filter(|i| sectors[*i] == k).collect();
        if range.len() < 2 {
            continue;
        }
        let mut pos = Vec::new();
        let mut idx: Vec<u32> = Vec::new();
        let mut prev: Option<usize> = None;
        for &i in &range {
            let sd = side(i) * (half * 0.62);
            let y = ys[i] + 0.01;
            let base = pos.len() as u32;
            pos.push([pts[i].x + sd.x, y, pts[i].y + sd.y]);
            pos.push([pts[i].x - sd.x, y, pts[i].y - sd.y]);
            if let Some(p) = prev {
                if (p + 1) % n == i {
                    idx.extend_from_slice(&[base - 2, base, base - 1, base - 1, base, base + 1]);
                }
            }
            prev = Some(i);
        }
        let normals = vec![[0.0, 1.0, 0.0]; pos.len()];
        let m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
            .with_inserted_indices(Indices::U32(idx));
        let c = crate::menu::SECTOR_COLOURS[k];
        commands.spawn((Showroom, MapRibbon, Mesh3d(meshes.add(m)), MeshMaterial3d(materials.add(StandardMaterial { base_color: c, unlit: true, double_sided: true, cull_mode: None, ..default() })), Transform::from_translation(MAP_AT)));
    }
    // The start line
    let p = pts[0];
    commands.spawn((
        Showroom,
        MapRibbon,
        Mesh3d(meshes.add(Cuboid::new(0.12, 1.6, 0.12))),
        MeshMaterial3d(materials.add(StandardMaterial { base_color: Color::srgb(0.08, 0.08, 0.09), ..default() })),
        Transform::from_translation(MAP_AT + Vec3::new(p.x, ys[0] + 0.8, p.y)),
    ));
}

/// The real circuit in miniature: its model scaled down onto the floor, each sector painted over its road (a band a
/// little narrower than the road, just above it), and a chequered start line across it
#[allow(clippy::too_many_arguments)]
fn real_map(commands: &mut Commands, assets: &AssetServer, id: &str, pts: &[Vec2], heights: &[f32], widths: &[f32], sectors: &[usize], centre: Vec2, scale: f32, meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) {
    let low = heights.iter().cloned().fold(f32::MAX, f32::min);
    let lift = 0.15;
    let scene = assets.load(GltfAssetLabel::Scene(0).from_asset(format!("tracks://{id}/track.glb")));
    commands.spawn((
        Showroom,
        MapRibbon,
        WorldAssetRoot(scene),
        Transform { translation: MAP_AT + Vec3::new(-centre.x * scale, lift - low * scale, -centre.y * scale), scale: Vec3::splat(scale), ..default() },
    ));
    let n = pts.len();
    let side = |i: usize| {
        let d = (pts[(i + 1) % n] - pts[(i + n - 1) % n]).normalize_or_zero();
        Vec2::new(-d.y, d.x)
    };
    let y_at = |i: usize| lift + (heights[i] - low) * scale + 0.04;
    for k in 0..3usize {
        let mut pos = Vec::new();
        let mut idx: Vec<u32> = Vec::new();
        let mut prev: Option<usize> = None;
        for i in (0..=n).map(|i| i % n).filter(|i| sectors[*i] == k) {
            let sd = side(i) * (widths[i] * scale * 0.42);
            let y = y_at(i);
            let base = pos.len() as u32;
            pos.push([pts[i].x + sd.x, y, pts[i].y + sd.y]);
            pos.push([pts[i].x - sd.x, y, pts[i].y - sd.y]);
            if prev.is_some_and(|p| (p + 1) % n == i) {
                idx.extend_from_slice(&[base - 2, base, base - 1, base - 1, base, base + 1]);
            }
            prev = Some(i);
        }
        if idx.is_empty() {
            continue;
        }
        let normals = vec![[0.0, 1.0, 0.0]; pos.len()];
        let m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
            .with_inserted_indices(Indices::U32(idx));
        let c = crate::menu::SECTOR_COLOURS[k].with_alpha(0.88);
        let mat = StandardMaterial { base_color: c, unlit: true, alpha_mode: AlphaMode::Blend, double_sided: true, cull_mode: None, depth_bias: 50.0, ..default() };
        commands.spawn((Showroom, MapRibbon, Mesh3d(meshes.add(m)), MeshMaterial3d(materials.add(mat)), Transform::from_translation(MAP_AT)));
    }
    // The start line: a chequered bar across the road at the first sample
    let sd = side(0);
    let w = widths[0] * scale * 1.05;
    let along = Vec2::new(sd.y, -sd.x);
    let squares = 8;
    for q in 0..squares {
        for row in 0..2 {
            let t = (q as f32 + 0.5) / squares as f32 - 0.5;
            let p = pts[0] + sd * (t * w) + along * ((row as f32 - 0.5) * w / squares as f32);
            let dark = (q + row) % 2 == 0;
            commands.spawn((
                Showroom,
                MapRibbon,
                Mesh3d(meshes.add(Cuboid::new(w / squares as f32, 0.02, w / squares as f32))),
                MeshMaterial3d(materials.add(StandardMaterial { base_color: if dark { Color::srgb(0.05, 0.05, 0.06) } else { Color::WHITE }, unlit: true, ..default() })),
                Transform::from_translation(MAP_AT + Vec3::new(p.x, y_at(0) + 0.01, p.y)).with_rotation(Quat::from_rotation_y(-sd.y.atan2(sd.x))),
            ));
        }
    }
}

/// The circuit's line seen from above (x, z), from its samples; the built-in circuit has none on disk
fn centreline(id: &str) -> Option<(Vec<Vec2>, Vec<f32>, Vec<usize>, Vec<f32>)> {
    let text = std::fs::read_to_string(crate::track_model::tracks_dir().join(id).join("track_data.json")).ok()?;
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

/// Each screen has its shot; the camera glides to it
#[allow(clippy::type_complexity)]
fn glide(time: Res<Time>, menu: Res<Menu>, mut stage: ResMut<Stage>, mut cam: Query<&mut Transform, (With<MenuCamera>, Without<MapCamera>)>, mut map_cam: Query<(&mut Camera, &mut Transform), (With<MapCamera>, Without<MenuCamera>)>, window: Query<&Window, With<PrimaryWindow>>) {
    // The map camera: on the circuit screen and on the title screen's Pista, filling the window's right part
    let show_map = matches!((menu.screen, menu.focus_index()), (Screen::Track, _) | (Screen::Main, 5));
    if let (Ok((mut c, mut tr)), Ok(w)) = (map_cam.single_mut(), window.single()) {
        c.is_active = show_map;
        let (ww, wh) = (w.physical_width(), w.physical_height());
        let left = (ww as f32 * if menu.screen == Screen::Track { 0.44 } else { 0.5 }) as u32;
        if ww > left + 8 && wh > 8 {
            c.viewport = Some(Viewport { physical_position: UVec2::new(left, 0), physical_size: UVec2::new(ww - left, wh), ..default() });
        }
        let t = time.elapsed_secs() * 0.04;
        let eye = MAP_AT + Vec3::new(t.sin() * 3.0, 54.0, 21.0 + t.cos() * 2.0);
        *tr = Transform::from_translation(eye).looking_at(MAP_AT + Vec3::new(0.0, 0.0, 1.0), Vec3::Y);
    }
    let t = time.elapsed_secs();
    let (eye, look) = match (menu.screen, menu.focus_index()) {
        // Each place on the title screen is its own shot: the car low in front, its side, the map, a close rear view, far away
        (Screen::Main, 0) => (Vec3::new(4.8, 1.0, 8.2), Vec3::new(-1.6, 0.9, 0.0)),
        (Screen::Main, 1) => (Vec3::new(-5.5, 1.3, 8.5), Vec3::new(-0.6, 0.7, 0.0)),
        (Screen::Main, 2 | 3) => (Vec3::new(0.5, 0.6, 7.0), Vec3::new(-2.2, 0.6, 0.0)),
        (Screen::Main, 4) => (Vec3::new(-1.0, 1.6, 11.0), Vec3::new(-2.6, 0.6, 0.0)),
        (Screen::Main, 5) => (Vec3::new(-1.0, 1.6, 11.0), Vec3::new(-2.6, 0.6, 0.0)),
        (Screen::Main, 6) => (Vec3::new(-6.4, 2.4, -5.2), Vec3::new(-0.8, 0.6, 1.4)),
        (Screen::Career, _) => (Vec3::new(-2.0, 1.4, 10.0), Vec3::new(-2.4, 0.7, 0.0)),
        (Screen::Main, _) => (Vec3::new(16.0, 7.0, 20.0), Vec3::new(-3.0, 1.5, 0.0)),
        (Screen::Car, _) => (Vec3::new(1.5, 1.7, 10.5), Vec3::new(-1.4, 0.8, 0.0)),
        // The map has its own camera on the right; this one rests on the empty dark floor behind the text
        (Screen::Track, _) => (Vec3::new(30.0, 8.0, 40.0), Vec3::new(30.0, 0.0, 0.0)),
        // The car small, up on the left, between the title and the settings column
        _ => (Vec3::new(-2.0, 3.6, 16.0), Vec3::new(4.6, -0.9, 0.0)),
    };
    // A slow breath in the shot
    let eye = eye + Vec3::new((t * 0.21).sin() * 0.25, (t * 0.17).sin() * 0.08, 0.0);
    if !stage.started {
        stage.started = true;
        stage.eye = eye + Vec3::new(-4.0, 1.5, 6.0);
        stage.look = look;
    }
    let k = 1.0 - (-time.delta_secs() * 2.2).exp();
    stage.eye = stage.eye.lerp(eye, k);
    stage.look = stage.look.lerp(look, k);
    for mut tr in &mut cam {
        *tr = Transform::from_translation(stage.eye).looking_at(stage.look, Vec3::Y);
    }
}

