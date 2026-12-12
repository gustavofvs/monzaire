//! The driving HUD: small, dark and in 3D.
//! The car panels are drawn into textures and hung on plates in front of the driving camera, tilted towards the
//! middle of the screen and swaying a touch with the car's G forces. They are real 3D, but cost no extra camera or
//! render pass: every extra 3D view would redraw the sun's shadows.
//!  - right plate: shift lights, gear (it pops on a shift), speed, revs, pedals and the hybrid's charge
//!  - left plate: the four tyres (temperature as colour, wear as a bar, a coral rim while one slides) and a G meter
//!  - a 3D map: the whole circuit as a small floating model in the bottom-left corner, turning with the car, which is
//!    a glowing dot on it
//!  - a proximity radar, top centre, that only grows in while another car is within 25 m, with a sweep turning in it
//!    and coral glows on the screen edge a car is alongside
//! Everything is the player's own: each part can be switched off, and the accent, size, glass and motion are settings.
use crate::lc_track::Circuit;
use crate::menu::Settings;
use crate::{CarState, Drive, MainCamera};
use bevy::asset::RenderAssetUsages;
use bevy::camera::RenderTarget;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use bevy::transform::TransformSystems;
use bevy::window::PrimaryWindow;
use std::f32::consts::PI;

pub const INK: Color = Color::srgb(0.02, 0.024, 0.032);
pub const MINT: Color = Color::srgb(0.3, 0.92, 0.7);
pub const CORAL: Color = Color::srgb(1.0, 0.36, 0.3);
const AMBER: Color = Color::srgb(1.0, 0.74, 0.25);
const DIM: Color = Color::srgba(1.0, 1.0, 1.0, 0.1);

/// The accent colours the player picks from
pub const ACCENTS: [(&str, Color); 6] = [
    ("Vermelho", Color::srgb(1.0, 0.24, 0.2)),
    ("Ciano", Color::srgb(0.15, 0.85, 1.0)),
    ("Âmbar", Color::srgb(1.0, 0.74, 0.25)),
    ("Menta", Color::srgb(0.3, 0.92, 0.7)),
    ("Lilás", Color::srgb(0.7, 0.6, 1.0)),
    ("Branco", Color::srgb(0.95, 0.96, 1.0)),
];

const RADAR_RANGE: f32 = 25.0;
const MAX_RIVALS: usize = 8;
/// How far in front of the eye the plates hang (m): nearer than any cockpit part
const DEPTH: f32 = 0.2;
/// Texture pixels per logical pixel, for crisp text on the plates
const SUPER: f32 = 2.0;

/// The other cars on track (position, orientation): the radar and the map draw them. Empty while driving alone;
/// `MONZAIRE_RADAR_DEMO=1` puts two phantom cars beside and behind the player to see the radar work
#[derive(Resource, Default)]
pub struct Rivals(pub Vec<(Vec3, Quat)>);

/// When the HUD was (re)built, for its entrance
#[derive(Resource, Default)]
struct Born(f32);

#[derive(Component)]
struct HudRoot;
/// The UI drawn on a plate: its content glides in and sways inside the plate, so the plate itself never moves
/// against the camera (motion blur would smear a moving plate and could black out the frame)
#[derive(Component)]
struct PlateUi {
    right: bool,
    delay: f32,
}
/// A plate in front of the camera: where it sits on screen (logical px from the corner it hangs in), its size, its
/// tilt and its entrance
#[derive(Component, Clone, Copy)]
struct Plate {
    right: bool,
    margin: Vec2,
    size: Vec2,
    yaw: f32,
    pitch: f32,
    delay: f32,
}
/// The floating circuit model and its pivot
#[derive(Component)]
struct MapPivot;
#[derive(Component)]
struct MapModel;
#[derive(Component)]
struct MapDot;
/// A segment of one of the dial's arcs, with its place along it, 0..1
#[derive(Component, Clone, Copy)]
enum ArcSeg {
    Rev(f32),
    Throttle(f32),
    Brake(f32),
}
#[derive(Component)]
enum Readout {
    Gear,
    Speed,
    Unit,
    Rpm,
}
#[derive(Component)]
struct ErsFill;
#[derive(Component)]
struct TyreTile(usize);
#[derive(Component)]
struct TyreTemp(usize);
#[derive(Component)]
struct TyreWear(usize);
#[derive(Component)]
struct GDot;
/// The radar disc and how far it has grown in, 0..1
#[derive(Component)]
struct Radar(f32);
#[derive(Component)]
struct RadarBlip(usize);
#[derive(Component)]
struct SideGlow(bool);

/// Everything the HUD's layout depends on: a change rebuilds it
#[derive(PartialEq, Clone, Copy)]
struct Style {
    on: bool,
    map: i32,
    radar: bool,
    tyres: bool,
    gmeter: bool,
    pedals: bool,
    motion: bool,
    scale: f32,
    accent: i32,
    opacity: f32,
}

impl Style {
    fn of(s: &Settings) -> Self {
        Style { on: s.hud, map: s.hud_map, radar: s.hud_radar, tyres: s.hud_tyres, gmeter: s.hud_gmeter, pedals: s.hud_pedals, motion: s.hud_motion, scale: s.hud_scale, accent: s.hud_accent, opacity: s.hud_opacity }
    }
    fn accent(&self) -> Color {
        accent(self.accent)
    }
}

