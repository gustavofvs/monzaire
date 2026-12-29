//! The circuit's meshes and the world around it: asphalt with kerbs and lines, grass, barriers, grandstands and trees.
//! Few materials and shared meshes, so it draws in a handful of batches on a weak GPU.

use crate::track::{Track, HALF_WIDTH, KERB_WIDTH, WALL_OFFSET};
use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

/// Small deterministic hash noise in 0..1
pub(crate) fn hash(x: u32, y: u32, seed: u32) -> f32 {
    let mut h = x.wrapping_mul(374_761_393) ^ y.wrapping_mul(668_265_263) ^ seed.wrapping_mul(2_147_483_647);
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    ((h ^ (h >> 16)) & 0xffff) as f32 / 65535.0
}

/// Value noise, smoothed, tiling over `size`
pub(crate) fn value_noise(x: f32, y: f32, period: u32, seed: u32) -> f32 {
    let (xi, yi) = (x.floor() as i64, y.floor() as i64);
    let (fx, fy) = (x - x.floor(), y - y.floor());
    let s = |t: f32| t * t * (3.0 - 2.0 * t);
    let at = |dx: i64, dy: i64| {
        let px = (xi + dx).rem_euclid(period as i64) as u32;
        let py = (yi + dy).rem_euclid(period as i64) as u32;
        hash(px, py, seed)
    };
    let (a, b, c, d) = (at(0, 0), at(1, 0), at(0, 1), at(1, 1));
    let (u, v) = (s(fx), s(fy));
    a + (b - a) * u + (c - a) * v + (a - b - c + d) * u * v
}

/// A tiling texture from a per-pixel colour function, with a repeating, filtered sampler
pub(crate) fn make_texture(size: u32, f: impl Fn(u32, u32) -> [u8; 4]) -> Image {
    let mut data = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            data.extend_from_slice(&f(x, y));
        }
    }
    let mut img = Image::new(
        Extent3d { width: size, height: size, depth_or_array_layers: 1 },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        anisotropy_clamp: 8,
        ..default()
    });
    img
}

pub(crate) fn asphalt_texture() -> Image {
    make_texture(256, |x, y| {
        let (fx, fy) = (x as f32, y as f32);
        let grain = hash(x, y, 7) * 0.5 + value_noise(fx / 4.0, fy / 4.0, 64, 3) * 0.5;
        let patch = value_noise(fx / 48.0, fy / 48.0, 6, 11);
        let v = 0.30 + 0.07 * grain + 0.05 * patch;
        let c = (v * 255.0) as u8;
        [c, c, (v * 1.03 * 255.0).min(255.0) as u8, 255]
    })
}

pub(crate) fn grass_texture() -> Image {
    make_texture(256, |x, y| {
        let (fx, fy) = (x as f32, y as f32);
        let blade = hash(x, y, 21);
        let clump = value_noise(fx / 16.0, fy / 16.0, 16, 5);
        let big = value_noise(fx / 64.0, fy / 64.0, 4, 9);
        let g = 0.32 + 0.12 * clump + 0.08 * blade + 0.06 * big;
        [(g * 0.45 * 255.0) as u8, (g * 255.0) as u8, (g * 0.28 * 255.0) as u8, 255]
    })
}

#[derive(Default)]
pub(crate) struct MeshBuilder {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    pub colors: Vec<[f32; 4]>,
    pub indices: Vec<u32>,
}

impl MeshBuilder {
    pub fn vertex(&mut self, p: Vec3, n: Vec3, uv: Vec2, c: [f32; 4]) -> u32 {
        self.positions.push(p.into());
        self.normals.push(n.into());
        self.uvs.push(uv.into());
        self.colors.push(c);
        (self.positions.len() - 1) as u32
    }

    pub fn build(self) -> Mesh {
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
            .with_inserted_indices(Indices::U32(self.indices))
    }
}

