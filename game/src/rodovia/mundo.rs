//! Procedural elevated highway ("Anel Expresso") and traffic meshes/lights for the Rodovia / Costura mode.
//! Built into a handful of batched meshes for high FPS on any GPU, with dynamic day/night lighting and player headlights.

use crate::lc_track::Circuit;
use crate::rodovia::{Car, Costura, Kind, Lane};
use crate::scenery::{asphalt_texture, hash, make_texture, MeshBuilder};
use crate::CarBody;
use bevy::light::NotShadowCaster;
use bevy::prelude::*;

#[derive(Component)]
pub struct HighwayWorld;

#[derive(Component)]
pub struct TrafficCar;

#[derive(Component)]
pub struct StreetLampBulb;

#[derive(Component)]
pub struct PlayerHeadlight;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum Lamp {
    Brake,
    Left,
    Right,
    Head,
}

#[derive(Resource)]
pub struct TrafficAssets {
    bodies: [Handle<Mesh>; 4],
    cabins: [Handle<Mesh>; 4],
    wheel: Handle<Mesh>,
    lamp_brake: Handle<Mesh>,
    lamp_blink: Handle<Mesh>,
    lamp_head: Handle<Mesh>,
    paints: [Handle<StandardMaterial>; 8],
    glass: Handle<StandardMaterial>,
    tyre: Handle<StandardMaterial>,
    cargo: Handle<StandardMaterial>,
    brake_mat: Handle<StandardMaterial>,
    blink_mat: Handle<StandardMaterial>,
    head_mat: Handle<StandardMaterial>,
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

/// Build a smooth lofted 3D vehicle body mesh along longitudinal stations `(z, half_w, y_bot, y_top, tumble)` so
/// highway traffic looks like real curved cars instead of flat boxes while keeping draw calls tiny.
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
    // End caps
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
    // Guarantee mathematically positive signed volume (outward CCW winding) so no traffic car is inside-out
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

fn make_assets(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) -> TrafficAssets {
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
    let lamp_brake = meshes.add(Cuboid::new(0.34, 0.14, 0.08));
    let lamp_blink = meshes.add(Cuboid::new(0.16, 0.12, 0.08));
    let lamp_head = meshes.add(Cuboid::new(0.32, 0.14, 0.08));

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
        base_color: Color::srgb(0.06, 0.09, 0.13),
        metallic: 0.1,
        perceptual_roughness: 0.12,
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
    let brake_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.12, 0.10),
        emissive: LinearRgba::rgb(8.0, 0.4, 0.25),
        unlit: true,
        ..default()
    });
    let blink_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.65, 0.05),
        emissive: LinearRgba::rgb(6.5, 3.2, 0.15),
        unlit: true,
        ..default()
    });
    let head_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.96, 0.86),
        emissive: LinearRgba::rgb(9.0, 8.2, 6.2),
        unlit: true,
        ..default()
    });

    TrafficAssets { bodies, cabins, wheel, lamp_brake, lamp_blink, lamp_head, paints, glass, tyre, cargo, brake_mat, blink_mat, head_mat }
}

fn kind_index(k: Kind) -> usize {
    match k {
        Kind::Sedan => 0,
        Kind::Hatch => 1,
        Kind::Van => 2,
        Kind::Truck => 3,
    }
}

