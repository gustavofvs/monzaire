//! The driving HUD, flat and dark, in two parts.
//!  - the car's dial, bottom right: an open ring of revs (white, red at the top) with the throttle and brake as
//!    thin inner arcs, speed above a big gear, revs beside it, mode lights, then tags for the distance driven, the
//!    driver aids and a bar for the tyres (or the hybrid's charge)
//!  - the session, as on a broadcast: a timing tower of this session's laps (best first, with the gap to it and the
//!    lap being driven at the bottom), a name strip for the driver and the car, and a chart of the sectors against
//!    the best ones
//! Also: the whole circuit as a small floating 3D model in the bottom-left corner turning with the car, and a
//! proximity radar that only grows in while another car is within 25 m.
//! Each part can be switched off; accent, size, glass and motion are settings (the HUD rebuilds when one changes).
use crate::lc_track::Circuit;
use crate::menu::Settings;
use crate::modes::Timing;
use crate::{CarState, Drive, MainCamera};
use bevy::asset::RenderAssetUsages;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::transform::TransformSystems;
use bevy::window::PrimaryWindow;
use std::f32::consts::PI;

pub const INK: Color = Color::srgb(0.02, 0.024, 0.032);
pub const MINT: Color = Color::srgb(0.3, 0.92, 0.6);
pub const CORAL: Color = Color::srgb(1.0, 0.33, 0.28);
const GREY: Color = Color::srgba(0.62, 0.64, 0.68, 0.55);
const FAINT: Color = Color::srgba(1.0, 1.0, 1.0, 0.22);
const PURPLE: Color = Color::srgb(0.7, 0.6, 1.0);

/// The accent colours the player picks from
pub const ACCENTS: [(&str, Color); 6] = [
    ("Ciano", Color::srgb(0.1, 0.88, 1.0)),
    ("Vermelho", Color::srgb(1.0, 0.24, 0.2)),
    ("Âmbar", Color::srgb(1.0, 0.74, 0.25)),
    ("Menta", Color::srgb(0.3, 0.92, 0.6)),
    ("Lilás", Color::srgb(0.7, 0.6, 1.0)),
    ("Branco", Color::srgb(0.95, 0.96, 1.0)),
];

const RADAR_RANGE: f32 = 25.0;
const MAX_RIVALS: usize = 8;
const TOWER_ROWS: usize = 10;
/// How far in front of the eye the map model hangs (m): nearer than any cockpit part
const DEPTH: f32 = 0.2;

/// The other cars on track (position, orientation): the radar draws them. Empty while driving alone;
/// `MONZAIRE_RADAR_DEMO=1` puts two phantom cars beside and behind the player to see the radar work
#[derive(Resource, Default)]
pub struct Rivals(pub Vec<(Vec3, Quat)>);

/// When the HUD was (re)built, for its entrance; and the distance driven this session
#[derive(Resource, Default)]
struct Born(f32);
#[derive(Resource, Default)]
struct Odometer(f32);

#[derive(Component)]
struct HudRoot;
/// A panel that slides in from an edge at the start: its offset and its delay
#[derive(Component)]
struct Enter(Vec2, f32);
#[derive(Component)]
struct MapPivot;
#[derive(Component)]
struct MapModel;
#[derive(Component)]
struct MapDot;
/// A segment of one of the dial's arcs, with its place along it, 0..1 (the rev ring), or fixed
#[derive(Component, Clone, Copy)]
enum ArcSeg {
    Rev(f32),
    Fixed,
    Throttle(f32),
    Brake(f32),
}
#[derive(Component)]
enum Readout {
    Gear,
    Speed,
    Unit,
    Rpm,
    Odo,
    BarLabel,
}
#[derive(Component)]
enum Lamp {
    Straight,
    Auto,
    Limiter,
}
#[derive(Component)]
struct BarFill;
#[derive(Component)]
struct TyreDot(usize);
#[derive(Component)]
enum TowerText {
    Title,
    Clock,
    Row(usize, u8),
    LiveTime,
    LiveGap,
}
#[derive(Component)]
struct TowerRow(usize);
#[derive(Component)]
struct TowerBadge(usize);
#[derive(Component)]
struct SectorBar(usize, bool);
#[derive(Component)]
struct SectorGap(usize);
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
    tower: bool,
    pedals: bool,
    motion: bool,
    scale: f32,
    accent: i32,
    opacity: f32,
}

