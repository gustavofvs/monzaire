//! Detailed procedural 3D cars for every built-in class (used both on track and on the showroom turntable whenever
//! a user-imported `car.glb` is not present):
//!  - `m3-g80`: BMW M3 Competition Sedan (G80) with power-dome hood, twin kidney grilles, carbon roof, quad exhaust
//!              with live pop/backfire flames, LED DRLs & tail lights, forged staggered wheels and brake callipers
//!  - `lmh-499`: Le Mans Hypercar closed-cockpit prototype with sculpted fenders, dorsal fin and wide wing
//!  - `sr3-xxr`: Open-cockpit club prototype with roll hoop, front splitter and swan-neck rear wing
//!  - `lc26`: 2026 F1 single-seater with halo, sidepods, floor and active front/rear wings

use crate::tyre_visual;
use bevy::prelude::*;

/// A team's colours. Original schemes only: no real sponsor logos or marks
#[derive(Resource, Clone, Debug)]
pub struct Livery {
    pub name: &'static str,
    pub primary: Color,
    pub secondary: Color,
    pub accent: Color,
}

impl Livery {
    pub fn navy_bull() -> Self {
        Self {
            name: "Navy Bull Racing",
            primary: Color::srgb(0.03, 0.06, 0.2),
            secondary: Color::srgb(0.82, 0.04, 0.1),
            accent: Color::srgb(1.0, 0.78, 0.0),
        }
    }
    #[allow(dead_code)]
    pub fn all() -> Vec<Self> {
        vec![
            Self::navy_bull(),
            Self { name: "Rosso Veloce", primary: Color::srgb(0.75, 0.02, 0.04), secondary: Color::srgb(0.95, 0.95, 0.95), accent: Color::srgb(1.0, 0.85, 0.1) },
            Self { name: "Silver Arrow GP", primary: Color::srgb(0.6, 0.62, 0.65), secondary: Color::srgb(0.02, 0.02, 0.02), accent: Color::srgb(0.0, 0.85, 0.75) },
            Self { name: "Papaya Works", primary: Color::srgb(1.0, 0.5, 0.0), secondary: Color::srgb(0.05, 0.1, 0.3), accent: Color::srgb(0.2, 0.7, 1.0) },
            Self { name: "Verde Corsa", primary: Color::srgb(0.0, 0.33, 0.25), secondary: Color::srgb(0.75, 0.95, 0.2), accent: Color::srgb(0.95, 0.95, 0.95) },
        ]
    }
}

/// The car body's root; follows the physics body
#[derive(Component)]
pub struct CarBody;

/// One of the four wheels (FL, FR, RL, RR): its carrier, steered and cambered but not spinning
#[derive(Component)]
pub struct CarWheel(pub usize);

/// The spinning part of wheel `i` (rim, hub, spokes), under its carrier
#[derive(Component)]
pub struct WheelSpin(pub usize);

/// Exhaust flame cone flashed whenever `engine_audio::ExhaustFlash` pulses.
#[derive(Component)]
pub struct ExhaustFlame;

fn paint(materials: &mut Assets<StandardMaterial>, c: Color) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial {
        base_color: c,
        metallic: 0.35,
        perceptual_roughness: 0.26,
        clearcoat: 1.0,
        clearcoat_perceptual_roughness: 0.06,
        ..default()
    })
}

fn spawn_box(c: &mut ChildSpawnerCommands, meshes: &mut Assets<Mesh>, size: Vec3, at: Vec3, mat: &Handle<StandardMaterial>, rot: Quat) {
    c.spawn((Mesh3d(meshes.add(Cuboid::from_size(size))), MeshMaterial3d(mat.clone()), Transform::from_translation(at).with_rotation(rot)));
}

