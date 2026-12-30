//! Monzaire's race HUD in the garage's look: dark glass panels with a blue edge, white type, segmented bars.
//!  - top left: your place, big, over the cars round you (yours a white row)
//!  - top right: the lap clock, the lap count, the best lap and the gap to it
//!  - bottom right: the speed big, the gear in a white box, the revs as a bar of segments that turns red at the
//!    limiter, the battery under it
//!  - bottom left: the circuit with every car on it
//!  - the start: 3, 2, 1 in a white frame that punches in, then "VAI!"
//! "Estilo do painel" in the HUD tab picks it ("Moderno") or the classic HUD.
use crate::lc_track::Circuit;
use crate::menu::Settings;
use crate::modes::Timing;
use crate::race::Race;
use crate::{CarState, Drive};
use bevy::prelude::*;

const ACCENT: Color = Color::srgb(0.25, 0.8, 1.0);
const WHITE: Color = Color::srgb(0.97, 0.98, 1.0);
const INK: Color = Color::srgb(0.02, 0.02, 0.04);
const DIM: Color = Color::srgba(0.92, 0.95, 1.0, 0.6);
const FAINT: Color = Color::srgba(0.92, 0.95, 1.0, 0.38);
const PANEL: Color = Color::srgba(0.02, 0.022, 0.03, 0.82);
const OFF: Color = Color::srgba(1.0, 1.0, 1.0, 0.12);
const RED: Color = Color::srgb(1.0, 0.22, 0.2);
const LIME: Color = Color::srgb(0.6, 0.95, 0.3);

const REV_SEGS: usize = 24;
const ERS_SEGS: usize = 12;
const MAP_W: f32 = 230.0;
const MAP_H: f32 = 170.0;
const MAP_DOTS: usize = 240;
const LIST_ROWS: usize = 6;

/// The modern HUD is on (the HUD shown, in this style)
pub fn on(s: &Settings) -> bool {
    s.hud && s.hud_style == "neon"
}

pub struct NeonPlugin;

impl Plugin for NeonPlugin {
    fn build(&self, app: &mut App) {
        let driving = || in_state(crate::menu::AppState::Driving).and_then(resource_exists::<Circuit>).and_then(not(resource_exists::<crate::rodovia::Costura>));
        app.add_systems(Update, (build, gauges, corner_texts, list, minimap, countdown).chain().after(crate::step_physics).run_if(driving()));
    }
}

fn font(size: f32, w: FontWeight) -> TextFont {
    crate::menu::font(size, w)
}

fn t(s: &str, size: f32, w: FontWeight, c: Color) -> (Text, TextFont, TextColor) {
    (Text::new(s), font(size, w), TextColor(c))
}

/// A panel of dark glass with the blue edge on one side
fn panel(edge: UiRect, mut node: Node) -> impl Bundle {
    node.border = edge;
    node.padding = UiRect::all(Val::Px(14.0));
    (node, BackgroundColor(PANEL), BorderColor::all(ACCENT))
}

/// A small caption over a figure
fn caption(s: &str) -> (Text, TextFont, TextColor) {
    t(s, 11.0, FontWeight::BOLD, FAINT)
}

#[derive(Component)]
struct HudRoot;
#[derive(Component)]
struct RevSeg(usize);
#[derive(Component)]
struct ErsSeg(usize);
#[derive(Component)]
enum T {
    Speed,
    Unit,
    Gear,
    Place,
    Field,
    Clock,
    LapCount,
    Best,
    Delta,
}
#[derive(Component)]
struct GearBox;
#[derive(Component)]
struct PlacePanel;
#[derive(Component)]
struct ListRow(usize);
#[derive(Component)]
enum ListPart {
    Pos,
    Name,
    Gap,
    Swatch,
}
#[derive(Component)]
struct MapRival(usize);
#[derive(Component)]
struct MapMe;

#[derive(Resource, Default)]
pub struct NeonState {
    built: Option<bool>,
    xf: Option<(Vec2, f32, Vec2)>,
}