impl Style {
    fn of(s: &Settings) -> Self {
        Style { on: s.hud, map: s.hud_map, radar: s.hud_radar, tyres: s.hud_tyres, tower: s.hud_gmeter, pedals: s.hud_pedals, motion: s.hud_motion, scale: s.hud_scale, accent: s.hud_accent, opacity: s.hud_opacity }
    }
    fn accent(&self) -> Color {
        accent(self.accent)
    }
    fn px(&self, v: f32) -> Val {
        Val::Px(v * self.scale)
    }
    fn bg(&self) -> Color {
        Color::srgba(0.03, 0.035, 0.045, (self.opacity.max(0.2) * 1.3).min(0.95))
    }
}

/// Dark glass, used by other panels too
pub fn glass(a: f32) -> impl Bundle {
    (BackgroundColor(Color::srgba(0.03, 0.035, 0.045, (a * 1.3).min(0.95))), BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.08)))
}

fn accent(i: i32) -> Color {
    ACCENTS[i.rem_euclid(ACCENTS.len() as i32) as usize].1
}

fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

fn text(s: &str, size: f32, weight: FontWeight, c: Color) -> impl Bundle {
    (Text::new(s), crate::menu::font(size, weight), TextColor(c))
}

fn set(t: &mut Text, s: String) {
    if t.0 != s {
        t.0 = s;
    }
}

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        let driving = || in_state(crate::menu::AppState::Driving).and_then(resource_exists::<Circuit>);
        app.init_resource::<Rivals>()
            .init_resource::<Born>()
            .init_resource::<Odometer>()
            .add_systems(Update, (demo_rivals, build, enter, update_dial, update_tower, update_radar, fade_help).chain().run_if(driving()))
            .add_systems(PostUpdate, place_map.before(TransformSystems::Propagate).run_if(driving()));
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

/// The key help fades after the first seconds
fn fade_help(time: Res<Time>, born: Res<Born>, mut help: Query<&mut Visibility, With<crate::HelpText>>) {
    if born.0 > -50.0 && time.elapsed_secs() - born.0 > 10.0 {
        for mut v in &mut help {
            if *v != Visibility::Hidden {
                *v = Visibility::Hidden;
            }
        }
    }
}

