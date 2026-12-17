//! The menu's kit: the palette, the faces, blades (the slanted shapes every button is cut as), glass panels, the
//! streaking backdrop, the swoosh between screens, the circuits drawn as lines of light, and the little ticks and
//! clicks. Everything here is cheap: a few small materials and flat nodes.

use bevy::asset::RenderAssetUsages;
use bevy::audio::{AudioPlayer, AudioSource, PlaybackSettings, Volume};
use bevy::ecs::system::SystemParam;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, Extent3d, TextureDimension, TextureFormat};
use bevy::shader::ShaderRef;
use bevy::ui_render::prelude::{MaterialNode, UiMaterial, UiMaterialPlugin};

// ---- The palette: night, with volt for what matters ----
/// Near black: type on a lit blade, the deepest shade
pub const INK: Color = Color::srgb(0.02, 0.025, 0.035);
/// Panels: dark glass over the scene
pub const GLASS: Color = Color::srgba(0.035, 0.042, 0.06, 0.84);
/// A blade at rest: darker glass
pub const SHADE: Color = Color::srgba(0.03, 0.035, 0.05, 0.72);
/// Hairlines and empty tracks
pub const HAIR: Color = Color::srgba(1.0, 1.0, 1.0, 0.10);
pub const TRACK: Color = Color::srgba(1.0, 1.0, 1.0, 0.12);
pub const TEXT: Color = Color::srgb(0.97, 0.97, 0.98);
pub const SUB: Color = Color::srgb(0.66, 0.70, 0.77);
pub const DIM: Color = Color::srgb(0.44, 0.47, 0.54);
pub const VOLT: Color = Color::srgb(0.8, 1.0, 0.0);
pub const KERB: Color = Color::srgb(1.0, 0.42, 0.1);
pub const RED: Color = Color::srgb(1.0, 0.18, 0.22);
pub const SKY: Color = Color::srgb(0.2, 0.72, 1.0);
pub const GOLD: Color = Color::srgb(1.0, 0.78, 0.15);

// ---- Faces, read from the system at start (never shipped) ----
static BODY_FONT: std::sync::OnceLock<Handle<Font>> = std::sync::OnceLock::new();
static DISPLAY_FONT: std::sync::OnceLock<Handle<Font>> = std::sync::OnceLock::new();

pub fn load_fonts(mut fonts: ResMut<Assets<Font>>) {
    for path in ["/System/Library/Fonts/SFNS.ttf", "/System/Library/Fonts/HelveticaNeue.ttc"] {
        if let Ok(bytes) = std::fs::read(path) {
            let _ = BODY_FONT.set(fonts.add(Font::from_bytes(bytes)));
            break;
        }
    }
    // A narrow, tall face for the big words, as painted on a pit wall
    for path in ["/System/Library/Fonts/Supplemental/DIN Condensed Bold.ttf", "/System/Library/Fonts/Supplemental/Impact.ttf", "/System/Library/Fonts/SFNS.ttf"] {
        if let Ok(bytes) = std::fs::read(path) {
            let _ = DISPLAY_FONT.set(fonts.add(Font::from_bytes(bytes)));
            break;
        }
    }
}

/// Body text: the system face
pub fn body(size: f32, weight: FontWeight) -> TextFont {
    TextFont { font: FontSource::Handle(BODY_FONT.get().cloned().unwrap_or_default()), font_size: FontSize::Px(size), weight, ..default() }
}

/// The big words: condensed, leaning forward
pub fn display(size: f32) -> TextFont {
    TextFont { font: FontSource::Handle(DISPLAY_FONT.get().cloned().unwrap_or_default()), font_size: FontSize::Px(size), weight: FontWeight::BOLD, style: FontStyle::Oblique(Some(12.0)), ..default() }
}

pub fn txt(s: impl Into<String>, size: f32, weight: FontWeight, c: Color) -> (Text, TextFont, TextColor) {
    (Text::new(s), body(size, weight), TextColor(c))
}

pub fn big(s: impl Into<String>, size: f32, c: Color) -> (Text, TextFont, TextColor) {
    (Text::new(s), display(size), TextColor(c))
}

// ---- Materials ----

#[derive(AsBindGroup, Asset, TypePath, Debug, Clone)]
pub struct BladeMat {
    #[uniform(0)]
    pub fill: LinearRgba,
    #[uniform(0)]
    pub hot: LinearRgba,
    /// slant (px), focus, accent bar (px), seed
    #[uniform(0)]
    pub a: Vec4,
    /// weave, top light, sheen, _
    #[uniform(0)]
    pub b: Vec4,
}

