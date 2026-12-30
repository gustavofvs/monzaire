//! The single-seater HUD: LibreCorsa's "F1-Like" race screen (AGPL-3.0), ported to Bevy.
//!  - top left: the lap header with the race's progress, then five rows of the running order centred on you
//!  - top right: the three sectors, your place and the lap clock, best and last laps, the delta as a full bar
//!  - bottom left: the circuit with every car on it
//!  - bottom centre: the twin-ring dial (battery and power flow on the left, revs and pedals on the right) with the
//!    rev lights, the gear, what the battery is doing and the boost call in the bridge between them
//!  - bottom right: the car from above with a life ring at each tyre
//! "Estilo do painel" picks it ("Monoposto").
use crate::lc_track::Circuit;
use crate::menu::Settings;
use crate::modes::Timing;
use crate::race::Race;
use crate::{CarState, Drive};
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;
use bevy::ui_render::prelude::{MaterialNode, UiMaterial, UiMaterialPlugin};

const CHALK: Color = Color::srgb(0.961, 0.969, 0.98);
const FOG: Color = Color::srgb(0.773, 0.796, 0.847);
const SLATE: Color = Color::srgb(0.557, 0.588, 0.667);
const LINE: Color = Color::srgb(0.149, 0.169, 0.239);
const VOID: Color = Color::srgb(0.031, 0.035, 0.051);
const WELL: Color = Color::srgb(0.02, 0.024, 0.031);
const VOLT: Color = Color::srgb(0.8, 1.0, 0.0);
const CYAN: Color = Color::srgb(0.0, 0.898, 1.0);
const INFO: Color = Color::srgb(0.18, 0.66, 1.0);
const GAIN: Color = Color::srgb(0.0, 0.902, 0.463);
const LOSS: Color = Color::srgb(1.0, 0.165, 0.235);
const CAUTION: Color = Color::srgb(1.0, 0.702, 0.0);
const BEST: Color = Color::srgb(0.722, 0.271, 1.0);
const GLASS: Color = Color::srgba(0.031, 0.035, 0.051, 0.74);

const EDGE: f32 = 22.0;
const TOWER_ROWS: usize = 5;
const PIPS: usize = 15;
const MAP_W: f32 = 204.0;
const MAP_H: f32 = 132.0;
const MAP_DOTS: usize = 260;

/// Drawn natively on every platform (macOS can opt into LibreCorsa's WebKit page via `MONZAIRE_WEBHUD=1`).
pub fn on(s: &Settings) -> bool {
    s.hud && s.hud_style == "f1" && !crate::webhud::on(s)
}

#[derive(AsBindGroup, Asset, TypePath, Debug, Clone)]
pub struct DialMaterial {
    #[uniform(0)]
    a: Vec4,
    #[uniform(0)]
    b: Vec4,
    #[uniform(0)]
    soc_color: LinearRgba,
    #[uniform(0)]
    rpm_color: LinearRgba,
    #[uniform(0)]
    flow_color: LinearRgba,
}

impl UiMaterial for DialMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://monzaire/dial.wesl".into()
    }
}

#[derive(AsBindGroup, Asset, TypePath, Debug, Clone)]
pub struct RingMaterial {
    #[uniform(0)]
    a: Vec4,
    #[uniform(0)]
    color: LinearRgba,
}

impl UiMaterial for RingMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://monzaire/ring.wesl".into()
    }
}

pub struct F1LikePlugin;

impl Plugin for F1LikePlugin {
    fn build(&self, app: &mut App) {
        bevy::asset::embedded_asset!(app, "dial.wesl");
        bevy::asset::embedded_asset!(app, "ring.wesl");
        app.add_plugins((UiMaterialPlugin::<DialMaterial>::default(), UiMaterialPlugin::<RingMaterial>::default()));
        let driving = || in_state(crate::menu::AppState::Driving).and_then(resource_exists::<Circuit>).and_then(not(resource_exists::<crate::rodovia::Costura>));
        app.add_systems(Update, (build, dial, tower, timing_card, minimap, tyres).chain().after(crate::step_physics).run_if(driving()));
    }
}

#[derive(Component)]
struct Root;
#[derive(Component)]
struct Dial(Handle<DialMaterial>);
#[derive(Component)]
struct Pip(usize);
#[derive(Component)]
struct GearTile;
#[derive(Component)]
struct ShiftUp;
#[derive(Component)]
struct FlowFill;
#[derive(Component)]
struct Orb;
#[derive(Component)]
struct PowerBadge;
#[derive(Component)]
enum T {
    PodLabel,
    PodValue,
    Gear,
    ErsWord,
    Power,
    Unit,
    Speed,
    Rpm,
    Header,
    State,
    Place,
    Field,
    Clock,
    Best,
    Last,
    Delta,
    TowerSimple,
}
#[derive(Component)]
struct Progress;
#[derive(Component)]
struct StateStrip;
#[derive(Component)]
struct Rows;
#[derive(Component)]
struct TowerFull;
#[derive(Component)]
struct TowerCompact;
#[derive(Component)]
struct Row(usize);
#[derive(Component)]
enum RowPart {
    Pos,
    Swatch,
    Name,
    Gap,
}
#[derive(Component)]
struct SectorBar(usize);
#[derive(Component)]
struct SectorLabel(usize);
#[derive(Component)]
struct PlaceBox;
#[derive(Component)]
struct LastRow;
#[derive(Component)]
struct DeltaBar;
#[derive(Component)]
struct MapMe;
#[derive(Component)]
struct MapRival(usize);
#[derive(Component)]
struct Tyre(usize, Handle<RingMaterial>);