fn spawn_wheel_visual(
    c: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    r: f32,
    w: f32,
    pos: Vec3,
    rim_mat: &Handle<StandardMaterial>,
    tyre_mat: &Handle<StandardMaterial>,
    calliper_mat: &Handle<StandardMaterial>,
) {
    let lay = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
    c.spawn((Transform::from_translation(pos), Visibility::default())).with_children(|wc| {
        wc.spawn((Mesh3d(meshes.add(Cylinder::new(r, w))), MeshMaterial3d(tyre_mat.clone()), Transform::from_rotation(lay)));
        wc.spawn((Mesh3d(meshes.add(Cylinder::new(r * 0.72, w + 0.01))), MeshMaterial3d(rim_mat.clone()), Transform::from_rotation(lay)));
        for k in 0..5 {
            let a = k as f32 * std::f32::consts::TAU / 5.0;
            wc.spawn((
                Mesh3d(meshes.add(Cuboid::new(w + 0.025, r * 0.09, r * 1.32))),
                MeshMaterial3d(rim_mat.clone()),
                Transform::from_rotation(Quat::from_rotation_x(a)),
            ));
        }
        wc.spawn((
            Mesh3d(meshes.add(Cuboid::new(w * 0.5, r * 0.42, r * 0.24))),
            MeshMaterial3d(calliper_mat.clone()),
            Transform::from_xyz(0.0, r * 0.08, -r * 0.34),
        ));
    });
}