impl UiMaterial for BladeMat {
    fn fragment_shader() -> ShaderRef {
        "embedded://monzaire/menu/blade.wesl".into()
    }
}

#[derive(AsBindGroup, Asset, TypePath, Debug, Clone)]
pub struct StreakMat {
    /// streaks, left shade, bottom shade, speed
    #[uniform(0)]
    pub a: Vec4,
}

impl UiMaterial for StreakMat {
    fn fragment_shader() -> ShaderRef {
        "embedded://monzaire/menu/streaks.wesl".into()
    }
}

#[derive(AsBindGroup, Asset, TypePath, Debug, Clone)]
pub struct WipeMat {
    /// progress, direction
    #[uniform(0)]
    pub a: Vec4,
}

impl UiMaterial for WipeMat {
    fn fragment_shader() -> ShaderRef {
        "embedded://monzaire/menu/wipe.wesl".into()
    }
}

/// The shared pieces
#[derive(Resource)]
pub struct Art {
    pub tick: Handle<AudioSource>,
    pub click: Handle<AudioSource>,
}

/// Each circuit's line, drawn once
#[derive(Resource, Default)]
pub struct TrackArt(HashMap<String, Option<Handle<Image>>>);

impl TrackArt {
    pub fn get(&self, id: &str) -> Option<Handle<Image>> {
        self.0.get(id).cloned().flatten()
    }
}

#[derive(SystemParam)]
pub struct Kit<'w> {
    pub blades: ResMut<'w, Assets<BladeMat>>,
    pub streaks: ResMut<'w, Assets<StreakMat>>,
    pub images: ResMut<'w, Assets<Image>>,
    pub tracks: ResMut<'w, TrackArt>,
}

pub fn plugin(app: &mut App) {
    bevy::asset::embedded_asset!(app, "blade.wesl");
    bevy::asset::embedded_asset!(app, "streaks.wesl");
    bevy::asset::embedded_asset!(app, "wipe.wesl");
    app.add_plugins((UiMaterialPlugin::<BladeMat>::default(), UiMaterialPlugin::<StreakMat>::default(), UiMaterialPlugin::<WipeMat>::default()))
        .init_resource::<TrackArt>()
        .add_systems(PreStartup, load_fonts)
        .add_systems(Startup, setup_art);
}

fn setup_art(mut commands: Commands, mut sounds: ResMut<Assets<AudioSource>>) {
    commands.insert_resource(Art {
        tick: sounds.add(AudioSource { bytes: wav(&blip(1900.0, 1400.0, 0.035, 0.15)).into() }),
        click: sounds.add(AudioSource { bytes: wav(&blip(900.0, 2400.0, 0.08, 0.05)).into() }),
    });
}

// ---- Building blocks ----

pub fn full() -> Node {
    Node { position_type: PositionType::Absolute, left: Val::Px(0.0), right: Val::Px(0.0), top: Val::Px(0.0), bottom: Val::Px(0.0), ..default() }
}

/// A glass panel: dark, a hairline round it, a soft shadow under it
pub fn glass(node: Node) -> (Node, BackgroundColor, BorderColor, BoxShadow) {
    (
        Node { border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(4.0)), ..node },
        BackgroundColor(GLASS),
        BorderColor::all(HAIR),
        BoxShadow::new(Color::srgba(0.0, 0.0, 0.0, 0.45), Val::Px(0.0), Val::Px(12.0), Val::Px(0.0), Val::Px(30.0)),
    )
}

/// The blade a focusable thing is drawn on (its focus drives it)
#[derive(Component)]
pub struct BladeOf(pub usize);

/// Lays a blade under a node's content: spawn it first
pub fn blade(p: &mut ChildSpawnerCommands, kit: &mut Kit, slant: f32, fill: Color, hot: Color, accent: f32, sheen: f32, extra: impl Bundle) {
    let seed = (p.target_entity().index().index() % 97) as f32 * 0.137;
    let h = kit.blades.add(BladeMat { fill: fill.to_linear(), hot: hot.to_linear(), a: Vec4::new(slant, 0.0, accent, seed), b: Vec4::new(0.012, 0.16, sheen, 0.0) });
    p.spawn((MaterialNode(h), full(), extra));
}