/// Dark glass: a slight sheen at the top, a faint rim
pub fn glass(a: f32) -> impl Bundle {
    (BackgroundGradient(vec![glass_gradient(a)]), BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.09)))
}

fn glass_gradient(a: f32) -> Gradient {
    Gradient::Linear(LinearGradient::to_bottom(vec![ColorStop::auto(Color::srgba(0.09, 0.1, 0.12, (a * 1.25).min(1.0))), ColorStop::auto(Color::srgba(0.01, 0.012, 0.016, (a * 1.45).min(1.0)))]))
}

fn accent(i: i32) -> Color {
    ACCENTS[i.rem_euclid(ACCENTS.len() as i32) as usize].1
}

fn mix(a: Color, b: Color, t: f32) -> Color {
    let (a, b) = (a.to_srgba(), b.to_srgba());
    let t = t.clamp(0.0, 1.0);
    Color::srgba(a.red + (b.red - a.red) * t, a.green + (b.green - a.green) * t, a.blue + (b.blue - a.blue) * t, a.alpha + (b.alpha - a.alpha) * t)
}

fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

fn px(v: f32) -> Val {
    Val::Px(v * SUPER)
}

fn radius(v: f32) -> BorderRadius {
    BorderRadius::all(Val::Px(v * SUPER))
}

fn text(s: &str, size: f32, weight: FontWeight, c: Color) -> impl Bundle {
    (Text::new(s), crate::menu::font(size * SUPER, weight), TextColor(c))
}

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        let driving = || in_state(crate::menu::AppState::Driving).and_then(resource_exists::<Circuit>);
        app.init_resource::<Rivals>()
            .init_resource::<Born>()
            .add_systems(Update, (demo_rivals, build, update_cluster, update_tyres, update_radar).chain().run_if(driving()))
            // After the camera has moved for the frame, before transforms propagate
            .add_systems(PostUpdate, (place_plates, place_map).before(TransformSystems::Propagate).run_if(driving()));
    }
}

fn demo_rivals(car: Res<CarState>, time: Res<Time>, mut rivals: ResMut<Rivals>, mut on: Local<Option<bool>>) {
    let on = *on.get_or_insert_with(|| std::env::var("MONZAIRE_RADAR_DEMO").is_ok());
    if !on {
        return;
    }
    let t = time.elapsed_secs();
    let local = [Vec3::new(2.4, 0.0, -1.5 + 4.5 * (t * 0.35).sin()), Vec3::new(-0.6, 0.0, -11.0 + 3.0 * (t * 0.2).cos())];
    rivals.0 = local.iter().map(|l| (car.position + car.rotation * *l, car.rotation)).collect();
}

/// A texture the UI draws a plate into, the camera that draws it, and the plate in front of the driving camera
#[allow(clippy::too_many_arguments)]
fn plate(commands: &mut Commands, images: &mut Assets<Image>, meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>, cam: Entity, order: isize, p: Plate) -> Entity {
    let image = images.add(Image::new_target_texture((p.size.x * SUPER) as u32, (p.size.y * SUPER) as u32, TextureFormat::Bgra8UnormSrgb, None));
    let ui_cam = commands.spawn((HudRoot, Camera2d, Camera { order, clear_color: ClearColorConfig::Custom(Color::NONE), ..default() }, RenderTarget::Image(image.clone().into()))).id();
    let material = materials.add(StandardMaterial {
        base_color_texture: Some(image),
        unlit: true,
        fog_enabled: false,
        // Cut out, not blended: blended things are left out of the motion-vector pass, and motion blur would smear
        // the plate with the road behind it
        alpha_mode: AlphaMode::Mask(0.3),
        cull_mode: None,
        double_sided: true,
        ..default()
    });
    commands.spawn((HudRoot, p, Mesh3d(meshes.add(Rectangle::new(1.0, 1.0))), MeshMaterial3d(material), Transform::default(), Visibility::Hidden, NotShadowCaster, NotShadowReceiver, ChildOf(cam)));
    ui_cam
}