fn txt(s: &str, size: f32, w: FontWeight, c: Color, k: f32) -> (Text, TextFont, TextColor) {
    (Text::new(s), crate::menu::font(size * k, w), TextColor(c))
}

/// The small tracked caption over a figure
fn lbl(s: &str, k: f32) -> (Text, TextFont, TextColor) {
    txt(s, 10.0, FontWeight::SEMIBOLD, SLATE, k)
}

/// The HUD's dark glass tile
fn glass(k: f32, mut node: Node) -> impl Bundle {
    node.border = UiRect::all(Val::Px(1.0));
    node.border_radius = BorderRadius::all(Val::Px(10.0 * k));
    node.overflow = Overflow::clip();
    (node, BackgroundColor(GLASS), BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.1)))
}

#[derive(Resource, Default)]
pub struct F1LikeState {
    last: Option<(bool, i32, bool)>,
    xf: Option<(Vec2, f32, Vec2)>,
}

fn build(
    mut commands: Commands,
    settings: Res<Settings>,
    drive: Res<Drive>,
    circuit: Res<Circuit>,
    old: Query<Entity, With<Root>>,
    mut dials: ResMut<Assets<DialMaterial>>,
    mut rings: ResMut<Assets<RingMaterial>>,
    state: Option<ResMut<F1LikeState>>,
) {
    let has_ers = settings.car == "lc26" || drive.frame.ers_pct < 99.5;
    let key = (on(&settings), (settings.hud_scale * 100.0) as i32, has_ers);
    let last = state.as_ref().and_then(|s| s.last);
    if last.as_ref() == Some(&key) && (old.iter().next().is_some() == key.0) {
        return;
    }
    if let Some(mut s) = state {
        s.last = Some(key);
        s.xf = None;
    } else {
        commands.insert_resource(F1LikeState { last: Some(key), xf: None });
    }
    for e in &old {
        commands.entity(e).despawn();
    }
    if !on(&settings) {
        return;
    }
    let k = settings.hud_scale.clamp(0.6, 1.6) * 1.15;
    let px = |v: f32| Val::Px(v * k);
    commands
        .spawn((crate::SessionEntity, Root, Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() }, Pickable::IGNORE, GlobalZIndex(4)))
        .with_children(|root| {
            // ---------------- Top left: the running order ----------------
            root.spawn(Node { position_type: PositionType::Absolute, left: px(EDGE), top: px(EDGE), width: px(264.0), flex_direction: FlexDirection::Column, ..default() }).with_children(|col| {
                col.spawn((TowerCompact, glass(k, Node { height: px(40.0), align_items: AlignItems::Center, padding: UiRect::horizontal(px(14.0)), ..default() }))).with_children(|c| {
                    c.spawn((T::TowerSimple, txt("", 16.0, FontWeight::BOLD, CHALK, k)));
                });
                col.spawn((TowerFull, glass(k, Node { flex_direction: FlexDirection::Column, display: Display::None, ..default() }))).with_children(|t| {
                    t.spawn((Node { height: px(2.5), width: Val::Percent(100.0), ..default() }, BackgroundColor(CHALK.with_alpha(0.75))));
                    t.spawn(Node { height: px(38.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() }).with_children(|h| {
                        h.spawn((T::Header, txt("", 17.0, FontWeight::BOLD, CHALK, k)));
                        h.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(0.0), right: Val::Px(0.0), bottom: Val::Px(0.0), height: px(2.0), ..default() }, BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.08)))).with_children(|b| {
                            b.spawn((Progress, Node { height: Val::Percent(100.0), width: Val::Percent(0.0), ..default() }, BackgroundColor(CHALK.with_alpha(0.65))));
                        });
                    });
                    t.spawn((StateStrip, Node { height: px(30.0), align_items: AlignItems::Center, padding: UiRect::horizontal(px(12.0)), display: Display::None, ..default() }, BackgroundColor(Color::NONE))).with_children(|s| {
                        s.spawn((T::State, txt("", 13.0, FontWeight::BOLD, CHALK, k)));
                    });
                    t.spawn((Rows, Node { flex_direction: FlexDirection::Column, ..default() })).with_children(|rows| {
                        for i in 0..TOWER_ROWS {
                            rows.spawn((Row(i), Node { height: px(30.0), align_items: AlignItems::Center, column_gap: px(8.0), padding: UiRect::new(px(8.0), px(10.0), Val::Px(0.0), Val::Px(0.0)), border: UiRect::top(Val::Px(if i == 0 { 0.0 } else { 1.0 })), ..default() }, BackgroundColor(Color::NONE), BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.06)))).with_children(|r| {
                                r.spawn((Row(i), RowPart::Pos, txt("", 12.0, FontWeight::SEMIBOLD, FOG, k), Node { width: px(20.0), justify_content: JustifyContent::FlexEnd, ..default() }, TextLayout::justify(Justify::Right)));
                                r.spawn((Row(i), RowPart::Swatch, Node { width: px(3.0), height: px(16.0), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(Color::NONE)));
                                r.spawn((Row(i), RowPart::Name, txt("", 13.0, FontWeight::BOLD, CHALK, k), Node { flex_grow: 1.0, ..default() }));
                                r.spawn((Row(i), RowPart::Gap, txt("", 12.0, FontWeight::SEMIBOLD, CHALK, k), Node { width: px(60.0), ..default() }, TextLayout::justify(Justify::Right)));
                            });
                        }
                    });
                });
            });

            // ---------------- Top right: timing ----------------
            root.spawn(glass(k, Node { position_type: PositionType::Absolute, right: px(EDGE), top: px(EDGE), width: px(258.0), flex_direction: FlexDirection::Column, ..default() })).with_children(|c| {
                c.spawn((Node { display: Display::Grid, grid_template_columns: RepeatedGridTrack::flex(3, 1.0), border: UiRect::bottom(Val::Px(1.0)), ..default() }, BackgroundColor(WELL.with_alpha(0.55)), BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.08)))).with_children(|g| {
                    for i in 0..3 {
                        g.spawn(Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, border: UiRect::left(Val::Px(if i == 0 { 0.0 } else { 1.0 })), ..default() }).insert(BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.08))).with_children(|s| {
                            s.spawn((SectorLabel(i), lbl(&format!("S{}", i + 1), k), Node { margin: UiRect::vertical(px(4.0)), ..default() }));
                            s.spawn((SectorBar(i), Node { height: px(3.0), width: Val::Percent(100.0), ..default() }, BackgroundColor(LINE)));
                        });
                    }
                });
                c.spawn(Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, padding: UiRect::axes(px(12.0), px(8.0)), ..default() }).with_children(|r| {
                    r.spawn((PlaceBox, Node { align_items: AlignItems::Baseline, column_gap: px(2.0), ..default() })).with_children(|p| {
                        p.spawn((T::Place, txt("", 32.0, FontWeight::BOLD, CHALK, k)));
                        p.spawn((T::Field, txt("", 13.0, FontWeight::SEMIBOLD, SLATE, k)));
                    });
                    r.spawn((T::Clock, txt("0:00.000", 24.0, FontWeight::BOLD, CHALK, k)));
                });
                c.spawn((Node { height: px(2.0), width: Val::Percent(100.0), ..default() }, BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.14))));
                c.spawn(Node { height: px(32.0), justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, padding: UiRect::horizontal(px(12.0)), ..default() }).with_children(|r| {
                    r.spawn(lbl("MELHOR", k));
                    r.spawn((T::Best, txt("-:--.---", 14.0, FontWeight::SEMIBOLD, CHALK, k)));
                });
                c.spawn((LastRow, Node { height: px(32.0), justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, padding: UiRect::horizontal(px(12.0)), border: UiRect::top(Val::Px(1.0)), ..default() }, BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.06)))).with_children(|r| {
                    r.spawn(lbl("ÚLTIMA", k));
                    r.spawn((T::Last, txt("-:--.---", 14.0, FontWeight::SEMIBOLD, CHALK, k)));
                });
                c.spawn((DeltaBar, Node { height: px(36.0), justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, padding: UiRect::horizontal(px(12.0)), display: Display::None, ..default() }, BackgroundColor(GAIN))).with_children(|r| {
                    r.spawn(txt("DELTA", 10.0, FontWeight::BOLD, VOID.with_alpha(0.8), k));
                    r.spawn((T::Delta, txt("", 16.0, FontWeight::BOLD, VOID, k)));
                });
            });

            // ---------------- Bottom left: the circuit ----------------
            root.spawn(glass(k, Node { position_type: PositionType::Absolute, left: px(EDGE), bottom: px(EDGE), width: px(228.0), padding: UiRect::axes(px(12.0), px(8.0)), ..default() })).with_children(|m| {
                m.spawn(Node { width: px(MAP_W), height: px(MAP_H), ..default() }).with_children(|m| {
                    let xf = fit_xf(&circuit);
                    let n = circuit.samples.len().max(1);
                    for i in 0..MAP_DOTS {
                        let s = &circuit.samples[i * n / MAP_DOTS];
                        let q = to_map(xf, Vec3::new(s.p[0], s.p[1], s.p[2]));
                        let start = i == 0;
                        let d = if start { 6.0 } else { 3.2 };
                        m.spawn((Node { position_type: PositionType::Absolute, left: px(q.x - d / 2.0), top: px(q.y - d / 2.0), width: px(d), height: px(d), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(if start { CHALK } else { CHALK.with_alpha(0.42) })));
                    }
                    for i in 0..16 {
                        m.spawn((MapRival(i), Node { position_type: PositionType::Absolute, width: px(7.0), height: px(7.0), border_radius: BorderRadius::MAX, display: Display::None, ..default() }, BackgroundColor(CHALK)));
                    }
                    m.spawn((MapMe, Node { position_type: PositionType::Absolute, width: px(10.0), height: px(10.0), border_radius: BorderRadius::MAX, border: UiRect::all(px(1.5)), ..default() }, BackgroundColor(VOLT), BorderColor::all(VOID)));
                });
            });

            // ---------------- Bottom centre: the dial ----------------
            root.spawn(Node { position_type: PositionType::Absolute, left: Val::Px(0.0), right: Val::Px(0.0), bottom: px(EDGE), justify_content: JustifyContent::Center, ..default() }).with_children(|row| {
                let mat = dials.add(DialMaterial { a: Vec4::new(0.0, 0.0, 0.0, if has_ers { 1.0 } else { 0.0 }), b: Vec4::new(0.0, 0.0, 0.0, 0.86), soc_color: INFO.into(), rpm_color: CHALK.into(), flow_color: INFO.into() });
                row.spawn((Dial(mat.clone()), MaterialNode(mat), Node { width: px(386.0), height: px(128.0), ..default() })).with_children(|d| {
                    // Left pod text
                    d.spawn(Node { position_type: PositionType::Absolute, top: px(16.0), left: px(12.0), width: px(96.0), height: px(96.0), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..default() }).with_children(|p| {
                        p.spawn((T::PodLabel, lbl(if has_ers { "BATERIA" } else { "PEDAL" }, k)));
                        p.spawn((T::PodValue, txt("0%", 24.0, FontWeight::BOLD, CHALK, k)));
                    });
                    d.spawn((Orb, Node { position_type: PositionType::Absolute, top: px(100.0), left: px(50.0), width: px(20.0), height: px(20.0), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(WELL), BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.14))));
                    // The bridge
                    d.spawn(Node { position_type: PositionType::Absolute, top: px(6.0), bottom: px(6.0), left: px(116.0), width: px(154.0), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, justify_content: JustifyContent::SpaceBetween, padding: UiRect::vertical(px(6.0)), ..default() }).with_children(|b| {
                        b.spawn((Node { column_gap: px(3.5), padding: UiRect::axes(px(8.0), px(4.0)), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::MAX, align_items: AlignItems::Center, ..default() }, BackgroundColor(WELL.with_alpha(0.8)), BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.06)))).with_children(|p| {
                            for i in 0..PIPS {
                                p.spawn((Pip(i), Node { width: px(5.0), height: px(5.0), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(CHALK.with_alpha(0.14))));
                            }
                        });
                        b.spawn(Node { align_items: AlignItems::Center, column_gap: px(8.0), ..default() }).with_children(|g| {
                            g.spawn(Node { width: px(28.0), ..default() });
                            g.spawn((GearTile, Node { width: px(44.0), height: px(44.0), border_radius: BorderRadius::all(px(6.0)), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() }, BackgroundColor(VOLT))).with_children(|t| {
                                t.spawn((T::Gear, txt("N", 34.0, FontWeight::BLACK, VOID, k)));
                            });
                            g.spawn(Node { width: px(28.0), ..default() }).with_children(|s| {
                                s.spawn((ShiftUp, txt("▲", 16.0, FontWeight::BOLD, CYAN, k), Visibility::Hidden));
                            });
                        });
                        if has_ers {
                            b.spawn(Node { width: px(124.0), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: px(4.0), ..default() }).with_children(|e| {
                                e.spawn((T::ErsWord, txt("NEUTRO", 10.0, FontWeight::BOLD, SLATE, k)));
                                e.spawn((Node { width: Val::Percent(100.0), height: px(3.0), border_radius: BorderRadius::MAX, overflow: Overflow::clip(), ..default() }, BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.1)))).with_children(|bar| {
                                    bar.spawn((Node { position_type: PositionType::Absolute, left: Val::Percent(50.0), width: Val::Px(1.0), height: Val::Percent(100.0), ..default() }, BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.3))));
                                    bar.spawn((FlowFill, Node { position_type: PositionType::Absolute, left: Val::Percent(50.0), width: Val::Percent(0.0), height: Val::Percent(100.0), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(INFO)));
                                });
                            });
                            b.spawn((PowerBadge, Node { padding: UiRect::axes(px(8.0), px(2.0)), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(Color::NONE), BorderColor::all(INFO))).with_children(|p| {
                                p.spawn((T::Power, txt(if settings.car == "lc26" { "ULTRAPASSAGEM" } else { "BOOST" }, 10.0, FontWeight::BOLD, INFO, k)));
                            });
                        } else {
                            b.spawn(Node { height: px(16.0), ..default() });
                        }
                    });
                    // Right pod text
                    d.spawn(Node { position_type: PositionType::Absolute, top: px(15.0), right: px(12.0), width: px(96.0), height: px(96.0), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..default() }).with_children(|p| {
                        p.spawn((T::Unit, lbl("KM/H", k)));
                        p.spawn((T::Speed, txt("0", 29.0, FontWeight::BOLD, CHALK, k)));
                        p.spawn((T::Rpm, txt("0 RPM", 10.0, FontWeight::SEMIBOLD, FOG, k)));
                    });
                });
            });

            // ---------------- Bottom right: the tyres ----------------
            root.spawn(glass(k, Node { position_type: PositionType::Absolute, right: px(EDGE), bottom: px(EDGE), width: px(228.0), flex_direction: FlexDirection::Column, padding: UiRect::new(px(10.0), px(10.0), px(8.0), px(8.0)), row_gap: px(4.0), ..default() })).with_children(|c| {
                c.spawn(Node { width: px(208.0), height: px(140.0), ..default() }).with_children(|b| {
                    // The car from above: nose, body, wings and the wheels
                    let part = |x: f32, y: f32, w: f32, h: f32, r: f32, a: f32| (Node { position_type: PositionType::Absolute, left: px(x - w / 2.0), top: px(y - h / 2.0), width: px(w), height: px(h), border_radius: BorderRadius::all(px(r)), ..default() }, BackgroundColor(CHALK.with_alpha(a)));
                    b.spawn(part(104.0, 16.0, 70.0, 7.0, 2.0, 0.55));
                    b.spawn(part(104.0, 46.0, 12.0, 52.0, 6.0, 0.4));
                    b.spawn(part(104.0, 88.0, 36.0, 56.0, 12.0, 0.4));
                    b.spawn(part(104.0, 126.0, 56.0, 8.0, 2.0, 0.55));
                    for (x, y) in [(76.0, 36.0), (132.0, 36.0), (74.0, 104.0), (134.0, 104.0)] {
                        b.spawn(part(x, y, 12.0, 24.0, 3.0, 0.7));
                    }
                    for (i, (x, y)) in [(28.0, 36.0), (180.0, 36.0), (28.0, 104.0), (180.0, 104.0)].into_iter().enumerate() {
                        let mat = rings.add(RingMaterial { a: Vec4::new(1.0, 0.0, 0.0, 0.0), color: CHALK.into() });
                        let tick: (f32, f32) = if i % 2 == 0 { (x + 26.0, 40.0) } else { (x - 26.0 - 14.0, 40.0) };
                        b.spawn((Node { position_type: PositionType::Absolute, left: px(tick.0), top: px(y), width: px(14.0), height: Val::Px(1.0), ..default() }, BackgroundColor(CHALK.with_alpha(0.18))));
                        b.spawn((Tyre(i, mat.clone()), MaterialNode(mat), Node { position_type: PositionType::Absolute, left: px(x - 25.0), top: px(y - 25.0), width: px(50.0), height: px(50.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() })).with_children(|t| {
                            t.spawn((Tyre(i, Handle::default()), txt("100%", 11.5, FontWeight::BOLD, CHALK, k)));
                        });
                    }
                });
                c.spawn((Node { justify_content: JustifyContent::SpaceBetween, padding: UiRect::top(px(6.0)), border: UiRect::top(Val::Px(1.0)), ..default() }, BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.08)))).with_children(|f| {
                    f.spawn(lbl("PNEUS", k));
                    f.spawn(lbl("SEM DANOS", k));
                });
            });
        });
}