/// The HUD, built once per style change
fn build(mut commands: Commands, settings: Res<Settings>, circuit: Res<Circuit>, roots: Query<Entity, With<HudRoot>>, state: Option<ResMut<NeonState>>) {
    let want = on(&settings);
    let cur = state.as_ref().and_then(|s| s.built);
    if cur == Some(want) && (roots.iter().next().is_some() == want) {
        return;
    }
    if let Some(mut s) = state {
        s.built = Some(want);
        s.xf = None;
    } else {
        commands.insert_resource(NeonState { built: Some(want), xf: None });
    }
    for e in &roots {
        commands.entity(e).despawn();
    }
    if !want {
        return;
    }
    commands
        .spawn((crate::SessionEntity, HudRoot, Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() }, Pickable::IGNORE, GlobalZIndex(4)))
        .with_children(|root| {
            // ---- Place and the cars round you, top left ----
            root.spawn((PlacePanel, panel(UiRect::left(Val::Px(3.0)), Node { position_type: PositionType::Absolute, left: Val::Px(36.0), top: Val::Px(30.0), width: Val::Px(250.0), flex_direction: FlexDirection::Column, row_gap: Val::Px(4.0), ..default() }))).with_children(|p| {
                p.spawn(caption("POSIÇÃO"));
                p.spawn(Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Baseline, column_gap: Val::Px(4.0), margin: UiRect::bottom(Val::Px(6.0)), ..default() }).with_children(|r| {
                    r.spawn((T::Place, t("", 56.0, FontWeight::BOLD, WHITE)));
                    r.spawn((T::Field, t("", 22.0, FontWeight::BOLD, DIM)));
                });
                for i in 0..LIST_ROWS {
                    p.spawn((ListRow(i), Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, height: Val::Px(26.0), column_gap: Val::Px(10.0), padding: UiRect::horizontal(Val::Px(6.0)), ..default() }, BackgroundColor(Color::NONE))).with_children(|r| {
                        r.spawn((ListRow(i), ListPart::Pos, t("", 14.0, FontWeight::BOLD, DIM), Node { width: Val::Px(18.0), ..default() }));
                        r.spawn((ListRow(i), ListPart::Swatch, Node { width: Val::Px(4.0), height: Val::Px(14.0), ..default() }, BackgroundColor(Color::NONE)));
                        r.spawn((ListRow(i), ListPart::Name, t("", 15.0, FontWeight::BOLD, WHITE), Node { flex_grow: 1.0, ..default() }));
                        r.spawn((ListRow(i), ListPart::Gap, t("", 14.0, FontWeight::SEMIBOLD, DIM)));
                    });
                }
            });

            // ---- The lap clock, top right ----
            root.spawn(panel(UiRect::right(Val::Px(3.0)), Node { position_type: PositionType::Absolute, right: Val::Px(36.0), top: Val::Px(30.0), min_width: Val::Px(230.0), flex_direction: FlexDirection::Column, align_items: AlignItems::FlexEnd, row_gap: Val::Px(2.0), ..default() })).with_children(|c| {
                c.spawn((T::LapCount, t("", 12.0, FontWeight::BOLD, ACCENT)));
                c.spawn((T::Clock, t("0:00.000", 38.0, FontWeight::BOLD, WHITE)));
                c.spawn((Node { height: Val::Px(1.0), width: Val::Percent(100.0), margin: UiRect::vertical(Val::Px(6.0)), ..default() }, BackgroundColor(OFF)));
                c.spawn(Node { flex_direction: FlexDirection::Row, column_gap: Val::Px(16.0), align_items: AlignItems::Baseline, ..default() }).with_children(|r| {
                    r.spawn((T::Delta, t("", 15.0, FontWeight::BOLD, WHITE)));
                    r.spawn((T::Best, t("", 14.0, FontWeight::SEMIBOLD, DIM)));
                });
            });

            // ---- Speed, gear and revs, bottom right ----
            root.spawn(panel(UiRect::right(Val::Px(3.0)), Node { position_type: PositionType::Absolute, right: Val::Px(36.0), bottom: Val::Px(30.0), width: Val::Px(330.0), flex_direction: FlexDirection::Column, row_gap: Val::Px(10.0), ..default() })).with_children(|c| {
                // The revs: segments left to right
                c.spawn(Node { flex_direction: FlexDirection::Row, column_gap: Val::Px(3.0), height: Val::Px(12.0), ..default() }).with_children(|r| {
                    for i in 0..REV_SEGS {
                        r.spawn((RevSeg(i), Node { flex_grow: 1.0, height: Val::Percent(100.0), ..default() }, BackgroundColor(OFF)));
                    }
                });
                c.spawn(Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, justify_content: JustifyContent::SpaceBetween, ..default() }).with_children(|r| {
                    r.spawn(Node { flex_direction: FlexDirection::Column, ..default() }).with_children(|s| {
                        s.spawn((T::Unit, caption("KM/H")));
                        s.spawn((T::Speed, t("0", 72.0, FontWeight::BOLD, WHITE)));
                    });
                    r.spawn((GearBox, Node { width: Val::Px(78.0), height: Val::Px(78.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, flex_direction: FlexDirection::Column, ..default() }, BackgroundColor(WHITE))).with_children(|g| {
                        g.spawn(t("MARCHA", 9.0, FontWeight::BOLD, Color::srgba(0.02, 0.02, 0.04, 0.55)));
                        g.spawn((T::Gear, t("N", 46.0, FontWeight::BOLD, INK)));
                    });
                });
                c.spawn(Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: Val::Px(10.0), ..default() }).with_children(|r| {
                    r.spawn(caption("BATERIA"));
                    r.spawn(Node { flex_direction: FlexDirection::Row, flex_grow: 1.0, column_gap: Val::Px(3.0), height: Val::Px(6.0), ..default() }).with_children(|b| {
                        for i in 0..ERS_SEGS {
                            b.spawn((ErsSeg(i), Node { flex_grow: 1.0, height: Val::Percent(100.0), ..default() }, BackgroundColor(OFF)));
                        }
                    });
                });
            });

            // ---- The circuit, bottom left ----
            root.spawn(panel(UiRect::left(Val::Px(3.0)), Node { position_type: PositionType::Absolute, left: Val::Px(36.0), bottom: Val::Px(30.0), flex_direction: FlexDirection::Column, row_gap: Val::Px(6.0), ..default() })).with_children(|m| {
                m.spawn(caption("CIRCUITO"));
                m.spawn(Node { width: Val::Px(MAP_W), height: Val::Px(MAP_H), ..default() }).with_children(|m| {
                    let xf = fit_xf(&circuit);
                    let n = circuit.samples.len().max(1);
                    for i in 0..MAP_DOTS {
                        let s = &circuit.samples[i * n / MAP_DOTS];
                        let q = to_map(xf, Vec3::new(s.p[0], s.p[1], s.p[2]));
                        m.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(q.x - 2.0), top: Val::Px(q.y - 2.0), width: Val::Px(4.0), height: Val::Px(4.0), ..default() }, BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.5))));
                    }
                    for i in 0..16 {
                        m.spawn((MapRival(i), Node { position_type: PositionType::Absolute, width: Val::Px(8.0), height: Val::Px(8.0), border_radius: BorderRadius::MAX, display: Display::None, ..default() }, BackgroundColor(WHITE)));
                    }
                    m.spawn((MapMe, Node { position_type: PositionType::Absolute, width: Val::Px(12.0), height: Val::Px(12.0), border_radius: BorderRadius::MAX, border: UiRect::all(Val::Px(2.0)), ..default() }, BackgroundColor(ACCENT), BorderColor::all(WHITE)));
                });
            });
        });
}

