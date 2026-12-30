//! The circuit LibreCorsa's physics drives on (RISE Motordrome, its MIT track data), drawn from the same samples the
//! physics reads: the road at the heights of each sample's lateral profile, kerbs where the data has them, painted
//! run-off, gravel, grass and the barriers at the data's wall lines.

use crate::lc_sim::{Sample, TrackInfo};
use crate::scenery::{asphalt_texture, grass_texture, hash, make_texture, MeshBuilder};
use bevy::prelude::*;
use std::collections::HashMap;

const LAT: [f32; 9] = [-12.0, -8.0, -5.0, -2.5, 0.0, 2.5, 5.0, 8.0, 12.0];
const CELL: f32 = 30.0;

#[derive(Resource)]
pub struct Circuit {
    pub samples: Vec<Sample>,
    pub length: f32,
    pub lock_deg: f32,
    grid: HashMap<(i32, i32), Vec<usize>>,
}

#[derive(Clone, Copy, Debug)]
pub struct At {
    pub index: usize,
    pub s: f32,
    /// + right
    pub lateral: f32,
}

impl Circuit {
    pub fn new(info: TrackInfo) -> Self {
        let mut grid: HashMap<(i32, i32), Vec<usize>> = HashMap::new();
        for (i, s) in info.samples.iter().enumerate() {
            grid.entry(((s.p[0] / CELL).floor() as i32, (s.p[2] / CELL).floor() as i32)).or_default().push(i);
        }
        Self { samples: info.samples, length: info.length, lock_deg: info.lock_deg, grid }
    }

    fn n(&self) -> usize {
        self.samples.len()
    }

    /// Right across the road, level
    pub fn right(&self, i: usize) -> Vec3 {
        let b = self.samples[i].b;
        Vec3::new(b[0], 0.0, b[2]).normalize_or(Vec3::X)
    }

    pub fn forward(&self, i: usize) -> Vec3 {
        let t = self.samples[i].t;
        Vec3::new(t[0], t[1], t[2]).normalize_or(Vec3::Z)
    }

    /// The ground's height `lat` metres right of the centre: the lateral profile, carried on at its edge slope a
    /// little past it and level after that
    pub fn height(&self, i: usize, lat: f32) -> f32 {
        let s = &self.samples[i];
        let Some(y) = s.y else { return s.p[1] };
        let lat = lat.clamp(-24.0, 24.0);
        if lat <= LAT[0] {
            return y[0] + (y[1] - y[0]) / (LAT[1] - LAT[0]) * (lat - LAT[0]);
        }
        if lat >= LAT[8] {
            return y[8] + (y[8] - y[7]) / (LAT[8] - LAT[7]) * (lat - LAT[8]);
        }
        let k = (0..8).find(|&k| lat <= LAT[k + 1]).unwrap_or(7);
        let a = (lat - LAT[k]) / (LAT[k + 1] - LAT[k]);
        y[k] + (y[k + 1] - y[k]) * a
    }

    pub fn point(&self, i: usize, lat: f32) -> Vec3 {
        let s = &self.samples[i];
        let c = Vec3::new(s.p[0], 0.0, s.p[2]) + self.right(i) * lat;
        Vec3::new(c.x, self.height(i, lat), c.z)
    }

    pub fn locate(&self, p: Vec3) -> At {
        let (cx, cz) = ((p.x / CELL).floor() as i32, (p.z / CELL).floor() as i32);
        let mut best = (f32::INFINITY, 0usize);
        for r in 1..=3 {
            for dx in -r..=r {
                for dz in -r..=r {
                    for &i in self.grid.get(&(cx + dx, cz + dz)).into_iter().flatten() {
                        let s = &self.samples[i];
                        let d = (s.p[0] - p.x).powi(2) + (s.p[2] - p.z).powi(2);
                        if d < best.0 {
                            best = (d, i);
                        }
                    }
                }
            }
            if best.0.is_finite() {
                break;
            }
        }
        if !best.0.is_finite() {
            for (i, s) in self.samples.iter().enumerate() {
                let d = (s.p[0] - p.x).powi(2) + (s.p[2] - p.z).powi(2);
                if d < best.0 {
                    best = (d, i);
                }
            }
        }
        let i = best.1;
        let s = &self.samples[i];
        let rel = Vec3::new(p.x - s.p[0], 0.0, p.z - s.p[2]);
        let f = self.forward(i);
        let along = rel.dot(Vec3::new(f.x, 0.0, f.z).normalize_or(Vec3::Z));
        At { index: i, s: (s.s + along).rem_euclid(self.length), lateral: rel.dot(self.right(i)) }
    }

