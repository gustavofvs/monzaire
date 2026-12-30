//! Dark Fantasy Highway ("Anel Expresso") world: real CC0 3D gothic cathedrals, realistic skyscrapers,
//! stone aqueducts, gargoyle street lamps, gnarled dead trees, wet reflective asphalt, real CC0 exterior-only
//! traffic cars, exhaust spark showers and progressive crash destruction (debris, sparks, smoke, deformation).

use crate::car_model::ModelRoot;
use crate::lc_track::Circuit;
use crate::rodovia::{Car, Costura, Kind, Lane};
use crate::scenery::{asphalt_texture, hash, make_texture, MeshBuilder};
use crate::{CarBody, CarState, Drive};
use bevy::asset::io::AssetSourceBuilder;
use bevy::light::{GeneratedEnvironmentMapLight, NotShadowCaster, Skybox};
use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::prelude::*;

#[derive(Component)]
pub struct HighwayWorld;

#[derive(Component)]
pub struct TrafficCar;

#[derive(Component)]
pub struct StreetLampBulb;

#[derive(Component)]
pub struct HighwayLampPool(usize);

#[derive(Component)]
pub struct PlayerHeadlight;

/// Flying metallic debris shard, exhaust spark, or rising engine smoke puff.
#[derive(Component)]
pub struct FxParticle {
    vel: Vec3,
    ang: Vec3,
    age: f32,
    life: f32,
    gravity: f32,
    grow: f32,
    base_scale: Vec3,
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum Lamp {
    Brake,
    Tail,
    Left,
    Right,
    Head,
}

#[derive(Clone)]
struct GlbVehicle {
    scene: Handle<WorldAsset>,
    /// Native dimensions (w, h, l) and bottom Y of the raw CC0 model
    raw_size: Vec3,
    raw_min_y: f32,
}

#[derive(Resource)]
pub struct TrafficAssets {
    glb_sedans: Vec<GlbVehicle>,
    glb_hatch: Option<GlbVehicle>,
    glb_vans: Vec<GlbVehicle>,
    glb_truck: Option<GlbVehicle>,
    // Fallback procedural meshes when bundled rodovia assets are absent
    bodies: [Handle<Mesh>; 4],
    cabins: [Handle<Mesh>; 4],
    wheel: Handle<Mesh>,
    shadow_quad: Handle<Mesh>,
    lamp_brake: Handle<Mesh>,
    lamp_blink: Handle<Mesh>,
    lamp_head: Handle<Mesh>,
    paints: [Handle<StandardMaterial>; 8],
    glass: Handle<StandardMaterial>,
    tyre: Handle<StandardMaterial>,
    cargo: Handle<StandardMaterial>,
    shadow_mat: Handle<StandardMaterial>,
    tail_mat: Handle<StandardMaterial>,
    brake_mat: Handle<StandardMaterial>,
    blink_mat: Handle<StandardMaterial>,
    head_mat: Handle<StandardMaterial>,
    // Shared FX particle meshes/materials (exhaust sparks, crash debris, engine smoke)
    spark_mesh: Handle<Mesh>,
    debris_mesh: Handle<Mesh>,
    smoke_mesh: Handle<Mesh>,
    spark_mat: Handle<StandardMaterial>,
    debris_mat: Handle<StandardMaterial>,
    smoke_mat: Handle<StandardMaterial>,
}

/// Register the `rodovia://` asset source pointing to `data/rodovia` before `DefaultPlugins` starts.
pub fn register_source(app: &mut App) {
    if let Some(dir) = crate::paths::bundled_rodovia_dir() {
        app.register_asset_source("rodovia", AssetSourceBuilder::platform_default(&dir.to_string_lossy(), None));
    }
}

const CAR_COLOURS: [(f32, f32, f32); 8] = [
    (0.86, 0.88, 0.90), // pearl white
    (0.11, 0.12, 0.14), // graphite black
    (0.58, 0.62, 0.67), // silver
    (0.76, 0.10, 0.12), // crimson
    (0.10, 0.24, 0.56), // deep blue
    (0.22, 0.31, 0.26), // forest green
    (0.85, 0.58, 0.10), // ochre
    (0.28, 0.30, 0.34), // gunmetal
];

fn loft_vehicle(stations: &[(f32, f32, f32, f32, f32)], segs: usize, roundness: f32) -> Mesh {
    let mut mb = MeshBuilder::default();
    let s_count = stations.len();
    for (si, &(z, hw, y_bot, y_top, tumble)) in stations.iter().enumerate() {
        let ym = (y_bot + y_top) * 0.5;
        let hh = ((y_top - y_bot) * 0.5).max(0.02);
        let v = si as f32 / (s_count - 1).max(1) as f32;
        for ri in 0..segs {
            let a = ri as f32 / segs as f32 * std::f32::consts::TAU;
            let (sx, cy) = (a.sin(), a.cos());
            let px = sx.signum() * sx.abs().powf(roundness);
            let py = cy.signum() * cy.abs().powf(roundness);
            let w_scale = 1.0 - tumble * cy.max(0.0).powf(1.6);
            let p = Vec3::new(px * hw * w_scale, ym + py * hh, z);
            let n = Vec3::new(sx, cy, 0.0).normalize_or(Vec3::Y);
            mb.vertex(p, n, Vec2::new(ri as f32 / segs as f32, v), [1.0; 4]);
        }
    }
    let r = segs as u32;
    for si in 0..(s_count - 1) as u32 {
        for ri in 0..r {
            let rn = (ri + 1) % r;
            let a = si * r + ri;
            let b = si * r + rn;
            let c = (si + 1) * r + rn;
            let d = (si + 1) * r + ri;
            mb.indices.extend_from_slice(&[a, b, c, a, c, d]);
        }
    }
    let cap = |mb: &mut MeshBuilder, ring_start: u32, z: f32, y: f32, n: Vec3, front: bool| {
        let ci = mb.vertex(Vec3::new(0.0, y, z), n, Vec2::splat(0.5), [1.0; 4]);
        for ri in 0..r {
            let rn = (ri + 1) % r;
            if front {
                mb.indices.extend_from_slice(&[ci, ring_start + ri, ring_start + rn]);
            } else {
                mb.indices.extend_from_slice(&[ci, ring_start + rn, ring_start + ri]);
            }
        }
    };
    let s0 = stations[0];
    cap(&mut mb, 0, s0.0, (s0.2 + s0.3) * 0.5, -Vec3::Z, false);
    let sn = stations[s_count - 1];
    cap(&mut mb, (s_count - 1) as u32 * r, sn.0, (sn.2 + sn.3) * 0.5, Vec3::Z, true);
    let mut vol6 = 0.0f32;
    for tri in mb.indices.chunks_exact(3) {
        let a = Vec3::from(mb.positions[tri[0] as usize]);
        let b = Vec3::from(mb.positions[tri[1] as usize]);
        let c = Vec3::from(mb.positions[tri[2] as usize]);
        vol6 += a.dot(b.cross(c));
    }
    if vol6 < 0.0 {
        for tri in mb.indices.chunks_exact_mut(3) {
            tri.swap(1, 2);
        }
    }
    let mut mesh = mb.build();
    mesh.compute_smooth_normals();
    mesh
}

fn make_assets(
    asset_server: &AssetServer,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> TrafficAssets {
    let has_rodovia = crate::paths::bundled_rodovia_dir().is_some();
    let load_veh = |file: &str, raw_size: Vec3, raw_min_y: f32| -> Option<GlbVehicle> {
        if !has_rodovia {
            return None;
        }
        let exists = crate::paths::bundled_rodovia_dir()?.join("traffic").join(file).exists();
        if !exists {
            return None;
        }
        Some(GlbVehicle {
            scene: asset_server.load(GltfAssetLabel::Scene(0).from_asset(format!("rodovia://traffic/{file}"))),
            raw_size,
            raw_min_y,
        })
    };

    let glb_sedans: Vec<GlbVehicle> = [
        load_veh("traffic_sedan_1.glb", Vec3::new(0.81, 0.62, 1.90), -0.31),
        load_veh("traffic_sedan_2.glb", Vec3::new(0.76, 0.54, 1.90), -0.27),
    ]
    .into_iter()
    .flatten()
    .collect();
    let glb_hatch = load_veh("traffic_hatch.glb", Vec3::new(0.96, 0.74, 1.90), -0.43);
    let glb_vans: Vec<GlbVehicle> = [
        load_veh("traffic_suv.glb", Vec3::new(0.88, 0.83, 1.88), -0.42),
        load_veh("traffic_van.glb", Vec3::new(0.89, 1.01, 1.91), -0.51),
    ]
    .into_iter()
    .flatten()
    .collect();
    let glb_truck = load_veh("traffic_truck.glb", Vec3::new(0.68, 0.96, 1.91), -0.48);

    let body_mesh = |k: Kind| {
        let d = k.dims();
        let (hw, l) = (d.x * 0.5, d.z * 0.5);
        match k {
            Kind::Sedan => loft_vehicle(&[
                (-l, hw * 0.78, 0.24, 0.72, 0.14),
                (-l * 0.88, hw * 0.96, 0.20, 0.84, 0.12),
                (-l * 0.45, hw, 0.19, 0.86, 0.08),
                (l * 0.55, hw, 0.19, 0.82, 0.08),
                (l * 0.88, hw * 0.94, 0.20, 0.74, 0.14),
                (l, hw * 0.76, 0.24, 0.60, 0.18),
            ], 18, 0.58),
            Kind::Hatch => loft_vehicle(&[
                (-l, hw * 0.80, 0.22, 0.78, 0.14),
                (-l * 0.86, hw * 0.98, 0.20, 0.88, 0.10),
                (l * 0.50, hw, 0.19, 0.84, 0.08),
                (l * 0.88, hw * 0.93, 0.20, 0.74, 0.14),
                (l, hw * 0.76, 0.24, 0.60, 0.18),
            ], 18, 0.58),
            Kind::Van => loft_vehicle(&[
                (-l, hw * 0.88, 0.26, d.y * 0.90, 0.08),
                (-l * 0.92, hw, 0.24, d.y * 0.96, 0.06),
                (l * 0.58, hw, 0.24, d.y * 0.96, 0.06),
                (l * 0.84, hw * 0.96, 0.24, d.y * 0.64, 0.12),
                (l, hw * 0.82, 0.26, d.y * 0.48, 0.16),
            ], 18, 0.34),
            Kind::Truck => loft_vehicle(&[
                (-l, hw * 0.96, 0.62, d.y * 0.98, 0.02),
                (-l * 0.96, hw, 0.58, d.y, 0.01),
                (l * 0.48, hw, 0.58, d.y, 0.01),
                (l * 0.52, hw * 0.96, 0.62, d.y * 0.98, 0.02),
            ], 16, 0.16),
        }
    };
    let cabin_mesh = |k: Kind| {
        let d = k.dims();
        let hw = d.x * 0.44;
        match k {
            Kind::Sedan => loft_vehicle(&[
                (-d.z * 0.34, hw * 0.88, 0.0, 0.14, 0.18),
                (-d.z * 0.20, hw * 0.96, -0.02, 0.56, 0.18),
                (d.z * 0.06, hw * 0.96, -0.02, 0.58, 0.18),
                (d.z * 0.24, hw * 0.86, 0.0, 0.14, 0.20),
            ], 16, 0.55),
            Kind::Hatch => loft_vehicle(&[
                (-d.z * 0.44, hw * 0.90, 0.0, 0.20, 0.16),
                (-d.z * 0.32, hw * 0.98, -0.02, 0.58, 0.16),
                (d.z * 0.08, hw * 0.96, -0.02, 0.58, 0.18),
                (d.z * 0.24, hw * 0.84, 0.0, 0.14, 0.20),
            ], 16, 0.52),
            Kind::Van => loft_vehicle(&[
                (-d.z * 0.12, hw * 0.98, 0.0, 0.62, 0.12),
                (d.z * 0.10, hw * 0.92, 0.0, 0.56, 0.16),
                (d.z * 0.16, hw * 0.84, 0.0, 0.18, 0.18),
            ], 14, 0.35),
            Kind::Truck => loft_vehicle(&[
                (-d.z * 0.11, hw * 1.02, -0.45, 1.05, 0.08),
                (d.z * 0.08, hw * 1.00, -0.45, 1.00, 0.10),
                (d.z * 0.12, hw * 0.90, -0.40, 0.62, 0.14),
            ], 14, 0.28),
        }
    };
    let kinds = [Kind::Sedan, Kind::Hatch, Kind::Van, Kind::Truck];
    let bodies = kinds.map(|k| meshes.add(body_mesh(k)));
    let cabins = kinds.map(|k| meshes.add(cabin_mesh(k)));
    let wheel = meshes.add(Cylinder::new(0.34, 0.22));
    let shadow_quad = meshes.add(Plane3d::default().mesh().size(1.0, 1.0));
    let lamp_brake = meshes.add(Cuboid::new(0.38, 0.12, 0.07));
    let lamp_blink = meshes.add(Cuboid::new(0.18, 0.11, 0.07));
    let lamp_head = meshes.add(Cuboid::new(0.36, 0.13, 0.07));

    let paints = CAR_COLOURS.map(|(r, g, b)| {
        materials.add(StandardMaterial {
            base_color: Color::srgb(r, g, b),
            metallic: 0.25,
            perceptual_roughness: 0.32,
            clearcoat: 0.8,
            clearcoat_perceptual_roughness: 0.12,
            ..default()
        })
    });
    let glass = materials.add(StandardMaterial {
        base_color: Color::srgb(0.05, 0.08, 0.12),
        metallic: 0.12,
        perceptual_roughness: 0.10,
        ..default()
    });
    let tyre = materials.add(StandardMaterial {
        base_color: Color::srgb(0.05, 0.05, 0.055),
        perceptual_roughness: 0.85,
        ..default()
    });
    let cargo = materials.add(StandardMaterial {
        base_color: Color::srgb(0.84, 0.85, 0.87),
        perceptual_roughness: 0.72,
        ..default()
    });
    let shadow_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.01, 0.012, 0.018, 0.62),
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        ..default()
    });
    let tail_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.10, 0.08),
        emissive: LinearRgba::rgb(6.5, 0.32, 0.18),
        unlit: true,
        ..default()
    });
    let brake_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.18, 0.12),
        emissive: LinearRgba::rgb(16.0, 0.9, 0.35),
        unlit: true,
        ..default()
    });
    let blink_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.68, 0.06),
        emissive: LinearRgba::rgb(9.5, 4.5, 0.2),
        unlit: true,
        ..default()
    });
    let head_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.96, 0.88),
        emissive: LinearRgba::rgb(14.0, 12.8, 9.6),
        unlit: true,
        ..default()
    });

    let spark_mesh = meshes.add(Cuboid::new(0.04, 0.04, 0.42));
    let debris_mesh = meshes.add(Cuboid::new(0.26, 0.08, 0.34));
    let smoke_mesh = meshes.add(Sphere::new(0.14));
    let spark_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.78, 0.25),
        emissive: LinearRgba::rgb(26.0, 11.0, 2.2),
        unlit: true,
        ..default()
    });
    let debris_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.06, 0.22, 0.14),
        metallic: 0.75,
        perceptual_roughness: 0.28,
        ..default()
    });
    let smoke_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.18, 0.19, 0.22, 0.24),
        perceptual_roughness: 0.98,
        alpha_mode: AlphaMode::Blend,
        ..default()
    });

    TrafficAssets {
        glb_sedans,
        glb_hatch,
        glb_vans,
        glb_truck,
        bodies,
        cabins,
        wheel,
        shadow_quad,
        lamp_brake,
        lamp_blink,
        lamp_head,
        paints,
        glass,
        tyre,
        cargo,
        shadow_mat,
        tail_mat,
        brake_mat,
        blink_mat,
        head_mat,
        spark_mesh,
        debris_mesh,
        smoke_mesh,
        spark_mat,
        debris_mat,
        smoke_mat,
    }
}