fn gear_label(g: i32) -> String {
    match g {
        g if g < 0 => "R".into(),
        0 => "N".into(),
        g => g.to_string(),
    }
}

/// The dial: its shader's readings and the bridge
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn dial(
    settings: Res<Settings>,
    car: Res<CarState>,
    drive: Res<Drive>,
    time: Res<Time>,
    mut rate: Local<(f32, f32)>,
    dials: Query<&Dial>,
    mut mats: ResMut<Assets<DialMaterial>>,
    mut pips: Query<(&Pip, &mut BackgroundColor), (Without<GearTile>, Without<FlowFill>, Without<PowerBadge>)>,
    mut tile: Query<&mut BackgroundColor, (With<GearTile>, Without<Pip>, Without<FlowFill>, Without<PowerBadge>)>,
    mut flow_fill: Query<(&mut Node, &mut BackgroundColor), (With<FlowFill>, Without<Pip>, Without<GearTile>, Without<PowerBadge>)>,
    mut badge: Query<(&mut BackgroundColor, &mut BorderColor), (With<PowerBadge>, Without<Pip>, Without<GearTile>, Without<FlowFill>, Without<Orb>)>,
    mut orb: Query<&mut BorderColor, (With<Orb>, Without<PowerBadge>)>,
    mut shift_up: Query<&mut Visibility, With<ShiftUp>>,
    mut texts: Query<(&T, &mut Text, &mut TextColor)>,
) {
    if !on(&settings) {
        return;
    }
    let f = &drive.frame;
    let has_ers = settings.car == "lc26" || f.ers_pct < 99.5;
    let limiter = if car.limiter_rpm > 1000.0 { car.limiter_rpm } else { 12000.0 };
    let rev = (car.rpm / limiter).clamp(0.0, 1.0);
    let shift = rev >= 0.965;
    // How the battery moves: %/s, smoothed; positive flow is the motor deploying
    let dt = time.delta_secs().max(1e-3);
    let r = (f.ers_pct - rate.0) / dt;
    rate.0 = f.ers_pct;
    if r.abs() < 50.0 {
        rate.1 += (r - rate.1) * (1.0 - (-dt * 5.0).exp());
    }
    let flow = if has_ers { (-rate.1 / 4.0).clamp(-1.0, 1.0) } else { 0.0 };
    let soc = (f.ers_pct / 100.0).clamp(0.0, 1.0);
    let batt = if soc < 0.1 { LOSS } else if soc < 0.2 { CAUTION } else { INFO };
    let rpm_band = if shift { CYAN } else if rev >= 0.92 { LOSS } else if rev >= 0.82 { CAUTION } else { CHALK };
    for d in &dials {
        if let Some(mut m) = mats.get_mut(&d.0) {
            m.a = Vec4::new(soc, flow, rev, if has_ers { 1.0 } else { 0.0 });
            m.b = Vec4::new(f.brake.clamp(0.0, 1.0), f.throttle.clamp(0.0, 1.0), f.throttle.clamp(0.0, 1.0), 0.86);
            m.soc_color = if has_ers { batt.into() } else { CHALK.into() };
            m.rpm_color = rpm_band.into();
            m.flow_color = if flow > 0.0 { INFO.into() } else { GAIN.into() };
        }
    }
    // The rev lights: from 75 % of the limiter, green, red, violet; all cyan at the shift point
    let lit = (((rev - 0.75) / 0.215).clamp(0.0, 1.0) * PIPS as f32).round() as usize;
    for (p, mut bg) in &mut pips {
        bg.0 = if shift {
            CYAN
        } else if p.0 < lit {
            if p.0 < 5 { GAIN } else if p.0 < 10 { LOSS } else { BEST }
        } else {
            CHALK.with_alpha(0.14)
        };
    }
    for mut bg in &mut tile {
        bg.0 = if shift { CYAN } else { VOLT };
    }
    for mut v in &mut shift_up {
        *v = if shift { Visibility::Inherited } else { Visibility::Hidden };
    }
    for (mut n, mut bg) in &mut flow_fill {
        n.left = Val::Percent(if flow > 0.0 { 50.0 } else { 50.0 + flow * 50.0 });
        n.width = Val::Percent(if flow.abs() > 0.02 { flow.abs() * 50.0 } else { 0.0 });
        bg.0 = if flow > 0.0 { INFO } else { GAIN };
    }
    for mut b in &mut orb {
        *b = BorderColor::all(if flow > 0.02 { INFO.with_alpha(0.7) } else if flow < -0.02 { GAIN.with_alpha(0.7) } else { Color::srgba(1.0, 1.0, 1.0, 0.14) });
    }
    for (mut bg, mut border) in &mut badge {
        bg.0 = if f.boost { INFO } else { Color::NONE };
        *border = BorderColor::all(INFO);
    }
    // What the battery is doing
    let (word, word_c) = if f.boost {
        (if settings.car == "lc26" { "ULTRAPASSAGEM" } else { "BOOST" }, INFO)
    } else if flow > 0.05 {
        ("USANDO", INFO)
    } else if flow < -0.05 && f.brake > 0.1 {
        ("FRENAGEM", GAIN)
    } else if flow < -0.05 && f.throttle < 0.1 {
        ("TIRANDO O PÉ", GAIN)
    } else if flow < -0.05 {
        ("CARREGANDO", GAIN)
    } else {
        ("NEUTRO", SLATE)
    };
    let kmh = car.speed_ms * 3.6;
    for (t, mut text, mut colour) in &mut texts {
        let s = match t {
            T::PodValue => format!("{}%", ((if has_ers { soc } else { f.throttle.clamp(0.0, 1.0) }) * 100.0).round() as i32),
            T::Gear => gear_label(car.gear),
            T::ErsWord => {
                colour.0 = word_c;
                word.to_string()
            }
            T::Power => {
                colour.0 = if f.boost { VOID } else { INFO };
                continue;
            }
            T::Unit => (if settings.kmh { "KM/H" } else { "MPH" }).into(),
            T::Speed => format!("{}", if settings.kmh { kmh } else { kmh / 1.609 }.round() as i32),
            T::Rpm => format!("{} RPM", car.rpm.round() as i32),
            _ => continue,
        };
        if text.0 != s {
            text.0 = s;
        }
    }
}

