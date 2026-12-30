//! The picture: the graphics presets (from light enough for a weak laptop to everything on), the sky and its
//! reflections, the colour grade, and the speed effects that make the onboard cameras feel fast.

use crate::menu::Settings;
use crate::{CameraMode, CarState, MainCamera};
use bevy::anti_alias::fxaa::Fxaa;
use bevy::asset::RenderAssetUsages;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::light::{CascadeShadowConfigBuilder, DirectionalLightShadowMap, GeneratedEnvironmentMapLight, Skybox};
use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::post_process::bloom::Bloom;
use bevy::post_process::effect_stack::{ChromaticAberration, Vignette};
use bevy::post_process::motion_blur::MotionBlur;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor, TextureViewDimension};
use bevy::render::view::{ColorGrading, ColorGradingGlobal, ColorGradingSection, Msaa};

/// Where the sun is (the light's rotation, as `setup` spawns it)
pub fn sun_rotation() -> Quat {
    Quat::from_euler(EulerRot::YXZ, 0.9, -0.85, 0.0)
}

/// The sky as a small cubemap, painted on the CPU once: deep blue overhead, a pale warm haze at the horizon (the
/// fog's colour, so the far scenery melts into it), a glow round the sun, and a dull ground below. It is drawn
/// behind everything and, filtered on the GPU, lights and reflects off the cars.
pub fn sky(images: &mut Assets<Image>) -> Handle<Image> {
    if toon() {
        return toon_sky(images);
    }
    let n = 256u32;
    let sun = sun_rotation() * Vec3::Z;
    let zenith = Vec3::new(0.16, 0.36, 0.78);
    let upper = Vec3::new(0.36, 0.58, 0.9);
    let horizon = Vec3::new(0.78, 0.84, 0.9);
    let ground = Vec3::new(0.32, 0.31, 0.29);
    let mut data = Vec::with_capacity((n * n * 6 * 4) as usize);
    for face in 0..6 {
        for y in 0..n {
            for x in 0..n {
                let u = 2.0 * (x as f32 + 0.5) / n as f32 - 1.0;
                let v = 2.0 * (y as f32 + 0.5) / n as f32 - 1.0;
                let d = match face {
                    0 => Vec3::new(1.0, -v, -u),
                    1 => Vec3::new(-1.0, -v, u),
                    2 => Vec3::new(u, 1.0, v),
                    3 => Vec3::new(u, -1.0, -v),
                    4 => Vec3::new(u, -v, 1.0),
                    _ => Vec3::new(-u, -v, -1.0),
                }
                .normalize();
                let h = d.y;
                let mut c = if h >= 0.0 {
                    let t = h.powf(0.45);
                    if t < 0.5 { horizon.lerp(upper, t / 0.5) } else { upper.lerp(zenith, (t - 0.5) / 0.5) }
                } else {
                    horizon.lerp(ground, (-h * 6.0).min(1.0))
                };
                let s = d.dot(sun).max(0.0);
                c += Vec3::new(1.0, 0.86, 0.62) * (s.powf(8.0) * 0.25 + s.powf(64.0) * 0.5);
                if s > 0.9993 {
                    c = Vec3::ONE;
                }
                for k in 0..3 {
                    data.push((c[k].clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0) as u8);
                }
                data.push(255);
            }
        }
    }
    let mut img = Image::new(Extent3d { width: n, height: n, depth_or_array_layers: 6 }, TextureDimension::D2, data, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD);
    img.texture_view_descriptor = Some(TextureViewDescriptor { dimension: Some(TextureViewDimension::Cube), ..default() });
    images.add(img)
}