/// Build (or rebuild) everything when the style changes
#[allow(clippy::too_many_arguments)]
fn build(
    mut commands: Commands,
    settings: Res<Settings>,
    drive: Res<Drive>,
    circuit: Res<Circuit>,
    time: Res<Time>,
    mut born: ResMut<Born>,
    main: Query<Entity, With<MainCamera>>,
    old: Query<Entity, With<HudRoot>>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut last: Local<Option<Style>>,
) {
    let st = Style::of(&settings);
    if *last == Some(st) {
        return;
    }
    let Ok(cam) = main.single() else { return };
    // Only the first build glides in: a change in the pause menu should show at once
    born.0 = if last.is_none() { time.elapsed_secs() + 0.5 } else { -10.0 };
    *last = Some(st);
    for e in &old {
        commands.entity(e).despawn();
    }
    // The screen's own UI (radar, timing) draws with the driving camera, as one pass
    commands.entity(cam).insert(IsDefaultUiCamera);
    if !st.on {
        return;
    }
    let k = st.scale;
    let accent = st.accent();
    let has_ers = settings.car == "lc26" || drive.frame.ers_pct < 99.5;

    // ---- Right plate: the dial ----
    // A dark disc: the revs round the outside (270°, gap at the bottom), throttle and brake as inner arcs on the
    // left and right, speed above the gear, revs below it; the driver aids as small tags under the disc
    let dial = 236.0;
    let size = Vec2::new(dial, dial + 34.0);
    let ui = plate(&mut commands, &mut images, &mut meshes, &mut materials, cam, -2, Plate { right: true, margin: Vec2::new(34.0, 26.0) * k, size: size * k, yaw: -0.3, pitch: -0.14, delay: 0.1 });
    let tag = |s: String| (Node { padding: UiRect::axes(px(8.0), px(3.0)), border: UiRect::all(px(1.0)), border_radius: radius(8.0), ..default() }, BackgroundColor(Color::srgba(0.02, 0.024, 0.032, 0.85)), BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.14)), children![(Text::new(s), crate::menu::font(11.0 * SUPER, FontWeight::SEMIBOLD), TextColor(Color::WHITE))]);
    let aid = |name: &str, v: i32| format!("{name} {}", match v { x if x < 0 => "auto".into(), 0 => "off".into(), x => x.to_string() });
    commands
        .spawn((HudRoot, UiTargetCamera(ui), PlateUi { right: true, delay: 0.1 }, UiTransform::IDENTITY, Node { width: Val::Percent(100.0), height: Val::Percent(100.0), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: px(6.0), ..default() }))
        .with_children(|root| {
            let c = dial / 2.0;
            root.spawn((
                Node { width: px(dial), height: px(dial), border: UiRect::all(px(1.0)), border_radius: BorderRadius::MAX, justify_content: JustifyContent::Center, align_items: AlignItems::Center, flex_direction: FlexDirection::Column, ..default() },
                BackgroundGradient(vec![Gradient::Radial(RadialGradient::new(UiPosition::CENTER, RadialGradientShape::ClosestSide, vec![ColorStop::auto(Color::srgba(0.07, 0.08, 0.1, (st.opacity * 1.5).min(0.97))), ColorStop::auto(Color::srgba(0.01, 0.012, 0.016, (st.opacity * 1.5).min(0.97)))]))]),
                BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.1)),
            ))
            .with_children(|h| {
                let arc = |h: &mut ChildSpawnerCommands, r: f32, n: usize, from: f32, to: f32, w: f32, ht: f32, tag: &dyn Fn(f32) -> ArcSeg| {
                    for i in 0..n {
                        let f = (i as f32 + 0.5) / n as f32;
                        let a = (from + (to - from) * f).to_radians();
                        h.spawn((
                            tag(f),
                            Node { position_type: PositionType::Absolute, left: px(c + r * a.sin() - w / 2.0), top: px(c - r * a.cos() - ht / 2.0), width: px(w), height: px(ht), border_radius: radius(w / 2.0), ..default() },
                            UiTransform { rotation: Rot2::radians(a), ..default() },
                            BackgroundColor(DIM),
                        ));
                    }
                };
                arc(h, c - 12.0, 46, -135.0, 135.0, 4.0, 13.0, &|f| ArcSeg::Rev(f));
                if st.pedals {
                    arc(h, c - 30.0, 16, -128.0, -52.0, 4.0, 9.0, &|f| ArcSeg::Throttle(f));
                    arc(h, c - 30.0, 16, 128.0, 52.0, 4.0, 9.0, &|f| ArcSeg::Brake(f));
                }
                h.spawn(Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Baseline, column_gap: px(3.0), margin: UiRect::top(px(-6.0)), ..default() }).with_children(|s| {
                    s.spawn((Readout::Speed, text("0", 26.0, FontWeight::SEMIBOLD, Color::WHITE)));
                    s.spawn((Readout::Unit, text("km/h", 11.0, FontWeight::MEDIUM, Color::srgba(1.0, 1.0, 1.0, 0.55))));
                });
                h.spawn((Readout::Gear, text("N", 96.0, FontWeight::BOLD, Color::WHITE), UiTransform::IDENTITY, Node { margin: UiRect::vertical(px(-12.0)), ..default() }));
                h.spawn((Readout::Rpm, text("0", 17.0, FontWeight::BOLD, accent)));
                h.spawn(text("rpm", 10.0, FontWeight::MEDIUM, Color::srgba(1.0, 1.0, 1.0, 0.5)));
            });
            root.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(6.0), align_items: AlignItems::Center, ..default() }).with_children(|t| {
                t.spawn(tag(aid("TC", settings.tc_level)));
                t.spawn(tag(aid("ABS", settings.abs_level)));
                t.spawn(tag(if settings.brake_bias > 0.0 { format!("BB {:.1}", settings.brake_bias) } else { "BB auto".into() }));
                if has_ers {
                    t.spawn((Node { width: px(54.0), height: px(6.0), border_radius: radius(3.0), overflow: Overflow::clip(), ..default() }, BackgroundColor(DIM))).with_children(|b| {
                        b.spawn((ErsFill, Node { width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() }, BackgroundColor(accent)));
                    });
                }
            });
        });

    // ---- Left plate: tyres and G ----
    if st.tyres || st.gmeter {
        let w = if st.tyres && st.gmeter { 214.0 } else { 116.0 };
        let size = Vec2::new(w, 128.0);
        let bottom = if st.map > 0 { 30.0 + 150.0 } else { 30.0 };
        let ui = plate(&mut commands, &mut images, &mut meshes, &mut materials, cam, -1, Plate { right: false, margin: Vec2::new(34.0, bottom) * k, size: size * k, yaw: 0.32, pitch: -0.12, delay: 0.25 });
        commands
            .spawn((
                HudRoot,
                UiTargetCamera(ui),
                PlateUi { right: false, delay: 0.25 },
                UiTransform::IDENTITY,
                Node { width: Val::Percent(100.0), height: Val::Percent(100.0), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, justify_content: JustifyContent::SpaceEvenly, border: UiRect::all(px(1.0)), border_radius: radius(18.0), ..default() },
                glass(st.opacity),
            ))
            .with_children(|p| {
                if st.tyres {
                    p.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(5.0), align_items: AlignItems::Center, ..default() }).with_children(|car| {
                        let column = |car: &mut ChildSpawnerCommands, wheels: [usize; 2]| {
                            car.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(12.0), ..default() }).with_children(|c| {
                                for i in wheels {
                                    c.spawn((
                                        TyreTile(i),
                                        Node { width: px(34.0), height: px(44.0), flex_direction: FlexDirection::Column, justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, padding: UiRect::axes(px(3.0), px(5.0)), border: UiRect::all(px(1.5)), border_radius: radius(10.0), ..default() },
                                        BackgroundColor(MINT),
                                        BorderColor::all(Color::NONE),
                                    ))
                                    .with_children(|t| {
                                        t.spawn((TyreTemp(i), text("--", 12.0, FontWeight::BOLD, INK)));
                                        t.spawn((Node { width: Val::Percent(70.0), height: px(3.0), border_radius: radius(1.5), overflow: Overflow::clip(), ..default() }, BackgroundColor(INK.with_alpha(0.25)))).with_children(|w| {
                                            w.spawn((TyreWear(i), Node { width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() }, BackgroundColor(INK.with_alpha(0.85))));
                                        });
                                    });
                                }
                            });
                        };
                        column(car, [0, 2]);
                        car.spawn((Node { width: px(8.0), height: px(80.0), border_radius: radius(4.0), ..default() }, BackgroundColor(DIM)));
                        column(car, [1, 3]);
                    });
                }
                if st.gmeter {
                    let d = 84.0;
                    p.spawn((Node { width: px(d), height: px(d), border: UiRect::all(px(1.0)), border_radius: BorderRadius::MAX, justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() }, BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.18)))).with_children(|g| {
                        g.spawn((Node { position_type: PositionType::Absolute, width: px(d * 0.5), height: px(d * 0.5), border: UiRect::all(px(1.0)), border_radius: BorderRadius::MAX, ..default() }, BorderColor::all(DIM)));
                        g.spawn((Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: px(1.0), ..default() }, BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.07))));
                        g.spawn((Node { position_type: PositionType::Absolute, width: px(1.0), height: Val::Percent(100.0), ..default() }, BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.07))));
                        g.spawn((GDot, Node { position_type: PositionType::Absolute, width: px(10.0), height: px(10.0), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(accent), BoxShadow::new(accent.with_alpha(0.9), Val::Px(0.0), Val::Px(0.0), Val::Px(0.0), px(6.0))));
                    });
                }
            });
    }

    // ---- The floating circuit model ----
    if st.map > 0 {
        spawn_map(&mut commands, &circuit, cam, &st, &mut meshes, &mut materials);
    }

    // ---- The radar, top centre; hidden until a car comes near ----
    if st.radar {
        let d = 150.0 * k;
        commands
            .spawn((HudRoot, Node { position_type: PositionType::Absolute, top: Val::Px(18.0 * k), width: Val::Percent(100.0), justify_content: JustifyContent::Center, ..default() }))
            .with_children(|c| {
                c.spawn((
                    Radar(0.0),
                    Node { width: Val::Px(d), height: Val::Px(d), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::MAX, justify_content: JustifyContent::Center, align_items: AlignItems::Center, overflow: Overflow::clip(), ..default() },
                    glass(st.opacity),
                    UiTransform::IDENTITY,
                    Visibility::Hidden,
                ))
                .with_children(|r| {
                    for f in [0.4, 0.75] {
                        r.spawn((Node { position_type: PositionType::Absolute, width: Val::Px(d * f), height: Val::Px(d * f), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::MAX, ..default() }, BorderColor::all(DIM)));
                    }
                    let (cw, ch) = (9.0 * k, 20.0 * k);
                    r.spawn((Node { position_type: PositionType::Absolute, width: Val::Px(cw), height: Val::Px(ch), border_radius: BorderRadius::all(Val::Px(3.0 * k)), ..default() }, BackgroundColor(Color::WHITE)));
                    for i in 0..MAX_RIVALS {
                        r.spawn((
                            RadarBlip(i),
                            Node { position_type: PositionType::Absolute, width: Val::Px(cw), height: Val::Px(ch), border_radius: BorderRadius::all(Val::Px(3.0 * k)), ..default() },
                            BackgroundColor(CORAL),
                            BoxShadow::new(CORAL.with_alpha(0.8), Val::Px(0.0), Val::Px(0.0), Val::Px(0.0), Val::Px(8.0 * k)),
                            UiTransform::IDENTITY,
                            Visibility::Hidden,
                        ));
                    }
                });
            });
        for left in [true, false] {
            let mut node = Node { position_type: PositionType::Absolute, top: Val::Percent(15.0), height: Val::Percent(70.0), width: Val::Px(80.0 * k), ..default() };
            if left {
                node.left = Val::Px(0.0);
            } else {
                node.right = Val::Px(0.0);
            }
            commands.spawn((HudRoot, SideGlow(left), node, BackgroundGradient(vec![]), Visibility::Hidden));
        }
    }
}