/// The circuit fitted in the map box: its corner, scale and offset
fn fit_xf(circuit: &Circuit) -> (Vec2, f32, Vec2) {
    let (min, max) = circuit.samples.iter().fold((Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)), |(a, b), s| (a.min(Vec2::new(s.p[0], s.p[2])), b.max(Vec2::new(s.p[0], s.p[2]))));
    let span = (max - min).max(Vec2::splat(1.0));
    let k = ((MAP_W - 12.0) / span.x).min((MAP_H - 12.0) / span.y);
    let off = Vec2::new(MAP_W, MAP_H) / 2.0 - span * k / 2.0;
    (min, k, off)
}

fn to_map(xf: (Vec2, f32, Vec2), p: Vec3) -> Vec2 {
    // Mirrored in x so the map reads as seen from above (+X is the car's left)
    let q = xf.2 + Vec2::new(p.x - xf.0.x, p.z - xf.0.y) * xf.1;
    Vec2::new(MAP_W - q.x, q.y)
}

#[allow(clippy::type_complexity)]
fn gauges(
    settings: Res<Settings>,
    car: Res<CarState>,
    drive: Res<Drive>,
    mut revs: Query<(&RevSeg, &mut BackgroundColor), (Without<ErsSeg>, Without<GearBox>)>,
    mut ers: Query<(&ErsSeg, &mut BackgroundColor), (Without<RevSeg>, Without<GearBox>)>,
    mut gearbox: Query<&mut BackgroundColor, (With<GearBox>, Without<RevSeg>, Without<ErsSeg>)>,
    mut texts: Query<(&T, &mut Text, &mut TextColor)>,
) {
    if !on(&settings) {
        return;
    }
    let limiter = if car.limiter_rpm > 1000.0 { car.limiter_rpm } else { 12000.0 };
    let rev = (car.rpm / limiter).clamp(0.0, 1.0);
    let lit = (rev * REV_SEGS as f32).round() as usize;
    let at_limit = rev > 0.965;
    for (s, mut bg) in &mut revs {
        let k = s.0 as f32 / REV_SEGS as f32;
        bg.0 = if s.0 >= lit {
            OFF
        } else if at_limit || k > 0.82 {
            RED
        } else if k > 0.62 {
            ACCENT
        } else {
            WHITE
        };
    }
    let e = (drive.frame.ers_pct / 100.0).clamp(0.0, 1.0);
    let lit_e = (e * ERS_SEGS as f32).round() as usize;
    for (s, mut bg) in &mut ers {
        bg.0 = if s.0 < lit_e { LIME } else { OFF };
    }
    for mut bg in &mut gearbox {
        bg.0 = if at_limit { RED } else { WHITE };
    }
    let kmh = car.speed_ms * 3.6;
    for (t, mut text, mut colour) in &mut texts {
        let s = match t {
            T::Speed => format!("{}", if settings.kmh { kmh } else { kmh / 1.609 }.round() as i32),
            T::Unit => (if settings.kmh { "KM/H" } else { "MPH" }).to_string(),
            T::Gear => {
                colour.0 = if at_limit { WHITE } else { INK };
                match car.gear {
                    g if g < 0 => "R".into(),
                    0 => "N".into(),
                    g => g.to_string(),
                }
            }
            _ => continue,
        };
        if text.0 != s {
            text.0 = s;
        }
    }
}