/// Smooth value noise on a plane, for the clouds
fn noise2(p: Vec2) -> f32 {
    let hash = |x: i32, y: i32| {
        let mut h = (x as u32).wrapping_mul(374_761_393) ^ (y as u32).wrapping_mul(668_265_263);
        h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
        ((h ^ (h >> 16)) & 0xffff) as f32 / 65535.0
    };
    let i = p.floor();
    let f = p - i;
    let u = f * f * (Vec2::splat(3.0) - 2.0 * f);
    let (x, y) = (i.x as i32, i.y as i32);
    let a = hash(x, y) + (hash(x + 1, y) - hash(x, y)) * u.x;
    let b = hash(x, y + 1) + (hash(x + 1, y + 1) - hash(x, y + 1)) * u.x;
    a + (b - a) * u.y
}

fn fbm(p: Vec2) -> f32 {
    let (mut v, mut amp, mut q) = (0.0, 0.5, p);
    for _ in 0..4 {
        v += noise2(q) * amp;
        q = q * 2.03 + Vec2::new(17.1, 9.4);
        amp *= 0.5;
    }
    v
}

/// The stylised sky: a clean gradient from a saturated blue overhead to a pale horizon (the fog's colour), a sun
/// with a hard edge and a soft halo, and flat-shaded cumulus with crisp edges, lit white on top and lavender below.
/// Painted once on the CPU
fn toon_sky(images: &mut Assets<Image>) -> Handle<Image> {
    let n = 768u32;
    let sun = sun_rotation() * Vec3::Z;
    let zenith = Vec3::new(0.10, 0.34, 0.86);
    let upper = Vec3::new(0.30, 0.56, 0.94);
    let horizon = Vec3::new(0.80, 0.87, 0.96);
    let ground = Vec3::new(0.46, 0.50, 0.46);
    let cloud_lit = Vec3::new(1.0, 0.99, 0.96);
    let cloud_shade = Vec3::new(0.70, 0.72, 0.88);
    let mut data = Vec::with_capacity((n * n * 6 * 4) as usize);
    for face in 0..6 {
        for y in 0..n {
            for x in 0..n {
                let u = 2.0 * (x as f32 + 0.5) / n as f32 - 1.0;
                let v = 2.0 * (y as f32 + 0.5) / n as f32 - 1.0;
                let d = match face {
                    0 => Vec3::new(1.0, -v, -u),
                    1 => Vec3::new(-1.0, -v, u),
                    2 => Vec3::new(u, 1.0, v),
                    3 => Vec3::new(u, -1.0, -v),
                    4 => Vec3::new(u, -v, 1.0),
                    _ => Vec3::new(-u, -v, -1.0),
                }
                .normalize();
                let h = d.y;
                let mut c = if h >= 0.0 {
                    let t = h.powf(0.5);
                    if t < 0.45 { horizon.lerp(upper, t / 0.45) } else { upper.lerp(zenith, ((t - 0.45) / 0.55).min(1.0)) }
                } else {
                    horizon.lerp(ground, (-h * 8.0).min(1.0))
                };
                let s = d.dot(sun).max(0.0);
                c += Vec3::new(1.0, 0.9, 0.7) * (s.powf(12.0) * 0.22);
                if h > 0.02 {
                    // Clouds on a flat layer overhead: a coverage field cut with a narrow edge, a second sample
                    // towards the sun shading their undersides
                    let p = Vec2::new(d.x, d.z) / (h + 0.12) * 1.6;
                    let k = fbm(p);
                    let cover = ((k - 0.56) / 0.04).clamp(0.0, 1.0);
                    if cover > 0.0 {
                        let toward = Vec2::new(sun.x, sun.z).normalize_or_zero() * 0.12;
                        let lit = ((fbm(p + toward) - k + 0.02) / 0.02).clamp(0.0, 1.0);
                        let cc = cloud_shade.lerp(cloud_lit, 1.0 - lit * 0.85);
                        let fade = ((h - 0.02) / 0.12).clamp(0.0, 1.0);
                        c = c.lerp(cc.lerp(horizon, 1.0 - fade), cover * fade);
                    }
                }
                if s > 0.9994 {
                    c = Vec3::new(1.0, 0.98, 0.9);
                } else if s > 0.999 {
                    c = c.lerp(Vec3::new(1.0, 0.95, 0.8), 0.7);
                }
                for k in 0..3 {
                    data.push((c[k].clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0) as u8);
                }
                data.push(255);
            }
        }
    }
    let mut img = Image::new(Extent3d { width: n, height: n, depth_or_array_layers: 6 }, TextureDimension::D2, data, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD);
    img.texture_view_descriptor = Some(TextureViewDescriptor { dimension: Some(TextureViewDimension::Cube), ..default() });
    images.add(img)
}