fn build_body_geometry(
    c: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    car_id: &str,
    livery: &Livery,
    y_offset: f32,
) {
    let carbon = materials.add(StandardMaterial { base_color: Color::srgb(0.035, 0.038, 0.045), metallic: 0.15, perceptual_roughness: 0.32, clearcoat: 0.7, ..default() });
    let black = materials.add(StandardMaterial { base_color: Color::srgb(0.015, 0.016, 0.02), perceptual_roughness: 0.65, ..default() });
    let glass = materials.add(StandardMaterial { base_color: Color::srgb(0.05, 0.08, 0.12), metallic: 0.15, perceptual_roughness: 0.10, clearcoat: 1.0, ..default() });
    let metal = materials.add(StandardMaterial { base_color: Color::srgb(0.72, 0.74, 0.78), metallic: 0.92, perceptual_roughness: 0.20, ..default() });
    let drl = materials.add(StandardMaterial { base_color: Color::srgb(0.95, 0.98, 1.0), emissive: LinearRgba::rgb(9.0, 9.5, 11.0), unlit: true, ..default() });
    let tail = materials.add(StandardMaterial { base_color: Color::srgb(1.0, 0.08, 0.08), emissive: LinearRgba::rgb(9.0, 0.35, 0.2), unlit: true, ..default() });
    let flame_mat = materials.add(StandardMaterial { base_color: Color::srgb(0.35, 0.72, 1.0), emissive: LinearRgba::rgb(6.0, 12.0, 26.0), unlit: true, ..default() });
    let id = Quat::IDENTITY;

    let lift = |x: f32, y: f32, z: f32| Vec3::new(x, y + y_offset, z);

    match car_id {
        "m3-g80" => {
            // Iconic Isle of Man Green / metallic dark racing green finish
            let body_paint = paint(materials, Color::srgb(0.02, 0.32, 0.21));
            let stripe_red = paint(materials, Color::srgb(0.84, 0.06, 0.10));
            let cal_gold = paint(materials, Color::srgb(0.92, 0.68, 0.10));
            let _ = cal_gold;

            // Lower sills & floor
            spawn_box(c, meshes, Vec3::new(1.86, 0.08, 4.42), lift(0.0, 0.18, 0.0), &carbon, id);
            // Main sculpted sedan lower body (4.79 m long, 1.90 m wide)
            spawn_box(c, meshes, Vec3::new(1.82, 0.56, 4.62), lift(0.0, 0.50, 0.0), &body_paint, id);
            // Flared M fenders front & rear (clear above staggered 18"/19" wheels)
            for s in [-1.0f32, 1.0] {
                spawn_box(c, meshes, Vec3::new(0.24, 0.48, 1.08), lift(s * 0.87, 0.54, 1.42), &body_paint, id);
                spawn_box(c, meshes, Vec3::new(0.26, 0.50, 1.16), lift(s * 0.88, 0.56, -1.42), &body_paint, id);
                // Side mirror M caps
                spawn_box(c, meshes, Vec3::new(0.24, 0.11, 0.14), lift(s * 0.96, 0.94, 0.62), &carbon, id);
                // Side rocker skirts
                spawn_box(c, meshes, Vec3::new(0.10, 0.06, 2.02), lift(s * 0.91, 0.19, 0.0), &carbon, id);
            }
            // Long hood with raised M power dome
            spawn_box(c, meshes, Vec3::new(1.56, 0.12, 1.48), lift(0.0, 0.81, 1.48), &body_paint, Quat::from_rotation_x(0.06));
            spawn_box(c, meshes, Vec3::new(0.68, 0.07, 1.12), lift(0.0, 0.88, 1.40), &body_paint, Quat::from_rotation_x(0.05));
            // Cabin / greenhouse + windshield + rear glass
            spawn_box(c, meshes, Vec3::new(1.48, 0.44, 1.92), lift(0.0, 1.08, -0.22), &glass, id);
            spawn_box(c, meshes, Vec3::new(1.42, 0.42, 0.68), lift(0.0, 1.04, 0.68), &glass, Quat::from_rotation_x(-0.62));
            spawn_box(c, meshes, Vec3::new(1.40, 0.40, 0.65), lift(0.0, 1.04, -1.16), &glass, Quat::from_rotation_x(0.60));
            // Exposed carbon fibre roof
            spawn_box(c, meshes, Vec3::new(1.38, 0.06, 1.66), lift(0.0, 1.38, -0.24), &carbon, id);
            // Boot lid & subtle M carbon lip spoiler
            spawn_box(c, meshes, Vec3::new(1.62, 0.12, 0.92), lift(0.0, 0.88, -1.94), &body_paint, Quat::from_rotation_x(-0.04));
            spawn_box(c, meshes, Vec3::new(1.58, 0.06, 0.16), lift(0.0, 0.98, -2.32), &carbon, Quat::from_rotation_x(-0.22));
            // Front splitter + bold vertical G80 double-kidney grille + LED DRL headlamps
            spawn_box(c, meshes, Vec3::new(1.90, 0.05, 0.34), lift(0.0, 0.16, 2.34), &carbon, id);
            for s in [-1.0f32, 1.0] {
                spawn_box(c, meshes, Vec3::new(0.28, 0.46, 0.08), lift(s * 0.18, 0.48, 2.33), &black, id);
                spawn_box(c, meshes, Vec3::new(0.26, 0.42, 0.05), lift(s * 0.18, 0.48, 2.36), &carbon, id);
                spawn_box(c, meshes, Vec3::new(0.38, 0.09, 0.10), lift(s * 0.64, 0.66, 2.28), &drl, Quat::from_rotation_y(-s * 0.12));
                // Rear intake vents + L-shaped tail lights
                spawn_box(c, meshes, Vec3::new(0.46, 0.09, 0.08), lift(s * 0.62, 0.72, -2.31), &tail, id);
                spawn_box(c, meshes, Vec3::new(0.16, 0.05, 0.09), lift(s * 0.80, 0.79, -2.29), &tail, id);
                // Side air breathers with subtle M accent
                spawn_box(c, meshes, Vec3::new(0.04, 0.22, 0.12), lift(s * 0.92, 0.56, 0.92), &stripe_red, id);
            }
            // Rear diffuser + quad M exhaust tips + live exhaust flame cones
            spawn_box(c, meshes, Vec3::new(1.56, 0.22, 0.20), lift(0.0, 0.27, -2.30), &carbon, id);
            let pipe_mesh = meshes.add(Cylinder::new(0.055, 0.16));
            let flame_mesh = meshes.add(Cone::new(0.068, 0.44));
            let lay_z = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
            let flame_rot = Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2);
            for x in [-0.52f32, -0.37, 0.37, 0.52] {
                c.spawn((Mesh3d(pipe_mesh.clone()), MeshMaterial3d(metal.clone()), Transform::from_translation(lift(x, 0.25, -2.38)).with_rotation(lay_z)));
                c.spawn((
                    ExhaustFlame,
                    Mesh3d(flame_mesh.clone()),
                    MeshMaterial3d(flame_mat.clone()),
                    Transform::from_translation(lift(x, 0.25, -2.62)).with_rotation(flame_rot).with_scale(Vec3::ZERO),
                    Visibility::Hidden,
                ));
            }
        }
        "lmh-499" => {
            let primary = paint(materials, Color::srgb(0.76, 0.04, 0.06));
            let secondary = paint(materials, Color::srgb(0.96, 0.86, 0.14));
            // Low wide hypercar tub & floor
            spawn_box(c, meshes, Vec3::new(1.98, 0.10, 4.75), lift(0.0, 0.14, 0.0), &carbon, id);
            spawn_box(c, meshes, Vec3::new(1.86, 0.42, 4.55), lift(0.0, 0.36, 0.0), &primary, id);
            for s in [-1.0f32, 1.0] {
                // Sculpted LMP front & rear fender arches
                spawn_box(c, meshes, Vec3::new(0.54, 0.46, 1.48), lift(s * 0.72, 0.50, 1.38), &primary, id);
                spawn_box(c, meshes, Vec3::new(0.56, 0.48, 1.56), lift(s * 0.72, 0.52, -1.35), &primary, id);
                spawn_box(c, meshes, Vec3::new(0.32, 0.08, 0.10), lift(s * 0.70, 0.62, 2.28), &drl, id);
                spawn_box(c, meshes, Vec3::new(0.05, 0.44, 0.68), lift(s * 0.94, 0.68, -2.18), &primary, id);
            }
            // Teardrop closed cockpit + canopy
            spawn_box(c, meshes, Vec3::new(1.02, 0.48, 1.85), lift(0.0, 0.76, 0.25), &glass, Quat::from_rotation_x(-0.08));
            spawn_box(c, meshes, Vec3::new(0.84, 0.22, 1.15), lift(0.0, 0.96, -0.35), &primary, id);
            // Dorsal shark fin & rear wing
            spawn_box(c, meshes, Vec3::new(0.04, 0.42, 1.55), lift(0.0, 0.88, -1.25), &secondary, id);
            spawn_box(c, meshes, Vec3::new(1.94, 0.05, 0.40), lift(0.0, 0.88, -2.22), &carbon, Quat::from_rotation_x(0.14));
            // Full-width LED tail bar
            spawn_box(c, meshes, Vec3::new(1.76, 0.06, 0.08), lift(0.0, 0.56, -2.36), &tail, id);
            // Front splitter
            spawn_box(c, meshes, Vec3::new(2.00, 0.04, 0.42), lift(0.0, 0.12, 2.38), &carbon, id);
        }
        "sr3-xxr" => {
            let primary = paint(materials, Color::srgb(0.95, 0.36, 0.04));
            let accent = paint(materials, Color::srgb(0.96, 0.96, 0.98));
            // Compact open-cockpit club prototype
            spawn_box(c, meshes, Vec3::new(1.78, 0.08, 4.02), lift(0.0, 0.14, 0.0), &carbon, id);
            spawn_box(c, meshes, Vec3::new(1.66, 0.36, 3.85), lift(0.0, 0.34, 0.0), &primary, id);
            for s in [-1.0f32, 1.0] {
                spawn_box(c, meshes, Vec3::new(0.42, 0.40, 1.15), lift(s * 0.66, 0.44, 1.18), &primary, id);
                spawn_box(c, meshes, Vec3::new(0.44, 0.42, 1.25), lift(s * 0.66, 0.45, -1.16), &primary, id);
                spawn_box(c, meshes, Vec3::new(0.24, 0.07, 0.08), lift(s * 0.64, 0.52, 1.94), &drl, id);
                spawn_box(c, meshes, Vec3::new(0.04, 0.38, 0.50), lift(s * 0.84, 0.72, -1.90), &accent, id);
                // Swan-neck wing uprights
                spawn_box(c, meshes, Vec3::new(0.04, 0.48, 0.12), lift(s * 0.36, 0.66, -1.78), &carbon, id);
            }
            // Roll hoop & cockpit recess
            spawn_box(c, meshes, Vec3::new(0.76, 0.14, 0.92), lift(0.0, 0.50, 0.18), &black, id);
            spawn_box(c, meshes, Vec3::new(0.56, 0.34, 0.08), lift(0.0, 0.78, -0.45), &metal, id);
            spawn_box(c, meshes, Vec3::new(1.76, 0.05, 0.34), lift(0.0, 0.88, -1.92), &carbon, Quat::from_rotation_x(0.16));
            spawn_box(c, meshes, Vec3::new(1.80, 0.04, 0.36), lift(0.0, 0.12, 2.02), &carbon, id);
        }
        _ => {
            // Default: lc26 F1 2026 single-seater
            let primary = paint(materials, livery.primary);
            let secondary = paint(materials, livery.secondary);
            let accent = paint(materials, livery.accent);
            let halo = materials.add(StandardMaterial { base_color: Color::srgb(0.12, 0.12, 0.13), metallic: 0.9, perceptual_roughness: 0.25, ..default() });
            let helmet = meshes.add(Sphere::new(0.13));

            spawn_box(c, meshes, Vec3::new(0.62, 0.42, 2.4), lift(0.0, 0.38, 0.55), &primary, id);
            spawn_box(c, meshes, Vec3::new(0.42, 0.06, 0.75), lift(0.0, 0.60, 0.45), &black, id);
            spawn_box(c, meshes, Vec3::new(0.36, 0.22, 1.25), lift(0.0, 0.28, 2.25), &primary, Quat::from_rotation_x(0.12));
            spawn_box(c, meshes, Vec3::new(0.20, 0.12, 0.30), lift(0.0, 0.20, 2.95), &accent, Quat::from_rotation_x(0.12));
            spawn_box(c, meshes, Vec3::new(0.50, 0.50, 1.70), lift(0.0, 0.55, -0.75), &primary, Quat::from_rotation_x(-0.08));
            spawn_box(c, meshes, Vec3::new(0.28, 0.30, 0.40), lift(0.0, 0.88, -0.05), &primary, id);
            spawn_box(c, meshes, Vec3::new(0.03, 0.35, 1.20), lift(0.0, 0.92, -0.90), &secondary, Quat::from_rotation_x(-0.15));
            for s in [-1.0f32, 1.0] {
                spawn_box(c, meshes, Vec3::new(0.46, 0.38, 1.70), lift(s * 0.52, 0.30, -0.10), &primary, Quat::from_rotation_y(s * 0.05));
                spawn_box(c, meshes, Vec3::new(0.47, 0.08, 1.50), lift(s * 0.53, 0.42, -0.15), &secondary, Quat::from_rotation_y(s * 0.05));
                spawn_box(c, meshes, Vec3::new(0.40, 0.26, 0.06), lift(s * 0.52, 0.32, 0.76), &black, id);
                spawn_box(c, meshes, Vec3::new(0.42, 0.04, 0.08), lift(s * 0.52, 0.47, 0.77), &accent, id);
            }
            spawn_box(c, meshes, Vec3::new(1.50, 0.03, 3.40), lift(0.0, 0.08, -0.15), &carbon, id);
            spawn_box(c, meshes, Vec3::new(1.95, 0.025, 0.42), lift(0.0, 0.10, 3.00), &carbon, id);
            spawn_box(c, meshes, Vec3::new(1.90, 0.02, 0.20), lift(0.0, 0.17, 2.85), &secondary, Quat::from_rotation_x(-0.35));
            for s in [-1.0f32, 1.0] {
                spawn_box(c, meshes, Vec3::new(0.025, 0.22, 0.50), lift(s * 0.97, 0.17, 2.95), &primary, id);
            }
            spawn_box(c, meshes, Vec3::new(1.00, 0.05, 0.36), lift(0.0, 0.85, -2.05), &carbon, Quat::from_rotation_x(0.12));
            spawn_box(c, meshes, Vec3::new(1.00, 0.03, 0.20), lift(0.0, 0.96, -2.15), &secondary, Quat::from_rotation_x(0.45));
            for s in [-1.0f32, 1.0] {
                spawn_box(c, meshes, Vec3::new(0.025, 0.50, 0.60), lift(s * 0.51, 0.75, -2.05), &primary, id);
                spawn_box(c, meshes, Vec3::new(0.026, 0.06, 0.50), lift(s * 0.512, 0.92, -2.05), &accent, id);
            }
            spawn_box(c, meshes, Vec3::new(0.90, 0.03, 0.20), lift(0.0, 0.35, -2.00), &carbon, id);
            spawn_box(c, meshes, Vec3::new(1.00, 0.25, 0.50), lift(0.0, 0.16, -1.95), &carbon, Quat::from_rotation_x(-0.3));
            spawn_box(c, meshes, Vec3::new(0.05, 0.25, 0.05), lift(0.0, 0.73, 0.92), &halo, Quat::from_rotation_x(-0.3));
            spawn_box(c, meshes, Vec3::new(0.05, 0.05, 0.75), lift(0.0, 0.85, 0.55), &halo, id);
            for s in [-1.0f32, 1.0] {
                spawn_box(c, meshes, Vec3::new(0.05, 0.05, 0.55), lift(s * 0.22, 0.80, 0.25), &halo, Quat::from_rotation_y(-s * 0.4));
            }
            c.spawn((Mesh3d(helmet), MeshMaterial3d(accent), Transform::from_translation(lift(0.0, 0.72, 0.25))));
            for (x, z) in [(0.78f32, 1.86f32), (-0.78, 1.86), (0.74, -1.54), (-0.74, -1.54)] {
                spawn_box(c, meshes, Vec3::new(0.62, 0.025, 0.06), lift(x * 0.62, 0.33, z), &carbon, id);
                spawn_box(c, meshes, Vec3::new(0.62, 0.025, 0.06), lift(x * 0.62, 0.22, z - 0.1), &carbon, id);
            }
        }
    }
}