/// Segments along an arc of a circle of radius `r` about (c, c), from `from` to `to` degrees (0 at the top,
/// clockwise)
#[allow(clippy::too_many_arguments)]
fn arc(p: &mut ChildSpawnerCommands, st: &Style, c: f32, r: f32, n: usize, from: f32, to: f32, w: f32, h: f32, tag: impl Fn(f32) -> ArcSeg, colour: Color) {
    for i in 0..n {
        let f = (i as f32 + 0.5) / n as f32;
        let a = (from + (to - from) * f).to_radians();
        p.spawn((
            tag(f),
            Node { position_type: PositionType::Absolute, left: st.px(c + r * a.sin() - w / 2.0), top: st.px(c - r * a.cos() - h / 2.0), width: st.px(w), height: st.px(h), ..default() },
            UiTransform { rotation: Rot2::radians(a), ..default() },
            BackgroundColor(colour),
        ));
    }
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
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut last: Local<Option<Style>>,
) {
    let st = Style::of(&settings);
    if *last == Some(st) {
        return;
    }
    let Ok(cam) = main.single() else { return };
    born.0 = if last.is_none() { time.elapsed_secs() + 0.5 } else { -100.0 };
    *last = Some(st);
    for e in &old {
        commands.entity(e).despawn();
    }
    commands.entity(cam).insert(IsDefaultUiCamera);
    if !st.on {
        return;
    }
    let k = st.scale;
    let acc = st.accent();
    let has_ers = settings.car == "lc26" || drive.frame.ers_pct < 99.5;
    let car = crate::menu::CARS.iter().find(|c| c.id == settings.car);

    // ---- The dial, bottom right ----
    let d = 290.0;
    let c = d / 2.0;
    let tag = |s: String| {
        (
            Node { padding: UiRect::axes(st.px(10.0), st.px(3.0)), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(st.px(7.0)), ..default() },
            BackgroundColor(st.bg()),
            BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.16)),
            children![(Text::new(s), crate::menu::font(13.0 * k, FontWeight::SEMIBOLD), TextColor(Color::WHITE))],
        )
    };
    let aid = |n: &str, v: i32| match v {
        x if x < 0 => format!("{n} auto"),
        0 => format!("{n} off"),
        x => format!("{n} {x}"),
    };
    commands
        .spawn((HudRoot, Enter(Vec2::new(60.0, 60.0), 0.1), UiTransform::IDENTITY, Node { position_type: PositionType::Absolute, right: st.px(26.0), bottom: st.px(16.0), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: st.px(7.0), ..default() }))
        .with_children(|col| {
            col.spawn((
                Node { width: st.px(d), height: st.px(d), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
                // A soft shade behind it, so it reads over a bright sky
                BackgroundGradient(vec![Gradient::Radial(RadialGradient::new(UiPosition::CENTER, RadialGradientShape::ClosestSide, vec![ColorStop::auto(Color::srgba(0.0, 0.0, 0.0, st.opacity * 0.8)), ColorStop::auto(Color::srgba(0.0, 0.0, 0.0, st.opacity * 0.6)), ColorStop::auto(Color::srgba(0.0, 0.0, 0.0, 0.0))]))]),
            ))
            .with_children(|h| {
                // The ring of revs, open at the bottom
                arc(h, &st, c, c - 12.0, 110, -128.0, 128.0, 4.6, 15.0, ArcSeg::Rev, GREY);
                // The top marker
                h.spawn((Node { position_type: PositionType::Absolute, left: st.px(c - 4.5), top: st.px(28.0), width: st.px(9.0), height: st.px(9.0), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(Color::WHITE)));
                // A thin arc over the speed
                arc(h, &st, c, c - 36.0, 28, -42.0, 42.0, 3.0, 3.0, |_| ArcSeg::Fixed, GREY);
                if st.pedals {
                    arc(h, &st, c, c - 30.0, 30, -122.0, -52.0, 3.4, 6.0, ArcSeg::Throttle, GREY);
                    arc(h, &st, c, c - 30.0, 30, 122.0, 52.0, 3.4, 6.0, ArcSeg::Brake, GREY);
                }
                // Mode lights left of the gear, revs right of it
                h.spawn(Node { position_type: PositionType::Absolute, left: st.px(56.0), top: st.px(110.0), flex_direction: FlexDirection::Column, row_gap: st.px(9.0), align_items: AlignItems::Center, ..default() }).with_children(|l| {
                    l.spawn((Lamp::Straight, text("DRS", 12.0 * k, FontWeight::BOLD, FAINT)));
                    l.spawn((Lamp::Auto, text("AUTO", 12.0 * k, FontWeight::BOLD, FAINT)));
                    l.spawn((Lamp::Limiter, text("LIM", 12.0 * k, FontWeight::BOLD, FAINT)));
                });
                h.spawn(Node { position_type: PositionType::Absolute, right: st.px(46.0), top: st.px(124.0), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, ..default() }).with_children(|r| {
                    r.spawn((Readout::Rpm, text("0", 24.0 * k, FontWeight::BOLD, Color::WHITE)));
                    r.spawn(text("rpm", 15.0 * k, FontWeight::MEDIUM, Color::WHITE));
                });
                h.spawn(Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, margin: UiRect::top(st.px(4.0)), ..default() }).with_children(|m| {
                    m.spawn((Readout::Speed, text("0", 34.0 * k, FontWeight::MEDIUM, Color::WHITE)));
                    m.spawn((Readout::Unit, text("km/h", 13.0 * k, FontWeight::MEDIUM, Color::srgba(1.0, 1.0, 1.0, 0.8))));
                    m.spawn((Readout::Gear, text("N", 112.0 * k, FontWeight::BOLD, Color::WHITE), UiTransform::IDENTITY, Node { margin: UiRect::top(st.px(-14.0)), ..default() }));
                });
            });
            col.spawn(tag(String::new())).insert(Readout::Odo);
            col.spawn(Node { flex_direction: FlexDirection::Row, column_gap: st.px(8.0), ..default() }).with_children(|r| {
                r.spawn(tag(aid("TC", settings.tc_level)));
                r.spawn(tag(aid("ABS", settings.abs_level)));
                r.spawn(tag(if settings.brake_bias > 0.0 { format!("BB {:.0}%", settings.brake_bias) } else { "BB auto".into() }));
            });
            col.spawn(Node { flex_direction: FlexDirection::Row, column_gap: st.px(8.0), align_items: AlignItems::Center, ..default() }).with_children(|r| {
                r.spawn((Readout::BarLabel, text(if has_ers { "ERS" } else { "Pneus" }, 13.0 * k, FontWeight::BOLD, Color::WHITE)));
                r.spawn((Node { width: st.px(150.0), height: st.px(10.0), ..default() }, BackgroundColor(Color::srgba(0.25, 0.26, 0.3, 0.8)))).with_children(|b| {
                    b.spawn((BarFill, Node { width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() }, BackgroundColor(Color::WHITE)));
                });
                if st.tyres {
                    for i in 0..4 {
                        r.spawn((TyreDot(i), Node { width: st.px(10.0), height: st.px(10.0), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(MINT)));
                    }
                }
            });
        });

    if st.tower {
        // ---- The timing tower, top left ----
        let head = Color::srgba(0.0, 0.0, 0.0, (st.opacity * 1.3).min(0.95));
        let row_bg = Color::srgba(0.02, 0.025, 0.035, (st.opacity * 1.1).min(0.9));
        commands
            .spawn((HudRoot, Enter(Vec2::new(-80.0, 0.0), 0.2), UiTransform::IDENTITY, Node { position_type: PositionType::Absolute, left: st.px(22.0), top: st.px(64.0), width: st.px(250.0), flex_direction: FlexDirection::Column, ..default() }))
            .with_children(|t| {
                t.spawn((Node { flex_direction: FlexDirection::Row, justify_content: JustifyContent::SpaceBetween, padding: UiRect::axes(st.px(10.0), st.px(6.0)), border: UiRect::top(st.px(3.0)), ..default() }, BackgroundColor(head), BorderColor::all(acc)))
                    .with_children(|h| {
                        h.spawn((TowerText::Title, text("", 13.0 * k, FontWeight::BOLD, Color::WHITE)));
                        h.spawn((TowerText::Clock, text("", 13.0 * k, FontWeight::SEMIBOLD, Color::WHITE)));
                    });
                t.spawn((Node { padding: UiRect::axes(st.px(10.0), st.px(4.0)), justify_content: JustifyContent::SpaceBetween, ..default() }, BackgroundColor(row_bg)))
                    .with_children(|h| {
                        h.spawn(text("Voltas da sessão", 11.0 * k, FontWeight::BOLD, Color::srgba(1.0, 1.0, 1.0, 0.65)));
                        h.spawn(text("Gap", 11.0 * k, FontWeight::BOLD, Color::srgba(1.0, 1.0, 1.0, 0.65)));
                    });
                for i in 0..TOWER_ROWS {
                    t.spawn((TowerRow(i), Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: st.px(8.0), padding: UiRect::axes(st.px(10.0), st.px(2.5)), display: Display::None, ..default() }, BackgroundColor(row_bg))).with_children(|r| {
                        r.spawn((TowerText::Row(i, 0), text("", 13.0 * k, FontWeight::BOLD, Color::WHITE), Node { width: st.px(22.0), ..default() }));
                        r.spawn((TowerText::Row(i, 1), text("", 13.0 * k, FontWeight::SEMIBOLD, Color::WHITE), Node { flex_grow: 1.0, ..default() }));
                        r.spawn((TowerBadge(i), Node { padding: UiRect::axes(st.px(5.0), st.px(0.0)), ..default() }, BackgroundColor(MINT))).with_children(|b| {
                            b.spawn((TowerText::Row(i, 2), text("", 11.0 * k, FontWeight::BOLD, INK)));
                        });
                        r.spawn((Node { width: st.px(66.0), justify_content: JustifyContent::FlexEnd, ..default() },)).with_children(|g| {
                            g.spawn((TowerText::Row(i, 3), text("", 13.0 * k, FontWeight::SEMIBOLD, Color::WHITE)));
                        });
                    });
                }
                // The lap being driven
                t.spawn((Node { flex_direction: FlexDirection::Row, justify_content: JustifyContent::SpaceBetween, padding: UiRect::axes(st.px(10.0), st.px(5.0)), margin: UiRect::top(st.px(2.0)), border: UiRect::left(st.px(3.0)), ..default() }, BackgroundColor(head), BorderColor::all(acc)))
                    .with_children(|r| {
                        r.spawn((TowerText::LiveTime, text("", 15.0 * k, FontWeight::BOLD, Color::WHITE)));
                        r.spawn((TowerText::LiveGap, text("", 15.0 * k, FontWeight::BOLD, Color::WHITE)));
                    });
            });

        // ---- The name strip, bottom centre ----
        let (name, class) = car.map(|c| (c.name, c.class)).unwrap_or(("", ""));
        commands
            .spawn((HudRoot, Enter(Vec2::new(0.0, 80.0), 0.35), UiTransform::IDENTITY, Node { position_type: PositionType::Absolute, bottom: st.px(22.0), width: Val::Percent(100.0), justify_content: JustifyContent::Center, ..default() }))
            .with_children(|w| {
                w.spawn((Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Stretch, ..default() }, BackgroundColor(head))).with_children(|s| {
                    s.spawn((Node { padding: UiRect::axes(st.px(11.0), st.px(6.0)), align_items: AlignItems::Center, ..default() }, BackgroundColor(acc))).with_children(|n| {
                        n.spawn(text("1", 18.0 * k, FontWeight::BOLD, INK));
                    });
                    s.spawn(Node { flex_direction: FlexDirection::Column, padding: UiRect::new(st.px(12.0), st.px(18.0), st.px(4.0), st.px(5.0)), ..default() }).with_children(|n| {
                        n.spawn(text("Você", 16.0 * k, FontWeight::BOLD, Color::WHITE));
                        n.spawn(text(&format!("{name}  ·  {class}"), 11.0 * k, FontWeight::MEDIUM, Color::srgba(1.0, 1.0, 1.0, 0.65)));
                    });
                });
            });

        // ---- The sector chart, above the dial ----
        commands
            .spawn((HudRoot, Enter(Vec2::new(60.0, 0.0), 0.3), UiTransform::IDENTITY, Node { position_type: PositionType::Absolute, right: st.px(30.0), bottom: st.px(420.0), width: st.px(240.0), flex_direction: FlexDirection::Column, row_gap: st.px(5.0), padding: UiRect::all(st.px(9.0)), border: UiRect::top(st.px(2.0)), ..default() }, BackgroundColor(row_bg), BorderColor::all(acc)))
            .with_children(|g| {
                g.spawn(text("Setores contra o recorde", 11.0 * k, FontWeight::BOLD, Color::srgba(1.0, 1.0, 1.0, 0.65)));
                for s in 0..3 {
                    g.spawn(Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: st.px(6.0), ..default() }).with_children(|r| {
                        r.spawn((Node { width: st.px(22.0), ..default() },)).with_children(|l| {
                            l.spawn(text(&format!("S{}", s + 1), 12.0 * k, FontWeight::BOLD, Color::WHITE));
                        });
                        r.spawn(Node { flex_direction: FlexDirection::Column, row_gap: st.px(2.0), flex_grow: 1.0, ..default() }).with_children(|b| {
                            b.spawn((SectorBar(s, false), Node { width: Val::Percent(0.0), height: st.px(6.0), ..default() }, BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.3))));
                            b.spawn((SectorBar(s, true), Node { width: Val::Percent(0.0), height: st.px(6.0), ..default() }, BackgroundColor(Color::WHITE)));
                        });
                        r.spawn((Node { width: st.px(56.0), justify_content: JustifyContent::FlexEnd, ..default() },)).with_children(|l| {
                            l.spawn((SectorGap(s), text("", 12.0 * k, FontWeight::BOLD, Color::WHITE)));
                        });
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
                    BackgroundGradient(vec![]),
                    BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.12)),
                    UiTransform::IDENTITY,
                    Visibility::Hidden,
                ))
                .with_children(|r| {
                    for f in [0.4, 0.75] {
                        r.spawn((Node { position_type: PositionType::Absolute, width: Val::Px(d * f), height: Val::Px(d * f), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::MAX, ..default() }, BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.1))));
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

/// Panels slide in from their edge at the start
fn enter(time: Res<Time>, born: Res<Born>, settings: Res<Settings>, mut q: Query<(&Enter, &mut UiTransform)>) {
    let t = time.elapsed_secs() - born.0;
    if t > 2.5 {
        return;
    }
    for (e, mut tr) in &mut q {
        let f = if settings.hud_motion { ease_out((t - e.1) / 0.7) } else { 1.0 };
        let off = e.0 * (1.0 - f) * settings.hud_scale;
        tr.translation = Val2::px(off.x, off.y);
    }
}

/// The whole circuit as a small slab on a dark disc with an accent rim, hung in the bottom-left corner. The pivot
/// turns it with the car; the model never changes
fn spawn_map(commands: &mut Commands, circuit: &Circuit, cam: Entity, st: &Style, meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) {
    let n = circuit.samples.len();
    let (min, max) = circuit.samples.iter().fold((Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)), |(a, b), s| (a.min(Vec2::new(s.p[0], s.p[2])), b.max(Vec2::new(s.p[0], s.p[2]))));
    let centre = (min + max) / 2.0;
    let floor = circuit.samples.iter().map(|s| s.p[1]).fold(f32::MAX, f32::min);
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
    // Opaque only: blended things miss the motion-vector pass and motion blur would smear them with the road
    let unlit = |c: Color| StandardMaterial { base_color: c, unlit: true, fog_enabled: false, cull_mode: None, ..default() };
    let quiet = || (NotShadowCaster, NotShadowReceiver);
    let pivot = commands.spawn((HudRoot, MapPivot, Transform::default(), Visibility::Hidden, ChildOf(cam))).id();
    let model = commands.spawn((MapModel, Transform::default(), Visibility::Inherited, ChildOf(pivot))).id();
    commands.spawn((Mesh3d(meshes.add(slab)), MeshMaterial3d(materials.add(unlit(Color::WHITE))), quiet(), ChildOf(model)));
    let p0 = at(0, 0.0);
    let f0 = circuit.forward(0);
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new((circuit.samples[0].w + 14.0) * unit, 0.004, 0.012))),
        MeshMaterial3d(materials.add(unlit(st.accent()))),
        Transform::from_translation(p0 + Vec3::Y * 0.002).with_rotation(Quat::from_rotation_y(f0.x.atan2(f0.z))),
        quiet(),
        ChildOf(model),
    ));
    commands.spawn((Mesh3d(meshes.add(Cylinder::new(0.62, 0.01))), MeshMaterial3d(materials.add(unlit(Color::srgb(0.02, 0.024, 0.03)))), Transform::from_xyz(0.0, -0.02, 0.0), quiet(), ChildOf(pivot)));
    commands.spawn((Mesh3d(meshes.add(Torus::new(0.615, 0.63))), MeshMaterial3d(materials.add(unlit(st.accent()))), Transform::from_xyz(0.0, -0.015, 0.0), quiet(), ChildOf(pivot)));
    commands.spawn((MapDot, Mesh3d(meshes.add(Sphere::new(0.035))), MeshMaterial3d(materials.add(unlit(CORAL))), Transform::default(), quiet(), ChildOf(model)));
    commands.insert_resource(MapFrame { centre, floor, unit });
}