/// A flat strip along the track between two lateral offsets, `y` above the ground; `color(i)` per sample
#[allow(dead_code)]
fn strip(track: &Track, from: f64, to: f64, y: f32, uv_scale: f32, color: impl Fn(usize, f64) -> [f32; 4]) -> Mesh {
    let mut b = MeshBuilder::default();
    let m = track.points.len();
    let sp = track.spacing() as f32;
    for i in 0..=m {
        let k = i % m;
        let p = track.points[k];
        let l = track.left(k);
        let v = i as f32 * sp / uv_scale;
        let s = i as f64 * track.spacing();
        let pa = p + l * from;
        let pb = p + l * to;
        b.vertex(Vec3::new(pa.x as f32, y, pa.y as f32), Vec3::Y, Vec2::new(from as f32 / uv_scale, v), color(k, s));
        b.vertex(Vec3::new(pb.x as f32, y, pb.y as f32), Vec3::Y, Vec2::new(to as f32 / uv_scale, v), color(k, s));
    }
    for i in 0..m as u32 {
        let (a, bb, c, d) = (2 * i, 2 * i + 1, 2 * i + 2, 2 * i + 3);
        // Winding so the face points up whichever side is `from`
        if to > from { b.indices.extend_from_slice(&[a, c, bb, bb, c, d]) } else { b.indices.extend_from_slice(&[a, bb, c, bb, d, c]) }
    }
    b.build()
}

/// A vertical wall following the track at `offset`, facing the track, striped
#[allow(dead_code)]
fn wall(track: &Track, offset: f64, height: f32) -> Mesh {
    let mut b = MeshBuilder::default();
    let m = track.points.len();
    let sp = track.spacing();
    for i in 0..=m {
        let k = i % m;
        let p = track.points[k] + track.left(k) * offset;
        let l = track.left(k);
        let n = if offset > 0.0 { -l } else { l };
        let normal = Vec3::new(n.x as f32, 0.0, n.y as f32);
        let band = ((i as f64 * sp / 6.0) as i64) % 2 == 0;
        let c = if band { [0.85, 0.08, 0.08, 1.0] } else { [0.92, 0.92, 0.92, 1.0] };
        let v = (i as f64 * sp / 3.0) as f32;
        b.vertex(Vec3::new(p.x as f32, 0.0, p.y as f32), normal, Vec2::new(0.0, v), c);
        b.vertex(Vec3::new(p.x as f32, height, p.y as f32), normal, Vec2::new(1.0, v), c);
    }
    for i in 0..m as u32 {
        let (a, bb, c, d) = (2 * i, 2 * i + 1, 2 * i + 2, 2 * i + 3);
        if offset > 0.0 { b.indices.extend_from_slice(&[a, c, bb, bb, c, d]) } else { b.indices.extend_from_slice(&[a, bb, c, bb, d, c]) }
    }
    b.build()
}