/// Spawn the car's body and wheels on track; returns the body entity. Body frame: X left, Y up, Z forward, origin at CG.
#[allow(clippy::too_many_arguments)]
pub fn spawn_car(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    livery: &Livery,
    car_id: &str,
    front_radius: f32,
    rear_radius: f32,
    with_body: bool,
) -> Entity {
    let body = commands.spawn((crate::SessionEntity, CarBody, Transform::default(), Visibility::default())).id();
    if !with_body {
        return body;
    }
    let y_offset = match car_id {
        "m3-g80" => -0.50,
        "lmh-499" | "sr3-xxr" => -0.34,
        _ => -0.30,
    };
    commands.entity(body).with_children(|c| {
        build_body_geometry(c, meshes, materials, car_id, livery, y_offset);
    });

    // Wheels: deformable tyre on carrier, rim and spoke spinning under it
    let rubber = tyre_visual::material(materials);
    let rim = materials.add(StandardMaterial { base_color: Color::srgb(0.16, 0.16, 0.18), metallic: 0.9, perceptual_roughness: 0.26, ..default() });
    let (fw, rw) = match car_id {
        "m3-g80" => (0.275, 0.285),
        "sr3-xxr" => (0.21, 0.24),
        _ => (0.305, 0.405),
    };
    for i in 0..4 {
        let front = i < 2;
        let r = if front { front_radius } else { rear_radius };
        let w = if front { fw } else { rw };
        let lay = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
        let carrier = commands.spawn((crate::SessionEntity, CarWheel(i), Transform::default(), Visibility::default())).id();
        commands.entity(carrier).with_children(|c| {
            c.spawn((WheelSpin(i), Transform::default(), Visibility::default())).with_children(|c| {
                c.spawn((Mesh3d(meshes.add(Cylinder::new(r * 0.69, w * 0.92))), MeshMaterial3d(rim.clone()), Transform::from_rotation(lay)));
                for k in 0..3 {
                    let a = k as f32 * std::f32::consts::TAU / 3.0;
                    c.spawn((Mesh3d(meshes.add(Cuboid::new(w * 0.95, r * 1.24, 0.05))), MeshMaterial3d(rim.clone()), Transform::from_rotation(Quat::from_rotation_x(a))));
                }
            });
        });
        let tyre = tyre_visual::build(meshes, i, r, r * 0.7, w * 0.5);
        tyre_visual::spawn_on(commands, carrier, tyre, rubber.clone());
    }
    body
}