/// Stormy Dark Fantasy twilight sky cubemap for Rodovia: luminous silver-slate storm clouds, moody gothic indigo
/// zenith, misty silver horizon and a glowing crimson Blood Moon aura — atmospheric and well-lit, never pitch black.
pub fn dark_fantasy_sky(images: &mut Assets<Image>, night: bool) -> Handle<Image> {
    let n = 256u32;
    let moon_dir = Vec3::new(0.28, 0.34, 0.89).normalize();
    let (zenith, mid, horizon, ground, cloud_hi, cloud_lo) = if night {
        (
            Vec3::new(0.06, 0.08, 0.13),
            Vec3::new(0.13, 0.17, 0.24),
            Vec3::new(0.26, 0.30, 0.36),
            Vec3::new(0.07, 0.08, 0.10),
            Vec3::new(0.36, 0.40, 0.46),
            Vec3::new(0.09, 0.11, 0.15),
        )
    } else {
        (
            Vec3::new(0.13, 0.17, 0.23),
            Vec3::new(0.25, 0.30, 0.37),
            Vec3::new(0.45, 0.50, 0.56),
            Vec3::new(0.14, 0.16, 0.18),
            Vec3::new(0.60, 0.64, 0.68),
            Vec3::new(0.18, 0.22, 0.27),
        )
    };
    let mut data = Vec::with_capacity((n * n * 6 * 4) as usize);
    for face in 0..6 {
        for y in 0..n {
            for x in 0..n {
                let u = 2.0 * (x as f32 + 0.5) / n as f32 - 1.0;
                let v = 2.0 * (y as f32 + 0.5) / n as f32 - 1.0;
                let d = match face {
                    0 => Vec3::new(1.0, -v, -u),
                    1 => Vec3::new(-1.0, -v, u),
                    2 => Vec3::new(u, 1.0, v),
                    3 => Vec3::new(u, -1.0, -v),
                    4 => Vec3::new(u, -v, 1.0),
                    _ => Vec3::new(-u, -v, -1.0),
                }
                .normalize();
                let h = d.y;
                let mut c = if h >= 0.0 {
                    let t = h.powf(0.48);
                    if t < 0.48 { horizon.lerp(mid, t / 0.48) } else { mid.lerp(zenith, ((t - 0.48) / 0.52).min(1.0)) }
                } else {
                    horizon.lerp(ground, (-h * 5.0).min(1.0))
                };
                if h > 0.01 {
                    let p = Vec2::new(d.x, d.z) / (h + 0.18) * 1.35;
                    let k = fbm(p);
                    let k2 = fbm(p * 2.1 + Vec2::new(4.3, -2.7));
                    let storm = ((k * 0.65 + k2 * 0.35 - 0.34) / 0.38).clamp(0.0, 1.0);
                    let edge_lit = ((k2 - k + 0.15) * 2.2).clamp(0.0, 1.0);
                    let cc = cloud_lo.lerp(cloud_hi, edge_lit);
                    let fade = ((h - 0.01) / 0.16).clamp(0.0, 1.0);
                    c = c.lerp(cc, storm * fade * 0.85);
                }
                let m = d.dot(moon_dir).max(0.0);
                c += Vec3::new(0.95, 0.28, 0.16) * (m.powf(14.0) * 0.45 + m.powf(96.0) * 0.78);
                if m > 0.9960 {
                    let rim = ((m - 0.9960) / 0.0040).clamp(0.0, 1.0);
                    let crater = 0.76 + 0.24 * fbm(Vec2::new(d.x * 42.0, d.y * 42.0));
                    let disc = Vec3::new(1.0, 0.40, 0.24) * crater;
                    c = c.lerp(disc, rim.sqrt());
                }
                for k in 0..3 {
                    data.push((c[k].clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0) as u8);
                }
                data.push(255);
            }
        }
    }
    let mut img = Image::new(Extent3d { width: n, height: n, depth_or_array_layers: 6 }, TextureDimension::D2, data, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD);
    img.texture_view_descriptor = Some(TextureViewDescriptor { dimension: Some(TextureViewDimension::Cube), ..default() });
    images.add(img)
}

