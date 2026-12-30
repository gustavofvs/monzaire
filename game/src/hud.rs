//! The driving HUD, converted from LibreCorsa's Classic HUD (MIT, 70b4bf7fb: `F1TelemetryHud.tsx` and
//! `components/hud/*`). Same corners, panels, colours and rules, drawn with Bevy UI:
//!  - top left: the lap panel (lap counter and delta pill, the ±1 s gauge, the lap clock, three sector cells, last and
//!    best lap)
//!  - top centre: the delta ribbon; just under the horizon: the proximity radar (only while a car is within 25 m)
//!  - top right: the circuit map (sectors in cyan, volt and pink, the car's dot) with its elevation profile
//!  - bottom left: the four-corner tyre and brake matrix (three tread bands, pressure against the optimum, tread
//!    life, brake glow) and the key hints
//!  - bottom centre: the input trace with its pedal bars, over the speed cluster (15 rev lights, speed, gear, pedals
//!    and force, the ERS battery, aero and boost)
//!  - off the track, a crimson edge glow
//! Each part can be switched off in the HUD tab; size and glass are settings too (the HUD rebuilds when one changes).
use crate::lc_track::Circuit;
use crate::menu::Settings;
use crate::modes::Timing;
use crate::{CarState, Drive};
use bevy::prelude::*;
use std::f32::consts::PI;

// LibreCorsa's palette (globals.css)
const VOID: Color = Color::srgb(0.031, 0.035, 0.051);
const WELL: Color = Color::srgb(0.02, 0.024, 0.031);
const CARBON: Color = Color::srgb(0.067, 0.075, 0.102);
const TITANIUM: Color = Color::srgb(0.106, 0.122, 0.169);
const LINE: Color = Color::srgb(0.149, 0.169, 0.239);
const SLATE: Color = Color::srgb(0.557, 0.588, 0.667);
const CHALK: Color = Color::srgb(0.961, 0.969, 0.98);
const VOLT: Color = Color::srgb(0.8, 1.0, 0.0);
const CRIMSON: Color = Color::srgb(1.0, 0.165, 0.235);
const CYAN: Color = Color::srgb(0.0, 0.898, 1.0);
const PURPLE: Color = Color::srgb(0.722, 0.271, 1.0);
const GREEN: Color = Color::srgb(0.0, 0.902, 0.463);
const AMBER: Color = Color::srgb(1.0, 0.702, 0.0);
const PINK: Color = Color::srgb(1.0, 0.42, 0.541);
// What the colours mean (palette.css)
const GAIN: Color = GREEN;
const LOSS: Color = CRIMSON;
const BEST: Color = PURPLE;
const INFO: Color = CYAN;
const CAUTION: Color = AMBER;
const SHIFT: Color = CYAN;

pub const INK: Color = VOID;
pub const MINT: Color = GREEN;
pub const CORAL: Color = CRIMSON;

/// The accent colours the player picks from (the player's own colour: LibreCorsa's volt first)
pub const ACCENTS: [(&str, Color); 6] = [
    ("Volt", VOLT),
    ("Ciano", CYAN),
    ("Vermelho", CRIMSON),
    ("Âmbar", AMBER),
    ("Roxo", PURPLE),
    ("Branco", CHALK),
];

const RADAR_RANGE: f32 = 25.0;
const MAX_RIVALS: usize = 8;
const REV_LEDS: usize = 15;
const TRACE_N: usize = 125;
const TRACE_W: f32 = 260.0;
const TRACE_H: f32 = 64.0;
const MAP_W: f32 = 262.0;
const MAP_H: f32 = 150.0;
const MAP_DOTS: usize = 260;
const ELEV_N: usize = 60;

/// The other cars on track (position, orientation): the radar draws them. Empty while driving alone;
/// `MONZAIRE_RADAR_DEMO=1` puts two phantom cars beside and behind the player to see the radar work
#[derive(Resource, Default)]
pub struct Rivals(pub Vec<(Vec3, Quat)>);

/// When the HUD was (re)built, for its entrance
#[derive(Resource, Default)]
pub struct Born(f32);

/// The input trace: the last five seconds of pedals and steering
#[derive(Resource)]
pub struct Trace {
    samples: [[f32; 3]; TRACE_N],
    head: usize,
    clock: f32,
}

impl Default for Trace {
    fn default() -> Self {
        Trace { samples: [[0.0; 3]; TRACE_N], head: 0, clock: 0.0 }
    }
}

#[derive(Component)]
struct HudRoot;
#[derive(Component)]
struct Enter(Vec2, f32);
#[derive(Component)]
struct Led(usize);
#[derive(Component)]
enum Txt {
    Rpm,
    Speed,
    SpeedSub,
    Gear,
    Ers,
    ErsLabel,
    Aero,
    Boost,
    LapNo,
    LapClock,
    Delta,
    DeltaBig,
    Last,
    Best,
    SectorTime(usize),
    SectorName(usize),
    TyreLife(usize),
    TyreTemp(usize),
    TyrePsi(usize),
    TyreBrake(usize),
    Window,
    Steer,
}
#[derive(Component)]
enum Bar {
    Brake,
    Throttle,
    Force,
    Ers,
    PedalBrake,
    PedalThrottle,
}
#[derive(Component)]
struct GearBox;
#[derive(Component)]
struct ShiftBadge;
#[derive(Component)]
struct AeroPill;
#[derive(Component)]
struct BoostPill;
#[derive(Component)]
struct DeltaPill;
/// The ±1 s gauge halves: ahead (left) or behind (right); `true` in the top ribbon
#[derive(Component)]
struct DeltaHalf(bool, bool);
#[derive(Component)]
struct SectorStrip(usize);
#[derive(Component)]
struct TyreBand(usize, usize);
#[derive(Component)]
struct TyreRing(usize);
#[derive(Component)]
struct BrakeFill(usize);
#[derive(Component)]
struct TraceDot(usize, usize);
#[derive(Component)]
pub struct MapCar;
#[derive(Component)]
struct OffTrackGlow;
#[derive(Component)]
struct Radar(f32);
#[derive(Component)]
struct RadarBlip(usize);
#[derive(Component)]
struct InvalidTag;

/// Everything the HUD's layout depends on: a change rebuilds it
#[derive(PartialEq, Clone, Copy)]
struct Style {
    f1: bool,
    on: bool,
    map: bool,
    radar: bool,
    tyres: bool,
    trace: bool,
    delta: bool,
    motion: bool,
    scale: f32,
    accent: i32,
    opacity: f32,
}

impl Style {
    fn of(s: &Settings) -> Self {
        Style { f1: s.hud_style == "f1", on: s.hud && s.hud_style != "neon" && s.hud_style != "f1", map: s.hud_map > 0, radar: s.hud_radar, tyres: s.hud_tyres, trace: s.hud_gmeter, delta: s.hud_pedals, motion: s.hud_motion, scale: s.hud_scale, accent: s.hud_accent, opacity: s.hud_opacity }
    }
    fn px(&self, v: f32) -> Val {
        Val::Px(v * self.scale)
    }
    fn f(&self, v: f32) -> f32 {
        v * self.scale
    }
    fn accent(&self) -> Color {
        ACCENTS[self.accent.rem_euclid(ACCENTS.len() as i32) as usize].1
    }
    /// HUD glass: void at 74 % (the opacity setting moves it), a white/7 hairline
    fn glass(&self, radius: f32) -> impl Bundle {
        (
            crate::menu::soft_fade((0.5 * self.opacity / 0.6).clamp(0.2, 0.7)),
            BorderColor::all(Color::NONE),
            Node { border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(self.px(radius)), ..default() },
        )
    }
}