/// The whole circuit as a small slab, centred on its middle, on a dark disc with an accent rim, hung in the
/// bottom-left corner. The pivot turns it with the car; the model itself never changes
fn spawn_map(commands: &mut Commands, circuit: &Circuit, cam: Entity, st: &Style, meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) {
    let n = circuit.samples.len();
    let (min, max) = circuit.samples.iter().fold((Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)), |(a, b), s| (a.min(Vec2::new(s.p[0], s.p[2])), b.max(Vec2::new(s.p[0], s.p[2]))));
    let centre = (min + max) / 2.0;
    let floor = circuit.samples.iter().map(|s| s.p[1]).fold(f32::MAX, f32::min);
    // In model units the circuit spans about 1, so its size on screen is the pivot's scale
    let unit = 1.0 / (max - min).max_element().max(1.0);
    let at = |i: usize, lat: f32| {
        let p = circuit.point(i, lat);
        Vec3::new(p.x - centre.x, (p.y - floor) * 3.0 + 6.0, p.z - centre.y) * unit
    };
    let mut pos = Vec::new();
    let mut col = Vec::new();
    let mut idx: Vec<u32> = Vec::new();
    let top = [0.92, 0.94, 0.97, 1.0];
    let side = [0.25, 0.28, 0.34, 1.0];
    let thick = 5.0 * unit;
    for i in 0..n {
        // Widened so the road reads at this size
        let half = circuit.samples[i].w * 0.5 + 6.0;
        let (l, r) = (at(i, -half), at(i, half));
        let down = Vec3::Y * thick;
        for p in [l, r, l, l - down, r, r - down] {
            pos.push(p.to_array());
        }
        col.extend_from_slice(&[top, top, side, side, side, side]);
    }
    for i in 0..n as u32 {
        let (a, b) = (i * 6, ((i + 1) % n as u32) * 6);
        for (p, q) in [(0, 1), (2, 3), (4, 5)] {
            idx.extend_from_slice(&[a + p, b + p, a + q, a + q, b + p, b + q]);
        }
    }
    let slab = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, col)
        .with_inserted_indices(Indices::U32(idx));
    let unlit = |c: Color, blend: bool| StandardMaterial { base_color: c, unlit: true, fog_enabled: false, cull_mode: None, alpha_mode: if blend { AlphaMode::Mask(0.3) } else { AlphaMode::Opaque }, ..default() };
    let quiet = || (NotShadowCaster, NotShadowReceiver);
    let pivot = commands.spawn((HudRoot, MapPivot, Transform::default(), Visibility::Hidden, ChildOf(cam))).id();
    let model = commands.spawn((MapModel, Transform::default(), Visibility::Inherited, ChildOf(pivot))).id();
    commands.spawn((Mesh3d(meshes.add(slab)), MeshMaterial3d(materials.add(unlit(Color::WHITE, false))), quiet(), ChildOf(model)));
    // The start line
    let p0 = at(0, 0.0);
    let f0 = circuit.forward(0);
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new((circuit.samples[0].w + 14.0) * unit, 0.004, 0.012))),
        MeshMaterial3d(materials.add(unlit(st.accent(), false))),
        Transform::from_translation(p0 + Vec3::Y * 0.002).with_rotation(Quat::from_rotation_y(f0.x.atan2(f0.z))),
        quiet(),
        ChildOf(model),
    ));
    // The base: a dark disc with an accent rim, under the model
    commands.spawn((Mesh3d(meshes.add(Cylinder::new(0.62, 0.01))), MeshMaterial3d(materials.add(unlit(Color::srgba(0.02, 0.024, 0.03, 1.0), true))), Transform::from_xyz(0.0, -0.02, 0.0), quiet(), ChildOf(pivot)));
    commands.spawn((Mesh3d(meshes.add(Torus::new(0.615, 0.63))), MeshMaterial3d(materials.add(unlit(st.accent(), true))), Transform::from_xyz(0.0, -0.015, 0.0), quiet(), ChildOf(pivot)));
    // The car
    commands.spawn((MapDot, Mesh3d(meshes.add(Sphere::new(0.035))), MeshMaterial3d(materials.add(unlit(st.accent(), false))), Transform::default(), quiet(), ChildOf(model)));
    commands.insert_resource(MapFrame { centre, floor, unit });
}