/// Spawn one kinematic traffic car with body, cabin, wheels and brake/blinker/headlamp children.
pub fn spawn_car(commands: &mut Commands, assets: &TrafficAssets, car: &Car) -> Entity {
    let ki = kind_index(car.kind);
    let d = car.kind.dims();
    let paint = assets.paints[car.colour % assets.paints.len()].clone();
    let body_mat = if car.kind == Kind::Truck { assets.cargo.clone() } else { paint.clone() };
    let (body_y, body_z, cabin_pos, cabin_mat) = match car.kind {
        Kind::Sedan => (0.0, 0.0, Vec3::new(0.0, 0.80, -0.05), assets.glass.clone()),
        Kind::Hatch => (0.0, 0.0, Vec3::new(0.0, 0.80, -0.06), assets.glass.clone()),
        Kind::Van => (0.0, 0.0, Vec3::new(0.0, 1.32, d.z * 0.34), assets.glass.clone()),
        Kind::Truck => (0.0, -d.z * 0.02, Vec3::new(0.0, 1.05, d.z * 0.38), paint),
    };
    let wheel_rot = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
    let half_w = d.x * 0.46;
    let half_l = d.z * 0.32;
    let lamp_y = (body_y * 0.85_f32).max(0.62);

    commands
        .spawn((
            TrafficCar,
            Transform::from_translation(car.pos).with_rotation(Quat::from_rotation_y(car.yaw)),
            Visibility::default(),
        ))
        .with_children(|c| {
            c.spawn((Mesh3d(assets.bodies[ki].clone()), MeshMaterial3d(body_mat), Transform::from_xyz(0.0, body_y, body_z)));
            c.spawn((Mesh3d(assets.cabins[ki].clone()), MeshMaterial3d(cabin_mat), Transform::from_translation(cabin_pos)));
            for &(sx, sz) in &[(-1.0f32, 1.0f32), (1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
                c.spawn((
                    Mesh3d(assets.wheel.clone()),
                    MeshMaterial3d(assets.tyre.clone()),
                    Transform::from_xyz(sx * half_w, 0.34, sz * half_l).with_rotation(wheel_rot),
                    NotShadowCaster,
                ));
            }
            // Rear brake lamps
            for sx in [-1.0f32, 1.0] {
                c.spawn((
                    Lamp::Brake,
                    Mesh3d(assets.lamp_brake.clone()),
                    MeshMaterial3d(assets.brake_mat.clone()),
                    Transform::from_xyz(sx * d.x * 0.34, lamp_y, -d.z * 0.50 - 0.02),
                    Visibility::Hidden,
                    NotShadowCaster,
                ));
            }
            // Turn indicators (rear + front)
            for (sx, side) in [(-1.0f32, Lamp::Right), (1.0, Lamp::Left)] {
                for sz in [-1.0f32, 1.0] {
                    c.spawn((
                        side,
                        Mesh3d(assets.lamp_blink.clone()),
                        MeshMaterial3d(assets.blink_mat.clone()),
                        Transform::from_xyz(sx * d.x * 0.41, lamp_y, sz * (d.z * 0.50 + 0.02)),
                        Visibility::Hidden,
                        NotShadowCaster,
                    ));
                }
            }
            // Front headlights (shown at night)
            for sx in [-1.0f32, 1.0] {
                c.spawn((
                    Lamp::Head,
                    Mesh3d(assets.lamp_head.clone()),
                    MeshMaterial3d(assets.head_mat.clone()),
                    Transform::from_xyz(sx * d.x * 0.34, lamp_y, d.z * 0.50 + 0.02),
                    Visibility::Hidden,
                    NotShadowCaster,
                ));
            }
        })
        .id()
}

/// Tiling asphalt texture with subtle dashed lane dividers baked into vertex colour strips instead of expensive alpha.
/// Push a CCW-wound quad whose front face points along `n`.
fn push_quad(b: &mut MeshBuilder, p0: Vec3, p1: Vec3, p2: Vec3, p3: Vec3, n: Vec3, uv0: Vec2, uv1: Vec2, uv2: Vec2, uv3: Vec2, col: [f32; 4]) {
    let base = b.positions.len() as u32;
    b.vertex(p0, n, uv0, col);
    b.vertex(p1, n, uv1, col);
    b.vertex(p2, n, uv2, col);
    b.vertex(p3, n, uv3, col);
    // Check geometric winding against requested normal so strips/walls are never back-face culled
    let gn = (p1 - p0).cross(p2 - p0);
    if gn.dot(n) >= 0.0 {
        b.indices.extend_from_slice(&[base, base + 1, base + 2, base + 1, base + 3, base + 2]);
    } else {
        b.indices.extend_from_slice(&[base, base + 2, base + 1, base + 1, base + 2, base + 3]);
    }
}

/// Build a ribbon along the circuit between lateral offsets `[a, b]` at height offset `y_off`.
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

/// Build a vertical wall / Jersey barrier along offset `lat` from `y0` to `y1`.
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
        // Left face
        push_quad(&mut mb, ci - ri * h + Vec3::Y * y0, ci - ri * h + Vec3::Y * y1, cj - rj * h + Vec3::Y * y0, cj - rj * h + Vec3::Y * y1, -ri, Vec2::new(0.0, v0), Vec2::new(1.0, v0), Vec2::new(0.0, v1), Vec2::new(1.0, v1), col);
        // Right face
        push_quad(&mut mb, ci + ri * h + Vec3::Y * y1, ci + ri * h + Vec3::Y * y0, cj + rj * h + Vec3::Y * y1, cj + rj * h + Vec3::Y * y0, ri, Vec2::new(0.0, v0), Vec2::new(1.0, v0), Vec2::new(0.0, v1), Vec2::new(1.0, v1), col);
        // Top cap
        push_quad(&mut mb, ci - ri * h + Vec3::Y * y1, ci + ri * h + Vec3::Y * y1, cj - rj * h + Vec3::Y * y1, cj + rj * h + Vec3::Y * y1, Vec3::Y, Vec2::new(0.0, v0), Vec2::new(1.0, v0), Vec2::new(0.0, v1), Vec2::new(1.0, v1), col);
        i += step;
    }
    mb.build()
}