/// The sky's handle, made once
#[derive(Resource)]
pub struct SkyMap(pub Handle<Image>);

/// The grade: richer colour, a little more contrast, warm highlights, cool shadows. A film look, not a filter
pub fn grade() -> ColorGrading {
    ColorGrading {
        global: ColorGradingGlobal { post_saturation: 1.04, ..default() },
        shadows: ColorGradingSection { saturation: 1.0, contrast: 1.06, lift: -0.01, ..default() },
        midtones: ColorGradingSection { saturation: 1.05, contrast: 1.12, ..default() },
        highlights: ColorGradingSection { saturation: 1.0, gain: 1.04, ..default() },
    }
}

fn fog() -> DistanceFog {
    DistanceFog {
        color: Color::srgba(0.72, 0.8, 0.9, 1.0),
        directional_light_color: Color::srgba(1.0, 0.9, 0.7, 0.55),
        directional_light_exponent: 24.0,
        falloff: FogFalloff::from_visibility_colors(2600.0, Color::srgb(0.45, 0.55, 0.68), Color::srgb(0.82, 0.86, 0.93)),
    }
}

/// The settings onto the driving camera and the sun
/// `MONZAIRE_NO=bloom,mblur,fog,fx,env,aa,shadows`: features turned off for measuring what each costs
pub fn off(what: &str) -> bool {
    std::env::var("MONZAIRE_NO").is_ok_and(|v| v.split(',').any(|w| w == what))
}

/// Whether the stylised toon look is on (opt-in via `MONZAIRE_TOON=1`; default is realistic PBR with reflections & bloom)
pub fn toon() -> bool {
    std::env::var("MONZAIRE_TOON").is_ok() && !off("toon")
}

/// The stylised look's fog: a clean blue-grey haze that swallows the far scenery into the sky's horizon, with no
/// sun glow (that would fetch the shadow map again for every pixel)
fn toon_fog() -> DistanceFog {
    DistanceFog {
        color: Color::srgb(0.70, 0.80, 0.92),
        directional_light_color: Color::NONE,
        directional_light_exponent: 8.0,
        falloff: FogFalloff::from_visibility_colors(1900.0, Color::srgb(0.52, 0.64, 0.82), Color::srgb(0.80, 0.87, 0.96)),
    }
}

