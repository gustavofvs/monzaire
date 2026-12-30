//! Tyres you can watch work: a dense rubber mesh deformed every frame from the physics' tyre state, and the rubber it
//! sheds onto the track.
//!
//! Deformation, in the wheel's carrier frame (steered and cambered, not spinning; X the axle, Y up, Z forward). The
//! carcass point at material angle `a` sits at carrier angle `a − rotation`, so the tread rolls through a patch that
//! stays put under the hub (the scheme of LibreCorsa's `tyre-deformation.ts`, MIT, done on the CPU here):
//!  - flattening: points below the road plane (its normal from the car's attitude and the wheel's camber, at the
//!    loaded radius) are lifted onto it, so the patch is flat with a crisp edge;
//!  - sidewall bulge: around the patch the sidewalls are pushed out along the axle by the deflection;
//!  - carcass shear: the tread around the patch moves with the lateral and longitudinal forces, more at the tread
//!    than at the bead.
//!
//! The rubber shows its state through vertex colour and shape: tread scrubbed lighter as it wears, a flat spot's
//! sector shaved down and polished, graining as torn streaks, blisters as dark pits, a compound band on the sidewall
//! and the rain tyres' grooves. A sliding tyre throws off rubber (marbles) that settle on the track and stay there.

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use monzaire_physics::Compound;
use std::f32::consts::{PI, TAU};

/// Segments around the tyre and points across its profile
const AROUND: usize = 240;
/// The visual deflection's exaggeration, so the squeeze reads from the chase camera
const GAIN: f32 = 1.4;
/// The most the carcass shears (m): a sliding tyre leans on its sidewall, it does not tear off its rim
const SHEAR_LIMIT_M: f32 = 0.025;
/// Lateral or longitudinal force (N) that gives most of the shear
const SHEAR_FORCE_N: f32 = 12000.0;
/// Arc past the patch edge (m) over which the shear and bulge fade: about a relaxation length
const PATCH_FALLOFF_M: f32 = 0.12;
/// Tread lost per unit of wear, shown (m): a slick's few millimetres, drawn three times deeper to be seen
const TREAD_LOSS_M: f32 = 0.009;
/// Marbles on the track at most; the oldest go first
const MAX_MARBLES: usize = 900;

/// One point of the tyre's cross-section
#[derive(Clone, Copy)]
struct ProfilePoint {
    /// Across the axle (m) and from the axle (m)
    x: f32,
    r: f32,
    /// 1 on the tread's contact surface, fading over the shoulder
    tread: f32,
    /// 1 at the sidewall's widest, 0 at the bead and the tread: how much of the bulge it takes
    side: f32,
    /// 0 at the bead, 1 at the tread: how much of the shear it takes
    lift: f32,
}

/// The cross-section of an open-wheel tyre on an 18-inch rim: a flat tread, round shoulders, sidewalls bowed out a
/// little past the rim flange
fn profile(radius: f32, rim_radius: f32, half_width: f32) -> Vec<ProfilePoint> {
    let height = radius - rim_radius;
    let shoulder = (0.32 * height).min(0.42 * half_width);
    let mut half = Vec::new();
    // Sidewall from the bead up to the shoulder's start
    let bead_x = half_width - 0.012;
    let side_top = radius - shoulder;
    let n_side = 14;
    for k in 0..n_side {
        let t = k as f32 / n_side as f32;
        let r = rim_radius + t * (side_top - rim_radius);
        let bow = (t * PI).sin();
        half.push(ProfilePoint { x: bead_x + 0.012 * bow + (half_width - bead_x) * t, r, tread: 0.0, side: bow, lift: t * 0.6 });
    }
    // Shoulder: a quarter circle from the sidewall onto the tread
    let n_sh = 10;
    for k in 0..=n_sh {
        let t = k as f32 / n_sh as f32;
        let ang = t * PI / 2.0;
        let x = half_width - shoulder + shoulder * ang.cos();
        let r = side_top + shoulder * ang.sin();
        half.push(ProfilePoint { x, r, tread: t * t, side: 0.0, lift: 0.6 + 0.4 * t });
    }
    // Tread to the centre line
    let tread_half = half_width - shoulder;
    let n_tr = 10;
    for k in 1..=n_tr {
        let t = k as f32 / n_tr as f32;
        half.push(ProfilePoint { x: tread_half * (1.0 - t), r: radius, tread: 1.0, side: 0.0, lift: 1.0 });
    }
    // Mirror: outer bead (+x) to centre, then centre to inner bead (−x)
    let mut pts: Vec<ProfilePoint> = half.iter().map(|p| ProfilePoint { x: p.x, ..*p }).collect();
    for p in half.iter().rev().skip(1) {
        pts.push(ProfilePoint { x: -p.x, ..*p });
    }
    pts
}