/// Build dashed lane markings in one batched mesh.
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
    let white = [0.95, 0.96, 0.98, 1.0];
    let n = c.samples.len();
    for i in 0..n {
        if i % 5 >= 2 {
            continue;
        }
        let j = (i + 1) % n;
        for &lat in &lines {
            let p0 = c.point(i, lat - 0.10) + Vec3::Y * 0.04;
            let p1 = c.point(i, lat + 0.10) + Vec3::Y * 0.04;
            let p2 = c.point(j, lat - 0.10) + Vec3::Y * 0.04;
            let p3 = c.point(j, lat + 0.10) + Vec3::Y * 0.04;
            push_quad(&mut mb, p0, p1, p2, p3, Vec3::Y, Vec2::ZERO, Vec2::X, Vec2::Y, Vec2::ONE, white);
        }
    }
    mb.build()
}

/// Spawn the highway world and insert `TrafficAssets` whenever Costura mode runs.
#[allow(clippy::too_many_arguments)]
pub fn spawn(
    mut commands: Commands,
    co: Option<Res<Costura>>,
    circuit: Res<Circuit>,
    settings: Res<crate::menu::Settings>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let Some(co) = co else { return };
    commands.insert_resource(make_assets(&mut meshes, &mut materials));

    // Only build procedural highway geometry when the track has no GLB model.
    if crate::paths::find_track_model_source(&settings.track).is_some() {
        return;
    }

    let asphalt = images.add(asphalt_texture());
    let road_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.28, 0.29, 0.31),
        base_color_texture: Some(asphalt),
        perceptual_roughness: 0.78,
        ..default()
    });
    let deck_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.42, 0.43, 0.45),
        perceptual_roughness: 0.9,
        ..default()
    });
    let wall_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.62, 0.63, 0.66),
        perceptual_roughness: 0.85,
        ..default()
    });
    let line_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.95, 0.95, 0.92),
        unlit: false,
        perceptual_roughness: 0.6,
        ..default()
    });
    let yellow_line = materials.add(StandardMaterial {
        base_color: Color::srgb(0.95, 0.72, 0.12),
        perceptual_roughness: 0.6,
        ..default()
    });
    let ground_img = images.add(make_texture(128, |x, y| {
        let n = hash(x, y, 41);
        let v = 0.08 + 0.05 * n;
        [(v * 0.9 * 255.0) as u8, (v * 0.98 * 255.0) as u8, (v * 0.85 * 255.0) as u8, 255]
    }));
    let ground_mat = materials.add(StandardMaterial {
        base_color_texture: Some(ground_img),
        base_color: Color::srgb(0.55, 0.58, 0.52),
        perceptual_roughness: 0.95,
        ..default()
    });
    let pillar_mat = materials.add(StandardMaterial { base_color: Color::srgb(0.46, 0.47, 0.49), perceptual_roughness: 0.92, ..default() });
    let pole_mat = materials.add(StandardMaterial { base_color: Color::srgb(0.32, 0.34, 0.38), metallic: 0.5, perceptual_roughness: 0.45, ..default() });
    let bulb_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.92, 0.72),
        emissive: LinearRgba::rgb(6.0, 4.8, 2.8),
        unlit: true,
        ..default()
    });
    let gantry_mat = materials.add(StandardMaterial { base_color: Color::srgb(0.08, 0.42, 0.24), perceptual_roughness: 0.55, ..default() });
    let skyline_mat = materials.add(StandardMaterial { base_color: Color::srgb(0.16, 0.19, 0.25), perceptual_roughness: 0.9, ..default() });

    let lw = co.lane_width;
    let main_min = co.lanes.iter().filter(|l| l.dir > 0.0).map(|l| l.offset).fold(f32::INFINITY, f32::min) - lw * 0.5 - 0.8;
    let main_max = co.lanes.iter().filter(|l| l.dir > 0.0).map(|l| l.offset).fold(f32::NEG_INFINITY, f32::max) + lw * 0.5 + 0.8;
    let on_min = co.lanes.iter().filter(|l| l.dir < 0.0).map(|l| l.offset).fold(f32::INFINITY, f32::min) - lw * 0.5 - 0.8;
    let on_max = co.lanes.iter().filter(|l| l.dir < 0.0).map(|l| l.offset).fold(f32::NEG_INFINITY, f32::max) + lw * 0.5 + 0.8;
    let has_oncoming = on_min.is_finite() && on_max.is_finite();
    let deck_min = if has_oncoming { on_min.min(main_min) } else { main_min } - 0.8;
    let deck_max = main_max + 0.8;

    // Road surfaces + underside slab + walls + solid edge lines + dashed lane lines
    let step = 4;
    commands.spawn((HighwayWorld, Mesh3d(meshes.add(build_strip(&circuit, main_min, main_max, 0.0, step, [1.0; 4], 4.0))), MeshMaterial3d(road_mat.clone())));
    if has_oncoming {
        commands.spawn((HighwayWorld, Mesh3d(meshes.add(build_strip(&circuit, on_min, on_max, 0.0, step, [0.95, 0.95, 0.98, 1.0], 3.0))), MeshMaterial3d(road_mat)));
        commands.spawn((HighwayWorld, Mesh3d(meshes.add(build_strip(&circuit, on_max + 0.1, main_min - 0.1, -0.05, step, [0.55, 0.56, 0.58, 1.0], 1.0))), MeshMaterial3d(deck_mat.clone())));
        commands.spawn((HighwayWorld, Mesh3d(meshes.add(build_wall(&circuit, on_min - 0.4, -0.6, 1.15, 0.55, step, [1.0; 4]))), MeshMaterial3d(wall_mat.clone())));
    }
    commands.spawn((HighwayWorld, Mesh3d(meshes.add(build_strip(&circuit, deck_min, deck_max, -0.65, step * 2, [0.85, 0.86, 0.88, 1.0], 2.0))), MeshMaterial3d(deck_mat), NotShadowCaster));
    commands.spawn((HighwayWorld, Mesh3d(meshes.add(build_wall(&circuit, main_min - 0.4, -0.6, 1.15, 0.55, step, [1.0; 4]))), MeshMaterial3d(wall_mat.clone())));
    commands.spawn((HighwayWorld, Mesh3d(meshes.add(build_wall(&circuit, main_max + 0.4, -0.6, 1.15, 0.55, step, [1.0; 4]))), MeshMaterial3d(wall_mat)));

    // Solid edge lines (yellow on left fast edge, white on right shoulder)
    commands.spawn((HighwayWorld, Mesh3d(meshes.add(build_strip(&circuit, main_min + 0.55, main_min + 0.72, 0.025, step, [1.0; 4], 1.0))), MeshMaterial3d(yellow_line), NotShadowCaster));
    commands.spawn((HighwayWorld, Mesh3d(meshes.add(build_strip(&circuit, main_max - 0.72, main_max - 0.55, 0.025, step, [1.0; 4], 1.0))), MeshMaterial3d(line_mat.clone()), NotShadowCaster));
    commands.spawn((HighwayWorld, Mesh3d(meshes.add(build_lane_dashes(&circuit, &co.lanes, lw))), MeshMaterial3d(line_mat), NotShadowCaster));

    // Distant flat ground beneath the viaduct (below the lowest elevation of the road)
    commands.spawn((
        HighwayWorld,
        Mesh3d(meshes.add(Plane3d::default().mesh().size(16_000.0, 16_000.0))),
        MeshMaterial3d(ground_mat),
        Transform::from_xyz(2000.0, 0.0, -1000.0),
        NotShadowCaster,
    ));

    // Viaduct pillars, light poles, overhead signs and distant skyline blocks (shared meshes!)
    let pillar_mesh = meshes.add(Cuboid::new(2.2, 18.0, 2.2));
    let pole_mesh = meshes.add(Cuboid::new(0.24, 9.5, 0.24));
    let arm_mesh = meshes.add(Cuboid::new(5.6, 0.16, 0.16));
    let bulb_mesh = meshes.add(Cuboid::new(1.1, 0.14, 0.36));
    let gantry_mesh = meshes.add(Cuboid::new(main_max - main_min, 2.4, 0.35));
    let gantry_leg = meshes.add(Cuboid::new(0.45, 7.6, 0.45));
    let block_mesh = meshes.add(Cuboid::new(1.0, 1.0, 1.0));

    let median_lat = if has_oncoming { (on_max + main_min) * 0.5 } else { main_min - 0.6 };
    let n = circuit.samples.len();
    for i in (0..n).step_by(14) {
        let s = circuit.samples[i].s;
        let f = circuit.forward(i);
        let yaw = f.x.atan2(f.z);
        let rot = Quat::from_rotation_y(yaw);
        let mid = circuit.point(i, (deck_min + deck_max) * 0.5);
        commands.spawn((HighwayWorld, Mesh3d(pillar_mesh.clone()), MeshMaterial3d(pillar_mat.clone()), Transform::from_xyz(mid.x, mid.y - 10.0, mid.z).with_rotation(rot), NotShadowCaster));

        // Street lamp pole in the median
        let mp = circuit.point(i, median_lat);
        commands.spawn((HighwayWorld, Mesh3d(pole_mesh.clone()), MeshMaterial3d(pole_mat.clone()), Transform::from_xyz(mp.x, mp.y + 4.75, mp.z).with_rotation(rot), NotShadowCaster));
        commands.spawn((HighwayWorld, Mesh3d(arm_mesh.clone()), MeshMaterial3d(pole_mat.clone()), Transform::from_xyz(mp.x, mp.y + 9.4, mp.z).with_rotation(rot), NotShadowCaster));
        for sx in [-2.3f32, 2.3] {
            let offset = rot * Vec3::new(sx, 9.25, 0.0);
            commands.spawn((
                HighwayWorld,
                StreetLampBulb,
                Mesh3d(bulb_mesh.clone()),
                MeshMaterial3d(bulb_mat.clone()),
                Transform::from_translation(mp + offset).with_rotation(rot),
                NotShadowCaster,
            ));
        }

        // Overhead green highway sign gantry every ~600 m
        if i % 112 == 0 {
            let cp = circuit.point(i, (main_min + main_max) * 0.5);
            let lp = circuit.point(i, main_min - 0.5);
            let rp = circuit.point(i, main_max + 0.5);
            commands.spawn((HighwayWorld, Mesh3d(gantry_leg.clone()), MeshMaterial3d(pole_mat.clone()), Transform::from_xyz(lp.x, lp.y + 3.8, lp.z).with_rotation(rot), NotShadowCaster));
            commands.spawn((HighwayWorld, Mesh3d(gantry_leg.clone()), MeshMaterial3d(pole_mat.clone()), Transform::from_xyz(rp.x, rp.y + 3.8, rp.z).with_rotation(rot), NotShadowCaster));
            commands.spawn((HighwayWorld, Mesh3d(gantry_mesh.clone()), MeshMaterial3d(gantry_mat.clone()), Transform::from_xyz(cp.x, cp.y + 7.2, cp.z).with_rotation(rot), NotShadowCaster));
        }

        // Sparse distant city blocks for parallax and speed reference
        if i % 28 == 0 && s > 60.0 {
            let side = if (i / 28) % 2 == 0 { 1.0 } else { -1.0 };
            let dist = 90.0 + hash(i as u32, 3, 19) * 180.0;
            let h = 24.0 + hash(i as u32, 9, 27) * 95.0;
            let w = 18.0 + hash(i as u32, 5, 13) * 26.0;
            let bp = circuit.point(i, side * dist);
            commands.spawn((
                HighwayWorld,
                Mesh3d(block_mesh.clone()),
                MeshMaterial3d(skyline_mat.clone()),
                Transform::from_xyz(bp.x, h * 0.5, bp.z).with_scale(Vec3::new(w, h, w)).with_rotation(rot),
                NotShadowCaster,
            ));
        }
    }
}

