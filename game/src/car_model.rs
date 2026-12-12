//! A car model you imported yourself (`tools/import_car.mjs`), loaded from your user data folder and rigged to the
//! physics: the body follows the chassis, each wheel its corner (steer, camber, travel; the rim spins, the tyre is
//! replaced by a deformable one), the uprights follow the wheels, the steering wheel turns, and the moving wing
//! elements open in straight mode. The livery colours the paint materials.
//!
//! The rig is LibreCorsa's ported-car layout: a root node with `wheelCentres` in its extras, `BODY`, `STEER_BASE`,
//! `WHEEL_RF/LF/RR/LR` each with `_RIM` and `_TYRE`, optional `SUSP_xx` uprights and wing nodes with `aeroClosed` /
//! `aeroOpen` matrices. Metres, +X left, +Y up, +Z forward, lowest tyre point at y = 0.

use crate::car_visual::{CarWheel, Livery, WheelSpin};
use crate::tyre_visual;
use bevy::asset::io::AssetSourceBuilder;
use bevy::gltf::{GltfExtras, GltfMaterialName};
use bevy::prelude::*;
use serde_json::Value;
use std::path::PathBuf;

/// Where imported cars live: your user data folder, never the repository
pub fn cars_dir() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_default();
    PathBuf::from(home).join("Library/Application Support/Monzaire/cars")
}

/// An imported car found on disk
#[derive(Resource, Clone)]
pub struct CarModel {
    pub id: String,
    /// Wheel centres in the model (FL, FR, RL, RR), and the tyres' radius and half width (front, rear)
    pub wheel_centres: [Vec3; 4],
    pub tyre_radius: [f32; 2],
    pub tyre_half_width: [f32; 2],
    /// The sound manifest's asset path, if the car has sound
    pub sound: Option<String>,
    /// The model's onboard camera anchors (LibreCorsa's `cameras` extras): name → (position, pitch rad, fov deg)
    pub cameras: std::collections::HashMap<String, (Vec3, f32, f32)>,
    /// Draw the model's own tyres (`"modelTyres": true` in car.json), spinning with the rims, instead of the game's
    /// deformable tyre: for a converted car whose tyres carry their real sidewalls
    pub model_tyres: bool,
}

/// The imported model of car `id`, if there is one (`none`: the built-in car)
pub fn find(id: &str) -> Option<CarModel> {
    if id.is_empty() || id == "none" {
        return None;
    }
    let dir = cars_dir().join(&id);
    let meta: Value = serde_json::from_str(&std::fs::read_to_string(dir.join("car.json")).ok()?).ok()?;
    let glb = std::fs::read(dir.join(meta["model"].as_str().unwrap_or("car.glb"))).ok()?;
    // The GLB's JSON chunk: 12-byte header, then the chunk's length, type and bytes
    let len = u32::from_le_bytes(glb.get(12..16)?.try_into().ok()?) as usize;
    let json: Value = serde_json::from_slice(glb.get(20..20 + len)?).ok()?;
    let root = json["nodes"].as_array()?.iter().find(|n| n["extras"]["wheelCentres"].is_object())?;
    let ex = &root["extras"];
    let v3 = |v: &Value| Vec3::new(v[0].as_f64().unwrap_or(0.0) as f32, v[1].as_f64().unwrap_or(0.0) as f32, v[2].as_f64().unwrap_or(0.0) as f32);
    let names = ["WHEEL_LF", "WHEEL_RF", "WHEEL_LR", "WHEEL_RR"];
    let wheel_centres = names.map(|n| v3(&ex["wheelCentres"][n]));
    let radius = |n: &str| ex["tyreRadius"][n].as_f64().unwrap_or(0.36) as f32;
    // Half widths: from the extras if given, else measured later from the tyre meshes; a 2026 car's as a default
    let half = |n: &str, d: f32| ex["tyreHalfWidth"][n].as_f64().map(|x| x as f32).unwrap_or(d);
    let cameras = ex["cameras"]
        .as_object()
        .map(|o| {
            o.iter()
                .map(|(k, c)| (k.clone(), (v3(&c["pos"]), (c["pitchDeg"].as_f64().unwrap_or(0.0) as f32).to_radians(), c["fov"].as_f64().unwrap_or(55.0) as f32)))
                .collect()
        })
        .unwrap_or_default();
    Some(CarModel {
        model_tyres: meta["modelTyres"].as_bool().unwrap_or(false),
        cameras,
        id: id.to_string(),
        wheel_centres,
        tyre_radius: [radius("WHEEL_LF"), radius("WHEEL_LR")],
        tyre_half_width: [half("LF", 0.167), half("LR", 0.212)],
        sound: meta["sound"].as_str().map(|s| format!("user://{id}/{s}")),
    })
}