fn clock(t: f64) -> String {
    let ms = (t.max(0.0) * 1000.0).round() as i64;
    format!("{}:{:02}.{:03}", ms / 60000, (ms / 1000) % 60, ms % 1000)
}

/// The running order: five rows centred on you, or just the session and lap outside a race
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn tower(
    settings: Res<Settings>,
    race: Option<Res<Race>>,
    timing: Res<Timing>,
    car: Res<CarState>,
    circuit: Res<Circuit>,
    mut full: Query<&mut Node, (With<TowerFull>, Without<TowerCompact>, Without<StateStrip>, Without<Progress>, Without<Row>)>,
    mut compact: Query<&mut Node, (With<TowerCompact>, Without<TowerFull>, Without<StateStrip>, Without<Progress>, Without<Row>)>,
    mut strip: Query<(&mut Node, &mut BackgroundColor), (With<StateStrip>, Without<TowerFull>, Without<TowerCompact>, Without<Progress>, Without<Row>)>,
    mut progress: Query<&mut Node, (With<Progress>, Without<TowerFull>, Without<TowerCompact>, Without<StateStrip>, Without<Row>)>,
    mut rows: Query<(&Row, &mut Node, &mut BackgroundColor), (Without<RowPart>, Without<TowerFull>, Without<TowerCompact>, Without<StateStrip>, Without<Progress>)>,
    mut parts: Query<(&Row, &RowPart, Option<&mut Text>, Option<&mut TextColor>, Option<&mut BackgroundColor>), (With<RowPart>, Without<Progress>)>,
    mut texts: Query<(&T, &mut Text, &mut TextColor), Without<Row>>,
) {
    if !on(&settings) {
        return;
    }
    let racing = race.as_ref().is_some_and(|r| !r.order.is_empty());
    for mut n in &mut full {
        n.display = if racing { Display::Flex } else { Display::None };
    }
    for mut n in &mut compact {
        n.display = if racing { Display::None } else { Display::Flex };
    }
    let Some(race) = race.as_ref().filter(|_| racing) else {
        for (t, mut text, _) in &mut texts {
            if let T::TowerSimple = t {
                let s = format!("{} · VOLTA {}", timing.title().to_uppercase(), timing.laps.len() + 1);
                if text.0 != s {
                    text.0 = s;
                }
            }
        }
        return;
    };
    let lap = race.lap.clamp(1, race.laps.max(1));
    let along = circuit.locate(car.position).s / circuit.length.max(1.0);
    let share = ((lap - 1) as f32 + along.clamp(0.0, 1.0)) / race.laps.max(1) as f32;
    for mut n in &mut progress {
        n.width = Val::Percent(share.clamp(0.0, 1.0) * 100.0);
    }
    // The race state strip
    let me_out = race.order.iter().any(|s| s.me && s.out);
    let (state, bg, fg) = if race.phase == "finished" {
        if me_out { ("FORA DA CORRIDA", LOSS, VOID) } else { ("BANDEIRADA", CHALK, VOID) }
    } else if race.yellow > 0 {
        ("BANDEIRA AMARELA", CAUTION, VOID)
    } else if race.lap >= race.laps && race.phase == "racing" {
        ("ÚLTIMA VOLTA", Color::srgba(1.0, 1.0, 1.0, 0.08), CHALK)
    } else {
        ("", Color::NONE, CHALK)
    };
    for (mut n, mut b) in &mut strip {
        n.display = if state.is_empty() { Display::None } else { Display::Flex };
        b.0 = bg;
    }
    for (t, mut text, mut colour) in &mut texts {
        let s = match t {
            T::Header => format!("VOLTA {lap}/{}", race.laps),
            T::State => {
                colour.0 = fg;
                state.to_string()
            }
            _ => continue,
        };
        if text.0 != s {
            text.0 = s;
        }
    }
    // Five rows round you, held inside the field
    let order = &race.order;
    let n = order.len();
    let me = order.iter().position(|s| s.me).unwrap_or(0);
    let start = me.saturating_sub(TOWER_ROWS / 2).min(n.saturating_sub(TOWER_ROWS));
    let show = race.phase != "lights";
    for (r, mut node, mut b) in &mut rows {
        let k = start + r.0;
        node.display = if show && k < n { Display::Flex } else { Display::None };
        b.0 = if order.get(k).is_some_and(|s| s.me) { VOLT } else { Color::NONE };
    }
    let mine = order.get(me);
    for (r, part, text, colour, b) in &mut parts {
        let k = start + r.0;
        let Some(s) = order.get(k) else { continue };
        if let RowPart::Swatch = part {
            if let Some(mut b) = b {
                b.0 = if s.me { VOID } else { s.color };
            }
            continue;
        }
        let (Some(mut text), Some(mut colour)) = (text, colour) else { continue };
        let (v, c) = match part {
            RowPart::Pos => ((k + 1).to_string(), if s.me { VOID } else { FOG }),
            RowPart::Name => (if s.me { "VOCÊ".into() } else { s.code.clone() }, if s.me { VOID } else { CHALK }),
            _ => {
                let v = if s.out {
                    "FORA".into()
                } else if s.pit {
                    "BOX".into()
                } else if s.me {
                    "-.---".into()
                } else {
                    let d = s.gap - mine.map_or(0.0, |m| m.gap);
                    format!("{}{:.3}", if d < 0.0 { "−" } else { "+" }, d.abs())
                };
                (v, if s.me { VOID.with_alpha(0.45) } else { CHALK })
            }
        };
        if text.0 != v {
            text.0 = v;
        }
        colour.0 = c;
    }
}