    /// The sample at `s` metres along the lap
    pub fn index_at(&self, s: f32) -> usize {
        let s = s.rem_euclid(self.length);
        self.samples.partition_point(|x| x.s <= s).saturating_sub(1)
    }

    /// How far out from the centre (per side) this sample's ground may reach before it would run into another part
    /// of the circuit
    fn reach(&self, i: usize, side: f32, want: f32) -> f32 {
        let n = self.n() as i64;
        let mut lat = self.samples[i].w * 0.5;
        while lat < want {
            let next = (lat + 4.0).min(want);
            let at = self.locate(self.point(i, side * next));
            let di = (at.index as i64 - i as i64).rem_euclid(n);
            if di.min(n - di) > 12 {
                break;
            }
            lat = next;
        }
        lat
    }
}

/// A ribbon along the whole lap between two offsets per sample (`lo` < `hi`, + right), `steps` across
fn ribbon(c: &Circuit, lift: f32, uv: f32, steps: usize, range: impl Fn(usize) -> (f32, f32), color: impl Fn(usize, f32) -> [f32; 4]) -> Mesh {
    let mut b = MeshBuilder::default();
    let n = c.n();
    let row = (steps + 1) as u32;
    for j in 0..=n {
        let i = j % n;
        let (lo, hi) = range(i);
        let v = if j == n { c.length } else { c.samples[i].s } / uv;
        for k in 0..=steps {
            let lat = lo + (hi - lo) * k as f32 / steps as f32;
            b.vertex(c.point(i, lat) + Vec3::Y * lift, Vec3::Y, Vec2::new(lat / uv, v), color(i, lat));
        }
    }
    for j in 0..n as u32 {
        for k in 0..steps as u32 {
            let a = j * row + k;
            let (bb, cc, d) = (a + 1, a + row, a + row + 1);
            // k grows to the right, j along the lap: (right × forward) is up
            b.indices.extend_from_slice(&[a, bb, cc, bb, d, cc]);
        }
    }
    let mut m = b.build();
    m.compute_smooth_normals();
    m
}

/// The barrier on one side at the data's wall line, facing the road
fn wall(c: &Circuit, side: f32, height: f32) -> Mesh {
    let mut b = MeshBuilder::default();
    let n = c.n();
    for j in 0..=n {
        let i = j % n;
        let lat = side * c.samples[i].wall[(side > 0.0) as usize];
        let p = c.point(i, lat);
        let normal = c.right(i) * -side;
        let s = if j == n { c.length } else { c.samples[i].s };
        let col = if ((s / 6.0) as i64) % 2 == 0 { [0.85, 0.1, 0.08, 1.0] } else { [0.93, 0.93, 0.93, 1.0] };
        b.vertex(p - Vec3::Y * 0.3, normal, Vec2::new(0.0, s / 3.0), col);
        b.vertex(p + Vec3::Y * height, normal, Vec2::new(1.0, s / 3.0), col);
    }
    for j in 0..n as u32 {
        let (a, bb, cc, d) = (2 * j, 2 * j + 1, 2 * j + 2, 2 * j + 3);
        if side > 0.0 {
            b.indices.extend_from_slice(&[a, bb, cc, bb, d, cc]);
        } else {
            b.indices.extend_from_slice(&[a, cc, bb, bb, cc, d]);
        }
    }
    b.build()
}