fn kind_index(k: Kind) -> usize {
    match k {
        Kind::Sedan => 0,
        Kind::Hatch => 1,
        Kind::Van => 2,
        Kind::Truck => 3,
    }
}

fn pick_glb<'a>(assets: &'a TrafficAssets, car: &Car) -> Option<&'a GlbVehicle> {
    match car.kind {
        Kind::Sedan => assets.glb_sedans.get(car.colour % assets.glb_sedans.len().max(1)),
        Kind::Hatch => assets.glb_hatch.as_ref().or_else(|| assets.glb_sedans.first()),
        Kind::Van => assets.glb_vans.get(car.colour % assets.glb_vans.len().max(1)),
        Kind::Truck => assets.glb_truck.as_ref(),
    }
}

/// Spawn one kinematic traffic car using a real CC0 exterior `.glb` model (with glowing taillights,
/// brake lights, turn blinkers, headlights and grounded shadow).
pub fn spawn_car(commands: &mut Commands, assets: &TrafficAssets, car: &Car) -> Entity {
    let ki = kind_index(car.kind);
    let d = car.kind.dims();
    let glb = pick_glb(assets, car);
    let lamp_y = match car.kind {
        Kind::Truck => 0.92,
        Kind::Van => 0.82,
        _ => 0.68,
    };

    commands
        .spawn((
            TrafficCar,
            Transform::from_translation(car.pos).with_rotation(Quat::from_rotation_y(car.yaw)),
            Visibility::default(),
        ))
        .with_children(|c| {
            // Soft contact shadow directly under the vehicle on the wet asphalt
            c.spawn((
                Mesh3d(assets.shadow_quad.clone()),
                MeshMaterial3d(assets.shadow_mat.clone()),
                Transform::from_xyz(0.0, 0.035, 0.0).with_scale(Vec3::new(d.x * 1.12, 1.0, d.z * 1.06)),
                NotShadowCaster,
            ));

            if let Some(v) = glb {
                let sx = d.x / v.raw_size.x.max(0.1);
                let sy = d.y / v.raw_size.y.max(0.1);
                let sz = d.z / v.raw_size.z.max(0.1);
                let y_off = -v.raw_min_y * sy;
                c.spawn((
                    WorldAssetRoot(v.scene.clone()),
                    Transform::from_xyz(0.0, y_off, 0.0).with_scale(Vec3::new(sx, sy, sz)),
                ));
            } else {
                let paint = assets.paints[car.colour % assets.paints.len()].clone();
                let body_mat = if car.kind == Kind::Truck { assets.cargo.clone() } else { paint.clone() };
                let (body_y, body_z, cabin_pos, cabin_mat) = match car.kind {
                    Kind::Sedan => (0.0, 0.0, Vec3::new(0.0, 0.80, -0.05), assets.glass.clone()),
                    Kind::Hatch => (0.0, 0.0, Vec3::new(0.0, 0.80, -0.06), assets.glass.clone()),
                    Kind::Van => (0.0, 0.0, Vec3::new(0.0, 1.32, d.z * 0.34), assets.glass.clone()),
                    Kind::Truck => (0.0, -d.z * 0.02, Vec3::new(0.0, 1.05, d.z * 0.38), paint),
                };
                let wheel_rot = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
                c.spawn((Mesh3d(assets.bodies[ki].clone()), MeshMaterial3d(body_mat), Transform::from_xyz(0.0, body_y, body_z)));
                c.spawn((Mesh3d(assets.cabins[ki].clone()), MeshMaterial3d(cabin_mat), Transform::from_translation(cabin_pos)));
                for &(sx, sz) in &[(-1.0f32, 1.0f32), (1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
                    c.spawn((
                        Mesh3d(assets.wheel.clone()),
                        MeshMaterial3d(assets.tyre.clone()),
                        Transform::from_xyz(sx * d.x * 0.46, 0.34, sz * d.z * 0.32).with_rotation(wheel_rot),
                        NotShadowCaster,
                    ));
                }
            }

            // Always-on glowing crimson taillights for dramatic Dark Fantasy highway readability
            for sx in [-1.0f32, 1.0] {
                c.spawn((
                    Lamp::Tail,
                    Mesh3d(assets.lamp_brake.clone()),
                    MeshMaterial3d(assets.tail_mat.clone()),
                    Transform::from_xyz(sx * d.x * 0.34, lamp_y, -d.z * 0.49 - 0.02),
                    Visibility::Inherited,
                    NotShadowCaster,
                ));
                // Extra-bright brake flare overlay when braking
                c.spawn((
                    Lamp::Brake,
                    Mesh3d(assets.lamp_brake.clone()),
                    MeshMaterial3d(assets.brake_mat.clone()),
                    Transform::from_xyz(sx * d.x * 0.34, lamp_y, -d.z * 0.50 - 0.03).with_scale(Vec3::new(1.18, 1.25, 1.0)),
                    Visibility::Hidden,
                    NotShadowCaster,
                ));
            }
            // Turn indicators
            for (sx, side) in [(-1.0f32, Lamp::Right), (1.0, Lamp::Left)] {
                for sz in [-1.0f32, 1.0] {
                    c.spawn((
                        side,
                        Mesh3d(assets.lamp_blink.clone()),
                        MeshMaterial3d(assets.blink_mat.clone()),
                        Transform::from_xyz(sx * d.x * 0.42, lamp_y, sz * (d.z * 0.50 + 0.02)),
                        Visibility::Hidden,
                        NotShadowCaster,
                    ));
                }
            }
            // Warm glowing headlights (always lit in Dark Fantasy twilight)
            for sx in [-1.0f32, 1.0] {
                c.spawn((
                    Lamp::Head,
                    Mesh3d(assets.lamp_head.clone()),
                    MeshMaterial3d(assets.head_mat.clone()),
                    Transform::from_xyz(sx * d.x * 0.34, lamp_y, d.z * 0.49 + 0.03),
                    Visibility::Inherited,
                    NotShadowCaster,
                ));
            }
        })
        .id()
}

fn push_quad(b: &mut MeshBuilder, p0: Vec3, p1: Vec3, p2: Vec3, p3: Vec3, n: Vec3, uv0: Vec2, uv1: Vec2, uv2: Vec2, uv3: Vec2, col: [f32; 4]) {
    let base = b.positions.len() as u32;
    b.vertex(p0, n, uv0, col);
    b.vertex(p1, n, uv1, col);
    b.vertex(p2, n, uv2, col);
    b.vertex(p3, n, uv3, col);
    let gn = (p1 - p0).cross(p2 - p0);
    if gn.dot(n) >= 0.0 {
        b.indices.extend_from_slice(&[base, base + 1, base + 2, base + 1, base + 3, base + 2]);
    } else {
        b.indices.extend_from_slice(&[base, base + 2, base + 1, base + 1, base + 2, base + 3]);
    }
}

fn build_strip(c: &Circuit, a: f32, b: f32, y_off: f32, step: usize, col: [f32; 4], uv_u: f32) -> Mesh {
    let mut mb = MeshBuilder::default();
    let n = c.samples.len();
    let mut i = 0;
    while i < n {
        let j = (i + step) % n;
        let pi_a = c.point(i, a) + Vec3::Y * y_off;
        let pi_b = c.point(i, b) + Vec3::Y * y_off;
        let pj_a = c.point(j, a) + Vec3::Y * y_off;
        let pj_b = c.point(j, b) + Vec3::Y * y_off;
        let v0 = c.samples[i].s * 0.08;
        let v1 = if j == 0 { c.length * 0.08 } else { c.samples[j].s * 0.08 };
        push_quad(&mut mb, pi_a, pi_b, pj_a, pj_b, Vec3::Y, Vec2::new(0.0, v0), Vec2::new(uv_u, v0), Vec2::new(0.0, v1), Vec2::new(uv_u, v1), col);
        i += step;
    }
    mb.build()
}

fn build_wall(c: &Circuit, lat: f32, y0: f32, y1: f32, thickness: f32, step: usize, col: [f32; 4]) -> Mesh {
    let mut mb = MeshBuilder::default();
    let n = c.samples.len();
    let h = thickness * 0.5;
    let mut i = 0;
    while i < n {
        let j = (i + step) % n;
        let ri = c.right(i);
        let rj = c.right(j);
        let ci = c.point(i, lat);
        let cj = c.point(j, lat);
        let v0 = c.samples[i].s * 0.05;
        let v1 = if j == 0 { c.length * 0.05 } else { c.samples[j].s * 0.05 };
        push_quad(&mut mb, ci - ri * h + Vec3::Y * y0, ci - ri * h + Vec3::Y * y1, cj - rj * h + Vec3::Y * y0, cj - rj * h + Vec3::Y * y1, -ri, Vec2::new(0.0, v0), Vec2::new(1.0, v0), Vec2::new(0.0, v1), Vec2::new(1.0, v1), col);
        push_quad(&mut mb, ci + ri * h + Vec3::Y * y1, ci + ri * h + Vec3::Y * y0, cj + rj * h + Vec3::Y * y1, cj + rj * h + Vec3::Y * y0, ri, Vec2::new(0.0, v0), Vec2::new(1.0, v0), Vec2::new(0.0, v1), Vec2::new(1.0, v1), col);
        push_quad(&mut mb, ci - ri * h + Vec3::Y * y1, ci + ri * h + Vec3::Y * y1, cj - rj * h + Vec3::Y * y1, cj + rj * h + Vec3::Y * y1, Vec3::Y, Vec2::new(0.0, v0), Vec2::new(1.0, v0), Vec2::new(0.0, v1), Vec2::new(1.0, v1), col);
        i += step;
    }
    mb.build()
}

fn build_lane_dashes(c: &Circuit, lanes: &[Lane], lw: f32) -> Mesh {
    let mut mb = MeshBuilder::default();
    let mut lines: Vec<f32> = Vec::new();
    for dir in [1.0f32, -1.0] {
        let mut offs: Vec<f32> = lanes.iter().filter(|l| l.dir == dir).map(|l| l.offset).collect();
        offs.sort_by(|a, b| a.partial_cmp(b).unwrap());
        for w in offs.windows(2) {
            if (w[1] - w[0] - lw).abs() < 1.0 {
                lines.push((w[0] + w[1]) * 0.5);
            }
        }
    }
    let white = [0.92, 0.94, 0.96, 1.0];
    let n = c.samples.len();
    for i in 0..n {
        if i % 5 >= 2 {
            continue;
        }
        let j = (i + 1) % n;
        for &lat in &lines {
            let p0 = c.point(i, lat - 0.11) + Vec3::Y * 0.04;
            let p1 = c.point(i, lat + 0.11) + Vec3::Y * 0.04;
            let p2 = c.point(j, lat - 0.11) + Vec3::Y * 0.04;
            let p3 = c.point(j, lat + 0.11) + Vec3::Y * 0.04;
            push_quad(&mut mb, p0, p1, p2, p3, Vec3::Y, Vec2::ZERO, Vec2::X, Vec2::Y, Vec2::ONE, white);
        }
    }
    mb.build()
}

/// Spawn the Dark Fantasy Highway world with real CC0 gothic cathedrals, skyscrapers, aqueducts,
/// gargoyle lamp posts, dead trees and wet reflective obsidian asphalt.
#[allow(clippy::too_many_arguments)]
pub fn spawn(
    mut commands: Commands,
    co: Option<Res<Costura>>,
    circuit: Res<Circuit>,
    settings: Res<crate::menu::Settings>,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let Some(co) = co else { return };
    commands.insert_resource(make_assets(&asset_server, &mut meshes, &mut materials));

    if crate::paths::find_track_model_source(&settings.track).is_some() {
        return;
    }

    // Wet reflective obsidian highway tarmac (deep dark asphalt with crisp twilight specular sheen)
    let asphalt = images.add(asphalt_texture());
    let road_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.17, 0.18, 0.20),
        base_color_texture: Some(asphalt),
        metallic: 0.10,
        perceptual_roughness: 0.34,
        reflectance: 0.80,
        clearcoat: 0.38,
        clearcoat_perceptual_roughness: 0.18,
        ..default()
    });
    let deck_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.28, 0.30, 0.33),
        perceptual_roughness: 0.88,
        ..default()
    });
    let wall_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.38, 0.40, 0.44),
        metallic: 0.22,
        perceptual_roughness: 0.58,
        ..default()
    });
    let rail_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.50, 0.53, 0.58),
        metallic: 0.72,
        perceptual_roughness: 0.36,
        ..default()
    });
    let line_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.94, 0.94, 0.92),
        perceptual_roughness: 0.42,
        ..default()
    });
    let yellow_line = materials.add(StandardMaterial {
        base_color: Color::srgb(0.96, 0.74, 0.16),
        emissive: LinearRgba::rgb(0.35, 0.22, 0.02),
        perceptual_roughness: 0.42,
        ..default()
    });
    let ground_img = images.add(make_texture(128, |x, y| {
        let n = hash(x, y, 41);
        let v = 0.09 + 0.06 * n;
        [(v * 0.85 * 255.0) as u8, (v * 0.92 * 255.0) as u8, (v * 1.0 * 255.0) as u8, 255]
    }));
    let ground_mat = materials.add(StandardMaterial {
        base_color_texture: Some(ground_img),
        base_color: Color::srgb(0.32, 0.36, 0.40),
        perceptual_roughness: 0.92,
        ..default()
    });
    let pillar_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.30, 0.32, 0.36),
        perceptual_roughness: 0.88,
        ..default()
    });
    let pole_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.20, 0.22, 0.26),
        metallic: 0.72,
        perceptual_roughness: 0.38,
        ..default()
    });
    let bulb_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.88, 0.62),
        emissive: LinearRgba::rgb(14.0, 9.2, 3.6),
        unlit: true,
        ..default()
    });
    let gantry_sign_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.08, 0.36, 0.22),
        perceptual_roughness: 0.45,
        ..default()
    });
    let gantry_accent_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.86, 0.66, 0.16),
        emissive: LinearRgba::rgb(0.45, 0.30, 0.05),
        perceptual_roughness: 0.40,
        ..default()
    });

    // Load real CC0 3D Dark Fantasy architecture & props from data/rodovia/buildings/
    let load_prop = |name: &str| -> Option<Handle<WorldAsset>> {
        let dir = crate::paths::bundled_rodovia_dir()?;
        if !dir.join("buildings").join(name).exists() {
            return None;
        }
        Some(asset_server.load(GltfAssetLabel::Scene(0).from_asset(format!("rodovia://buildings/{name}"))))
    };
    let cathedrals: Vec<Handle<WorldAsset>> = [
        load_prop("building_cathedral_1.glb"),
        load_prop("building_cathedral_2.glb"),
        load_prop("building_cathedral_3.glb"),
        load_prop("building_citadel.glb"),
    ]
    .into_iter()
    .flatten()
    .collect();
    let skyscrapers: Vec<Handle<WorldAsset>> = [
        load_prop("building_skyscraper_1.glb"),
        load_prop("building_skyscraper_2.glb"),
    ]
    .into_iter()
    .flatten()
    .collect();
    let aqueduct_scene = load_prop("prop_aqueduct.glb");
    let dead_tree_scene = load_prop("prop_dead_tree.glb");
    let gargoyle_scene = load_prop("prop_gargoyle.glb");

    let lw = co.lane_width;
    let main_min = co.lanes.iter().filter(|l| l.dir > 0.0).map(|l| l.offset).fold(f32::INFINITY, f32::min) - lw * 0.5 - 0.8;
    let main_max = co.lanes.iter().filter(|l| l.dir > 0.0).map(|l| l.offset).fold(f32::NEG_INFINITY, f32::max) + lw * 0.5 + 0.8;
    let on_min = co.lanes.iter().filter(|l| l.dir < 0.0).map(|l| l.offset).fold(f32::INFINITY, f32::min) - lw * 0.5 - 0.8;
    let on_max = co.lanes.iter().filter(|l| l.dir < 0.0).map(|l| l.offset).fold(f32::NEG_INFINITY, f32::max) + lw * 0.5 + 0.8;
    let has_oncoming = on_min.is_finite() && on_max.is_finite();
    let deck_min = if has_oncoming { on_min.min(main_min) } else { main_min } - 0.9;
    let deck_max = main_max + 0.9;

    // Road surfaces + underside slab + guardrails + solid edge lines + dashed lane lines
    let step = 4;
    commands.spawn((HighwayWorld, Mesh3d(meshes.add(build_strip(&circuit, main_min, main_max, 0.0, step, [1.0; 4], 4.0))), MeshMaterial3d(road_mat.clone())));
    if has_oncoming {
        commands.spawn((HighwayWorld, Mesh3d(meshes.add(build_strip(&circuit, on_min, on_max, 0.0, step, [0.95, 0.96, 0.99, 1.0], 3.0))), MeshMaterial3d(road_mat)));
        commands.spawn((HighwayWorld, Mesh3d(meshes.add(build_strip(&circuit, on_max + 0.1, main_min - 0.1, -0.05, step, [0.55, 0.57, 0.60, 1.0], 1.0))), MeshMaterial3d(deck_mat.clone())));
        commands.spawn((HighwayWorld, Mesh3d(meshes.add(build_wall(&circuit, on_min - 0.45, -0.6, 1.10, 0.45, step, [1.0; 4]))), MeshMaterial3d(wall_mat.clone())));
        commands.spawn((HighwayWorld, Mesh3d(meshes.add(build_wall(&circuit, on_min - 0.22, 0.58, 0.96, 0.12, step, [1.0; 4]))), MeshMaterial3d(rail_mat.clone()), NotShadowCaster));
    }
    commands.spawn((HighwayWorld, Mesh3d(meshes.add(build_strip(&circuit, deck_min, deck_max, -0.65, step * 2, [0.85, 0.86, 0.88, 1.0], 2.0))), MeshMaterial3d(deck_mat), NotShadowCaster));
    commands.spawn((HighwayWorld, Mesh3d(meshes.add(build_wall(&circuit, main_min - 0.45, -0.6, 1.10, 0.45, step, [1.0; 4]))), MeshMaterial3d(wall_mat.clone())));
    commands.spawn((HighwayWorld, Mesh3d(meshes.add(build_wall(&circuit, main_max + 0.45, -0.6, 1.10, 0.45, step, [1.0; 4]))), MeshMaterial3d(wall_mat)));
    // Metallic highway guardrails gleaming in twilight
    commands.spawn((HighwayWorld, Mesh3d(meshes.add(build_wall(&circuit, main_min - 0.20, 0.58, 0.96, 0.12, step, [1.0; 4]))), MeshMaterial3d(rail_mat.clone()), NotShadowCaster));
    commands.spawn((HighwayWorld, Mesh3d(meshes.add(build_wall(&circuit, main_max + 0.20, 0.58, 0.96, 0.12, step, [1.0; 4]))), MeshMaterial3d(rail_mat), NotShadowCaster));

    commands.spawn((HighwayWorld, Mesh3d(meshes.add(build_strip(&circuit, main_min + 0.55, main_min + 0.74, 0.025, step, [1.0; 4], 1.0))), MeshMaterial3d(yellow_line), NotShadowCaster));
    commands.spawn((HighwayWorld, Mesh3d(meshes.add(build_strip(&circuit, main_max - 0.74, main_max - 0.55, 0.025, step, [1.0; 4], 1.0))), MeshMaterial3d(line_mat.clone()), NotShadowCaster));
    commands.spawn((HighwayWorld, Mesh3d(meshes.add(build_lane_dashes(&circuit, &co.lanes, lw))), MeshMaterial3d(line_mat), NotShadowCaster));

    // Ground plane beneath the viaduct
    commands.spawn((
        HighwayWorld,
        Mesh3d(meshes.add(Plane3d::default().mesh().size(18_000.0, 18_000.0))),
        MeshMaterial3d(ground_mat),
        Transform::from_xyz(2000.0, -2.0, -1000.0),
        NotShadowCaster,
    ));

    // Shared highway hardware meshes
    let pillar_mesh = meshes.add(Cuboid::new(2.4, 20.0, 2.4));
    let pole_mesh = meshes.add(Cuboid::new(0.28, 10.2, 0.28));
    let arm_mesh = meshes.add(Cuboid::new(6.2, 0.18, 0.18));
    let bulb_mesh = meshes.add(Cuboid::new(1.15, 0.16, 0.40));
    let truss_bar = meshes.add(Cuboid::new(main_max - main_min + 2.2, 0.42, 0.42));
    let sign_panel_l = meshes.add(Cuboid::new((main_max - main_min) * 0.36, 2.5, 0.22));
    let sign_panel_r = meshes.add(Cuboid::new((main_max - main_min) * 0.26, 2.5, 0.22));
    let sign_stripe = meshes.add(Cuboid::new((main_max - main_min) * 0.26, 0.45, 0.26));
    let gantry_leg = meshes.add(Cuboid::new(0.48, 8.2, 0.48));
    let fallback_block = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let fallback_mat = materials.add(StandardMaterial { base_color: Color::srgb(0.16, 0.19, 0.24), perceptual_roughness: 0.88, ..default() });

    // Dynamic moving pool of 10 warm golden-amber highway lamp lights that snap to the nearest lamp posts
    // around the player — real warm pools of light streaking across the wet asphalt and car paint at high FPS!
    for k in 0..10 {
        commands.spawn((
            HighwayWorld,
            HighwayLampPool(k),
            PointLight {
                color: Color::srgb(1.0, 0.74, 0.32),
                intensity: if co.night { 3_400_000.0 } else { 1_100_000.0 },
                range: 84.0,
                radius: 0.8,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_xyz(0.0, -500.0, 0.0),
        ));
    }

    let median_lat = if has_oncoming { (on_max + main_min) * 0.5 } else { main_min - 0.65 };
    let n = circuit.samples.len();

    for i in (0..n).step_by(14) {
        let f = circuit.forward(i);
        let yaw = f.x.atan2(f.z);
        let rot = Quat::from_rotation_y(yaw);
        let mid = circuit.point(i, (deck_min + deck_max) * 0.5);
        commands.spawn((
            HighwayWorld,
            Mesh3d(pillar_mesh.clone()),
            MeshMaterial3d(pillar_mat.clone()),
            Transform::from_xyz(mid.x, mid.y - 10.6, mid.z).with_rotation(rot),
            NotShadowCaster,
        ));

        // Street lamp pole in the median with warm amber lanterns + perched stone gargoyle!
        let mp = circuit.point(i, median_lat);
        commands.spawn((HighwayWorld, Mesh3d(pole_mesh.clone()), MeshMaterial3d(pole_mat.clone()), Transform::from_xyz(mp.x, mp.y + 5.1, mp.z).with_rotation(rot), NotShadowCaster));
        commands.spawn((HighwayWorld, Mesh3d(arm_mesh.clone()), MeshMaterial3d(pole_mat.clone()), Transform::from_xyz(mp.x, mp.y + 10.0, mp.z).with_rotation(rot), NotShadowCaster));
        for sx in [-2.7f32, 2.7] {
            let offset = rot * Vec3::new(sx, 9.85, 0.0);
            commands.spawn((
                HighwayWorld,
                StreetLampBulb,
                Mesh3d(bulb_mesh.clone()),
                MeshMaterial3d(bulb_mat.clone()),
                Transform::from_translation(mp + offset).with_rotation(rot),
                NotShadowCaster,
            ));
        }
        if i % 28 == 0 {
            if let Some(ref garg) = gargoyle_scene {
                commands.spawn((
                    HighwayWorld,
                    WorldAssetRoot(garg.clone()),
                    Transform::from_xyz(mp.x, mp.y + 10.9, mp.z)
                        .with_rotation(rot * Quat::from_rotation_y(std::f32::consts::PI))
                        .with_scale(Vec3::splat(1.45)),
                ));
            }
        }

        // Overhead highway sign gantry truss (matches reference screenshot!)
        if i % 84 == 0 {
            let cp = circuit.point(i, (main_min + main_max) * 0.5);
            let lp = circuit.point(i, main_min - 0.6);
            let rp = circuit.point(i, main_max + 0.6);
            commands.spawn((HighwayWorld, Mesh3d(gantry_leg.clone()), MeshMaterial3d(pole_mat.clone()), Transform::from_xyz(lp.x, lp.y + 4.1, lp.z).with_rotation(rot), NotShadowCaster));
            commands.spawn((HighwayWorld, Mesh3d(gantry_leg.clone()), MeshMaterial3d(pole_mat.clone()), Transform::from_xyz(rp.x, rp.y + 4.1, rp.z).with_rotation(rot), NotShadowCaster));
            commands.spawn((HighwayWorld, Mesh3d(truss_bar.clone()), MeshMaterial3d(pole_mat.clone()), Transform::from_xyz(cp.x, cp.y + 8.1, cp.z).with_rotation(rot), NotShadowCaster));
            commands.spawn((HighwayWorld, Mesh3d(truss_bar.clone()), MeshMaterial3d(pole_mat.clone()), Transform::from_xyz(cp.x, cp.y + 6.9, cp.z).with_rotation(rot), NotShadowCaster));
            let s1 = circuit.point(i, main_min + (main_max - main_min) * 0.34);
            let s2 = circuit.point(i, main_min + (main_max - main_min) * 0.72);
            commands.spawn((HighwayWorld, Mesh3d(sign_panel_l.clone()), MeshMaterial3d(gantry_sign_mat.clone()), Transform::from_xyz(s1.x, s1.y + 7.45, s1.z).with_rotation(rot), NotShadowCaster));
            commands.spawn((HighwayWorld, Mesh3d(sign_panel_r.clone()), MeshMaterial3d(gantry_sign_mat.clone()), Transform::from_xyz(s2.x, s2.y + 7.45, s2.z).with_rotation(rot), NotShadowCaster));
            commands.spawn((HighwayWorld, Mesh3d(sign_stripe.clone()), MeshMaterial3d(gantry_accent_mat.clone()), Transform::from_xyz(s2.x, s2.y + 6.45, s2.z).with_rotation(rot), NotShadowCaster));
        }

        // Gnarled dead leafless trees flanking the highway shoulders (high-speed parallax!)
        if i % 28 == 0 {
            if let Some(ref tree) = dead_tree_scene {
                let side = if (i / 28) % 2 == 0 { 1.0 } else { -1.0 };
                let lat = if side > 0.0 { deck_max + 8.5 + hash(i as u32, 2, 7) * 8.0 } else { deck_min - 8.5 - hash(i as u32, 4, 11) * 8.0 };
                let tp = circuit.point(i, lat);
                let sc = 7.5 + hash(i as u32, 6, 13) * 6.5;
                let spin = hash(i as u32, 8, 17) * std::f32::consts::TAU;
                commands.spawn((
                    HighwayWorld,
                    WorldAssetRoot(tree.clone()),
                    Transform::from_xyz(tp.x, tp.y + sc * 0.70 - 2.0, tp.z)
                        .with_rotation(Quat::from_rotation_y(spin))
                        .with_scale(Vec3::splat(sc)),
                ));
            }
        }

        // Ruined stone aqueduct arches running parallel alongside both flanks of the highway!
        if i % 42 == 0 {
            if let Some(ref aq) = aqueduct_scene {
                for &side in &[-1.0f32, 1.0f32] {
                    let lat = if side > 0.0 { deck_max + 30.0 } else { deck_min - 30.0 };
                    let ap = circuit.point(i, lat);
                    let sc = 24.0;
                    // Align aqueduct arches along the highway tangent (+X of aqueduct -> highway forward)
                    commands.spawn((
                        HighwayWorld,
                        WorldAssetRoot(aq.clone()),
                        Transform::from_xyz(ap.x, ap.y + sc * 0.62 - 3.0, ap.z)
                            .with_rotation(rot * Quat::from_rotation_y(std::f32::consts::FRAC_PI_2))
                            .with_scale(Vec3::new(sc * 1.35, sc * 0.95, sc * 0.85)),
                    ));
                }
            }
        }

        // Towering Gothic Cathedrals & Realistic Skyscrapers lining BOTH sides of the Dark Fantasy skyline!
        if i % 28 == 0 {
            for &side in &[-1.0f32, 1.0f32] {
                let h_seed = hash(i as u32, if side > 0.0 { 11 } else { 23 }, 31);
                let dist_off = 52.0 + h_seed * 68.0;
                let lat = if side > 0.0 { deck_max + dist_off } else { deck_min - dist_off };
                let bp = circuit.point(i, lat);
                let use_cathedral = ((i / 28) + if side > 0.0 { 0 } else { 1 }) % 3 != 0;
                let picked = if use_cathedral && !cathedrals.is_empty() {
                    let idx = ((i / 28) + if side > 0.0 { 0 } else { 2 }) % cathedrals.len();
                    Some((cathedrals[idx].clone(), 28.0 + hash(i as u32, 15, 29) * 26.0, false))
                } else if !skyscrapers.is_empty() {
                    let idx = ((i / 28) + if side > 0.0 { 1 } else { 0 }) % skyscrapers.len();
                    Some((skyscrapers[idx].clone(), 46.0 + hash(i as u32, 19, 37) * 44.0, true))
                } else {
                    None
                };

                if let Some((scene, scale, is_tower)) = picked {
                    let face_road = rot * Quat::from_rotation_y(if side > 0.0 { -std::f32::consts::FRAC_PI_2 } else { std::f32::consts::FRAC_PI_2 });
                    let sx = if is_tower { scale * 1.1 } else { scale };
                    commands.spawn((
                        HighwayWorld,
                        WorldAssetRoot(scene),
                        Transform::from_xyz(bp.x, bp.y + scale * 0.85 - 6.0, bp.z)
                            .with_rotation(face_road)
                            .with_scale(Vec3::new(sx, scale * 1.15, sx)),
                    ));
                } else {
                    let h = 45.0 + h_seed * 80.0;
                    let w = 22.0 + hash(i as u32, 5, 13) * 24.0;
                    commands.spawn((
                        HighwayWorld,
                        Mesh3d(fallback_block.clone()),
                        MeshMaterial3d(fallback_mat.clone()),
                        Transform::from_xyz(bp.x, h * 0.5 - 2.0, bp.z).with_scale(Vec3::new(w, h, w)).with_rotation(rot),
                        NotShadowCaster,
                    ));
                }
            }
        }
    }
}