/// The timing card: sectors, place and clock, best and last, the delta
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn timing_card(
    settings: Res<Settings>,
    drive: Res<Drive>,
    timing: Res<Timing>,
    race: Option<Res<Race>>,
    mut bars: Query<(&SectorBar, &mut BackgroundColor), Without<DeltaBar>>,
    mut labels: Query<(&SectorLabel, &mut TextColor), Without<T>>,
    mut place: Query<&mut Node, (With<PlaceBox>, Without<LastRow>, Without<DeltaBar>)>,
    mut last_row: Query<&mut Node, (With<LastRow>, Without<PlaceBox>, Without<DeltaBar>)>,
    mut delta: Query<(&mut Node, &mut BackgroundColor), (With<DeltaBar>, Without<PlaceBox>, Without<LastRow>, Without<SectorBar>)>,
    mut texts: Query<(&T, &mut Text, &mut TextColor), Without<SectorLabel>>,
) {
    if !on(&settings) {
        return;
    }
    let racing = race.as_ref().is_some_and(|r| !r.order.is_empty());
    let (done, current, _) = timing.live_sectors(drive.elapsed);
    let best = timing.best_sectors();
    for (b, mut bg) in &mut bars {
        bg.0 = match done.get(b.0) {
            Some(t) => match best.as_ref().and_then(|v| v.get(b.0)) {
                Some(bt) if *t <= *bt + 0.0005 => BEST,
                Some(_) => CAUTION,
                None => GAIN,
            },
            None if b.0 == current => CHALK,
            None => LINE,
        };
    }
    for (l, mut c) in &mut labels {
        c.0 = if l.0 <= current || done.get(l.0).is_some() { CHALK } else { SLATE };
    }
    for mut n in &mut place {
        n.display = if racing { Display::Flex } else { Display::None };
    }
    for mut n in &mut last_row {
        n.display = if racing { Display::None } else { Display::Flex };
    }
    let d = timing.delta();
    for (mut n, mut bg) in &mut delta {
        n.display = if d.is_some() { Display::Flex } else { Display::None };
        bg.0 = if d.unwrap_or(0.0) <= 0.0 { GAIN } else { LOSS };
    }
    let clean = timing.clean();
    for (t, mut text, mut colour) in &mut texts {
        let s = match t {
            T::Place => race.as_ref().map(|r| r.pos.to_string()).unwrap_or_default(),
            T::Field => race.as_ref().map(|r| format!("/{}", r.n)).unwrap_or_default(),
            T::Clock => {
                colour.0 = if clean { CHALK } else { LOSS };
                clock(timing.lap_time(drive.elapsed).unwrap_or(0.0))
            }
            T::Best => timing.best_time().map(clock).unwrap_or_else(|| "-:--.---".into()),
            T::Last => match timing.last {
                Some((t, ok)) => {
                    colour.0 = if ok { CHALK } else { LOSS };
                    clock(t)
                }
                None => "-:--.---".into(),
            },
            T::Delta => match d {
                Some(d) => format!("{} {}{:.3}", if d <= 0.0 { "▲" } else { "▼" }, if d <= 0.0 { "−" } else { "+" }, d.abs()),
                None => String::new(),
            },
            _ => continue,
        };
        if text.0 != s {
            text.0 = s;
        }
    }
}