/// Spawn a complete procedural car (body + four detailed wheels resting at y = 0) for the showroom turntable.
pub fn spawn_showroom_car(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    livery: &Livery,
    car_id: &str,
) -> Entity {
    let root = commands.spawn((Transform::default(), Visibility::default())).id();
    let rim = materials.add(StandardMaterial { base_color: Color::srgb(0.20, 0.21, 0.24), metallic: 0.92, perceptual_roughness: 0.24, ..default() });
    let tyre = materials.add(StandardMaterial { base_color: Color::srgb(0.05, 0.05, 0.055), perceptual_roughness: 0.85, ..default() });
    let calliper = materials.add(StandardMaterial {
        base_color: match car_id {
            "m3-g80" => Color::srgb(0.92, 0.68, 0.08),
            _ => Color::srgb(0.86, 0.08, 0.10),
        },
        metallic: 0.3,
        perceptual_roughness: 0.3,
        ..default()
    });
    let (fr, rr, fw, rw, track_f, track_r, z_f, z_r) = match car_id {
        "m3-g80" => (0.338, 0.341, 0.275, 0.285, 0.81, 0.80, 1.43, -1.43),
        "lmh-499" => (0.345, 0.355, 0.31, 0.36, 0.84, 0.84, 1.50, -1.50),
        "sr3-xxr" => (0.29, 0.30, 0.21, 0.24, 0.72, 0.72, 1.18, -1.18),
        _ => (0.36, 0.36, 0.305, 0.405, 0.80, 0.78, 1.80, -1.60),
    };
    commands.entity(root).with_children(|c| {
        build_body_geometry(c, meshes, materials, car_id, livery, 0.0);
        for &(sx, z, r, w, tx) in &[
            (-1.0f32, z_f, fr, fw, track_f),
            (1.0, z_f, fr, fw, track_f),
            (-1.0, z_r, rr, rw, track_r),
            (1.0, z_r, rr, rw, track_r),
        ] {
            spawn_wheel_visual(c, meshes, r, w, Vec3::new(sx * tx, r, z), &rim, &tyre, &calliper);
        }
    });
    root
}