/// How world positions map onto the circuit model
#[derive(Resource)]
struct MapFrame {
    centre: Vec2,
    floor: f32,
    unit: f32,
}

/// Where a plate's logical-pixel rectangle lies in the camera's frame at `DEPTH`
fn screen_to_local(win: &Window, fov: f32, x: f32, y: f32) -> Vec3 {
    let h = DEPTH * (fov / 2.0).tan();
    let w = h * win.width() / win.height();
    Vec3::new((x / win.width() * 2.0 - 1.0) * w, (1.0 - y / win.height() * 2.0) * h, -DEPTH)
}

/// Keep the plates on their corners, at their size, whatever the camera's field of view does; tilted towards the
/// middle; swaying a touch with the car's G forces; and gliding in at the start
#[allow(clippy::type_complexity)]
fn place_plates(
    windows: Query<&Window, With<PrimaryWindow>>,
    cam: Query<&Projection, With<MainCamera>>,
    mut plates: Query<(&Plate, &mut Transform, &mut Visibility)>,
    mut uis: Query<(&PlateUi, &mut UiTransform, &ComputedNode)>,
    drive: Res<Drive>,
    settings: Res<Settings>,
    time: Res<Time>,
    born: Res<Born>,
    mut sway: Local<Vec2>,
) {
    let (Ok(win), Ok(Projection::Perspective(p))) = (windows.single(), cam.single()) else { return };
    let k = 1.0 - (-time.delta_secs() * 6.0).exp();
    let g = Vec2::new(drive.frame.lat_g, drive.frame.long_g).clamp(Vec2::splat(-3.0), Vec2::splat(3.0));
    let prev = *sway;
    *sway = prev + (g - prev) * k;
    let s = if settings.hud_motion { *sway } else { Vec2::ZERO };
    let t = time.elapsed_secs() - born.0;
    for (pl, mut tr, mut vis) in &mut plates {
        // The corner it hangs from, and its centre in logical px
        let cx = if pl.right { win.width() - pl.margin.x - pl.size.x / 2.0 } else { pl.margin.x + pl.size.x / 2.0 };
        let cy = win.height() - pl.margin.y - pl.size.y / 2.0;
        let centre = screen_to_local(win, p.fov, cx, cy);
        let a = screen_to_local(win, p.fov, 0.0, 0.0);
        let b = screen_to_local(win, p.fov, pl.size.x, pl.size.y);
        // The plate turns about its own centre; a tilt makes its outer edge come nearer, so pull it in a little
        let size = Vec2::new((b.x - a.x).abs(), (b.y - a.y).abs()) * 0.94;
        *tr = Transform::from_translation(centre).with_rotation(Quat::from_euler(EulerRot::YXZ, pl.yaw, pl.pitch, 0.0)).with_scale(size.extend(1.0));
        *vis = Visibility::Inherited;
    }
    // Inside the plates: the content glides in from the outer edge, then leans with the G forces, as if the
    // panel were sprung
    for (ui, mut tr, node) in &mut uis {
        let w = node.size().x;
        let enter = if settings.hud_motion { 1.0 - ease_out((t - ui.delay) / 0.7) } else { 0.0 };
        let side = if ui.right { 1.0 } else { -1.0 };
        tr.translation = Val2::px(side * enter * w - s.x * 4.0 * SUPER, s.y * 3.0 * SUPER);
        tr.rotation = Rot2::radians(-s.x * 0.01);
    }
}