#[allow(dead_code)]
pub fn spawn_world(
    track: &Track,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
) {
    let asphalt_tex = images.add(asphalt_texture());
    let grass_tex = images.add(grass_texture());
    let asphalt = materials.add(StandardMaterial {
        base_color_texture: Some(asphalt_tex),
        perceptual_roughness: 0.82,
        reflectance: 0.35,
        ..default()
    });
    let grass = materials.add(StandardMaterial { base_color_texture: Some(grass_tex), perceptual_roughness: 0.95, reflectance: 0.2, ..default() });
    let painted = materials.add(StandardMaterial { base_color: Color::WHITE, perceptual_roughness: 0.55, ..default() });

    // Grass: one big plane, its texture tiled every 8 m
    let mut ground = Mesh::from(Plane3d::default().mesh().size(4000.0, 4000.0));
    if let Some(bevy::mesh::VertexAttributeValues::Float32x2(uvs)) = ground.attribute_mut(Mesh::ATTRIBUTE_UV_0) {
        for uv in uvs.iter_mut() {
            uv[0] *= 500.0;
            uv[1] *= 500.0;
        }
    }
    commands.spawn((Mesh3d(meshes.add(ground)), MeshMaterial3d(grass), Transform::from_xyz(400.0, -0.02, 200.0)));

    // Asphalt, its texture every 10 m
    let white = |_: usize, _: f64| [1.0, 1.0, 1.0, 1.0];
    commands.spawn((Mesh3d(meshes.add(strip(track, -HALF_WIDTH, HALF_WIDTH, 0.0, 10.0, white))), MeshMaterial3d(asphalt)));

    // Edge lines
    for side in [-1.0, 1.0] {
        let (a, b) = (side * (HALF_WIDTH - 0.45), side * (HALF_WIDTH - 0.2));
        commands.spawn((Mesh3d(meshes.add(strip(track, a, b, 0.006, 1.0, white))), MeshMaterial3d(painted.clone())));
    }

    // Kerbs on the corners' both edges: red and white, every 3 m
    let kerb_color = move |_: usize, s: f64| if ((s / 3.0) as i64) % 2 == 0 { [0.86, 0.06, 0.06, 1.0] } else { [0.95, 0.95, 0.95, 1.0] };
    let tame = |c: [f32; 4]| [c[0] * 0.25 + 0.06, c[1] * 0.25 + 0.2, c[2] * 0.25 + 0.06, 1.0];
    let in_corner: Vec<bool> = (0..track.points.len())
        .map(|i| {
            let m = track.points.len();
            (-8i64..=8).any(|d| track.curvature[((i as i64 + d).rem_euclid(m as i64)) as usize].abs() > 1.0 / 220.0)
        })
        .collect();
    for side in [-1.0, 1.0] {
        let ic = in_corner.clone();
        let mesh = strip(track, side * HALF_WIDTH, side * (HALF_WIDTH + KERB_WIDTH), 0.012, 1.0, move |k, s| {
            let c = kerb_color(k, s);
            if ic[k] { c } else { tame(c) }
        });
        commands.spawn((Mesh3d(meshes.add(mesh)), MeshMaterial3d(painted.clone())));
    }

    // Start / finish line and the grid boxes
    let (start, yaw) = track.pose_at(0.0, 0.0);
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new((2.0 * HALF_WIDTH) as f32, 0.01, 1.0))),
        MeshMaterial3d(painted.clone()),
        Transform::from_xyz(start.x as f32, 0.008, start.z as f32).with_rotation(Quat::from_rotation_y(yaw as f32)),
    ));
    for k in 1..=10 {
        let (p, yaw) = track.pose_at(-(k as f64) * 8.0, if k % 2 == 0 { -2.6 } else { 2.6 });
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(2.4, 0.01, 0.25))),
            MeshMaterial3d(painted.clone()),
            Transform::from_xyz(p.x as f32, 0.008, p.z as f32).with_rotation(Quat::from_rotation_y(yaw as f32)),
        ));
    }

    // Barriers both sides
    let barrier = materials.add(StandardMaterial { base_color: Color::WHITE, perceptual_roughness: 0.6, ..default() });
    for side in [-1.0, 1.0] {
        commands.spawn((Mesh3d(meshes.add(wall(track, side * WALL_OFFSET, 1.1))), MeshMaterial3d(barrier.clone())));
    }

    // Grandstands along the main straight
    let stand = materials.add(StandardMaterial { base_color: Color::srgb(0.55, 0.57, 0.6), perceptual_roughness: 0.8, ..default() });
    let crowd_tex = images.add(make_texture(128, |x, y| {
        let r = hash(x / 2, y / 2, 33);
        let palette = [[30, 40, 140], [200, 30, 40], [240, 200, 30], [230, 230, 230], [40, 40, 40], [60, 120, 200]];
        let c = palette[(r * palette.len() as f32) as usize % palette.len()];
        [c[0], c[1], c[2], 255]
    }));
    let crowd = materials.add(StandardMaterial { base_color_texture: Some(crowd_tex), perceptual_roughness: 0.9, ..default() });
    let roof = materials.add(StandardMaterial { base_color: Color::srgb(0.08, 0.1, 0.18), metallic: 0.6, perceptual_roughness: 0.4, ..default() });
    for s in [60.0, 160.0, 260.0, 360.0] {
        let (p, yaw) = track.pose_at(s, WALL_OFFSET + 9.0);
        let rot = Quat::from_rotation_y(yaw as f32);
        let base = Vec3::new(p.x as f32, 0.0, p.z as f32);
        let right = rot * Vec3::X; // away from the track (the stands are on its left)
        for step in 0..6 {
            let h = 1.2 + step as f32 * 1.4;
            let pos = base + right * (step as f32 * 1.6) + Vec3::Y * (h * 0.5);
            commands.spawn((Mesh3d(meshes.add(Cuboid::new(1.6, h, 80.0))), MeshMaterial3d(stand.clone()), Transform::from_translation(pos).with_rotation(rot)));
            let crowd_pos = base + right * (step as f32 * 1.6) + Vec3::Y * (h + 0.4);
            commands.spawn((Mesh3d(meshes.add(Cuboid::new(1.2, 0.8, 79.0))), MeshMaterial3d(crowd.clone()), Transform::from_translation(crowd_pos).with_rotation(rot)));
        }
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(11.0, 0.3, 82.0))),
            MeshMaterial3d(roof.clone()),
            Transform::from_translation(base + right * 4.0 + Vec3::Y * 12.5).with_rotation(rot * Quat::from_rotation_z(-0.12)),
        ));
    }

    // Pit building on the other side of the straight
    let pit = materials.add(StandardMaterial { base_color: Color::srgb(0.9, 0.9, 0.92), perceptual_roughness: 0.5, ..default() });
    let glass = materials.add(StandardMaterial { base_color: Color::srgb(0.05, 0.08, 0.12), metallic: 0.9, perceptual_roughness: 0.08, ..default() });
    let (p, yaw) = track.pose_at(200.0, -(WALL_OFFSET + 14.0));
    let rot = Quat::from_rotation_y(yaw as f32);
    let base = Vec3::new(p.x as f32, 0.0, p.z as f32);
    commands.spawn((Mesh3d(meshes.add(Cuboid::new(16.0, 9.0, 300.0))), MeshMaterial3d(pit), Transform::from_translation(base + Vec3::Y * 4.5).with_rotation(rot)));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(16.2, 2.6, 298.0))),
        MeshMaterial3d(glass),
        Transform::from_translation(base + Vec3::Y * 6.6).with_rotation(rot),
    ));

    // Trees: two shared meshes and materials, placed outside the barriers
    let trunk_mesh = meshes.add(Cylinder::new(0.25, 3.0));
    let crown_mesh = meshes.add(Sphere::new(1.0).mesh().ico(2).unwrap());
    let trunk = materials.add(StandardMaterial { base_color: Color::srgb(0.3, 0.2, 0.12), perceptual_roughness: 1.0, ..default() });
    let leaves = [
        materials.add(StandardMaterial { base_color: Color::srgb(0.13, 0.33, 0.12), perceptual_roughness: 0.9, ..default() }),
        materials.add(StandardMaterial { base_color: Color::srgb(0.18, 0.4, 0.14), perceptual_roughness: 0.9, ..default() }),
        materials.add(StandardMaterial { base_color: Color::srgb(0.1, 0.27, 0.1), perceptual_roughness: 0.9, ..default() }),
    ];
    let mut placed = 0;
    let mut k = 0u32;
    while placed < 700 && k < 20_000 {
        k += 1;
        let x = -300.0 + hash(k, 1, 77) as f64 * 1400.0;
        let z = -500.0 + hash(k, 2, 77) as f64 * 1400.0;
        let d = track.locate(x, z).lateral.abs();
        if d < WALL_OFFSET + 18.0 {
            continue;
        }
        let scale = 2.2 + hash(k, 3, 77) * 2.8;
        let pos = Vec3::new(x as f32, 0.0, z as f32);
        commands.spawn((Mesh3d(trunk_mesh.clone()), MeshMaterial3d(trunk.clone()), Transform::from_translation(pos + Vec3::Y * 1.5 * scale / 3.0).with_scale(Vec3::splat(scale / 3.0))));
        commands.spawn((
            Mesh3d(crown_mesh.clone()),
            MeshMaterial3d(leaves[(k % 3) as usize].clone()),
            Transform::from_translation(pos + Vec3::Y * (scale * 0.9 + 1.0)).with_scale(Vec3::new(scale, scale * 1.25, scale)),
        ));
        placed += 1;
    }
}