/// A deformable tyre on wheel `index`
#[derive(Component)]
pub struct DeformableTyre {
    pub index: usize,
    mesh: Handle<Mesh>,
    profile: Vec<ProfilePoint>,
    radius: f32,
    /// A fixed per-vertex random value (graining streaks, blister pits)
    noise: Vec<f32>,
    /// Scratch buffers, kept between frames
    pos: Vec<[f32; 3]>,
    nrm: Vec<[f32; 3]>,
    col: Vec<[f32; 4]>,
}

fn hash(a: u32, b: u32) -> f32 {
    let mut h = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA77);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    (h & 0xFFFF) as f32 / 65535.0
}

/// Build a tyre mesh for wheel `index` (radius, rim radius and half width in m); returns the component and the mesh
/// to spawn it with
pub fn build(meshes: &mut Assets<Mesh>, index: usize, radius: f32, rim_radius: f32, half_width: f32) -> (DeformableTyre, Mesh3d) {
    let profile = profile(radius, rim_radius, half_width);
    let p = profile.len();
    let n = AROUND * p;
    let mut indices = Vec::with_capacity(AROUND * (p - 1) * 6);
    for j in 0..AROUND {
        let j1 = (j + 1) % AROUND;
        for i in 0..p - 1 {
            let (a, b, c, d) = ((j * p + i) as u32, (j1 * p + i) as u32, (j1 * p + i + 1) as u32, (j * p + i + 1) as u32);
            indices.extend_from_slice(&[a, b, c, a, c, d]);
        }
    }
    let noise = (0..n).map(|k| hash(k as u32 / p as u32, (k % p) as u32)).collect();
    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0f32; 3]; n]);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0f32, 1.0, 0.0]; n]);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, vec![[0.04f32, 0.04, 0.04, 1.0]; n]);
    mesh.insert_indices(Indices::U32(indices));
    let handle = meshes.add(mesh);
    let tyre = DeformableTyre {
        index,
        mesh: handle.clone(),
        profile,
        radius,
        noise,
        pos: vec![[0.0; 3]; n],
        nrm: vec![[0.0; 3]; n],
        col: vec![[0.0; 4]; n],
    };
    (tyre, Mesh3d(handle))
}

/// The rubber's material: vertex colours carry its state, so the base is white
pub fn material(materials: &mut Assets<StandardMaterial>) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial { base_color: Color::WHITE, perceptual_roughness: 0.82, reflectance: 0.3, ..default() })
}

/// What one tyre is doing this frame, in its carrier frame
pub struct TyreLoad {
    pub rotation: f32,
    /// Radial deflection (m), before the visual gain
    pub deflection: f32,
    /// The road's normal in the carrier frame
    pub road_normal: Vec3,
    /// Lateral (along the axle) and longitudinal tyre forces (N)
    pub fy: f32,
    pub fx: f32,
    pub wear: f32,
    pub sector_wear: [f32; 16],
    pub grain: f32,
    pub blister: f32,
    pub compound: Compound,
}

/// The sidewall band's colour for a compound
fn compound_colour(c: Compound) -> [f32; 3] {
    match c {
        Compound::Soft => [0.75, 0.03, 0.03],
        Compound::Medium => [0.85, 0.7, 0.02],
        Compound::Hard => [0.8, 0.8, 0.8],
        Compound::Intermediate => [0.05, 0.6, 0.1],
        Compound::Wet => [0.03, 0.2, 0.8],
    }
}

/// Is the tread at material angle `a` (rad) and lateral position `x` (m) in a rain tyre's groove?
fn groove(c: Compound, a: f32, x: f32, radius: f32) -> f32 {
    let s = a * radius;
    match c {
        // Chevrons swept back from the centre line, and two circumferential channels
        Compound::Intermediate => {
            let chev = ((s + x.abs() * 0.9) / 0.075).fract();
            if chev < 0.13 && x.abs() > 0.02 { 1.0 } else { 0.0 }
        }
        Compound::Wet => {
            let chev = ((s + x.abs() * 1.2) / 0.06).fract();
            let chan = (x.abs() - 0.055).abs() < 0.007;
            if (chev < 0.18 && x.abs() > 0.015) || chan { 1.0 } else { 0.0 }
        }
        _ => 0.0,
    }
}