/// The stylised look on the driving camera: no reflections, bloom, motion blur or colour fringes; the ink pass does
/// the outlines and the grade, FXAA smooths them. One or two shadow cascades over the near ground, where a car's
/// shadow reads; past that the bands of sun do the work
fn apply_toon(commands: &mut Commands, cam: Entity, sun: Option<Entity>, settings: &Settings, sky: Option<&SkyMap>) {
    let mut e = commands.entity(cam);
    e.remove::<(Bloom, MotionBlur, ChromaticAberration, GeneratedEnvironmentMapLight)>();
    e.insert((Tonemapping::None, ColorGrading::default(), Msaa::Off, crate::toon::Ink::default()));
    // The ink reads the depth buffer
    e.insert(Camera3d { depth_texture_usages: (bevy::render::render_resource::TextureUsages::RENDER_ATTACHMENT | bevy::render::render_resource::TextureUsages::TEXTURE_BINDING).into(), ..default() });
    if settings.aa >= 1 {
        e.insert(Fxaa::default());
    } else {
        e.remove::<Fxaa>();
    }
    if settings.fog {
        e.insert(toon_fog());
    } else {
        e.remove::<DistanceFog>();
    }
    // No vignette: on the 8-bit picture its dark falloff bands into rings, and onboard it closed in on the view.
    // The speed streaks carry the sense of speed
    e.remove::<Vignette>();
    match sky {
        Some(s) => {
            e.insert(Skybox { image: Some(s.0.clone()), brightness: 1000.0, ..default() });
        }
        None => {
            e.remove::<Skybox>();
        }
    }
    // For what stays on the standard material (the steering wheel): plain sky light
    commands.insert_resource(GlobalAmbientLight { color: Color::srgb(0.85, 0.9, 1.0), brightness: 900.0, ..default() });
    let (size, cascades, reach) = match settings.shadow_q {
        1 => (1024, 1, 45.0),
        2 => (2048, 1, 70.0),
        3 => (2048, 2, 110.0),
        _ => (2048, 2, 160.0),
    };
    commands.insert_resource(DirectionalLightShadowMap { size });
    if let Some(sun) = sun {
        commands.entity(sun).insert(CascadeShadowConfigBuilder { num_cascades: cascades, first_cascade_far_bound: 22.0, maximum_distance: reach, ..default() }.build());
    }
}

pub fn apply(commands: &mut Commands, cam: Entity, sun: Option<Entity>, settings: &Settings, sky: Option<&SkyMap>) {
    if toon() {
        let mut s2 = settings.clone();
        if off("fog") { s2.fog = false; }
        if off("fx") { s2.speed_fx = false; }
        if off("aa") { s2.aa = 0; }
        if off("shadows") { s2.shadow_q = 1; }
        apply_toon(commands, cam, sun, &s2, sky);
        return;
    }
    let mut s2 = settings.clone();
    if off("bloom") { s2.bloom = false; }
    if off("mblur") { s2.motion_blur = false; }
    if off("fog") { s2.fog = false; }
    if off("fx") { s2.speed_fx = false; }
    if off("env") { s2.reflections = false; }
    if off("aa") { s2.aa = 0; }
    if off("shadows") { s2.shadow_q = 1; }
    let settings = &s2;
    let cinema = settings.quality == 4;
    let mut e = commands.entity(cam);
    e.insert((
        Tonemapping::TonyMcMapface,
        if cinema {
            ColorGrading {
                global: ColorGradingGlobal { post_saturation: 1.12, exposure: 0.14, ..default() },
                shadows: ColorGradingSection { saturation: 1.04, contrast: 1.10, lift: -0.008, ..default() },
                midtones: ColorGradingSection { saturation: 1.08, contrast: 1.16, ..default() },
                highlights: ColorGradingSection { saturation: 1.06, gain: 1.10, ..default() },
            }
        } else {
            grade()
        },
    ));
    e.insert(match settings.aa {
        2 => Msaa::Sample4,
        _ => Msaa::Off,
    });
    if settings.aa == 1 {
        e.insert(Fxaa::default());
    } else {
        e.remove::<Fxaa>();
    }
    if settings.bloom {
        e.insert(if cinema {
            Bloom { intensity: 0.24, low_frequency_boost: 0.72, low_frequency_boost_curvature: 0.95, ..Bloom::NATURAL }
        } else {
            Bloom { intensity: 0.14, low_frequency_boost: 0.62, ..Bloom::NATURAL }
        });
    } else {
        e.remove::<Bloom>();
    }
    if settings.motion_blur {
        e.insert(MotionBlur { shutter_angle: 0.0, samples: if cinema { 8 } else if settings.quality >= 3 { 6 } else { 3 } });
    } else {
        e.remove::<MotionBlur>();
    }
    if settings.fog {
        e.insert(fog());
    } else {
        e.remove::<DistanceFog>();
    }
    if settings.speed_fx {
        e.insert((Vignette { intensity: 0.0, radius: 0.9, smoothness: 3.0, roundness: 1.6, ..default() }, ChromaticAberration { intensity: 0.0, max_samples: if cinema { 8 } else { 6 }, ..default() }));
    } else {
        e.remove::<(Vignette, ChromaticAberration)>();
    }
    match sky {
        Some(s) => {
            e.insert(Skybox { image: Some(s.0.clone()), brightness: if cinema { 1300.0 } else { 1150.0 }, ..default() });
            if settings.reflections {
                e.insert(GeneratedEnvironmentMapLight { environment_map: s.0.clone(), intensity: if cinema { 460.0 } else { 320.0 }, ..default() });
            } else {
                e.remove::<GeneratedEnvironmentMapLight>();
            }
        }
        None => {
            e.remove::<(Skybox, GeneratedEnvironmentMapLight)>();
        }
    }
    commands.insert_resource(GlobalAmbientLight { color: Color::srgb(0.86, 0.90, 0.98), brightness: if settings.reflections { if cinema { 420.0 } else { 340.0 } } else { 750.0 }, ..default() });
    let (size, cascades, reach) = if cinema {
        (4096, 4, 320.0)
    } else {
        match settings.shadow_q {
            1 => (1024, 1, 60.0),
            2 => (2048, 2, 110.0),
            3 => (2048, 2, 160.0),
            _ => (4096, 3, 240.0),
        }
    };
    commands.insert_resource(DirectionalLightShadowMap { size });
    if let Some(sun) = sun {
        commands.entity(sun).insert(CascadeShadowConfigBuilder { num_cascades: cascades, first_cascade_far_bound: 16.0, maximum_distance: reach, ..default() }.build());
    }
}

