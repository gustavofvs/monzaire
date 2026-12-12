//! The car drawn from simple shapes, in a team livery. Liveries are data, so a season's teams (F1, WEC, IMSA) are
//! entries in a list, not code.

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
    /// Navy, red and yellow, the energy-drink team's scheme in spirit
    pub fn navy_bull() -> Self {
        Self { name: "Navy Bull Racing", primary: Color::srgb(0.03, 0.06, 0.2), secondary: Color::srgb(0.82, 0.04, 0.1), accent: Color::srgb(1.0, 0.78, 0.0) }
    }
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

fn paint(materials: &mut Assets<StandardMaterial>, c: Color) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial { base_color: c, metallic: 0.35, perceptual_roughness: 0.3, clearcoat: 1.0, clearcoat_perceptual_roughness: 0.08, ..default() })
}

/// Spawn the car's body and wheels; returns the body entity. Body frame: X left, Y up, Z forward, origin at the CG
pub fn spawn_car(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    livery: &Livery,
    front_radius: f32,
    rear_radius: f32,
    with_body: bool,
) -> Entity {
    let primary = paint(materials, livery.primary);
    let secondary = paint(materials, livery.secondary);
    let accent = paint(materials, livery.accent);
    let carbon = materials.add(StandardMaterial { base_color: Color::srgb(0.03, 0.03, 0.035), metallic: 0.2, perceptual_roughness: 0.35, clearcoat: 0.6, ..default() });
    let black = materials.add(StandardMaterial { base_color: Color::srgb(0.01, 0.01, 0.01), perceptual_roughness: 0.6, ..default() });
    let halo = materials.add(StandardMaterial { base_color: Color::srgb(0.12, 0.12, 0.13), metallic: 0.9, perceptual_roughness: 0.25, ..default() });

    let helmet = meshes.add(Sphere::new(0.13));
    let mut part = |c: &mut ChildSpawnerCommands, size: Vec3, at: Vec3, mat: &Handle<StandardMaterial>, rot: Quat| {
        c.spawn((Mesh3d(meshes.add(Cuboid::from_size(size))), MeshMaterial3d(mat.clone()), Transform::from_translation(at).with_rotation(rot)));
    };
    let id = Quat::IDENTITY;
    let body = commands.spawn((CarBody, Transform::default(), Visibility::default())).id();
    if !with_body {
        return body;
    }
    commands
        .entity(body)
        .with_children(|c| {
            // Survival cell and cockpit
            part(c, Vec3::new(0.62, 0.42, 2.4), Vec3::new(0.0, 0.08, 0.55), &primary, id);
            part(c, Vec3::new(0.42, 0.06, 0.75), Vec3::new(0.0, 0.3, 0.45), &black, id);
            // Nose, sloping down to the front wing
            part(c, Vec3::new(0.36, 0.22, 1.25), Vec3::new(0.0, -0.02, 2.25), &primary, Quat::from_rotation_x(0.12));
            part(c, Vec3::new(0.2, 0.12, 0.3), Vec3::new(0.0, -0.1, 2.95), &accent, Quat::from_rotation_x(0.12));
            // Engine cover, airbox and fin
            part(c, Vec3::new(0.5, 0.5, 1.7), Vec3::new(0.0, 0.25, -0.75), &primary, Quat::from_rotation_x(-0.08));
            part(c, Vec3::new(0.28, 0.3, 0.4), Vec3::new(0.0, 0.58, -0.05), &primary, id);
            part(c, Vec3::new(0.03, 0.35, 1.2), Vec3::new(0.0, 0.62, -0.9), &secondary, Quat::from_rotation_x(-0.15));
            // Sidepods, with a red flash and the yellow inlet
            for s in [-1.0f32, 1.0] {
                part(c, Vec3::new(0.46, 0.38, 1.7), Vec3::new(s * 0.52, 0.0, -0.1), &primary, Quat::from_rotation_y(s * 0.05));
                part(c, Vec3::new(0.47, 0.08, 1.5), Vec3::new(s * 0.53, 0.12, -0.15), &secondary, Quat::from_rotation_y(s * 0.05));
                part(c, Vec3::new(0.4, 0.26, 0.06), Vec3::new(s * 0.52, 0.02, 0.76), &black, id);
                part(c, Vec3::new(0.42, 0.04, 0.08), Vec3::new(s * 0.52, 0.17, 0.77), &accent, id);
            }
            // Floor
            part(c, Vec3::new(1.5, 0.03, 3.4), Vec3::new(0.0, -0.22, -0.15), &carbon, id);
            // Front wing: planes, flap in the team colour, endplates
            part(c, Vec3::new(1.95, 0.025, 0.42), Vec3::new(0.0, -0.2, 3.0), &carbon, id);
            part(c, Vec3::new(1.9, 0.02, 0.2), Vec3::new(0.0, -0.13, 2.85), &secondary, Quat::from_rotation_x(-0.35));
            for s in [-1.0f32, 1.0] {
                part(c, Vec3::new(0.025, 0.22, 0.5), Vec3::new(s * 0.97, -0.13, 2.95), &primary, id);
            }
            // Rear wing: main plane, flap, endplates, beam wing
            part(c, Vec3::new(1.0, 0.05, 0.36), Vec3::new(0.0, 0.55, -2.05), &carbon, Quat::from_rotation_x(0.12));
            part(c, Vec3::new(1.0, 0.03, 0.2), Vec3::new(0.0, 0.66, -2.15), &secondary, Quat::from_rotation_x(0.45));
            for s in [-1.0f32, 1.0] {
                part(c, Vec3::new(0.025, 0.5, 0.6), Vec3::new(s * 0.51, 0.45, -2.05), &primary, id);
                part(c, Vec3::new(0.026, 0.06, 0.5), Vec3::new(s * 0.512, 0.62, -2.05), &accent, id);
            }
            part(c, Vec3::new(0.9, 0.03, 0.2), Vec3::new(0.0, 0.05, -2.0), &carbon, id);
            // Diffuser
            part(c, Vec3::new(1.0, 0.25, 0.5), Vec3::new(0.0, -0.14, -1.95), &carbon, Quat::from_rotation_x(-0.3));
            // Halo: centre pillar and the hoop
            part(c, Vec3::new(0.05, 0.25, 0.05), Vec3::new(0.0, 0.43, 0.92), &halo, Quat::from_rotation_x(-0.3));
            part(c, Vec3::new(0.05, 0.05, 0.75), Vec3::new(0.0, 0.55, 0.55), &halo, id);
            for s in [-1.0f32, 1.0] {
                part(c, Vec3::new(0.05, 0.05, 0.55), Vec3::new(s * 0.22, 0.5, 0.25), &halo, Quat::from_rotation_y(-s * 0.4));
            }
            // Driver's helmet
            c.spawn((
                Mesh3d(helmet.clone()),
                MeshMaterial3d(accent.clone()),
                Transform::from_xyz(0.0, 0.42, 0.25),
            ));
            // Suspension arms to each wheel (thin carbon struts)
            for (x, z) in [(0.78f32, 1.86f32), (-0.78, 1.86), (0.74, -1.54), (-0.74, -1.54)] {
                part(c, Vec3::new(0.62, 0.025, 0.06), Vec3::new(x * 0.62, 0.03, z), &carbon, id);
                part(c, Vec3::new(0.62, 0.025, 0.06), Vec3::new(x * 0.62, -0.08, z - 0.1), &carbon, id);
            }
        });

    // Wheels: a deformable tyre on the carrier, the rim and a spoke spinning under it
    let rubber = tyre_visual::material(materials);
    let rim = materials.add(StandardMaterial { base_color: Color::srgb(0.15, 0.15, 0.16), metallic: 0.9, perceptual_roughness: 0.3, ..default() });
    for i in 0..4 {
        let front = i < 2;
        let r = if front { front_radius } else { rear_radius };
        let w = if front { 0.305 } else { 0.405 };
        // Cylinders stand on Y; lay them on X (the axle)
        let lay = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
        let carrier = commands.spawn((CarWheel(i), Transform::default(), Visibility::default())).id();
        commands.entity(carrier).with_children(|c| {
            c.spawn((WheelSpin(i), Transform::default(), Visibility::default())).with_children(|c| {
                c.spawn((Mesh3d(meshes.add(Cylinder::new(r * 0.69, w * 0.9))), MeshMaterial3d(rim.clone()), Transform::from_rotation(lay)));
                // A spoke so the spin shows
                c.spawn((Mesh3d(meshes.add(Cuboid::new(w * 0.9 + 0.02, r * 1.2, 0.05))), MeshMaterial3d(rim.clone()), Transform::default()));
            });
        });
        let tyre = tyre_visual::build(meshes, i, r, r * 0.7, w * 0.5);
        tyre_visual::spawn_on(commands, carrier, tyre, rubber.clone());
    }
    body
}