/// Hang the circuit model in its corner, tilted to be seen from above, turned so the car drives up the screen
#[allow(clippy::type_complexity)]
fn place_map(
    windows: Query<&Window, With<PrimaryWindow>>,
    cam: Query<&Projection, With<MainCamera>>,
    mut pivot: Query<(&mut Transform, &mut Visibility), (With<MapPivot>, Without<MapModel>, Without<MapDot>)>,
    mut model: Query<&mut Transform, (With<MapModel>, Without<MapPivot>, Without<MapDot>)>,
    mut dot: Query<&mut Transform, (With<MapDot>, Without<MapPivot>, Without<MapModel>)>,
    frame: Option<Res<MapFrame>>,
    car: Res<CarState>,
    settings: Res<Settings>,
    time: Res<Time>,
    born: Res<Born>,
) {
    let (Ok(win), Ok(Projection::Perspective(p)), Some(f)) = (windows.single(), cam.single(), frame) else { return };
    let Ok((mut pt, mut vis)) = pivot.single_mut() else { return };
    let k = settings.hud_scale;
    let size = 150.0 * k;
    let t = time.elapsed_secs() - born.0;
    let grow = if settings.hud_motion { ease_out((t - 0.4) / 0.7) } else { 1.0 };
    let (cx, cy) = (34.0 * k + size / 2.0, win.height() - 30.0 * k - size / 2.0);
    let c = screen_to_local(win, p.fov, cx, cy);
    let a = screen_to_local(win, p.fov, 0.0, 0.0);
    let b = screen_to_local(win, p.fov, size, 0.0);
    let span = (b.x - a.x).abs();
    // Seen from above at an angle (3D), or straight down (flat)
    let tilt = if settings.hud_map == 2 { 1.45 } else { 0.95 };
    let fwd = (car.rotation * Vec3::Z).with_y(0.0).normalize_or(Vec3::Z);
    let heading = fwd.x.atan2(fwd.z);
    // The model's +Z is the world's +Z: turn it so the car's heading points away from the eye (up the screen)
    *pt = Transform::from_translation(c).with_rotation(Quat::from_rotation_x(tilt)).with_scale(Vec3::splat(span * 0.82 * grow.max(0.001)));
    // Turn the model about the vertical so the car's forward points up the screen (-Z in the pivot's frame)
    if let Ok(mut m) = model.single_mut() {
        m.rotation = Quat::from_rotation_y(PI - heading);
    }
    if let Ok(mut d) = dot.single_mut() {
        let pulse = 1.0;
        d.translation = Vec3::new(car.position.x - f.centre.x, (car.position.y - f.floor) * 3.0 + 9.0, car.position.z - f.centre.y) * f.unit;
        d.scale = Vec3::splat(pulse);
    }
    *vis = Visibility::Inherited;
}