fn clock(t: f64) -> String {
    let ms = (t.max(0.0) * 1000.0).round() as u64;
    format!("{}:{:02}.{:03}", ms / 60000, (ms / 1000) % 60, ms % 1000)
}

fn corner_texts(settings: Res<Settings>, drive: Res<Drive>, timing: Res<Timing>, race: Option<Res<Race>>, mut texts: Query<(&T, &mut Text, &mut TextColor)>, mut place: Query<&mut Node, With<PlacePanel>>) {
    if !on(&settings) {
        return;
    }
    let racing = race.as_ref().is_some_and(|r| !r.order.is_empty());
    for mut n in &mut place {
        n.display = if racing { Display::Flex } else { Display::None };
    }
    for (t, mut text, mut colour) in &mut texts {
        let s = match t {
            T::Place => race.as_ref().map(|r| r.pos.to_string()).unwrap_or_default(),
            T::Field => race.as_ref().map(|r| format!("/ {}", r.n)).unwrap_or_default(),
            T::Clock => clock(timing.lap_time(drive.elapsed).unwrap_or(0.0)),
            T::LapCount => match &race {
                Some(r) if racing => {
                    if r.lap >= r.laps && r.phase == "racing" {
                        colour.0 = RED;
                        "ÚLTIMA VOLTA".into()
                    } else {
                        colour.0 = ACCENT;
                        format!("VOLTA {} / {}", r.lap.clamp(1, r.laps), r.laps)
                    }
                }
                _ => {
                    colour.0 = ACCENT;
                    format!("VOLTA {}", timing.laps.len() + 1)
                }
            },
            T::Delta => match timing.delta() {
                Some(d) => {
                    colour.0 = if d <= 0.0 { LIME } else { RED };
                    format!("{}{:.3}", if d <= 0.0 { "−" } else { "+" }, d.abs())
                }
                None => String::new(),
            },
            T::Best => timing.best_time().map(|b| format!("MELHOR  {}", clock(b))).unwrap_or_else(|| "MELHOR  —".into()),
            _ => continue,
        };
        if text.0 != s {
            text.0 = s;
        }
    }
}