/// How each part of a car is finished (`finish` in its car.json): its paint and its bare carbon, by material name
#[derive(Clone, Default)]
pub struct Finish {
    pub paint: Vec<String>,
    pub carbon: Vec<String>,
    /// Real metal (rims, discs, exhausts, chrome): keeps its metalness
    pub metal: Vec<String>,
}

pub fn finish_of(id: &str) -> Finish {
    let meta: Value = std::fs::read_to_string(cars_dir().join(id).join("car.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    let list = |k: &str| meta["finish"][k].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
    Finish { paint: list("paint"), carbon: list("carbon"), metal: list("metal") }
}

/// Paint as a car wears it: a glossy clear coat over a non-metallic colour (the livery textures stay), so the sky
/// and the sun slide across the bodywork; bare carbon gets a thinner lacquer. Everything else that is not real metal
/// is made non-metallic: model exports often leave plastics, rubber and even the paint at full metalness (the glTF
/// default), which turns a car silver and tints it with the sky. Returns whether it touched the material
pub fn finish_material(name: &str, finish: &Finish, mat: &mut StandardMaterial) -> bool {
    let has = |l: &[String]| l.iter().any(|p| p == name);
    if has(&finish.paint) {
        mat.metallic = 0.0;
        mat.perceptual_roughness = 0.42;
        mat.metallic_roughness_texture = None;
        mat.clearcoat = 1.0;
        mat.clearcoat_perceptual_roughness = 0.05;
        mat.reflectance = 0.5;
    } else if has(&finish.carbon) {
        mat.metallic = 0.0;
        mat.perceptual_roughness = 0.4;
        mat.metallic_roughness_texture = None;
        mat.clearcoat = 0.8;
        mat.clearcoat_perceptual_roughness = 0.1;
    } else if has(&finish.metal) {
        mat.perceptual_roughness = mat.perceptual_roughness.max(0.15);
    } else if !matches!(mat.alpha_mode, AlphaMode::Blend | AlphaMode::Add) && mat.metallic_roughness_texture.is_none() {
        mat.metallic = 0.0;
        mat.perceptual_roughness = mat.perceptual_roughness.max(0.35);
    } else {
        return false;
    }
    true
}

/// Make `user://` read from the imported cars' folder. Call before adding the default plugins
pub fn register_source(app: &mut App) {
    let dir = cars_dir();
    let _ = std::fs::create_dir_all(&dir);
    app.register_asset_source("user", AssetSourceBuilder::platform_default(&dir.to_string_lossy(), None));
}

/// The model's scene, under the car body
#[derive(Component)]
pub struct ModelRoot;

/// An upright that follows wheel `i` (its travel and steer, not its camber or spin)
#[derive(Component)]
pub struct Upright(pub usize);

/// The steering wheel, about its column (local +Z), from its rest pose
#[derive(Component)]
pub struct SteeringWheel(pub Transform, pub Option<(Vec3, Vec3)>);

/// A wing element that moves between its closed and open (straight-mode) poses
#[derive(Component)]
pub struct AeroFlap {
    closed: Transform,
    open: Transform,
}

/// Whether the loaded scene has been rigged yet
#[derive(Resource, Default)]
pub struct Rigged(pub bool);

/// Spawn the model under the car body, placed so its wheels sit on the physics' wheel centres (`body_centres`, in the
/// body frame at rest)
pub fn spawn(commands: &mut Commands, assets: &AssetServer, model: &CarModel, body: Entity, body_centres: [Vec3; 4]) {
    let mean = |c: &[Vec3; 4]| c.iter().copied().sum::<Vec3>() / 4.0;
    let offset = mean(&body_centres) - mean(&model.wheel_centres);
    let scene = assets.load(GltfAssetLabel::Scene(0).from_asset(format!("user://{}/car.glb", model.id)));
    commands.entity(body).with_children(|c| {
        c.spawn((ModelRoot, WorldAssetRoot(scene), Transform::from_translation(offset)));
    });
}

fn mat4(v: &Value) -> Option<Transform> {
    let a: Vec<f32> = v.as_array()?.iter().filter_map(|x| x.as_f64().map(|f| f as f32)).collect();
    (a.len() == 16).then(|| Transform::from_matrix(Mat4::from_cols_array(&a.try_into().unwrap())))
}

/// Once the scene is in: take the wheels and uprights out to follow the physics, swap the tyres for deformable ones,
/// mark the steering wheel and the moving wings, and paint the livery
#[allow(clippy::too_many_arguments)]
pub fn rig(
    mut commands: Commands,
    mut rigged: ResMut<Rigged>,
    model: Option<Res<CarModel>>,
    nodes: Query<(Entity, &Name, &Transform, Option<&GltfExtras>)>,
    mats: Query<(&GltfMaterialName, &MeshMaterial3d<StandardMaterial>)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    livery: Res<Livery>,
) {
    let Some(model) = model else { return };
    if rigged.0 || !nodes.iter().any(|(_, n, _, _)| n.as_str() == "WHEEL_LF_TYRE") {
        return;
    }
    rigged.0 = true;
    let names = ["LF", "RF", "LR", "RR"];
    let rubber = tyre_visual::material(&mut materials);
    // A steering wheel converted from an AC car turns about the pivot and column the root's `steer` extras give
    let steer_axis = nodes.iter().find_map(|(_, n, _, x)| {
        if n.as_str() != "CAR" {
            return None;
        }
        let v: Value = serde_json::from_str(&x?.value).ok()?;
        let p = &v["steer"]["pivot"];
        let a = &v["steer"]["columnAxis"];
        let f = |j: &Value, i: usize| j[i].as_f64().map(|x| x as f32);
        Some((Vec3::new(f(p, 0)?, f(p, 1)?, f(p, 2)?), Vec3::new(f(a, 0)?, f(a, 1)?, f(a, 2)?).normalize()))
    });
    for (e, name, t, extras) in &nodes {
        let n = name.as_str();
        if let Some(i) = names.iter().position(|w| n == format!("WHEEL_{w}")) {
            commands.entity(e).remove::<ChildOf>().insert(CarWheel(i));
            if model.model_tyres {
                continue;
            }
            let ax = if i < 2 { 0 } else { 1 };
            let rim_r = model.tyre_radius[ax] * 0.7;
            let tyre = tyre_visual::build(&mut meshes, i, model.tyre_radius[ax], rim_r, model.tyre_half_width[ax]);
            tyre_visual::spawn_on(&mut commands, e, tyre, rubber.clone());
        } else if names.iter().any(|w| n == format!("WHEEL_{w}_RIM")) {
            let i = names.iter().position(|w| n == format!("WHEEL_{w}_RIM")).unwrap();
            commands.entity(e).insert(WheelSpin(i));
        } else if let Some(i) = names.iter().position(|w| n == format!("WHEEL_{w}_TYRE")) {
            if model.model_tyres {
                commands.entity(e).insert(WheelSpin(i));
            } else {
                commands.entity(e).insert(Visibility::Hidden);
            }
        } else if let Some(i) = names.iter().position(|w| n == format!("SUSP_{w}")) {
            commands.entity(e).remove::<ChildOf>().insert(Upright(i));
        } else if n == "STEER_BASE" || n == "STEER" {
            commands.entity(e).insert(SteeringWheel(*t, if *t == Transform::IDENTITY { steer_axis } else { None }));
        } else if let Some(x) = extras {
            if let Ok(v) = serde_json::from_str::<Value>(&x.value) {
                if let (Some(closed), Some(open)) = (mat4(&v["aeroClosed"]), mat4(&v["aeroOpen"])) {
                    commands.entity(e).insert(AeroFlap { closed, open });
                }
            }
        }
    }
    // The finish: clear-coated paint and carbon
    let finish = finish_of(&model.id);
    for (name, m) in &mats {
        if let Some(mut mat) = materials.get_mut(&m.0) {
            finish_material(&name.0, &finish, &mut mat);
        }
    }
    // Livery: the three paint materials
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
            mat.perceptual_roughness = 0.28;
            mat.clearcoat = 1.0;
            mat.clearcoat_perceptual_roughness = 0.06;
        }
    }
}