/// Tracks whether the Dark Fantasy atmosphere has already been applied for the current session.
#[derive(Resource, Default)]
pub struct NightApplied(pub Option<bool>);

/// Apply the dramatic, well-lit Dark Fantasy Stormy Twilight atmosphere + Blood Moon skybox in Rodovia mode.
/// Deliberately bright and legible (cool silver-slate sky + strong ambient/directional illumination) so the wet
/// road, gothic cathedrals and traffic cars look cinematic and crystal clear — never pitch black.
#[allow(clippy::too_many_arguments)]
pub fn night(
    mut commands: Commands,
    co: Option<Res<Costura>>,
    settings: Res<crate::menu::Settings>,
    mut clear: ResMut<ClearColor>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut images: ResMut<Assets<Image>>,
    mut sun: Query<&mut DirectionalLight, With<crate::Sun>>,
    cam_q: Query<Entity, With<crate::MainCamera>>,
    applied: Option<ResMut<NightApplied>>,
) {
    let Some(co) = co else { return };
    if let Some(mut app) = applied {
        if app.0 == Some(co.night) {
            return;
        }
        app.0 = Some(co.night);
    } else {
        commands.insert_resource(NightApplied(Some(co.night)));
    }

    let sky_img = crate::graphics::dark_fantasy_sky(&mut images, co.night);
    let (fog_col, amb_col, amb_bright, sun_col, sun_lux, sky_bright, env_int, fog_vis) = if co.night {
        // Dark-side nocturnal gothic mood: deep obsidian sky + Blood Moon + rich warm golden street lamps!
        (
            Color::srgba(0.055, 0.065, 0.095, 1.0),
            Color::srgb(0.42, 0.45, 0.56),
            290.0,
            Color::srgb(0.74, 0.54, 0.48),
            3_600.0,
            640.0,
            260.0,
            680.0,
        )
    } else {
        // Overcast cloudy day ("dia nublado") with warm amber street lamps glowing through the silver mist
        (
            Color::srgba(0.34, 0.38, 0.43, 1.0),
            Color::srgb(0.76, 0.80, 0.85),
            620.0,
            Color::srgb(0.95, 0.90, 0.82),
            14_500.0,
            1180.0,
            420.0,
            920.0,
        )
    };

    clear.0 = fog_col;
    ambient.color = amb_col;
    ambient.brightness = amb_bright;
    for mut l in &mut sun {
        l.color = sun_col;
        l.illuminance = sun_lux;
    }
    for cam in &cam_q {
        let mut e = commands.entity(cam);
        e.insert(Skybox { image: Some(sky_img.clone()), brightness: sky_bright, ..default() });
        if settings.reflections {
            e.insert(GeneratedEnvironmentMapLight { environment_map: sky_img.clone(), intensity: if settings.quality == 4 { env_int * 1.25 } else { env_int }, ..default() });
        }
        if settings.fog {
            e.insert(DistanceFog {
                color: fog_col,
                directional_light_color: if co.night { Color::srgba(0.95, 0.32, 0.18, 0.42) } else { Color::srgba(0.98, 0.82, 0.55, 0.25) },
                directional_light_exponent: 16.0,
                falloff: FogFalloff::from_visibility_colors(
                    fog_vis,
                    if co.night { Color::srgb(0.06, 0.07, 0.11) } else { Color::srgb(0.28, 0.32, 0.38) },
                    if co.night { Color::srgb(0.14, 0.15, 0.21) } else { Color::srgb(0.46, 0.50, 0.55) },
                ),
            });
        }
    }
}