fn update_cluster(
    drive: Res<Drive>,
    settings: Res<Settings>,
    time: Res<Time>,
    mut segs: Query<(&ArcSeg, &mut BackgroundColor)>,
    mut readouts: Query<(&Readout, &mut Text, Option<&mut UiTransform>)>,
    mut ers: Query<&mut Node, With<ErsFill>>,
    mut smooth: Local<(f32, f32, f32)>,
    mut gear: Local<(i32, f32)>,
) {
    let f = &drive.frame;
    let now = time.elapsed_secs();
    let accent = Style::of(&settings).accent();
    let lim = f.limiter_rpm.max(1.0);
    // Light smoothing so the arcs sweep instead of flickering
    let k = 1.0 - (-time.delta_secs() * 18.0).exp();
    smooth.0 += (f.rpm - smooth.0) * k;
    smooth.1 += (f.throttle - smooth.1) * k;
    smooth.2 += (f.brake - smooth.2) * k;
    let fill = (smooth.0 / lim).clamp(0.0, 1.0);
    let flash = f.rpm > lim * 0.975 && (now * 16.0).sin() > 0.0;
    for (s, mut bg) in &mut segs {
        bg.0 = match *s {
            // White through the range, the accent near the top, coral at the very top; all coral at the limiter
            ArcSeg::Rev(p) if flash => CORAL.with_alpha(if p <= fill { 1.0 } else { 0.35 }),
            ArcSeg::Rev(p) if p <= fill => if p < 0.72 { Color::WHITE } else if p < 0.9 { accent } else { CORAL },
            ArcSeg::Rev(p) if p >= 0.9 => CORAL.with_alpha(0.25),
            ArcSeg::Throttle(p) if p <= smooth.1 => MINT,
            ArcSeg::Brake(p) if p <= smooth.2 => CORAL,
            _ => DIM,
        };
    }
    if f.gear != gear.0 {
        *gear = (f.gear, now);
    }
    for (r, mut t, tr) in &mut readouts {
        let s: String = match r {
            Readout::Gear => {
                // A pop on every shift
                if let Some(mut tr) = tr {
                    let a = if settings.hud_motion { 1.0 - ease_out((now - gear.1) / 0.26) } else { 0.0 };
                    tr.scale = Vec2::splat(1.0 + 0.2 * a);
                }
                match f.gear {
                    -1 => "R".into(),
                    0 => "N".into(),
                    g => g.to_string(),
                }
            }
            Readout::Speed => format!("{:.0}", f.speed_ms * if settings.kmh { 3.6 } else { 2.236_94 }),
            Readout::Unit => (if settings.kmh { "km/h" } else { "mph" }).into(),
            Readout::Rpm => format!("{:.0}", (f.rpm / 50.0).round() * 50.0),
        };
        // Only touch the text when it changes: a new string lays out the glyphs again
        if t.0 != s {
            t.0 = s;
        }
    }
    for mut n in &mut ers {
        n.width = Val::Percent(f.ers_pct.clamp(0.0, 100.0));
    }
}