/// Dark glass, used by other panels too
pub fn glass(a: f32) -> impl Bundle {
    (crate::menu::soft_fade((a * 0.8).clamp(0.2, 0.7)), BorderColor::all(Color::NONE))
}

fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

fn mix(a: Color, b: Color, t: f32) -> Color {
    let (a, b) = (LinearRgba::from(a), LinearRgba::from(b));
    let t = t.clamp(0.0, 1.0);
    Color::LinearRgba(LinearRgba::new(a.red + (b.red - a.red) * t, a.green + (b.green - a.green) * t, a.blue + (b.blue - a.blue) * t, a.alpha + (b.alpha - a.alpha) * t))
}

/// Tread temperature against the working window: cold cyan, ideal green, hot crimson, blended over 15 °C
fn heat(t: f32, w: [f32; 2]) -> Color {
    let (lo, hi) = if w[1] > w[0] { (w[0], w[1]) } else { (85.0, 105.0) };
    if t < lo {
        mix(GREEN, CYAN, (lo - t) / 15.0)
    } else if t > hi {
        mix(GREEN, CRIMSON, (t - hi) / 15.0)
    } else {
        GREEN
    }
}

/// A brake disc's glow: slate when cold, amber when working, crimson when glowing
fn brake_glow(t: f32) -> Color {
    if t < 350.0 {
        mix(SLATE, AMBER, (t - 150.0) / 200.0)
    } else {
        mix(AMBER, CRIMSON, (t - 550.0) / 350.0)
    }
}

/// m:ss.mmm, or dashes
fn lap_time(t: Option<f64>) -> String {
    match t {
        Some(t) if t.is_finite() && t > 0.0 => {
            let ms = (t * 1000.0).round() as u64;
            format!("{}:{:02}.{:03}", ms / 60000, (ms / 1000) % 60, ms % 1000)
        }
        _ => "-:--.---".into(),
    }
}

fn delta_text(d: f64) -> String {
    format!("{}{:.3}", if d <= 0.0 { "−" } else { "+" }, d.abs())
}

fn set(t: &mut Text, s: String) {
    if t.0 != s {
        t.0 = s;
    }
}

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        let driving = || in_state(crate::menu::AppState::Driving).and_then(resource_exists::<Circuit>).and_then(not(resource_exists::<crate::rodovia::Costura>));
        app.init_resource::<Rivals>()
            .init_resource::<Born>()
            .init_resource::<Trace>()
            .add_systems(Update, (demo_rivals, build, enter, update_cluster, update_lap, update_tyres, update_trace, update_map, update_radar, hide_help).chain().run_if(driving()));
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

/// The key hints live in the HUD's own pill: the old help line stays hidden while the HUD is on
fn hide_help(settings: Res<Settings>, mut help: Query<&mut Visibility, With<crate::HelpText>>) {
    for mut v in &mut help {
        let want = if settings.hud { Visibility::Hidden } else { Visibility::Inherited };
        if *v != want {
            *v = want;
        }
    }
}

/// The field label: small, bold, letter-spaced, upper case, slate
fn lbl(st: &Style, s: &str) -> impl Bundle {
    (Text::new(s.to_uppercase()), crate::menu::font(st.f(9.5), FontWeight::BOLD), TextColor(SLATE))
}

fn data(st: &Style, s: &str, size: f32, c: Color) -> impl Bundle {
    (Text::new(s), crate::menu::font(st.f(size), FontWeight::BOLD), TextColor(c))
}

/// A pill badge (aero, boost, shift, class)
fn badge(st: &Style, s: &str, fg: Color, bg: Color) -> impl Bundle {
    (
        Node { padding: UiRect::axes(st.px(8.0), st.px(3.0)), border_radius: BorderRadius::MAX, align_items: AlignItems::Center, ..default() },
        BackgroundColor(bg),
        children![(Text::new(s.to_uppercase()), crate::menu::font(st.f(10.0), FontWeight::BOLD), TextColor(fg))],
    )
}

/// A vertical input bar with its letter under it
fn input_bar(p: &mut ChildSpawnerCommands, st: &Style, bar: Bar, letter: &str, colour: Color, h: f32) {
    p.spawn(Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: st.px(3.0), ..default() }).with_children(|c| {
        c.spawn((Node { width: st.px(7.0), height: st.px(h), border_radius: BorderRadius::MAX, overflow: Overflow::clip(), justify_content: JustifyContent::FlexEnd, flex_direction: FlexDirection::Column, ..default() }, BackgroundColor(TITANIUM)))
            .with_children(|b| {
                b.spawn((bar, Node { width: Val::Percent(100.0), height: Val::Percent(0.0), ..default() }, BackgroundColor(colour)));
            });
        c.spawn(lbl(st, letter));
    });
}

#[derive(Resource, Default)]
pub struct HudState {
    last: Option<Style>,
}