/// Attach the M3 G80's four live fiery amber-gold exhaust flame cones to a rigged `car.glb` body entity.
pub fn spawn_m3_exhaust_flames(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    body: Entity,
) {
    let flame_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.72, 0.22),
        emissive: LinearRgba::rgb(28.0, 10.5, 1.8),
        unlit: true,
        alpha_mode: AlphaMode::Add,
        ..default()
    });
    let flame_mesh = meshes.add(Cone::new(0.075, 0.58));
    let flame_rot = Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2);
    commands.entity(body).with_children(|c| {
        for x in [-0.46f32, -0.32, 0.32, 0.46] {
            c.spawn((
                ExhaustFlame,
                Mesh3d(flame_mesh.clone()),
                MeshMaterial3d(flame_mat.clone()),
                Transform::from_xyz(x, -0.06, -2.56).with_rotation(flame_rot).with_scale(Vec3::ZERO),
                Visibility::Hidden,
            ));
        }
    });
}

/// Animate the procedural quad-exhaust flames when S58 / engine pops fire or under full-throttle boost.
pub fn update_exhaust_flames(
    flash: Res<crate::engine_audio::ExhaustFlash>,
    drive: Option<Res<crate::Drive>>,
    time: Res<Time>,
    mut flames: Query<(&mut Transform, &mut Visibility), With<ExhaustFlame>>,
) {
    let boost_fire = drive
        .as_deref()
        .map(|d| if d.frame.boost && d.frame.throttle > 0.7 { 0.85 } else if d.frame.throttle > 0.9 && d.frame.rpm > 6200.0 { 0.35 } else { 0.0 })
        .unwrap_or(0.0);
    let f = flash.0.max(boost_fire);
    let flicker = 0.68 + 0.32 * (time.elapsed_secs() * 110.0).sin().abs();
    for (mut t, mut v) in &mut flames {
        if f > 0.05 {
            *v = Visibility::Inherited;
            let s = (f * flicker).clamp(0.15, 1.45);
            t.scale = Vec3::new(0.85 + 0.32 * s, s * 1.65, 0.85 + 0.32 * s);
        } else {
            *v = Visibility::Hidden;
        }
    }
}