/// Cold blue → working mint → hot amber → overheated coral
fn temp_colour(t: f32) -> Color {
    let stops = [(40.0, Color::srgb(0.35, 0.6, 1.0)), (70.0, Color::srgb(0.3, 0.85, 0.95)), (85.0, MINT), (105.0, MINT), (118.0, AMBER), (130.0, CORAL)];
    let mut c = stops[0].1;
    for w in stops.windows(2) {
        if t >= w[0].0 {
            c = mix(w[0].1, w[1].1, (t - w[0].0) / (w[1].0 - w[0].0));
        }
    }
    c
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn update_tyres(
    drive: Res<Drive>,
    car: Res<CarState>,
    time: Res<Time>,
    settings: Res<Settings>,
    mut tiles: Query<(&TyreTile, &mut BackgroundColor, &mut BorderColor)>,
    mut temps: Query<(&TyreTemp, &mut Text)>,
    mut wear: Query<(&TyreWear, &mut Node), Without<GDot>>,
    mut dot: Query<&mut Node, (With<GDot>, Without<TyreWear>)>,
    mut g: Local<Vec2>,
) {
    let f = &drive.frame;
    let blink = if settings.hud_motion { 0.5 + 0.5 * (time.elapsed_secs() * 14.0).sin() } else { 1.0 };
    for (t, mut bg, mut border) in &mut tiles {
        bg.0 = temp_colour(f.tyre_temp_c[t.0]);
        let sliding = car.wheels[t.0].combined_slip > 0.12;
        *border = BorderColor::all(if sliding { Color::WHITE.with_alpha(blink) } else { Color::NONE });
    }
    for (t, mut txt) in &mut temps {
        let s = format!("{:.0}", f.tyre_temp_c[t.0]);
        if txt.0 != s {
            txt.0 = s;
        }
    }
    for (w, mut n) in &mut wear {
        n.width = Val::Percent((100.0 - f.tyre_wear_pct[w.0]).clamp(0.0, 100.0));
    }
    // The dot moves the way the body is thrown: right in a left-hander, forward under braking (3 g at the rim)
    let k = 1.0 - (-time.delta_secs() * 12.0).exp();
    let prev = *g;
    *g = prev + (Vec2::new(f.lat_g, f.long_g) - prev) * k;
    let half = 42.0 * SUPER;
    for mut n in &mut dot {
        let x = (g.x / 3.0).clamp(-1.0, 1.0) * half;
        let y = (g.y / 3.0).clamp(-1.0, 1.0) * half;
        n.left = Val::Px(half + x - 5.0 * SUPER);
        n.top = Val::Px(half + y - 5.0 * SUPER);
    }
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn update_radar(
    car: Res<CarState>,
    rivals: Res<Rivals>,
    settings: Res<Settings>,
    time: Res<Time>,
    mut radar: Query<(&mut Radar, &mut Visibility, &mut UiTransform, &mut BackgroundGradient), (Without<RadarBlip>, Without<SideGlow>)>,
    mut blips: Query<(&RadarBlip, &mut Node, &mut UiTransform, &mut Visibility), (Without<Radar>, Without<SideGlow>)>,
    mut glows: Query<(&SideGlow, &mut Visibility, &mut BackgroundGradient), (Without<Radar>, Without<RadarBlip>)>,
) {
    let st = Style::of(&settings);
    let now = time.elapsed_secs();
    let inv = car.rotation.inverse();
    let local: Vec<(Vec3, f32)> = rivals
        .0
        .iter()
        .map(|(p, q)| {
            let l = inv * (*p - car.position);
            let f = inv * (*q * Vec3::Z);
            (l, f.x.atan2(f.z))
        })
        .collect();
    let near = local.iter().any(|(l, _)| l.with_y(0.0).length() < RADAR_RANGE);
    for (mut r, mut v, mut tr, mut bg) in &mut radar {
        // Grows in when a car comes near, shrinks away when the last one has gone
        let target = if near { 1.0 } else { 0.0 };
        r.0 = if st.motion { r.0 + (target - r.0) * (1.0 - (-time.delta_secs() * 10.0).exp()) } else { target };
        let shown = r.0 > 0.02;
        *v = if shown { Visibility::Inherited } else { Visibility::Hidden };
        if !shown {
            continue;
        }
        tr.scale = Vec2::splat(0.6 + 0.4 * ease_out(r.0));
        let sweep = if st.motion { now * 2.4 } else { 0.0 };
        let acc = st.accent();
        bg.0 = vec![
            Gradient::Conic(ConicGradient {
                start: sweep,
                ..ConicGradient::new(UiPosition::CENTER, vec![AngularColorStop::new(acc.with_alpha(0.0), 0.0), AngularColorStop::new(acc.with_alpha(0.0), 1.4 * PI), AngularColorStop::new(acc.with_alpha(0.4), 2.0 * PI)])
            }),
            glass_gradient(st.opacity),
        ];
    }
    let half = 75.0 * st.scale;
    let px = half / RADAR_RANGE;
    for (b, mut n, mut t, mut v) in &mut blips {
        match local.get(b.0) {
            Some((l, yaw)) if l.with_y(0.0).length() < RADAR_RANGE => {
                // The car's +X is its left: draw it on the left
                n.left = Val::Px(half - l.x * px - 4.5 * st.scale);
                n.top = Val::Px(half - l.z * px - 10.0 * st.scale);
                t.rotation = Rot2::radians(-yaw);
                *v = Visibility::Inherited;
            }
            _ => *v = Visibility::Hidden,
        }
    }
    let breathe = if st.motion { 0.6 + 0.4 * (now * 6.0).sin() } else { 1.0 };
    for (g, mut v, mut bg) in &mut glows {
        let alongside = local.iter().any(|(l, _)| l.z.abs() < 5.5 && l.x.abs() < 4.5 && (l.x > 0.0) == g.0);
        *v = if alongside { Visibility::Inherited } else { Visibility::Hidden };
        if alongside {
            let c = CORAL.with_alpha(0.45 * breathe);
            let angle = if g.0 { PI / 2.0 } else { -PI / 2.0 };
            bg.0 = vec![Gradient::Linear(LinearGradient::new(angle, vec![ColorStop::auto(c), ColorStop::auto(c.with_alpha(0.0))]))];
        }
    }
}