#[allow(clippy::too_many_arguments)]
fn build(
    mut commands: Commands,
    settings: Res<Settings>,
    drive: Res<Drive>,
    circuit: Res<Circuit>,
    time: Res<Time>,
    mut born: ResMut<Born>,
    main: Query<Entity, With<crate::render_scale::ViewCamera>>,
    old: Query<Entity, With<HudRoot>>,
    state: Option<ResMut<HudState>>,
) {
    let st = Style::of(&settings);
    let last_val = state.as_ref().and_then(|s| s.last);
    if last_val == Some(st) && (old.iter().next().is_some() == st.on) {
        return;
    }
    let Ok(cam) = main.single() else { return };
    born.0 = if last_val.is_none() { time.elapsed_secs() + 0.4 } else { -100.0 };
    if let Some(mut s) = state {
        s.last = Some(st);
    } else {
        commands.insert_resource(HudState { last: Some(st) });
    }
    for e in &old {
        commands.entity(e).despawn();
    }
    let _ = cam;
    if !st.on {
        return;
    }
    let m = st.px(16.0);
    let has_ers = settings.car == "lc26" || drive.frame.ers_pct < 99.5;
    let car = crate::menu::cars().iter().find(|c| c.id == settings.car);

    // ---- Off the track: a crimson edge glow behind everything ----
    commands.spawn((
        crate::SessionEntity,
        HudRoot,
        OffTrackGlow,
        Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() },
        BackgroundGradient(vec![Gradient::Radial(RadialGradient::new(UiPosition::CENTER, RadialGradientShape::FarthestCorner, vec![ColorStop::new(Color::NONE, Val::Percent(62.0)), ColorStop::new(CRIMSON.with_alpha(0.32), Val::Percent(100.0))]))]),
        Visibility::Hidden,
        GlobalZIndex(-1),
    ));

    // ---- Top left: the lap panel ----
    commands
        .spawn((crate::SessionEntity, HudRoot, Enter(Vec2::new(-60.0, 0.0), 0.1), UiTransform::IDENTITY, Node { position_type: PositionType::Absolute, left: m, top: m, ..default() }))
        .with_children(|corner| {
            corner.spawn(st.glass(24.0)).insert(Node { width: st.px(256.0), padding: UiRect::all(st.px(14.0)), flex_direction: FlexDirection::Column, border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(st.px(24.0)), ..default() }).with_children(|p| {
                // Lap counter and the live delta pill
                p.spawn(Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, ..default() }).with_children(|r| {
                    r.spawn((Txt::LapNo, data(&st, "VOLTA 1", 13.0, CHALK)));
                    r.spawn((DeltaPill, Node { padding: UiRect::axes(st.px(8.0), st.px(2.0)), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(Color::NONE))).with_children(|b| {
                        b.spawn((Txt::Delta, data(&st, "SEM VOLTA DE REF.", 10.0, SLATE)));
                    });
                });
                // The ±1 s gauge
                p.spawn((Node { height: st.px(6.0), margin: UiRect::vertical(st.px(10.0)), border_radius: BorderRadius::MAX, overflow: Overflow::clip(), ..default() }, BackgroundColor(TITANIUM))).with_children(|g| {
                    g.spawn(Node { width: Val::Percent(50.0), height: Val::Percent(100.0), justify_content: JustifyContent::FlexEnd, ..default() }).with_children(|h| {
                        h.spawn((DeltaHalf(true, false), Node { width: Val::Percent(0.0), height: Val::Percent(100.0), ..default() }, BackgroundColor(GAIN)));
                    });
                    g.spawn(Node { width: Val::Percent(50.0), height: Val::Percent(100.0), ..default() }).with_children(|h| {
                        h.spawn((DeltaHalf(false, false), Node { width: Val::Percent(0.0), height: Val::Percent(100.0), ..default() }, BackgroundColor(LOSS)));
                    });
                    g.spawn((Node { position_type: PositionType::Absolute, left: Val::Percent(50.0), width: Val::Px(1.0), height: Val::Percent(100.0), ..default() }, BackgroundColor(CHALK.with_alpha(0.5))));
                });
                // The lap clock
                p.spawn(Node { align_items: AlignItems::Center, column_gap: st.px(8.0), ..default() }).with_children(|r| {
                    r.spawn((Txt::LapClock, data(&st, "-:--.---", 38.0, CHALK)));
                    r.spawn((InvalidTag, Node { padding: UiRect::axes(st.px(6.0), st.px(2.0)), border_radius: BorderRadius::MAX, display: Display::None, ..default() }, BackgroundColor(LOSS))).with_children(|b| {
                        b.spawn(data(&st, "INVÁLIDA", 10.0, CHALK));
                    });
                });
                // Sector cells
                p.spawn(Node { column_gap: st.px(4.0), margin: UiRect::top(st.px(10.0)), ..default() }).with_children(|r| {
                    for s in 0..3 {
                        r.spawn((Node { flex_grow: 1.0, flex_basis: Val::Px(0.0), flex_direction: FlexDirection::Column, padding: UiRect::axes(st.px(8.0), st.px(6.0)), border_radius: BorderRadius::all(st.px(8.0)), row_gap: st.px(4.0), ..default() }, BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.05))))
                            .with_children(|c| {
                                c.spawn((SectorStrip(s), Node { height: st.px(4.0), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(TITANIUM)));
                                c.spawn((Txt::SectorName(s), lbl(&st, &format!("S{}", s + 1))));
                                c.spawn((Txt::SectorTime(s), data(&st, "--.---", 12.0, SLATE)));
                            });
                    }
                });
                // Last and best lap
                p.spawn((Node { justify_content: JustifyContent::SpaceBetween, margin: UiRect::top(st.px(10.0)), padding: UiRect::top(st.px(10.0)), border: UiRect::top(Val::Px(1.0)), ..default() }, BorderColor::all(LINE))).with_children(|r| {
                    r.spawn(Node { flex_direction: FlexDirection::Column, ..default() }).with_children(|c| {
                        c.spawn(lbl(&st, "Última volta"));
                        c.spawn((Txt::Last, data(&st, "-:--.---", 15.0, CHALK.with_alpha(0.9))));
                    });
                    r.spawn(Node { flex_direction: FlexDirection::Column, align_items: AlignItems::FlexEnd, ..default() }).with_children(|c| {
                        c.spawn(lbl(&st, "Melhor volta"));
                        c.spawn((Txt::Best, data(&st, "-:--.---", 15.0, CHALK)));
                    });
                });
            });
        });

    // ---- Top centre: the ±1 s delta ribbon ----
    if st.delta {
        commands
            .spawn((HudRoot, Enter(Vec2::new(0.0, -50.0), 0.2), UiTransform::IDENTITY, Node { position_type: PositionType::Absolute, top: m, width: Val::Percent(100.0), justify_content: JustifyContent::Center, ..default() }))
            .with_children(|w| {
                w.spawn(st.glass(999.0)).insert(Node { width: st.px(260.0), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, padding: UiRect::axes(st.px(12.0), st.px(6.0)), row_gap: st.px(5.0), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::MAX, ..default() }).with_children(|p| {
                    p.spawn((Txt::DeltaBig, data(&st, "±0.000", 18.0, SLATE)));
                    p.spawn((Node { width: Val::Percent(100.0), height: st.px(5.0), border_radius: BorderRadius::MAX, overflow: Overflow::clip(), ..default() }, BackgroundColor(TITANIUM))).with_children(|g| {
                        g.spawn(Node { width: Val::Percent(50.0), height: Val::Percent(100.0), justify_content: JustifyContent::FlexEnd, ..default() }).with_children(|h| {
                            h.spawn((DeltaHalf(true, true), Node { width: Val::Percent(0.0), height: Val::Percent(100.0), ..default() }, BackgroundColor(GAIN)));
                        });
                        g.spawn(Node { width: Val::Percent(50.0), height: Val::Percent(100.0), ..default() }).with_children(|h| {
                            h.spawn((DeltaHalf(false, true), Node { width: Val::Percent(0.0), height: Val::Percent(100.0), ..default() }, BackgroundColor(LOSS)));
                        });
                    });
                });
            });
    }

    // ---- Top right: the circuit map ----
    if st.map {
        let info = crate::menu::track_info(&settings.track);
        let n = circuit.samples.len().max(1);
        let (min, max) = circuit.samples.iter().fold((Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)), |(a, b), s| (a.min(Vec2::new(s.p[0], s.p[2])), b.max(Vec2::new(s.p[0], s.p[2]))));
        let span = (max - min).max(Vec2::splat(1.0));
        let k = ((MAP_W - 16.0) / span.x).min((MAP_H - 16.0) / span.y);
        let off = Vec2::new((MAP_W - span.x * k) / 2.0, (MAP_H - span.y * k) / 2.0);
        let total: f32 = info.sectors.iter().sum::<f32>().max(1.0);
        let split = |s: f32| -> usize {
            let mut acc = 0.0;
            for (i, l) in info.sectors.iter().enumerate() {
                acc += l / total * circuit.length;
                if s < acc {
                    return i.min(2);
                }
            }
            2
        };
        let (lo_y, hi_y) = circuit.samples.iter().fold((f32::MAX, f32::MIN), |(a, b), s| (a.min(s.p[1]), b.max(s.p[1])));
        commands
            .spawn((HudRoot, Enter(Vec2::new(60.0, 0.0), 0.15), UiTransform::IDENTITY, Node { position_type: PositionType::Absolute, right: m, top: m, ..default() }))
            .with_children(|corner| {
                corner.spawn(st.glass(24.0)).insert(Node { width: st.px(290.0), padding: UiRect::all(st.px(14.0)), flex_direction: FlexDirection::Column, border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(st.px(24.0)), ..default() }).with_children(|p| {
                    p.spawn(data(&st, &info.name, 14.0, CHALK));
                    p.spawn(lbl(&st, &format!("{} · {:.2} km · {} curvas", info.place, info.length_km, info.turns)));
                    p.spawn(Node { width: st.px(MAP_W), height: st.px(MAP_H), margin: UiRect::top(st.px(8.0)), ..default() }).with_children(|mp| {
                        for d in 0..MAP_DOTS {
                            let i = d * n / MAP_DOTS;
                            let s = &circuit.samples[i];
                            let q = off + Vec2::new(s.p[0] - min.x, s.p[2] - min.y) * k;
                            let c = [CYAN, VOLT, PINK][split(s.s)];
                            mp.spawn((Node { position_type: PositionType::Absolute, left: st.px(q.x - 2.0), top: st.px(q.y - 2.0), width: st.px(4.0), height: st.px(4.0), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(c)));
                        }
                        // The start line
                        let s0 = &circuit.samples[0];
                        let q0 = off + Vec2::new(s0.p[0] - min.x, s0.p[2] - min.y) * k;
                        mp.spawn((Node { position_type: PositionType::Absolute, left: st.px(q0.x - 5.0), top: st.px(q0.y - 1.5), width: st.px(10.0), height: st.px(3.0), ..default() }, BackgroundColor(CHALK)));
                        mp.spawn((
                            MapCar,
                            Node { position_type: PositionType::Absolute, width: st.px(11.0), height: st.px(11.0), border: UiRect::all(st.px(2.0)), border_radius: BorderRadius::MAX, ..default() },
                            BackgroundColor(st.accent()),
                            BorderColor::all(VOID),
                            BoxShadow::new(st.accent().with_alpha(0.7), Val::Px(0.0), Val::Px(0.0), Val::Px(0.0), st.px(8.0)),
                        ));
                    });
                    commands_legend(p, &st);
                    // Elevation profile
                    p.spawn((Node { flex_direction: FlexDirection::Column, margin: UiRect::top(st.px(10.0)), padding: UiRect::all(st.px(10.0)), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(st.px(12.0)), row_gap: st.px(6.0), ..default() }, BackgroundColor(WELL), BorderColor::all(TITANIUM))).with_children(|e| {
                        e.spawn(Node { justify_content: JustifyContent::SpaceBetween, ..default() }).with_children(|r| {
                            r.spawn(lbl(&st, "Altimetria"));
                            r.spawn(data(&st, &format!("Δ {:.0} m", hi_y - lo_y), 12.0, CHALK));
                        });
                        e.spawn(Node { height: st.px(44.0), align_items: AlignItems::FlexEnd, column_gap: Val::Px(1.0), ..default() }).with_children(|b| {
                            for j in 0..ELEV_N {
                                let s = &circuit.samples[j * n / ELEV_N];
                                let f = if hi_y > lo_y { (s.p[1] - lo_y) / (hi_y - lo_y) } else { 0.5 };
                                b.spawn((Node { flex_grow: 1.0, height: Val::Percent(12.0 + f * 88.0), border_radius: BorderRadius::top(Val::Px(1.0)), ..default() }, BackgroundColor([CYAN, VOLT, PINK][split(s.s)].with_alpha(0.55))));
                            }
                        });
                    });
                });
            });
    }

    // ---- Bottom left: the tyre matrix and the key hints ----
    commands
        .spawn((HudRoot, Enter(Vec2::new(-60.0, 0.0), 0.25), UiTransform::IDENTITY, Node { position_type: PositionType::Absolute, left: m, bottom: m, flex_direction: FlexDirection::Column, align_items: AlignItems::FlexStart, row_gap: st.px(8.0), ..default() }))
        .with_children(|corner| {
            if st.tyres {
                corner.spawn(st.glass(24.0)).insert(Node { width: st.px(288.0), padding: UiRect::all(st.px(12.0)), flex_direction: FlexDirection::Column, row_gap: st.px(6.0), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(st.px(24.0)), ..default() }).with_children(|p| {
                    p.spawn(Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, ..default() }).with_children(|r| {
                        r.spawn(lbl(&st, "Pneus e freios"));
                        r.spawn((Txt::Window, lbl(&st, "")));
                    });
                    for row in 0..2 {
                        p.spawn(Node { column_gap: st.px(6.0), ..default() }).with_children(|r| {
                            for col in 0..2 {
                                tyre_card(r, &st, row * 2 + col);
                            }
                        });
                    }
                });
            }
            corner.spawn(st.glass(999.0)).insert(Node { padding: UiRect::new(st.px(10.0), st.px(14.0), st.px(7.0), st.px(7.0)), column_gap: st.px(12.0), align_items: AlignItems::Center, border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::MAX, ..default() }).with_children(|h| {
                for (k, l) in [("ESC", "Menu"), ("C", "Câmera"), ("R", "Pista"), ("Bksp", "Reiniciar"), ("P", "Piloto")] {
                    h.spawn(Node { column_gap: st.px(6.0), align_items: AlignItems::Center, ..default() }).with_children(|c| {
                        c.spawn((Node { padding: UiRect::axes(st.px(6.0), st.px(2.0)), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(st.px(5.0)), ..default() }, BackgroundColor(TITANIUM), BorderColor::all(LINE))).with_children(|kc| {
                            kc.spawn(data(&st, k, 11.0, CHALK));
                        });
                        c.spawn(data(&st, l, 12.0, CHALK));
                    });
                }
            });
        });

    // ---- Bottom centre: the input trace over the speed cluster ----
    let aero_label = if settings.car == "lc26" { "Modo reta" } else { "DRS" };
    commands
        .spawn((HudRoot, Enter(Vec2::new(0.0, 70.0), 0.3), UiTransform::IDENTITY, Node { position_type: PositionType::Absolute, bottom: m, width: Val::Percent(100.0), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: st.px(8.0), ..default() }))
        .with_children(|col| {
            if st.trace {
                col.spawn(st.glass(16.0)).insert(Node { flex_direction: FlexDirection::Column, row_gap: st.px(6.0), padding: UiRect::new(st.px(12.0), st.px(12.0), st.px(8.0), st.px(10.0)), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(st.px(16.0)), ..default() }).with_children(|p| {
                    p.spawn(Node { column_gap: st.px(10.0), align_items: AlignItems::Center, ..default() }).with_children(|r| {
                        for (c, l) in [(GREEN, "Acelerador"), (CRIMSON, "Freio"), (CYAN, "Direção")] {
                            r.spawn(Node { column_gap: st.px(4.0), align_items: AlignItems::Center, ..default() }).with_children(|k| {
                                k.spawn((Node { width: st.px(10.0), height: st.px(3.0), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(c)));
                                k.spawn(lbl(&st, l));
                            });
                        }
                        r.spawn((Txt::Steer, lbl(&st, "0.0°")));
                    });
                    p.spawn(Node { column_gap: st.px(10.0), align_items: AlignItems::FlexEnd, ..default() }).with_children(|r| {
                        r.spawn((Node { width: st.px(TRACE_W), height: st.px(TRACE_H), border_radius: BorderRadius::all(st.px(8.0)), overflow: Overflow::clip(), ..default() }, BackgroundColor(WELL))).with_children(|t| {
                            for y in [0.25, 0.5, 0.75] {
                                t.spawn((Node { position_type: PositionType::Absolute, top: Val::Percent(y * 100.0), width: Val::Percent(100.0), height: Val::Px(1.0), ..default() }, BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.08))));
                            }
                            for i in 0..TRACE_N {
                                for (k, c) in [GREEN, CRIMSON, CYAN].into_iter().enumerate() {
                                    t.spawn((TraceDot(i, k), Node { position_type: PositionType::Absolute, left: st.px(i as f32 * TRACE_W / TRACE_N as f32), top: st.px(TRACE_H - 2.0), width: st.px(2.6), height: st.px(2.6), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(c)));
                                }
                            }
                        });
                        // The pedal bars beside it
                        r.spawn(Node { column_gap: st.px(5.0), align_items: AlignItems::FlexEnd, ..default() }).with_children(|b| {
                            input_bar(b, &st, Bar::PedalBrake, "F", CRIMSON, TRACE_H - 14.0);
                            input_bar(b, &st, Bar::PedalThrottle, "A", GREEN, TRACE_H - 14.0);
                        });
                    });
                });
            }
            // The speed cluster (the single-seater style draws its own, in the middle)
            if !st.f1 { col.spawn(st.glass(24.0)).insert(Node { width: st.px(320.0), padding: UiRect::axes(st.px(14.0), st.px(12.0)), flex_direction: FlexDirection::Column, border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(st.px(24.0)), ..default() }).with_children(|p| {
                // Car badge, shift call and rpm
                p.spawn(Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, ..default() }).with_children(|r| {
                    r.spawn(Node { column_gap: st.px(6.0), align_items: AlignItems::Center, ..default() }).with_children(|b| {
                        b.spawn(badge(&st, car.map(|c| c.class).unwrap_or("Carro"), VOID, st.accent()));
                        b.spawn((ShiftBadge, badge(&st, "Troca", VOID, SHIFT))).insert(Visibility::Hidden);
                    });
                    r.spawn(Node { column_gap: st.px(4.0), align_items: AlignItems::Baseline, ..default() }).with_children(|t| {
                        t.spawn((Txt::Rpm, data(&st, "0", 13.0, CHALK)));
                        t.spawn(lbl(&st, "rpm"));
                    });
                });
                // 15 shift lights
                p.spawn((Node { margin: UiRect::vertical(st.px(10.0)), column_gap: st.px(4.0), padding: UiRect::axes(st.px(8.0), st.px(6.0)), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(WELL))).with_children(|l| {
                    for i in 0..REV_LEDS {
                        l.spawn((Led(i), Node { flex_grow: 1.0, height: st.px(8.0), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.07))));
                    }
                });
                // Inputs | speed | gear | battery
                p.spawn(Node { column_gap: st.px(14.0), align_items: AlignItems::Center, ..default() }).with_children(|r| {
                    r.spawn(Node { column_gap: st.px(5.0), align_items: AlignItems::FlexEnd, ..default() }).with_children(|b| {
                        input_bar(b, &st, Bar::Brake, "F", CRIMSON, 64.0);
                        input_bar(b, &st, Bar::Throttle, "A", GREEN, 64.0);
                        input_bar(b, &st, Bar::Force, "FF", INFO, 64.0);
                    });
                    r.spawn(Node { flex_grow: 1.0, flex_direction: FlexDirection::Column, align_items: AlignItems::FlexEnd, ..default() }).with_children(|c| {
                        c.spawn((Txt::Speed, data(&st, "0", 58.0, CHALK)));
                        c.spawn((Txt::SpeedSub, lbl(&st, "km/h")));
                    });
                    r.spawn((GearBox, Node { width: st.px(70.0), height: st.px(80.0), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, justify_content: JustifyContent::Center, border: UiRect::all(st.px(2.0)), border_radius: BorderRadius::all(st.px(24.0)), ..default() }, BackgroundColor(WELL), BorderColor::all(st.accent()), UiTransform::IDENTITY))
                        .with_children(|g| {
                            g.spawn(lbl(&st, "Marcha"));
                            g.spawn((Txt::Gear, data(&st, "N", 48.0, CHALK)));
                        });
                    r.spawn((Node { width: st.px(10.0), height: st.px(80.0), border_radius: BorderRadius::MAX, overflow: Overflow::clip(), flex_direction: FlexDirection::Column, justify_content: JustifyContent::FlexEnd, ..default() }, BackgroundColor(TITANIUM))).with_children(|b| {
                        b.spawn((Bar::Ers, Node { width: Val::Percent(100.0), height: Val::Percent(0.0), ..default() }, BackgroundColor(INFO)));
                    });
                });
                // Aero, boost and the battery (or longitudinal G)
                p.spawn((Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, margin: UiRect::top(st.px(12.0)), padding: UiRect::top(st.px(10.0)), border: UiRect::top(Val::Px(1.0)), ..default() }, BorderColor::all(LINE))).with_children(|r| {
                    r.spawn(Node { column_gap: st.px(6.0), ..default() }).with_children(|b| {
                        b.spawn((AeroPill, Node { padding: UiRect::axes(st.px(8.0), st.px(3.0)), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(TITANIUM))).with_children(|c| {
                            c.spawn((Txt::Aero, data(&st, &aero_label.to_uppercase(), 10.0, SLATE)));
                        });
                        if has_ers {
                            b.spawn((BoostPill, Node { padding: UiRect::axes(st.px(8.0), st.px(3.0)), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(TITANIUM))).with_children(|c| {
                                c.spawn((Txt::Boost, data(&st, if settings.car == "lc26" { "OVERTAKE" } else { "BOOST" }, 10.0, SLATE)));
                            });
                        }
                    });
                    r.spawn(Node { column_gap: st.px(6.0), align_items: AlignItems::Baseline, ..default() }).with_children(|t| {
                        t.spawn((Txt::ErsLabel, lbl(&st, if has_ers { "ERS" } else { "G long" })));
                        t.spawn((Txt::Ers, data(&st, "", 17.0, CHALK)));
                    });
                });
            }); }
        });

    // ---- The proximity radar: centred just under the horizon, hidden until a car is within 25 m ----
    if st.radar {
        let d = st.f(170.0);
        commands
            .spawn((HudRoot, Node { position_type: PositionType::Absolute, top: Val::Percent(58.0), width: Val::Percent(100.0), justify_content: JustifyContent::Center, margin: UiRect::top(Val::Px(-d / 2.0)), ..default() }))
            .with_children(|c| {
                c.spawn((
                    Radar(0.0),
                    Node { width: Val::Px(d), height: Val::Px(d), border_radius: BorderRadius::MAX, justify_content: JustifyContent::Center, align_items: AlignItems::Center, overflow: Overflow::clip(), ..default() },
                    BackgroundGradient(vec![Gradient::Radial(RadialGradient::new(UiPosition::CENTER, RadialGradientShape::ClosestSide, vec![ColorStop::auto(VOID.with_alpha(0.55)), ColorStop::auto(VOID.with_alpha(0.0))]))]),
                    UiTransform::IDENTITY,
                    Visibility::Hidden,
                ))
                .with_children(|r| {
                    for f in [0.45, 0.85] {
                        r.spawn((Node { position_type: PositionType::Absolute, width: Val::Px(d * f), height: Val::Px(d * f), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::MAX, ..default() }, BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.12))));
                    }
                    let (cw, ch) = (st.f(10.0), st.f(22.0));
                    r.spawn((Node { position_type: PositionType::Absolute, width: Val::Px(cw), height: Val::Px(ch), border_radius: BorderRadius::all(Val::Px(3.0)), ..default() }, BackgroundColor(st.accent())));
                    for i in 0..MAX_RIVALS {
                        r.spawn((RadarBlip(i), Node { position_type: PositionType::Absolute, width: Val::Px(cw), height: Val::Px(ch), border_radius: BorderRadius::all(Val::Px(3.0)), ..default() }, BackgroundColor(CHALK), UiTransform::IDENTITY, Visibility::Hidden));
                    }
                });
            });
    }
}