/// How fast it feels: 0 below 60 km/h, 1 at 290+ km/h
fn rush(speed_ms: f32) -> f32 {
    ((speed_ms - 16.0) / 64.0).clamp(0.0, 1.0)
}

fn onboard(mode: CameraMode) -> bool {
    matches!(mode, CameraMode::Cockpit | CameraMode::TCam | CameraMode::Nose)
}

/// Absurd sense-of-speed post-processing: crisp motion blur, peripheral tunnel vignette and chromatic split at speed
pub fn speed_post(car: Res<CarState>, mode: Res<CameraMode>, settings: Res<Settings>, mut cam: Query<(Option<&mut MotionBlur>, Option<&mut Vignette>, Option<&mut ChromaticAberration>), With<MainCamera>>) {
    let Ok((blur, vig, ca)) = cam.single_mut() else { return };
    let r = rush(car.speed_ms);
    let inside = onboard(*mode);
    if let Some(mut b) = blur {
        b.shutter_angle = match *mode {
            CameraMode::TV => 0.0,
            CameraMode::Chase => 0.18 + 0.52 * r * r,
            _ => 0.30 + 0.60 * r,
        };
    }
    if !settings.speed_fx {
        return;
    }
    if let Some(mut v) = vig {
        v.intensity = if inside { 0.22 + 0.55 * r * r } else { 0.08 + 0.38 * r * r };
    }
    if let Some(mut c) = ca {
        c.intensity = if inside { 0.004 + 0.024 * r * r } else { 0.016 * r * r };
    }
}

/// A streak of air: hangs still in the world, stretched along the car's path, fading in with speed
#[derive(Component)]
pub struct Streak;

const STREAKS: usize = 76;