/// Tracks whether night lighting has already been applied for the current session.
#[derive(Resource, Default)]
pub struct NightApplied(pub Option<bool>);

/// Apply night-time mood when `co.night` is enabled in Rodovia mode.
pub fn night(
    mut commands: Commands,
    co: Option<Res<Costura>>,
    mut clear: ResMut<ClearColor>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut sun: Query<&mut DirectionalLight, With<crate::Sun>>,
    mut fog: Query<&mut DistanceFog, With<crate::MainCamera>>,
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
    if co.night {
        let sky = Color::srgb(0.025, 0.032, 0.068);
        clear.0 = sky;
        ambient.color = Color::srgb(0.32, 0.42, 0.68);
        ambient.brightness = 280.0;
        for mut l in &mut sun {
            l.color = Color::srgb(0.45, 0.56, 0.85);
            l.illuminance = 1_800.0;
        }
        for mut f in &mut fog {
            f.color = sky;
        }
    }
}

/// Attach twin headlights to the player car during night Costura runs.
pub fn headlights(
    mut commands: Commands,
    co: Option<Res<Costura>>,
    body: Query<Entity, With<CarBody>>,
    existing: Query<Entity, With<PlayerHeadlight>>,
) {
    let want = co.is_some_and(|c| c.night);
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
        for sx in [-0.62f32, 0.62] {
            c.spawn((
                PlayerHeadlight,
                SpotLight {
                    intensity: 45_000.0,
                    range: 140.0,
                    outer_angle: 0.42,
                    inner_angle: 0.18,
                    color: Color::srgb(1.0, 0.96, 0.88),
                    shadow_maps_enabled: false,
                    ..default()
                },
                Transform::from_xyz(sx, 0.62, 2.25).looking_at(Vec3::new(sx * 0.4, 0.1, 40.0), Vec3::Y),
            ));
        }
    });
}