/// Move the 10 warm golden-amber highway lamp PointLights onto the nearest median poles around the player.
pub fn update_lamp_pool(
    co: Option<Res<Costura>>,
    circuit: Res<Circuit>,
    car: Res<CarState>,
    mut q: Query<(&HighwayLampPool, &mut Transform, &mut PointLight)>,
) {
    let Some(co) = co else { return };
    let n = circuit.samples.len();
    if n == 0 {
        return;
    }
    let lw = co.lane_width;
    let main_min = co.lanes.iter().filter(|l| l.dir > 0.0).map(|l| l.offset).fold(f32::INFINITY, f32::min) - lw * 0.5 - 0.8;
    let on_max = co.lanes.iter().filter(|l| l.dir < 0.0).map(|l| l.offset).fold(f32::NEG_INFINITY, f32::max) + lw * 0.5 + 0.8;
    let median_lat = if on_max.is_finite() { (on_max + main_min) * 0.5 } else { main_min - 0.65 };

    let at = circuit.locate(car.position);
    let step = 14usize;
    let base_pole = (at.index / step) as isize;
    let intensity = if co.night { 3_600_000.0 } else { 1_150_000.0 };

    for (pool, mut tr, mut light) in &mut q {
        // Place 2 poles behind and 8 poles ahead of the player
        let pole_idx = (base_pole + pool.0 as isize - 2).rem_euclid((n / step).max(1) as isize) as usize;
        let sample_i = (pole_idx * step) % n;
        let p = circuit.point(sample_i, median_lat);
        tr.translation = Vec3::new(p.x, p.y + 9.2, p.z);
        light.intensity = intensity;
    }
}