/// Thin luminous speed streaks around the camera that the car flies through for an exhilarating warp-speed rush
#[allow(clippy::too_many_arguments)]
pub fn speed_streaks(
    mut commands: Commands,
    car: Res<CarState>,
    mode: Res<CameraMode>,
    settings: Res<Settings>,
    cam: Query<&Transform, (With<MainCamera>, Without<Streak>)>,
    mut streaks: Query<(&mut Transform, &mut Visibility, &MeshMaterial3d<StandardMaterial>), With<Streak>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut seed: Local<u32>,
    mut shown: Local<f32>,
) {
    let Ok(cam) = cam.single() else { return };
    let mut rnd = || {
        *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (*seed >> 8) as f32 / (1u32 << 24) as f32
    };
    if streaks.is_empty() {
        let mesh = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
        let mat = materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 0.94, 0.84, 0.0),
            emissive: LinearRgba::rgb(2.2, 2.0, 1.8),
            unlit: true,
            alpha_mode: AlphaMode::Add,
            ..default()
        });
        for _ in 0..STREAKS {
            commands.spawn((crate::SessionEntity, Streak, Mesh3d(mesh.clone()), MeshMaterial3d(mat.clone()), Transform::from_translation(Vec3::splat(-1e4)), Visibility::Hidden, bevy::light::NotShadowCaster));
        }
        return;
    }
    let r = rush(car.speed_ms);
    let fwd = (car.rotation * Vec3::Z).normalize();
    let on = settings.speed_fx && r > 0.18 && *mode != CameraMode::TV;
    let alpha = ((r - 0.18) / 0.82).clamp(0.0, 1.0).powf(1.25) * if *mode == CameraMode::Cockpit { 0.36 } else { 0.24 };
    let len = 1.0 + car.speed_ms * 0.075;
    for (mut t, mut vis, _) in &mut streaks {
        if !on {
            *vis = Visibility::Hidden;
            continue;
        }
        let rel = t.translation - cam.translation;
        let ahead = rel.dot(fwd);
        let side = (rel - fwd * ahead).length();
        if ahead < -2.0 || ahead > 75.0 || side > 10.5 || side < 1.1 {
            let a = rnd() * std::f32::consts::TAU;
            let rad = 2.0 + rnd() * 6.2;
            let right = fwd.cross(Vec3::Y).normalize_or(Vec3::X);
            let up = right.cross(fwd);
            let off = right * a.cos() * rad + up * (a.sin() * rad * 0.55).max(-0.5);
            t.translation = cam.translation + fwd * (14.0 + rnd() * 55.0) + off;
        }
        t.rotation = Quat::from_rotation_arc(Vec3::Z, fwd);
        t.scale = Vec3::new(0.015, 0.015, len);
        *vis = Visibility::Visible;
    }
    if on && (alpha - *shown).abs() > 0.01 {
        if let Some((_, _, m)) = streaks.iter().next() {
            if let Some(mut mat) = materials.get_mut(&m.0) {
                mat.base_color = Color::srgba(1.0, 0.94, 0.84, alpha);
            }
        }
        *shown = alpha;
    }
}

/// Small things far away (barrier tyres, flags, parked trucks, fence panels) stop being drawn past a distance that
/// grows with the quality: a circuit model holds millions of vertices in them, and from 400 m they are a few pixels.
/// Roads, terrain and buildings, anything big, are always drawn
pub fn cull_far_props(mut commands: Commands, settings: Res<Settings>, added: Query<(Entity, &bevy::camera::primitives::Aabb, &GlobalTransform), (Added<bevy::camera::primitives::Aabb>, Without<bevy::camera::visibility::VisibilityRange>)>) {
    let far = match settings.quality {
        0 => 220.0,
        1 => 350.0,
        2 => 550.0,
        _ => 900.0,
    };
    for (e, aabb, gt) in &added {
        let size = (Vec3::from(aabb.half_extents) * gt.compute_transform().scale.abs()).max_element() * 2.0;
        if size < 20.0 {
            commands.entity(e).insert(bevy::camera::visibility::VisibilityRange { start_margin: 0.0..0.0, end_margin: far..far * 1.1, use_aabb: true });
        }
    }
}