fn fit_xf(circuit: &Circuit) -> (Vec2, f32, Vec2) {
    let (min, max) = circuit.samples.iter().fold((Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)), |(a, b), s| (a.min(Vec2::new(s.p[0], s.p[2])), b.max(Vec2::new(s.p[0], s.p[2]))));
    let span = (max - min).max(Vec2::splat(1.0));
    let k = ((MAP_W - 12.0) / span.x).min((MAP_H - 12.0) / span.y);
    let off = Vec2::new(MAP_W, MAP_H) / 2.0 - span * k / 2.0;
    (min, k, off)
}

fn to_map(xf: (Vec2, f32, Vec2), p: Vec3) -> Vec2 {
    let q = xf.2 + Vec2::new(p.x - xf.0.x, p.z - xf.0.y) * xf.1;
    Vec2::new(MAP_W - q.x, q.y)
}

#[allow(clippy::type_complexity)]
fn minimap(settings: Res<Settings>, car: Res<CarState>, circuit: Res<Circuit>, race: Option<Res<Race>>, mut me: Query<&mut Node, (With<MapMe>, Without<MapRival>)>, mut rivals: Query<(&MapRival, &mut Node, &mut BackgroundColor), Without<MapMe>>, state: Option<ResMut<F1LikeState>>) {
    if !on(&settings) {
        return;
    }
    let k = settings.hud_scale.clamp(0.6, 1.6) * 1.15;
    let xf = match state {
        Some(mut s) => *s.xf.get_or_insert_with(|| fit_xf(&circuit)),
        None => fit_xf(&circuit),
    };
    if let Ok(mut n) = me.single_mut() {
        let q = to_map(xf, car.position);
        n.left = Val::Px((q.x - 5.0) * k);
        n.top = Val::Px((q.y - 5.0) * k);
    }
    let cars = race.as_ref().map(|r| r.cars.as_slice()).unwrap_or(&[]);
    for (r, mut n, mut bg) in &mut rivals {
        match cars.get(r.0) {
            Some((_, c, p, _)) => {
                let q = to_map(xf, *p);
                n.display = Display::Flex;
                n.left = Val::Px((q.x - 3.5) * k);
                n.top = Val::Px((q.y - 3.5) * k);
                bg.0 = *c;
            }
            None => n.display = Display::None,
        }
    }
}

/// The tyre rings: the life left of each, red when low
fn tyres(settings: Res<Settings>, drive: Res<Drive>, mut mats: ResMut<Assets<RingMaterial>>, rings: Query<&Tyre, Without<Text>>, mut texts: Query<(&Tyre, &mut Text)>) {
    if !on(&settings) {
        return;
    }
    let f = &drive.frame;
    for r in &rings {
        let tread = (100.0 - f.tyre_wear_pct[r.0]).clamp(0.0, 100.0);
        let c = if tread < 25.0 { LOSS } else if tread < 55.0 { CAUTION } else { CHALK };
        if let Some(mut m) = mats.get_mut(&r.1) {
            m.a.x = tread / 100.0;
            m.color = c.into();
        }
    }
    for (r, mut t) in &mut texts {
        let s = format!("{}%", (100.0 - f.tyre_wear_pct[r.0]).clamp(0.0, 100.0).round() as i32);
        if t.0 != s {
            t.0 = s;
        }
    }
}