/// The cars round you: the leader, then the ones just ahead and behind
#[allow(clippy::type_complexity)]
fn list(
    settings: Res<Settings>,
    race: Option<Res<Race>>,
    mut rows: Query<(&ListRow, &mut Node, &mut BackgroundColor), Without<ListPart>>,
    mut parts: Query<(&ListRow, &ListPart, Option<&mut Text>, Option<&mut TextColor>, Option<&mut BackgroundColor>), With<ListPart>>,
) {
    if !on(&settings) {
        return;
    }
    let order = race.as_ref().map(|r| r.order.as_slice()).unwrap_or(&[]);
    let n = order.len();
    let me = order.iter().position(|s| s.me).unwrap_or(0);
    let mut picks: Vec<usize> = Vec::new();
    if n > 0 {
        picks.push(0);
        let hi = (me.max(1) + 3).min(n);
        let lo = hi.saturating_sub(LIST_ROWS - 1).max(1);
        picks.extend(lo..hi);
    }
    for (r, mut node, mut bg) in &mut rows {
        node.display = if r.0 < picks.len() { Display::Flex } else { Display::None };
        bg.0 = if picks.get(r.0).is_some_and(|&k| order[k].me) { WHITE } else { Color::NONE };
    }
    let mine = order.get(me);
    for (r, part, text, colour, bg) in &mut parts {
        let Some(&k) = picks.get(r.0) else { continue };
        let s = &order[k];
        if let ListPart::Swatch = part {
            if let Some(mut b) = bg {
                b.0 = s.color;
            }
            continue;
        }
        let (Some(mut text), Some(mut colour)) = (text, colour) else { continue };
        let soft = if s.me { INK } else { DIM };
        let (value, c) = match part {
            ListPart::Pos => ((k + 1).to_string(), soft),
            ListPart::Name => (if s.me { "VOCÊ".into() } else { s.code.clone() }, if s.me { INK } else { WHITE }),
            _ => {
                let v = if s.out {
                    "fora".into()
                } else if s.me {
                    String::new()
                } else {
                    let d = s.gap - mine.map_or(0.0, |m| m.gap);
                    format!("{}{:.1}", if d >= 0.0 { "+" } else { "−" }, d.abs())
                };
                (v, soft)
            }
        };
        if text.0 != value {
            text.0 = value;
        }
        colour.0 = c;
    }
}