impl DeformableTyre {
    /// Deform and paint the tyre for this frame's load
    pub fn update(&mut self, load: &TyreLoad, meshes: &mut Assets<Mesh>) {
        let p = self.profile.len();
        let radius = self.radius;
        let d = (load.deflection * GAIN).clamp(0.0, 0.05);
        let n = load.road_normal.normalize_or(Vec3::Y);
        // The road plane: n · q = −(R − d), the hub at the origin
        let plane = -(radius - d);
        let patch_half = ((radius - d) / radius).clamp(-1.0, 1.0).acos();
        let shear_x = SHEAR_LIMIT_M * (load.fy / SHEAR_FORCE_N).tanh();
        let shear_z = 0.8 * SHEAR_LIMIT_M * (load.fx / SHEAR_FORCE_N).tanh();
        let band = compound_colour(load.compound);
        let fresh = 0.018f32;
        let scrub = (load.wear * 4.0).clamp(0.0, 1.0);
        let rim_r = self.profile[0].r;
        for j in 0..AROUND {
            let a_mat = j as f32 / AROUND as f32 * TAU;
            let a = a_mat - load.rotation;
            let (sa, ca) = a.sin_cos();
            // Angle from the contact direction, wrapped to [0, π]
            let off = (a + PI).rem_euclid(TAU) - PI;
            let arc = (off.abs() - patch_half).max(0.0) * radius;
            let w = if d > 0.0 { (-(arc / PATCH_FALLOFF_M).powi(2)).exp() } else { 0.0 };
            let sector = ((a_mat / TAU * 16.0) as usize).min(15);
            let flat = load.sector_wear[sector];
            for i in 0..p {
                let pp = self.profile[i];
                let k = j * p + i;
                let noise = self.noise[k];
                let pit = if noise > 1.0 - 0.25 * load.blister { 1.0 } else { 0.0 };
                let gr = groove(load.compound, a_mat, pp.x, radius);
                // Rubber gone: the tread worn down, a flat spot shaved, blister pits, grooves cut in
                let r = pp.r - pp.tread * (load.wear * TREAD_LOSS_M + flat * 0.01 + pit * 0.0025 + gr * 0.003);
                let mut q = Vec3::new(pp.x, -r * ca, r * sa);
                // Bulge and shear around the patch
                q.x += pp.x.signum() * 0.8 * d * w * pp.side;
                q.x += shear_x * w * pp.lift;
                q.z += shear_z * w * pp.lift * ca;
                // Flatten onto the road
                let s = n.dot(q);
                if s < plane && pp.r > rim_r + 0.3 * (radius - rim_r) {
                    q += n * (plane - s);
                }
                self.pos[k] = q.to_array();

                // Colour: sidewall rubber, the compound band, the tread's state
                let mut c = [fresh, fresh, fresh * 1.05];
                if pp.tread < 0.1 {
                    let h = (pp.r - rim_r) / (radius - rim_r);
                    if (0.52..0.6).contains(&h) {
                        c = band;
                    }
                } else {
                    let t = pp.tread;
                    // Scrubbed: lighter, browner, as the rubber's top layer goes
                    let worn = [0.05, 0.046, 0.042];
                    for ch in 0..3 {
                        c[ch] += (worn[ch] - c[ch]) * scrub * t;
                    }
                    // Graining: torn streaks running around the tyre
                    let streak = hash(i as u32, (j / 3) as u32);
                    if streak > 1.0 - 0.6 * load.grain {
                        for ch in c.iter_mut() {
                            *ch += 0.022 * t;
                        }
                    }
                    // Blisters: dark pits where the rubber boiled out
                    if pit > 0.0 {
                        for ch in c.iter_mut() {
                            *ch *= 0.35;
                        }
                    }
                    // A flat spot is shaved and polished
                    if flat > 0.05 {
                        let f = (flat * 3.0).min(1.0) * t;
                        for ch in c.iter_mut() {
                            *ch += (0.12 - *ch) * f;
                        }
                    }
                    if gr > 0.0 {
                        for ch in c.iter_mut() {
                            *ch *= 0.4;
                        }
                    }
                }
                self.col[k] = [c[0], c[1], c[2], 1.0];
            }
        }
        // Normals from the grid's neighbours
        for j in 0..AROUND {
            let jn = (j + 1) % AROUND;
            let jp = (j + AROUND - 1) % AROUND;
            for i in 0..p {
                let ia = i.saturating_sub(1);
                let ib = (i + 1).min(p - 1);
                let k = j * p + i;
                let du = Vec3::from(self.pos[jn * p + i]) - Vec3::from(self.pos[jp * p + i]);
                let dv = Vec3::from(self.pos[j * p + ib]) - Vec3::from(self.pos[j * p + ia]);
                // Around (+a) × across (outer bead to inner) points out of the rubber
                self.nrm[k] = du.cross(dv).normalize_or(Vec3::Y).to_array();
            }
        }
        if let Some(mut mesh) = meshes.get_mut(&self.mesh) {
            mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, self.pos.clone());
            mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, self.nrm.clone());
            mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, self.col.clone());
        }
    }
}