#[derive(Resource)]
struct MapFrame {
    centre: Vec2,
    floor: f32,
    unit: f32,
}

fn screen_to_local(win: &Window, fov: f32, x: f32, y: f32) -> Vec3 {
    let h = DEPTH * (fov / 2.0).tan();
    let w = h * win.width() / win.height();
    Vec3::new((x / win.width() * 2.0 - 1.0) * w, (1.0 - y / win.height() * 2.0) * h, -DEPTH)
}

/// Hang the circuit model in its corner, tilted to be seen from above, turned so the car drives up the screen
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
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
    let c = screen_to_local(win, p.fov, 34.0 * k + size / 2.0, win.height() - 30.0 * k - size / 2.0);
    let a = screen_to_local(win, p.fov, 0.0, 0.0);
    let b = screen_to_local(win, p.fov, size, 0.0);
    let span = (b.x - a.x).abs();
    let tilt = if settings.hud_map == 2 { 1.45 } else { 0.95 };
    let fwd = (car.rotation * Vec3::Z).with_y(0.0).normalize_or(Vec3::Z);
    let heading = fwd.x.atan2(fwd.z);
    *pt = Transform::from_translation(c).with_rotation(Quat::from_rotation_x(tilt)).with_scale(Vec3::splat(span * 0.82 * grow.max(0.001)));
    if let Ok(mut m) = model.single_mut() {
        m.rotation = Quat::from_rotation_y(PI - heading);
    }
    if let Ok(mut d) = dot.single_mut() {
        d.translation = Vec3::new(car.position.x - f.centre.x, (car.position.y - f.floor) * 3.0 + 9.0, car.position.z - f.centre.y) * f.unit;
    }
    *vis = Visibility::Inherited;
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn update_dial(
    drive: Res<Drive>,
    settings: Res<Settings>,
    time: Res<Time>,
    mut odo: ResMut<Odometer>,
    mut segs: Query<(&ArcSeg, &mut BackgroundColor), (Without<BarFill>, Without<TyreDot>)>,
    mut readouts: Query<(&Readout, Option<&mut Text>, Option<&Children>, Option<&mut UiTransform>), Without<Lamp>>,
    mut texts: Query<&mut Text, (Without<Readout>, Without<Lamp>)>,
    mut lamps: Query<(&Lamp, &mut TextColor)>,
    mut bar: Query<&mut Node, With<BarFill>>,
    mut dots: Query<(&TyreDot, &mut BackgroundColor), (Without<ArcSeg>, Without<BarFill>)>,
    mut smooth: Local<(f32, f32, f32)>,
    mut gear: Local<(i32, f32)>,
) {
    let f = &drive.frame;
    let dt = time.delta_secs();
    let now = time.elapsed_secs();
    let acc = Style::of(&settings).accent();
    odo.0 += f.speed_ms * dt;
    let lim = f.limiter_rpm.max(1.0);
    let k = 1.0 - (-dt * 18.0).exp();
    smooth.0 += (f.rpm - smooth.0) * k;
    smooth.1 += (f.throttle - smooth.1) * k;
    smooth.2 += (f.brake - smooth.2) * k;
    let fill = (smooth.0 / lim).clamp(0.0, 1.0);
    let at_limit = f.rpm > lim * 0.975;
    let blink = (now * 16.0).sin() > 0.0;
    for (s, mut bg) in &mut segs {
        let want = match *s {
            ArcSeg::Fixed => GREY,
            ArcSeg::Rev(p) if at_limit && blink => {
                if p <= fill {
                    CORAL
                } else {
                    GREY
                }
            }
            ArcSeg::Rev(p) if p <= fill => {
                if p < 0.85 {
                    Color::WHITE
                } else {
                    CORAL
                }
            }
            ArcSeg::Rev(p) if p >= 0.85 => CORAL.with_alpha(0.35),
            ArcSeg::Throttle(p) if p <= smooth.1 => acc,
            ArcSeg::Brake(p) if p <= smooth.2 => CORAL,
            _ => GREY,
        };
        if bg.0 != want {
            bg.0 = want;
        }
    }
    if f.gear != gear.0 {
        *gear = (f.gear, now);
    }
    let tyre_left = (0..4).map(|i| 100.0 - f.tyre_wear_pct[i]).fold(100.0f32, f32::min);
    let has_ers = settings.car == "lc26" || f.ers_pct < 99.5;
    for (r, t, kids, tr) in &mut readouts {
        let s: String = match r {
            Readout::Gear => {
                if let Some(mut tr) = tr {
                    let a = if settings.hud_motion { 1.0 - ease_out((now - gear.1) / 0.26) } else { 0.0 };
                    tr.scale = Vec2::splat(1.0 + 0.18 * a);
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
            Readout::Odo => format!("{:.1} km", odo.0 / 1000.0),
            Readout::BarLabel => (if has_ers { "ERS" } else { "Pneus" }).into(),
        };
        if let Some(mut t) = t {
            set(&mut t, s);
        } else if let Some(kids) = kids {
            // A tag: its text is its child
            for c in kids.iter() {
                if let Ok(mut t) = texts.get_mut(c) {
                    set(&mut t, s.clone());
                }
            }
        }
    }
    for (l, mut c) in &mut lamps {
        let on = match l {
            Lamp::Straight => f.x_mode,
            Lamp::Auto => f.auto_gearbox,
            Lamp::Limiter => at_limit && blink,
        };
        c.0 = if !on {
            FAINT
        } else if matches!(l, Lamp::Limiter) {
            CORAL
        } else {
            acc
        };
    }
    for mut n in &mut bar {
        n.width = Val::Percent(if has_ers { f.ers_pct } else { tyre_left }.clamp(0.0, 100.0));
    }
    for (d, mut bg) in &mut dots {
        let t = f.tyre_temp_c[d.0];
        bg.0 = if t < 70.0 {
            Color::srgb(0.35, 0.6, 1.0)
        } else if t < 105.0 {
            MINT
        } else if t < 118.0 {
            Color::srgb(1.0, 0.74, 0.25)
        } else {
            CORAL
        };
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn update_tower(
    drive: Res<Drive>,
    timing: Res<Timing>,
    mut texts: Query<(&TowerText, &mut Text, &mut TextColor)>,
    mut rows: Query<(&TowerRow, &mut Node), Without<SectorBar>>,
    mut badges: Query<(&TowerBadge, &mut BackgroundColor), Without<SectorBar>>,
    mut bars: Query<(&SectorBar, &mut Node, &mut BackgroundColor), (Without<TowerBadge>, Without<TowerRow>)>,
    mut gaps: Query<(&SectorGap, &mut Text, &mut TextColor), Without<TowerText>>,
) {
    // This session's laps, quickest clean ones first, then the rest
    let mut laps: Vec<(usize, f64, bool)> = timing.laps.iter().enumerate().map(|(i, (t, _, c))| (i + 1, *t, *c)).collect();
    laps.sort_by(|a, b| (!a.2).cmp(&!b.2).then(a.1.total_cmp(&b.1)));
    let best = laps.first().filter(|l| l.2).map(|l| l.1);
    for (r, mut v) in &mut rows {
        let want = if r.0 < laps.len() { Display::Flex } else { Display::None };
        if v.display != want {
            v.display = want;
        }
    }
    for (b, mut bg) in &mut badges {
        if let Some(l) = laps.get(b.0) {
            bg.0 = if !l.2 {
                CORAL
            } else if Some(l.1) == best {
                PURPLE
            } else {
                MINT
            };
        }
    }
    let elapsed = drive.elapsed;
    for (t, mut txt, mut col) in &mut texts {
        let s = match t {
            TowerText::Title => timing.title(),
            TowerText::Clock => format!("Volta {}  ·  {:02}:{:02}", timing.laps.len() + 1, (elapsed / 60.0) as u32, (elapsed % 60.0) as u32),
            TowerText::Row(i, part) => match laps.get(*i) {
                Some(l) => match part {
                    0 => format!("{}", i + 1),
                    1 => format!("Volta {}", l.0),
                    2 => (if !l.2 {
                        "inválida"
                    } else if Some(l.1) == best {
                        "melhor"
                    } else {
                        "ok"
                    })
                    .into(),
                    _ => match best {
                        Some(b) if *i > 0 && l.2 => format!("+{:.3}", l.1 - b),
                        _ => crate::fmt_time(Some(l.1)),
                    },
                },
                None => String::new(),
            },
            TowerText::LiveTime => crate::fmt_time(timing.lap_time(elapsed)),
            TowerText::LiveGap => match timing.delta() {
                Some(g) => {
                    col.0 = if g < 0.0 { MINT } else { CORAL };
                    format!("{}{:.2}", if g < 0.0 { "−" } else { "+" }, g.abs())
                }
                None => {
                    let bad = timing.running() && !timing.clean();
                    col.0 = if bad { CORAL } else { Color::WHITE };
                    (if bad { "inválida" } else { "" }).into()
                }
            },
        };
        set(&mut txt, s);
    }
    // Sectors: this lap's (done ones, and the one being driven) against the record's
    let (done, now_s, now_t) = timing.live_sectors(elapsed);
    let rec = timing.best_sectors();
    let longest = rec.iter().flatten().chain(done.iter()).cloned().fold(1.0f64, f64::max).max(now_t);
    for (b, mut n, mut bg) in &mut bars {
        let v = if b.1 {
            if b.0 < done.len() {
                Some(done[b.0])
            } else if b.0 == now_s && timing.running() {
                Some(now_t)
            } else {
                None
            }
        } else {
            rec.as_ref().and_then(|r| r.get(b.0).copied())
        };
        n.width = Val::Percent(v.map(|v| (v / longest * 100.0) as f32).unwrap_or(0.0));
        if b.1 {
            let r = rec.as_ref().and_then(|r| r.get(b.0).copied());
            bg.0 = match (b.0 < done.len(), v, r) {
                (true, Some(v), Some(r)) if v < r => MINT,
                (true, Some(_), Some(_)) => CORAL,
                _ => Color::WHITE,
            };
        }
    }
    for (g, mut t, mut c) in &mut gaps {
        let s = match (done.get(g.0), rec.as_ref().and_then(|r| r.get(g.0))) {
            (Some(v), Some(r)) => {
                c.0 = if v < r { MINT } else { CORAL };
                format!("{}{:.3}", if v < r { "−" } else { "+" }, (v - r).abs())
            }
            (Some(v), None) => {
                c.0 = Color::WHITE;
                format!("{v:.3}")
            }
            _ => String::new(),
        };
        set(&mut t, s);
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
            Gradient::Linear(LinearGradient::to_bottom(vec![ColorStop::auto(st.bg()), ColorStop::auto(st.bg())])),
        ];
    }
    let half = 75.0 * st.scale;
    let px = half / RADAR_RANGE;
    for (b, mut n, mut t, mut v) in &mut blips {
        match local.get(b.0) {
            Some((l, yaw)) if l.with_y(0.0).length() < RADAR_RANGE => {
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