/// The backdrop's streaks and shade (the first child of the root)
pub fn streaks(p: &mut ChildSpawnerCommands, kit: &mut Kit, strength: f32, left: f32, bottom: f32) {
    let h = kit.streaks.add(StreakMat { a: Vec4::new(strength, left, bottom, 1.0) });
    p.spawn((MaterialNode(h), full()));
}

/// A slim segmented bar that fills to `value` (0..1)
#[derive(Component)]
pub struct StatFill(pub f32);

pub fn stat_bar(p: &mut ChildSpawnerCommands, value: f32, colour: Color, height: f32) {
    p.spawn((Node { height: Val::Px(height), flex_grow: 1.0, overflow: Overflow::clip(), ..default() }, BackgroundColor(TRACK))).with_children(|b| {
        b.spawn((StatFill(value), Node { width: Val::Percent(0.0), height: Val::Percent(100.0), ..default() }, BackgroundColor(colour)));
        for n in 1..10 {
            b.spawn((Node { position_type: PositionType::Absolute, left: Val::Percent(n as f32 * 10.0), width: Val::Px(2.0), top: Val::Px(0.0), bottom: Val::Px(0.0), ..default() }, BackgroundColor(INK.with_alpha(0.85))));
        }
    });
}

/// A small label on a solid slanted chip
pub fn tag(p: &mut ChildSpawnerCommands, kit: &mut Kit, s: impl Into<String>, fill: Color, ink: Color, size: f32) {
    p.spawn(Node { padding: UiRect::new(Val::Px(size * 0.7), Val::Px(size * 0.8), Val::Px(size * 0.12), Val::Px(0.0)), align_self: AlignSelf::FlexStart, ..default() }).with_children(|t| {
        blade(t, kit, size * 0.5, fill, fill, 0.0, 0.0, ());
        t.spawn(big(s, size, ink));
    });
}

// ---- Sounds ----

/// A short blip: a quick sweep from `f0` to `f1` Hz with a snappy decay, a little noise for a click
fn blip(f0: f32, f1: f32, len: f32, noise: f32) -> Vec<f32> {
    let rate = 44_100.0;
    let n = (len * rate) as usize;
    let mut phase = 0.0f32;
    let mut seed = 0x1234_5678u32;
    (0..n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let f = f0 + (f1 - f0) * (1.0 - (1.0 - t).powi(3));
            phase += f / rate * std::f32::consts::TAU;
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            let r = (seed as f32 / u32::MAX as f32) * 2.0 - 1.0;
            let env = (1.0 - t).powi(3) * (t * 60.0).min(1.0);
            (phase.sin() * (1.0 - noise) + r * noise) * env * 0.8
        })
        .collect()
}