/// Attach twin headlights to the player car in Rodovia Dark Fantasy twilight/night.
pub fn headlights(
    mut commands: Commands,
    co: Option<Res<Costura>>,
    body: Query<Entity, With<CarBody>>,
    existing: Query<Entity, With<PlayerHeadlight>>,
) {
    let want = co.is_some();
    if !want {
        for e in &existing {
            commands.entity(e).despawn();
        }
        return;
    }
    if !existing.is_empty() {
        return;
    }
    let Ok(body) = body.single() else { return };
    commands.entity(body).with_children(|c| {
        for sx in [-0.66f32, 0.66] {
            c.spawn((
                PlayerHeadlight,
                SpotLight {
                    intensity: 55_000.0,
                    range: 160.0,
                    outer_angle: 0.46,
                    inner_angle: 0.20,
                    color: Color::srgb(1.0, 0.96, 0.88),
                    shadow_maps_enabled: false,
                    ..default()
                },
                Transform::from_xyz(sx, 0.64, 2.25).looking_at(Vec3::new(sx * 0.35, 0.08, 42.0), Vec3::Y),
            ));
        }
    });
}

/// Live exhaust sparks, crash destruction debris/sparks/smoke and visual body crumple deformation.
#[allow(clippy::too_many_arguments)]
pub fn update_fx(
    mut commands: Commands,
    time: Res<Time>,
    car: Res<CarState>,
    drive: Option<Res<Drive>>,
    flash: Res<crate::engine_audio::ExhaustFlash>,
    mut co: ResMut<Costura>,
    assets: Option<Res<TrafficAssets>>,
    mut particles: Query<(Entity, &mut Transform, &mut FxParticle), Without<ModelRoot>>,
    mut model_root: Query<&mut Transform, (With<ModelRoot>, Without<FxParticle>)>,
    mut lights: Query<&mut SpotLight, With<PlayerHeadlight>>,
    mut base_offset: Local<Option<Vec3>>,
    mut smoke_cd: Local<f32>,
    mut spark_cd: Local<f32>,
) {
    let dt = time.delta_secs().min(0.05);
    let Some(assets) = assets else { return };

    // 1. Progressive visual car body deformation when crashed (resets instantly on repair / R!)
    if let Ok(mut mt) = model_root.single_mut() {
        let base = *base_offset.get_or_insert(mt.translation);
        let dmg = co.damage.clamp(0.0, 1.0);
        if dmg > 0.02 {
            // Crumple front/length, drop nose slightly and introduce an asymmetric wrecked twist
            mt.scale = Vec3::new(1.0 + dmg * 0.045, 1.0 - dmg * 0.075, 1.0 - dmg * 0.14);
            mt.rotation = Quat::from_euler(EulerRot::YXZ, dmg * 0.045, -dmg * 0.055, dmg * 0.085);
            mt.translation = base + Vec3::new(0.0, -dmg * 0.05, dmg * 0.08);
        } else {
            mt.scale = Vec3::ONE;
            mt.rotation = Quat::IDENTITY;
            mt.translation = base;
        }
    }

    // Flicker one headlight when heavily damaged
    let flicker_on = (time.elapsed_secs() * 23.0).sin() > -0.2;
    for (idx, mut l) in lights.iter_mut().enumerate() {
        l.intensity = if co.damage > 0.75 && idx == 0 {
            0.0
        } else if co.damage > 0.40 && idx == 0 && !flicker_on {
            6_000.0
        } else {
            55_000.0
        };
    }

    // 2. Crash destruction burst: flying metallic debris shards + blazing orange sparks!
    if let Some(hit_pos) = co.pending_crash_burst.take() {
        let fwd = car.rotation * Vec3::Z;
        for k in 0..26 {
            let is_debris = k < 10;
            let a = co.rng.range(0.0, std::f32::consts::TAU);
            let spd = if is_debris { co.rng.range(8.0, 22.0) } else { co.rng.range(12.0, 32.0) };
            let up = if is_debris { co.rng.range(4.0, 11.0) } else { co.rng.range(2.5, 10.0) };
            let dir = Vec3::new(a.cos() * spd, up, a.sin() * spd) + fwd * (car.speed_ms * 0.45);
            let scale = if is_debris {
                Vec3::new(co.rng.range(0.5, 1.4), co.rng.range(0.5, 1.2), co.rng.range(0.5, 1.5))
            } else {
                Vec3::new(1.0, 1.0, co.rng.range(1.2, 2.6))
            };
            commands.spawn((
                HighwayWorld,
                Mesh3d(if is_debris { assets.debris_mesh.clone() } else { assets.spark_mesh.clone() }),
                MeshMaterial3d(if is_debris { assets.debris_mat.clone() } else { assets.spark_mat.clone() }),
                Transform::from_translation(hit_pos + Vec3::Y * 0.55).with_scale(scale),
                NotShadowCaster,
                FxParticle {
                    vel: dir,
                    ang: Vec3::new(co.rng.range(-12.0, 12.0), co.rng.range(-12.0, 12.0), co.rng.range(-12.0, 12.0)),
                    age: 0.0,
                    life: if is_debris { co.rng.range(1.2, 2.4) } else { co.rng.range(0.45, 0.95) },
                    gravity: 16.0,
                    grow: 0.0,
                    base_scale: scale,
                },
            ));
        }
    }

    // 3. Exhaust sparks bursting behind the tailpipes during boost / flames / redline!
    *spark_cd = (*spark_cd - dt).max(0.0);
    let hot_exhaust = flash.0 > 0.12
        || drive.as_deref().is_some_and(|d| (d.frame.boost && d.frame.throttle > 0.65) || (d.frame.throttle > 0.9 && car.speed_ms > 52.0));
    if hot_exhaust && *spark_cd <= 0.0 {
        *spark_cd = if flash.0 > 0.25 { 0.018 } else { 0.045 };
        let fwd = car.rotation * Vec3::Z;
        let right = car.rotation * Vec3::NEG_X;
        let side = if co.rng.f() > 0.5 { 0.42 } else { -0.42 };
        let origin = car.position - fwd * 2.45 + right * side + Vec3::Y * 0.34;
        let vel = -fwd * co.rng.range(10.0, 22.0) + right * co.rng.range(-2.6, 2.6) + Vec3::Y * co.rng.range(0.5, 2.8) + fwd * (car.speed_ms * 0.35);
        let scale = Vec3::new(0.85, 0.85, co.rng.range(1.2, 2.2));
        commands.spawn((
            HighwayWorld,
            Mesh3d(assets.spark_mesh.clone()),
            MeshMaterial3d(assets.spark_mat.clone()),
            Transform::from_translation(origin).looking_to(vel.normalize_or(fwd), Vec3::Y).with_scale(scale),
            NotShadowCaster,
            FxParticle { vel, ang: Vec3::ZERO, age: 0.0, life: 0.34, gravity: 7.5, grow: 0.0, base_scale: scale },
        ));
    }

    // 4. Subtle rising engine-bay smoke wisps when heavily damaged (kept compact so camera stays clear!)
    *smoke_cd = (*smoke_cd - dt).max(0.0);
    if co.damage > 0.42 && *smoke_cd <= 0.0 {
        *smoke_cd = (0.16 - co.damage * 0.06).max(0.08);
        let fwd = car.rotation * Vec3::Z;
        let right = car.rotation * Vec3::NEG_X;
        let hood = car.position + fwd * 1.55 + right * co.rng.range(-0.35, 0.35) + Vec3::Y * 0.92;
        let scale = Vec3::splat(0.35 + co.damage * 0.25);
        commands.spawn((
            HighwayWorld,
            Mesh3d(assets.smoke_mesh.clone()),
            MeshMaterial3d(assets.smoke_mat.clone()),
            Transform::from_translation(hood).with_scale(scale),
            NotShadowCaster,
            FxParticle {
                vel: Vec3::new(co.rng.range(-0.9, 0.9), 2.2 + co.damage * 1.2, co.rng.range(-0.9, 0.9)) + fwd * (car.speed_ms * 0.65),
                ang: Vec3::ZERO,
                age: 0.0,
                life: 0.55,
                gravity: -1.4,
                grow: 0.85,
                base_scale: scale,
            },
        ));
    }

    // 5. Step all active FX particles
    for (e, mut tr, mut p) in &mut particles {
        p.age += dt;
        if p.age >= p.life {
            commands.entity(e).despawn();
            continue;
        }
        p.vel.y -= p.gravity * dt;
        tr.translation += p.vel * dt;
        if tr.translation.y < 0.06 && p.vel.y < 0.0 {
            tr.translation.y = 0.06;
            p.vel.y = -p.vel.y * 0.42;
            p.vel.x *= 0.72;
            p.vel.z *= 0.72;
        }
        if p.ang != Vec3::ZERO {
            tr.rotate_x(p.ang.x * dt);
            tr.rotate_y(p.ang.y * dt);
            tr.rotate_z(p.ang.z * dt);
        }
        let u = p.age / p.life;
        if p.grow > 0.0 {
            tr.scale = p.base_scale * (1.0 + u * p.grow) * (1.0 - u * 0.45);
        } else {
            tr.scale = p.base_scale * (1.0 - u * 0.75).max(0.05);
        }
    }
}