/// Uprights, steering wheel and wing flaps follow the car
pub fn animate(
    car: Res<crate::CarState>,
    time: Res<Time>,
    mut open: Local<f32>,
    mut uprights: Query<(&Upright, &mut Transform), (Without<SteeringWheel>, Without<AeroFlap>)>,
    mut wheel: Query<(&SteeringWheel, &mut Transform), (Without<Upright>, Without<AeroFlap>)>,
    mut flaps: Query<(&AeroFlap, &mut Transform), (Without<Upright>, Without<SteeringWheel>)>,
) {
    for (u, mut t) in &mut uprights {
        let w = &car.wheels[u.0];
        t.translation = w.hub;
        t.rotation = w.carrier;
    }
    for (s, mut t) in &mut wheel {
        // About 150° of wheel for full lock
        *t = match s.1 {
            // Turn about the column through the pivot: T(p) · R · T(−p)
            Some((pivot, axis)) => {
                let r = Quat::from_axis_angle(axis, car.steering * 2.6);
                s.0 * Transform::from_translation(pivot - r * pivot).with_rotation(r)
            }
            None => s.0 * Transform::from_rotation(Quat::from_rotation_z(car.steering * 2.6)),
        };
    }
    let want = if car.straight_mode { 1.0 } else { 0.0 };
    *open += (want - *open) * (1.0 - (-time.delta_secs() * 6.0).exp());
    for (f, mut t) in &mut flaps {
        t.translation = f.closed.translation.lerp(f.open.translation, *open);
        t.rotation = f.closed.rotation.slerp(f.open.rotation, *open);
    }
}