fn wav(samples: &[f32]) -> Vec<u8> {
    let rate = 44_100u32;
    let data = samples.len() as u32 * 2;
    let mut v = Vec::with_capacity(44 + data as usize);
    v.extend_from_slice(b"RIFF");
    v.extend_from_slice(&(36 + data).to_le_bytes());
    v.extend_from_slice(b"WAVEfmt ");
    v.extend_from_slice(&16u32.to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes());
    v.extend_from_slice(&rate.to_le_bytes());
    v.extend_from_slice(&(rate * 2).to_le_bytes());
    v.extend_from_slice(&2u16.to_le_bytes());
    v.extend_from_slice(&16u16.to_le_bytes());
    v.extend_from_slice(b"data");
    v.extend_from_slice(&data.to_le_bytes());
    for s in samples {
        v.extend_from_slice(&((s.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
    }
    v
}

/// A tick (focus) or a click (choose), quietly, under the engine volume
pub fn play(commands: &mut Commands, art: &Art, click: bool, volume: f32) {
    if volume <= 0.01 || std::env::var("MONZAIRE_MENU_SHOTS").is_ok() {
        return;
    }
    let h = if click { art.click.clone() } else { art.tick.clone() };
    commands.spawn((AudioPlayer(h), PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.12 * volume))));
}

// ---- Circuits as lines of light ----

/// The circuit's line (seen from above) drawn as a bright line in a volt glow, the start marked in volt
pub fn ribbon(points: &[Vec2], w: u32, h: u32, thick: f32) -> Image {
    let (wf, hf) = (w as f32, h as f32);
    let (min, max) = points.iter().fold((Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)), |(a, b), p| (a.min(*p), b.max(*p)));
    let span = (max - min).max(Vec2::splat(1.0));
    let margin = thick + 8.0;
    let k = ((wf - 2.0 * margin) / span.x).min((hf - 2.0 * margin) / span.y);
    let off = Vec2::new(wf, hf) / 2.0 - span * k / 2.0;
    // Seen from above: x mirrored, as the circuit's own maps are drawn
    let pts: Vec<Vec2> = points.iter().map(|p| {
        let q = off + (*p - min) * k;
        Vec2::new(wf - q.x, q.y)
    }).collect();
    let n = (w * h) as usize;
    let mut ink = vec![0f32; n];
    let mut road = vec![0f32; n];
        let stamp = |buf: &mut Vec<f32>, c: Vec2, r: f32| {
        let (x0, x1) = ((c.x - r - 1.0).floor().max(0.0) as i32, (c.x + r + 1.0).ceil().min(wf - 1.0) as i32);
        let (y0, y1) = ((c.y - r - 1.0).floor().max(0.0) as i32, (c.y + r + 1.0).ceil().min(hf - 1.0) as i32);
        for y in y0..=y1 {
            for x in x0..=x1 {
                let d = Vec2::new(x as f32 + 0.5, y as f32 + 0.5).distance(c);
                let cov = (r + 0.5 - d).clamp(0.0, 1.0);
                let i = (y as u32 * w + x as u32) as usize;
                if cov > buf[i] {
                    buf[i] = cov;
                }
            }
        }
    };
        let m = pts.len();
    for i in 0..m {
        let (a, b) = (pts[i], pts[(i + 1) % m]);
        let len = a.distance(b);
        let steps = (len / 1.0).ceil().max(1.0) as usize;
        for s in 0..steps {
            let c = a.lerp(b, s as f32 / steps as f32);
            stamp(&mut ink, c, thick + 4.0);
            stamp(&mut road, c, thick);
        }
    }
    let lin = |c: Color| c.to_srgba();
    let (ci, cr, cl) = (lin(VOLT), lin(TEXT), lin(VOLT));
    let mut data = vec![0u8; n * 4];
    for i in 0..n {
        let mut c = [ci.red, ci.green, ci.blue];
        let mut a = 0.0;
        let over = |c: &mut [f32; 3], a: &mut f32, col: Srgba, cov: f32| {
            for k in 0..3 {
                c[k] = c[k] * (1.0 - cov) + [col.red, col.green, col.blue][k] * cov;
            }
            *a = *a + cov * (1.0 - *a);
        };
        over(&mut c, &mut a, ci, ink[i] * 0.22);
        over(&mut c, &mut a, cr, road[i]);
        data[i * 4] = (c[0] * 255.0) as u8;
        data[i * 4 + 1] = (c[1] * 255.0) as u8;
        data[i * 4 + 2] = (c[2] * 255.0) as u8;
        data[i * 4 + 3] = (a.clamp(0.0, 1.0) * 255.0) as u8;
    }
    // The start: a chequered block across the road
    if m > 2 {
        let (p0, p1) = (pts[0], pts[1]);
        let dir = (p1 - p0).normalize_or_zero();
        let side = Vec2::new(-dir.y, dir.x);
        let cell = (thick * 0.5).max(5.0);
        for a in -2..2 {
            for b in -1..1 {
                let white = (a + b) % 2 == 0;
                for u in 0..cell as i32 {
                    for v in 0..cell as i32 {
                        let q = p0 + side * (a as f32 * cell + u as f32) + dir * (b as f32 * cell + v as f32);
                        let (x, y) = (q.x as i32, q.y as i32);
                        if x >= 0 && y >= 0 && (x as u32) < w && (y as u32) < h {
                            let i = (y as u32 * w + x as u32) as usize * 4;
                            let c = if white { cl } else { lin(INK) };
                            data[i] = (c.red * 255.0) as u8;
                            data[i + 1] = (c.green * 255.0) as u8;
                            data[i + 2] = (c.blue * 255.0) as u8;
                            data[i + 3] = 255;
                        }
                    }
                }
            }
        }
    }
    Image::new(Extent3d { width: w, height: h, depth_or_array_layers: 1 }, TextureDimension::D2, data, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD)
}

/// A circuit's ribbon (drawn the first time it is asked for); none for one without a line on disk
pub fn track_art(kit: &mut Kit, id: &str) -> Option<Handle<Image>> {
    if let Some(h) = kit.tracks.0.get(id) {
        return h.clone();
    }
    let h = crate::showroom::centreline(id).map(|(pts, ..)| kit.images.add(ribbon(&pts, 440, 300, 3.5)));
    kit.tracks.0.insert(id.to_string(), h.clone());
    h
}