pub fn spawn_world(c: &Circuit, commands: &mut Commands, meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>, images: &mut Assets<Image>) {
    let asphalt = materials.add(StandardMaterial { base_color_texture: Some(images.add(asphalt_texture())), perceptual_roughness: 0.82, reflectance: 0.35, ..default() });
    let grass = materials.add(StandardMaterial { base_color_texture: Some(images.add(grass_texture())), perceptual_roughness: 0.95, reflectance: 0.2, ..default() });
    let gravel_tex = images.add(make_texture(128, |x, y| {
        let g = 0.55 + 0.25 * hash(x, y, 41) + 0.1 * hash(x / 3, y / 3, 42);
        [(g * 0.86 * 255.0) as u8, (g * 0.74 * 255.0) as u8, (g * 0.55 * 255.0) as u8, 255]
    }));
    let gravel = materials.add(StandardMaterial { base_color_texture: Some(gravel_tex), perceptual_roughness: 1.0, ..default() });
    let painted = materials.add(StandardMaterial { base_color: Color::WHITE, perceptual_roughness: 0.55, ..default() });
    let white = |_: usize, _: f32| [1.0, 1.0, 1.0, 1.0];
    let half = |i: usize| c.samples[i].w * 0.5;

    // Road
    commands.spawn((crate::SessionEntity, Mesh3d(meshes.add(ribbon(c, 0.0, 10.0, 8, |i| (-half(i), half(i)), white))), MeshMaterial3d(asphalt.clone())));
    // Edge lines
    for side in [-1.0f32, 1.0] {
        let m = ribbon(c, 0.008, 1.0, 1, move |i| { let (a, b) = (side * (half(i) - 0.45), side * (half(i) - 0.2)); (a.min(b), a.max(b)) }, white);
        commands.spawn((crate::SessionEntity, Mesh3d(meshes.add(m)), MeshMaterial3d(painted.clone())));
    }
    // Kerbs where the data has them, red and white every 3 m; elsewhere the same strip in asphalt
    for side in [-1.0f32, 1.0] {
        let kerb = move |i: usize| if side < 0.0 { c.samples[i].kerb_left } else { c.samples[i].kerb_right };
        let m = ribbon(
            c,
            0.012,
            1.0,
            2,
            move |i| { let (a, b) = (side * half(i), side * (half(i) + if kerb(i) { 1.3 } else { 0.0 })); (a.min(b), a.max(b)) },
            move |i, _| if ((c.samples[i].s / 3.0) as i64) % 2 == 0 { [0.86, 0.07, 0.07, 1.0] } else { [0.95, 0.95, 0.95, 1.0] },
        );
        commands.spawn((crate::SessionEntity, Mesh3d(meshes.add(m)), MeshMaterial3d(painted.clone())));
    }
    // Painted run-off (asphalt, green-tinted), then gravel, then grass to the barrier and past it
    for side in [-1.0f32, 1.0] {
        let k = (side > 0.0) as usize;
        let edge = move |i: usize| half(i) + if if side < 0.0 { c.samples[i].kerb_left } else { c.samples[i].kerb_right } { 1.3 } else { 0.0 };
        let run_end = move |i: usize| edge(i) + c.samples[i].runoff[k].max(0.0);
        let grav_end = move |i: usize| run_end(i) + c.samples[i].gravel[k].max(0.0);
        let span = move |a: f32, b: f32| { let (a, b) = (side * a, side * b); (a.min(b), a.max(b)) };
        let tint = |_: usize, _: f32| [0.55, 0.72, 0.6, 1.0];
        commands.spawn((crate::SessionEntity, Mesh3d(meshes.add(ribbon(c, 0.004, 10.0, 3, move |i| span(edge(i), run_end(i)), tint))), MeshMaterial3d(asphalt.clone())));
        commands.spawn((crate::SessionEntity, Mesh3d(meshes.add(ribbon(c, 0.002, 4.0, 3, move |i| span(run_end(i), grav_end(i)), white))), MeshMaterial3d(gravel.clone())));
        let outer: Vec<f32> = (0..c.n()).map(|i| c.reach(i, side, c.samples[i].wall[k] + 45.0)).collect();
        let m = ribbon(c, 0.0, 8.0, 6, move |i| span(grav_end(i).min(outer[i]), outer[i]), white);
        commands.spawn((crate::SessionEntity, Mesh3d(meshes.add(m)), MeshMaterial3d(grass.clone())));
    }
    // Barriers
    let barrier = materials.add(StandardMaterial { base_color: Color::WHITE, perceptual_roughness: 0.6, ..default() });
    for side in [-1.0f32, 1.0] {
        commands.spawn((crate::SessionEntity, Mesh3d(meshes.add(wall(c, side, 1.1))), MeshMaterial3d(barrier.clone())));
    }
    // Far ground under it all, below the lowest road
    let min_y = c.samples.iter().map(|s| s.p[1]).fold(f32::INFINITY, f32::min);
    let (mut lo, mut hi) = (Vec2::splat(f32::INFINITY), Vec2::splat(f32::NEG_INFINITY));
    for s in &c.samples {
        lo = lo.min(Vec2::new(s.p[0], s.p[2]));
        hi = hi.max(Vec2::new(s.p[0], s.p[2]));
    }
    let size = (hi - lo).max_element() + 3000.0;
    let mut ground = Mesh::from(Plane3d::default().mesh().size(size, size));
    if let Some(bevy::mesh::VertexAttributeValues::Float32x2(uvs)) = ground.attribute_mut(Mesh::ATTRIBUTE_UV_0) {
        for uv in uvs.iter_mut() {
            uv[0] *= size / 8.0;
            uv[1] *= size / 8.0;
        }
    }
    let mid = (lo + hi) * 0.5;
    commands.spawn((crate::SessionEntity, Mesh3d(meshes.add(ground)), MeshMaterial3d(grass.clone()), Transform::from_xyz(mid.x, min_y - 3.0, mid.y)));

    // Start / finish line
    let p = c.point(0, 0.0) + Vec3::Y * 0.01;
    let f = c.forward(0);
    let yaw = f.x.atan2(f.z);
    commands.spawn((crate::SessionEntity, Mesh3d(meshes.add(Cuboid::new(c.samples[0].w, 0.01, 1.0))), MeshMaterial3d(painted.clone()), Transform::from_translation(p).with_rotation(Quat::from_rotation_y(yaw))));

    // Trees beyond the barriers
    let trunk_mesh = meshes.add(Cylinder::new(0.25, 3.0));
    let crown_mesh = meshes.add(Sphere::new(1.0).mesh().ico(2).unwrap());
    let trunk = materials.add(StandardMaterial { base_color: Color::srgb(0.3, 0.2, 0.12), perceptual_roughness: 1.0, ..default() });
    let leaves = [
        materials.add(StandardMaterial { base_color: Color::srgb(0.13, 0.33, 0.12), perceptual_roughness: 0.9, ..default() }),
        materials.add(StandardMaterial { base_color: Color::srgb(0.18, 0.4, 0.14), perceptual_roughness: 0.9, ..default() }),
    ];
    let mut placed = 0;
    let mut k = 0u32;
    while placed < 900 && k < 30_000 {
        k += 1;
        let i = (hash(k, 1, 77) * c.n() as f32) as usize % c.n();
        let side = if hash(k, 2, 77) < 0.5 { -1.0 } else { 1.0 };
        let wall_d = c.samples[i].wall[(side > 0.0) as usize];
        let lat = side * (wall_d + 8.0 + hash(k, 3, 77) * 35.0);
        let pos = c.point(i, lat);
        let at = c.locate(pos);
        if at.lateral.abs() < c.samples[at.index].wall[(at.lateral > 0.0) as usize] + 5.0 {
            continue;
        }
        let scale = 2.2 + hash(k, 4, 77) * 2.8;
        commands.spawn((crate::SessionEntity, Mesh3d(trunk_mesh.clone()), MeshMaterial3d(trunk.clone()), Transform::from_translation(pos + Vec3::Y * 1.5 * scale / 3.0).with_scale(Vec3::splat(scale / 3.0))));
        commands.spawn((
            crate::SessionEntity,
            Mesh3d(crown_mesh.clone()),
            MeshMaterial3d(leaves[(k % 2) as usize].clone()),
            Transform::from_translation(pos + Vec3::Y * (scale * 0.9 + 1.0)).with_scale(Vec3::new(scale, scale * 1.25, scale)),
        ));
        placed += 1;
    }
}