/// Spawn a deformable tyre as a child of a wheel carrier entity
pub fn spawn_on(commands: &mut Commands, parent: Entity, tyre: (DeformableTyre, Mesh3d), material: Handle<StandardMaterial>) {
    commands.entity(parent).with_children(|c| {
        c.spawn((tyre.0, tyre.1, MeshMaterial3d(material), Transform::default(), NoFrustumCulling));
    });
}

/// A piece of rubber thrown off a tyre: flying, then lying on the track
#[derive(Component)]
pub struct Marble {
    vel: Vec3,
    landed: bool,
}

/// Shared marble mesh and material, and the spawn bookkeeping
#[derive(Resource)]
pub struct Marbles {
    mesh: Handle<Mesh>,
    material: Handle<StandardMaterial>,
    owed: [f32; 4],
    last_wear: [f32; 4],
    queue: std::collections::VecDeque<Entity>,
    seed: u32,
}

impl Marbles {
    pub fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) -> Self {
        Self {
            mesh: meshes.add(Sphere::new(0.008).mesh().ico(1).unwrap()),
            material: materials.add(StandardMaterial { base_color: Color::srgb(0.03, 0.028, 0.026), perceptual_roughness: 0.9, ..default() }),
            owed: [0.0; 4],
            last_wear: [0.0; 4],
            queue: Default::default(),
            seed: 1,
        }
    }

    fn rand(&mut self) -> f32 {
        self.seed = self.seed.wrapping_add(1);
        hash(self.seed, 7) * 2.0 - 1.0
    }

    /// Shed rubber from wheel `i`: as much as it wore since last frame, from its contact patch
    pub fn shed(&mut self, commands: &mut Commands, i: usize, wear: f32, patch: Vec3, car_vel: Vec3, half_width: f32, across: Vec3) {
        let dw = (wear - self.last_wear[i]).max(0.0);
        self.last_wear[i] = wear;
        self.owed[i] += dw * 1.2e5;
        while self.owed[i] >= 1.0 {
            self.owed[i] -= 1.0;
            let at = patch + across * (self.rand() * half_width) + Vec3::Y * 0.02;
            let vel = car_vel * 0.55 + Vec3::new(self.rand() * 1.5, 1.5 + self.rand().abs() * 2.0, self.rand() * 1.5);
            let s = 0.6 + 0.6 * self.rand().abs();
            let e = commands
                .spawn((crate::SessionEntity, Marble { vel, landed: false }, Mesh3d(self.mesh.clone()), MeshMaterial3d(self.material.clone()), Transform::from_translation(at).with_scale(Vec3::splat(s))))
                .id();
            self.queue.push_back(e);
            if self.queue.len() > MAX_MARBLES {
                if let Some(old) = self.queue.pop_front() {
                    commands.entity(old).despawn();
                }
            }
        }
    }

    /// After a reset: forget the wear we last saw, so new tyres do not shed a burst
    pub fn reset_wear(&mut self, wear: [f32; 4]) {
        self.last_wear = wear;
    }
}

/// Fly the marbles under gravity until they land and stay
pub fn fly_marbles(time: Res<Time>, mut q: Query<(&mut Marble, &mut Transform)>) {
    let dt = time.delta_secs();
    for (mut m, mut t) in &mut q {
        if m.landed {
            continue;
        }
        m.vel.y -= 9.81 * dt;
        m.vel *= 1.0 - 0.8 * dt;
        t.translation += m.vel * dt;
        if t.translation.y < 0.008 {
            t.translation.y = 0.008;
            m.landed = true;
        }
    }
}