fn commands_legend(p: &mut ChildSpawnerCommands, st: &Style) {
    p.spawn(Node { column_gap: st.px(12.0), margin: UiRect::top(st.px(6.0)), ..default() }).with_children(|l| {
        for (c, s) in [(CYAN, "S1"), (VOLT, "S2"), (PINK, "S3")] {
            l.spawn(Node { column_gap: st.px(5.0), align_items: AlignItems::Center, ..default() }).with_children(|k| {
                k.spawn((Node { width: st.px(8.0), height: st.px(8.0), border_radius: BorderRadius::all(Val::Px(2.0)), ..default() }, BackgroundColor(c)));
                k.spawn(lbl(st, s));
            });
        }
    });
}

/// One corner card: the tyre from above (three tread bands in a carcass ring), the brake glow bar, temps, PSI and life
fn tyre_card(p: &mut ChildSpawnerCommands, st: &Style, i: usize) {
    let right = i % 2 == 1;
    let names = ["FE", "FD", "TE", "TD"];
    p.spawn((
        Node { flex_grow: 1.0, flex_basis: Val::Px(0.0), column_gap: st.px(7.0), padding: UiRect::all(st.px(7.0)), flex_direction: if right { FlexDirection::RowReverse } else { FlexDirection::Row }, border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(st.px(12.0)), ..default() },
        BackgroundColor(WELL),
        BorderColor::all(TITANIUM),
    ))
    .with_children(|c| {
        c.spawn((TyreRing(i), Node { width: st.px(30.0), height: st.px(48.0), column_gap: st.px(2.0), padding: UiRect::all(st.px(3.0)), border: UiRect::all(st.px(2.5)), border_radius: BorderRadius::all(st.px(7.0)), ..default() }, BorderColor::all(GREEN)))
            .with_children(|t| {
                for b in 0..3 {
                    t.spawn((Node { flex_grow: 1.0, flex_direction: FlexDirection::Column, justify_content: JustifyContent::FlexEnd, border_radius: BorderRadius::all(Val::Px(2.0)), overflow: Overflow::clip(), ..default() }, BackgroundColor(CARBON))).with_children(|f| {
                        f.spawn((TyreBand(i, b), Node { width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() }, BackgroundColor(GREEN)));
                    });
                }
            });
        c.spawn((Node { width: st.px(6.0), height: st.px(48.0), border_radius: BorderRadius::MAX, overflow: Overflow::clip(), flex_direction: FlexDirection::Column, justify_content: JustifyContent::FlexEnd, ..default() }, BackgroundColor(CARBON))).with_children(|b| {
            b.spawn((BrakeFill(i), Node { width: Val::Percent(100.0), height: Val::Percent(10.0), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(SLATE)));
        });
        c.spawn(Node { flex_grow: 1.0, flex_direction: FlexDirection::Column, align_items: if right { AlignItems::FlexEnd } else { AlignItems::FlexStart }, row_gap: Val::Px(1.0), ..default() }).with_children(|t| {
            t.spawn(Node { width: Val::Percent(100.0), justify_content: JustifyContent::SpaceBetween, flex_direction: if right { FlexDirection::RowReverse } else { FlexDirection::Row }, ..default() }).with_children(|h| {
                h.spawn(lbl(st, names[i]));
                h.spawn((Txt::TyreLife(i), data(st, "100%", 10.0, SLATE)));
            });
            t.spawn((Txt::TyreTemp(i), data(st, "--°", 16.0, GREEN)));
            t.spawn((Txt::TyrePsi(i), data(st, "", 10.0, SLATE)));
            t.spawn((Txt::TyreBrake(i), data(st, "", 10.0, SLATE)));
        });
    });
}

/// Panels slide in from their edge at the start
fn enter(time: Res<Time>, born: Res<Born>, settings: Res<Settings>, mut q: Query<(&Enter, &mut UiTransform)>) {
    let t = time.elapsed_secs() - born.0;
    if t > 2.5 {
        return;
    }
    for (e, mut tr) in &mut q {
        let f = if settings.hud_motion { ease_out((t - e.1) / 0.6) } else { 1.0 };
        let off = e.0 * (1.0 - f) * settings.hud_scale;
        tr.translation = Val2::px(off.x, off.y);
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn update_cluster(
    drive: Res<Drive>,
    settings: Res<Settings>,
    time: Res<Time>,
    mut leds: Query<(&Led, &mut BackgroundColor), (Without<Bar>, Without<AeroPill>, Without<BoostPill>)>,
    mut bars: Query<(&Bar, &mut Node, &mut BackgroundColor), (Without<Led>, Without<AeroPill>, Without<BoostPill>)>,
    mut gear_box: Query<(&mut BorderColor, &mut UiTransform), With<GearBox>>,
    mut shift: Query<&mut Visibility, With<ShiftBadge>>,
    mut aero: Query<&mut BackgroundColor, (With<AeroPill>, Without<Led>, Without<Bar>, Without<BoostPill>)>,
    mut boost: Query<&mut BackgroundColor, (With<BoostPill>, Without<Led>, Without<Bar>, Without<AeroPill>)>,
    mut texts: Query<(&Txt, &mut Text, &mut TextColor)>,
    mut last_gear: Local<(i32, f32)>,
) {
    let f = &drive.frame;
    let st = Style::of(&settings);
    let now = time.elapsed_secs();
    let full = f.limiter_rpm.max(1000.0);
    let start = full * 0.62;
    let lit = (((f.rpm - start) / (full * 0.985 - start)) * REV_LEDS as f32).round() as i32;
    let flash = f.rpm >= full * 0.97;
    let blink = !flash || (now * 12.0).sin() > 0.0;
    for (l, mut bg) in &mut leds {
        let on = flash || (l.0 as i32) < lit;
        let c = if !on || !blink {
            Color::srgba(1.0, 1.0, 1.0, 0.07)
        } else if flash {
            SHIFT
        } else if l.0 < 5 {
            GREEN
        } else if l.0 < 10 {
            AMBER
        } else if l.0 < 13 {
            CRIMSON
        } else {
            SHIFT
        };
        if bg.0 != c {
            bg.0 = c;
        }
    }
    let ffb = (f.ffb.abs() * 100.0).min(100.0);
    for (b, mut n, mut bg) in &mut bars {
        let v = match b {
            Bar::Brake | Bar::PedalBrake => f.brake * 100.0,
            Bar::Throttle | Bar::PedalThrottle => f.throttle * 100.0,
            Bar::Force => {
                bg.0 = if f.ffb_clip { LOSS } else { INFO };
                ffb
            }
            // Without a battery, the rev band (LibreCorsa's "Engine RPM Band")
            Bar::Ers if settings.car == "lc26" || f.ers_pct < 99.5 => f.ers_pct.clamp(0.0, 100.0),
            Bar::Ers => {
                bg.0 = if flash { SHIFT } else { INFO };
                (f.rpm / full * 100.0).min(100.0)
            }
        };
        n.height = Val::Percent(v);
    }
    if f.gear != last_gear.0 {
        *last_gear = (f.gear, now);
    }
    for (mut b, mut tr) in &mut gear_box {
        b.set_all(if flash { SHIFT } else if f.x_mode { INFO } else { st.accent() });
        let pop = if st.motion { 1.0 - ease_out((now - last_gear.1) / 0.22) } else { 0.0 };
        tr.scale = Vec2::splat(1.0 + 0.08 * pop);
    }
    for mut v in &mut shift {
        *v = if flash { Visibility::Inherited } else { Visibility::Hidden };
    }
    for mut bg in &mut aero {
        bg.0 = if f.x_mode { INFO } else { TITANIUM };
    }
    for mut bg in &mut boost {
        bg.0 = if f.boost { INFO } else { TITANIUM };
    }
    let has_ers = settings.car == "lc26" || f.ers_pct < 99.5;
    for (t, mut txt, mut col) in &mut texts {
        let s = match t {
            Txt::Rpm => format!("{:.0}", f.rpm),
            Txt::Speed => format!("{:.0}", f.speed_ms * if settings.kmh { 3.6 } else { 2.236_94 }),
            Txt::SpeedSub => format!("{}  ·  {:.1} g lat", if settings.kmh { "KM/H" } else { "MPH" }, f.lat_g.abs()),
            Txt::Gear => match f.gear {
                -1 => "R".into(),
                0 => "N".into(),
                g => g.to_string(),
            },
            Txt::Aero => {
                col.0 = if f.x_mode { VOID } else { SLATE };
                continue;
            }
            Txt::Boost => {
                col.0 = if f.boost { VOID } else { SLATE };
                continue;
            }
            Txt::ErsLabel => (if !has_ers {
                "G LONG"
            } else if f.mguk_kw < -5.0 {
                "RECARGA"
            } else if f.mguk_kw > 5.0 {
                "DEPLOY"
            } else {
                "ERS SOC"
            })
            .into(),
            Txt::Ers => {
                if has_ers {
                    col.0 = if f.boost || f.mguk_kw > 5.0 { INFO } else { CHALK };
                    format!("{:.0}%", f.ers_pct)
                } else {
                    format!("{}{:.1} g", if f.long_g >= 0.0 { "+" } else { "−" }, f.long_g.abs())
                }
            }
            _ => continue,
        };
        set(&mut txt, s);
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn update_lap(
    drive: Res<Drive>,
    timing: Res<Timing>,
    mut texts: Query<(&Txt, &mut Text, &mut TextColor)>,
    mut halves: Query<(&DeltaHalf, &mut Node), (Without<InvalidTag>, Without<SectorStrip>)>,
    mut pill: Query<&mut BackgroundColor, (With<DeltaPill>, Without<SectorStrip>)>,
    mut strips: Query<(&SectorStrip, &mut BackgroundColor), Without<DeltaPill>>,
    mut invalid: Query<&mut Node, (With<InvalidTag>, Without<DeltaHalf>)>,
) {
    let elapsed = drive.elapsed;
    let delta = timing.delta();
    let bad = timing.running() && !timing.clean();
    let (done, now_s, now_t) = timing.live_sectors(elapsed);
    let rec = timing.best_sectors();
    let norm = delta.map(|d| (d as f32).clamp(-1.0, 1.0)).unwrap_or(0.0);
    for (h, mut n) in &mut halves {
        let k = if h.0 { (-norm).max(0.0) } else { norm.max(0.0) };
        n.width = Val::Percent(k * 100.0);
    }
    for mut bg in &mut pill {
        bg.0 = match delta {
            Some(d) if d <= 0.0 => GAIN,
            Some(_) => LOSS,
            None => Color::NONE,
        };
    }
    for mut n in &mut invalid {
        n.display = if bad { Display::Flex } else { Display::None };
    }
    let sector_colour = |s: usize| -> Color {
        match (done.get(s), rec.as_ref().and_then(|r| r.get(s))) {
            (Some(v), Some(r)) if v < r => BEST,
            (Some(_), Some(_)) => CAUTION,
            (Some(_), None) => GAIN,
            _ if s == now_s && timing.running() => INFO.with_alpha(0.5),
            _ => TITANIUM,
        }
    };
    for (s, mut bg) in &mut strips {
        bg.0 = sector_colour(s.0);
    }
    for (t, mut txt, mut col) in &mut texts {
        let s = match t {
            Txt::LapNo => format!("VOLTA {}", timing.laps.len() + 1),
            Txt::LapClock => {
                col.0 = if bad { LOSS } else { CHALK };
                lap_time(timing.lap_time(elapsed))
            }
            Txt::Delta => match delta {
                Some(d) => {
                    col.0 = VOID;
                    delta_text(d)
                }
                None => {
                    col.0 = SLATE;
                    "SEM VOLTA DE REF.".into()
                }
            },
            Txt::DeltaBig => match delta {
                Some(d) => {
                    col.0 = if d <= 0.0 { GAIN } else { LOSS };
                    delta_text(d)
                }
                None => {
                    col.0 = SLATE;
                    "±0.000".into()
                }
            },
            Txt::Last => lap_time(timing.last.map(|l| l.0)),
            Txt::Best => {
                col.0 = if timing.best_time().is_some() { BEST } else { CHALK };
                lap_time(timing.best_time())
            }
            Txt::SectorName(s) => {
                col.0 = if *s == now_s && timing.running() { INFO } else { SLATE };
                continue;
            }
            Txt::SectorTime(s) => match done.get(*s) {
                Some(v) => {
                    col.0 = CHALK;
                    format!("{v:.3}")
                }
                None if *s == now_s && timing.running() => {
                    col.0 = SLATE;
                    format!("{now_t:.1}")
                }
                None => {
                    col.0 = SLATE;
                    "--.---".into()
                }
            },
            _ => continue,
        };
        set(&mut txt, s);
    }
}

#[allow(clippy::type_complexity)]
fn update_tyres(
    drive: Res<Drive>,
    mut bands: Query<(&TyreBand, &mut Node, &mut BackgroundColor), Without<BrakeFill>>,
    mut rings: Query<(&TyreRing, &mut BorderColor)>,
    mut brakes: Query<(&BrakeFill, &mut Node, &mut BackgroundColor), Without<TyreBand>>,
    mut texts: Query<(&Txt, &mut Text, &mut TextColor)>,
) {
    let f = &drive.frame;
    let w = f.temp_window;
    for (b, mut n, mut bg) in &mut bands {
        let life = (100.0 - f.tyre_wear_pct[b.0]).max(6.0);
        n.height = Val::Percent(life);
        let t = f.bands[b.0][b.1];
        bg.0 = heat(if t > 1.0 { t } else { f.tyre_temp_c[b.0] }, w);
    }
    for (r, mut c) in &mut rings {
        c.set_all(heat(f.tyre_temp_c[r.0], w));
    }
    for (b, mut n, mut bg) in &mut brakes {
        n.height = Val::Percent((f.brake_c[b.0] / 1100.0).clamp(0.04, 1.0) * 100.0);
        bg.0 = brake_glow(f.brake_c[b.0]);
    }
    for (t, mut txt, mut col) in &mut texts {
        let s = match t {
            Txt::TyreLife(i) => {
                let life = (100.0 - f.tyre_wear_pct[*i]).max(0.0);
                col.0 = if life > 65.0 { SLATE } else if life > 35.0 { CAUTION } else { LOSS };
                format!("{life:.0}%")
            }
            Txt::TyreTemp(i) => {
                col.0 = heat(f.tyre_temp_c[*i], w);
                format!("{:.0}°", f.tyre_temp_c[*i])
            }
            Txt::TyrePsi(i) => {
                if f.psi[*i] <= 0.0 {
                    String::new()
                } else {
                    let d = f.psi[*i] - f.psi_optimal[*i];
                    col.0 = if d.abs() <= 0.5 { GREEN } else if d.abs() <= 1.5 { CAUTION } else { LOSS };
                    format!("{:.1} psi ({}{:.1})", f.psi[*i], if d >= 0.0 { "+" } else { "−" }, d.abs())
                }
            }
            Txt::TyreBrake(i) => {
                col.0 = brake_glow(f.brake_c[*i]);
                format!("freio {:.0}°", f.brake_c[*i])
            }
            Txt::Window => {
                if w[1] > w[0] {
                    format!("JANELA {:.0}–{:.0}°C", w[0], w[1])
                } else {
                    String::new()
                }
            }
            _ => continue,
        };
        set(&mut txt, s);
    }
}

fn update_trace(drive: Res<Drive>, time: Res<Time>, settings: Res<Settings>, circuit: Res<Circuit>, mut trace: ResMut<Trace>, mut dots: Query<(&TraceDot, &mut Node)>, mut texts: Query<(&Txt, &mut Text)>) {
    let f = &drive.frame;
    trace.clock += time.delta_secs();
    let step = 5.0 / TRACE_N as f32;
    let mut moved = false;
    while trace.clock >= step {
        trace.clock -= step;
        let h = trace.head;
        trace.samples[h] = [f.throttle, f.brake, f.steering];
        trace.head = (h + 1) % TRACE_N;
        moved = true;
    }
    for (t, mut txt) in &mut texts {
        if matches!(t, Txt::Steer) {
            set(&mut txt, format!("{:.1}°", (f.steering * circuit.lock_deg.max(1.0)).abs()));
        }
    }
    if !moved {
        return;
    }
    let k = settings.hud_scale;
    for (d, mut n) in &mut dots {
        let s = trace.samples[(trace.head + d.0) % TRACE_N];
        let y = match d.1 {
            0 => 1.0 - s[0],
            1 => 1.0 - s[1],
            _ => 0.5 + s[2].clamp(-1.0, 1.0) * 0.5,
        };
        n.top = Val::Px((4.0 + y * (TRACE_H - 9.0)) * k);
    }
}

/// Where a point of the circuit is drawn on the map card (unscaled pixels)
pub fn map_point(circuit: &Circuit, p: Vec3) -> Vec2 {
    let (min, max) = circuit.samples.iter().fold((Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)), |(a, b), s| (a.min(Vec2::new(s.p[0], s.p[2])), b.max(Vec2::new(s.p[0], s.p[2]))));
    let span = (max - min).max(Vec2::splat(1.0));
    let k = ((MAP_W - 16.0) / span.x).min((MAP_H - 16.0) / span.y);
    let off = Vec2::new((MAP_W - span.x * k) / 2.0, (MAP_H - span.y * k) / 2.0);
    off + Vec2::new(p.x - min.x, p.z - min.y) * k
}

fn update_map(settings: Res<Settings>, car: Res<CarState>, circuit: Res<Circuit>, mut dot: Query<&mut Node, With<MapCar>>) {
    let Ok(mut n) = dot.single_mut() else { return };
    let q = map_point(&circuit, car.position);
    let s = settings.hud_scale;
    n.left = Val::Px((q.x - 5.5) * s);
    n.top = Val::Px((q.y - 5.5) * s);
}

#[allow(clippy::type_complexity)]
fn update_radar(
    car: Res<CarState>,
    drive: Res<Drive>,
    rivals: Res<Rivals>,
    settings: Res<Settings>,
    time: Res<Time>,
    mut radar: Query<(&mut Radar, &mut Visibility, &mut UiTransform), (Without<RadarBlip>, Without<OffTrackGlow>)>,
    mut blips: Query<(&RadarBlip, &mut Node, &mut UiTransform, &mut Visibility, &mut BackgroundColor), (Without<Radar>, Without<OffTrackGlow>)>,
    mut glow: Query<&mut Visibility, (With<OffTrackGlow>, Without<Radar>, Without<RadarBlip>)>,
) {
    let st = Style::of(&settings);
    for mut v in &mut glow {
        let want = if drive.frame.off_track { Visibility::Inherited } else { Visibility::Hidden };
        if *v != want {
            *v = want;
        }
    }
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
    for (mut r, mut v, mut tr) in &mut radar {
        let target = if near { 1.0 } else { 0.0 };
        r.0 = if st.motion { r.0 + (target - r.0) * (1.0 - (-time.delta_secs() * 10.0).exp()) } else { target };
        *v = if r.0 > 0.02 { Visibility::Inherited } else { Visibility::Hidden };
        tr.scale = Vec2::splat(0.7 + 0.3 * ease_out(r.0));
    }
    let half = st.f(85.0);
    let px = half / RADAR_RANGE;
    for (b, mut n, mut t, mut v, mut bg) in &mut blips {
        match local.get(b.0) {
            Some((l, yaw)) if l.with_y(0.0).length() < RADAR_RANGE => {
                n.left = Val::Px(half - l.x * px - st.f(5.0));
                n.top = Val::Px(half - l.z * px - st.f(11.0));
                t.rotation = Rot2::radians(-yaw);
                // Alongside: the warning colour
                bg.0 = if l.z.abs() < 5.5 && l.x.abs() < 4.5 { CAUTION } else { CHALK };
                *v = Visibility::Inherited;
            }
            _ => *v = Visibility::Hidden,
        }
    }
    let _ = PI;
}