#[allow(clippy::type_complexity)]
fn minimap(settings: Res<Settings>, car: Res<CarState>, circuit: Res<Circuit>, race: Option<Res<Race>>, mut me: Query<&mut Node, (With<MapMe>, Without<MapRival>)>, mut rivals: Query<(&MapRival, &mut Node, &mut BackgroundColor), Without<MapMe>>, state: Option<ResMut<NeonState>>) {
    if !on(&settings) {
        return;
    }
    let xf = match state {
        Some(mut s) => *s.xf.get_or_insert_with(|| fit_xf(&circuit)),
        None => fit_xf(&circuit),
    };
    if let Ok(mut n) = me.single_mut() {
        let q = to_map(xf, car.position);
        n.left = Val::Px(q.x - 6.0);
        n.top = Val::Px(q.y - 6.0);
    }
    let cars = race.as_ref().map(|r| r.cars.as_slice()).unwrap_or(&[]);
    for (r, mut n, mut bg) in &mut rivals {
        match cars.get(r.0) {
            Some((_, c, p, _)) => {
                let q = to_map(xf, *p);
                n.display = Display::Flex;
                n.left = Val::Px(q.x - 4.0);
                n.top = Val::Px(q.y - 4.0);
                bg.0 = *c;
            }
            None => n.display = Display::None,
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// The 3-2-1
// ---------------------------------------------------------------------------------------------------------------------

#[derive(Component)]
struct Count;
#[derive(Component)]
struct CountFrame;
#[derive(Component)]
struct CountText;
#[derive(Component)]
struct CountBar(usize);

/// The count: the number big in a white frame, three bars under it that fill one by one, then "VAI!" on solid blue
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn countdown(
    mut commands: Commands,
    time: Res<Time>,
    race: Option<Res<Race>>,
    settings: Res<Settings>,
    roots: Query<Entity, With<Count>>,
    mut frame: Query<(&mut UiTransform, &mut BackgroundColor, &mut BorderColor), (With<CountFrame>, Without<CountBar>)>,
    mut label: Query<(&mut Text, &mut TextColor), With<CountText>>,
    mut bars: Query<(&CountBar, &mut BackgroundColor), Without<CountFrame>>,
    mut state: Local<(String, f32)>,
) {
    let modern = settings.hud_style == "neon";
    let (label_s, step) = match race.as_deref() {
        Some(r) if modern && r.phase == "lights" => match r.lights {
            3 => ("3", 1),
            4 => ("2", 2),
            5 => ("1", 3),
            _ => ("", 0),
        },
        Some(r) if modern && r.phase == "racing" && r.since_go < 1.2 => ("VAI!", 4),
        _ => ("", 0),
    };
    if label_s != state.0 {
        state.0 = label_s.to_string();
        state.1 = 0.0;
    } else {
        state.1 += time.delta_secs();
    }
    if label_s.is_empty() {
        for e in &roots {
            commands.entity(e).despawn();
        }
        return;
    }
    if roots.is_empty() {
        commands
            .spawn((crate::SessionEntity, Count, Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, flex_direction: FlexDirection::Column, row_gap: Val::Px(16.0), padding: UiRect::bottom(Val::Px(120.0)), ..default() }, Pickable::IGNORE, GlobalZIndex(8)))
            .with_children(|c| {
                c.spawn((CountFrame, Node { min_width: Val::Px(220.0), height: Val::Px(220.0), padding: UiRect::horizontal(Val::Px(30.0)), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(Val::Px(4.0)), ..default() }, BackgroundColor(PANEL), BorderColor::all(WHITE), UiTransform::IDENTITY)).with_children(|f| {
                    f.spawn((CountText, t("", 170.0, FontWeight::BOLD, WHITE)));
                });
                c.spawn(Node { flex_direction: FlexDirection::Row, column_gap: Val::Px(8.0), ..default() }).with_children(|b| {
                    for i in 0..3 {
                        b.spawn((CountBar(i), Node { width: Val::Px(68.0), height: Val::Px(8.0), ..default() }, BackgroundColor(OFF)));
                    }
                });
            });
        return;
    }
    let t = state.1;
    let go = step == 4;
    // Punch in from big, settle; "VAI!" grows and fades
    let k = (t / 0.18).min(1.0);
    let scale = if go { 1.0 + 0.25 * (t / 1.2).min(1.0) } else { 1.35 - 0.35 * (1.0 - (1.0 - k).powi(3)) };
    let fade = if go { (1.0 - (t - 0.5).max(0.0) / 0.7).clamp(0.0, 1.0) } else { 1.0 };
    for (mut tr, mut bg, mut border) in &mut frame {
        tr.scale = Vec2::splat(scale);
        bg.0 = if go { ACCENT.with_alpha(fade) } else { PANEL };
        *border = BorderColor::all(WHITE.with_alpha(fade));
    }
    for (mut text, mut c) in &mut label {
        if text.0 != label_s {
            text.0 = label_s.to_string();
        }
        c.0 = (if go { INK } else { WHITE }).with_alpha(fade);
    }
    for (b, mut bg) in &mut bars {
        bg.0 = if go { ACCENT.with_alpha(fade) } else if b.0 < step { WHITE } else { OFF };
    }
}
