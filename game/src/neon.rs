//! Monzaire's neon look: a night-street HUD of thin light tubes over the road.
//!  - the start: a 3-2-1 drawn as glowing neon outlines that ignite with a flicker, punch in and fade, then "VAI!"
//!  - bottom right: a round speedometer, its rev ring of light ticks going from ice blue to hot pink at the limiter,
//!    the speed big in the middle, the gear under it, the boost / battery as a short arc below
//!  - top left: your place, big, over the cars round you; top right: the lap clock and the lap count
//!  - bottom left: a round map with every car on it
//! "Estilo do painel" in the HUD tab picks it or the classic HUD.
use crate::lc_track::Circuit;
use crate::menu::Settings;
use crate::modes::Timing;
use crate::race::Race;
use crate::{CarState, Drive};
use bevy::prelude::*;
use std::f32::consts::PI;

pub const ICE: Color = Color::srgb(0.35, 0.85, 1.0);
pub const HOT: Color = Color::srgb(1.0, 0.18, 0.62);
pub const VIOLET: Color = Color::srgb(0.62, 0.36, 1.0);
pub const LIME: Color = Color::srgb(0.72, 1.0, 0.2);
const WHITE: Color = Color::srgb(0.97, 0.98, 1.0);
const DIM: Color = Color::srgba(0.85, 0.9, 1.0, 0.55);
const NIGHT: Color = Color::srgba(0.02, 0.03, 0.07, 0.62);

const TICKS: usize = 44;
const SPEED_R: f32 = 128.0;
const DIAL: f32 = 300.0;
const MAP_D: f32 = 190.0;
const MAP_DOTS: usize = 220;
const LIST_ROWS: usize = 6;

/// The neon HUD is on (the HUD shown, in the neon style)
pub fn on(s: &Settings) -> bool {
    s.hud && s.hud_style == "neon"
}

pub struct NeonPlugin;

impl Plugin for NeonPlugin {
    fn build(&self, app: &mut App) {
        let driving = || in_state(crate::menu::AppState::Driving).and_then(resource_exists::<Circuit>);
        app.add_systems(Update, (build, speedo, corner_texts, list, minimap, countdown).chain().after(crate::step_physics).run_if(driving()));
    }
}

fn font(size: f32, w: FontWeight) -> TextFont {
    crate::menu::font(size, w)
}

fn mix(a: Color, b: Color, t: f32) -> Color {
    let (a, b) = (a.to_srgba(), b.to_srgba());
    let t = t.clamp(0.0, 1.0);
    Color::srgba(a.red + (b.red - a.red) * t, a.green + (b.green - a.green) * t, a.blue + (b.blue - a.blue) * t, a.alpha + (b.alpha - a.alpha) * t)
}

#[derive(Component)]
struct NeonRoot;
#[derive(Component)]
struct Tick(usize);
#[derive(Component)]
struct SpeedDot(usize);
#[derive(Component)]
struct BoostDot(usize);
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
}
#[derive(Component)]
struct ListRow(usize);
#[derive(Component)]
enum ListPart {
    Pos,
    Name,
    Gap,
    Bar,
}
#[derive(Component)]
struct MapTrack(usize);
#[derive(Component)]
struct MapRival(usize);
#[derive(Component)]
struct MapMe;
#[derive(Component)]
struct PlaceBlock;

/// A neon tube's glow round a node
fn glow(c: Color, a: f32, blur: f32) -> BoxShadow {
    BoxShadow::new(c.with_alpha(a), Val::Px(0.0), Val::Px(0.0), Val::Px(0.0), Val::Px(blur))
}

/// The HUD, built once per style change
fn build(mut commands: Commands, settings: Res<Settings>, circuit: Res<Circuit>, roots: Query<Entity, With<NeonRoot>>, mut built: Local<Option<bool>>) {
    let want = on(&settings);
    if *built == Some(want) && (roots.iter().next().is_some() == want) {
        return;
    }
    *built = Some(want);
    for e in &roots {
        commands.entity(e).despawn();
    }
    if !want {
        return;
    }
    commands
        .spawn((NeonRoot, Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() }, Pickable::IGNORE, GlobalZIndex(4)))
        .with_children(|root| {
            // ---- The speedometer, bottom right ----
            root.spawn(Node { position_type: PositionType::Absolute, right: Val::Px(34.0), bottom: Val::Px(18.0), width: Val::Px(DIAL), height: Val::Px(DIAL), ..default() }).with_children(|d| {
                // A dark disc behind, soft edged
                d.spawn((
                    Node { position_type: PositionType::Absolute, left: Val::Px(DIAL / 2.0 - 112.0), top: Val::Px(DIAL / 2.0 - 112.0), width: Val::Px(224.0), height: Val::Px(224.0), border_radius: BorderRadius::MAX, ..default() },
                    BackgroundColor(NIGHT),
                    BoxShadow::new(Color::srgba(0.0, 0.0, 0.05, 0.55), Val::Px(0.0), Val::Px(0.0), Val::Px(10.0), Val::Px(40.0)),
                ));
                // The rev ring: 240° of light ticks, from 210° (low left) clockwise to −30° (low right)
                for i in 0..TICKS {
                    let a = (210.0 - 240.0 * i as f32 / (TICKS - 1) as f32).to_radians();
                    let (len, w) = if i % 4 == 0 { (20.0, 4.0) } else { (12.0, 3.0) };
                    let c = Vec2::new(DIAL / 2.0 + SPEED_R * a.cos(), DIAL / 2.0 - SPEED_R * a.sin());
                    d.spawn((
                        Tick(i),
                        Node { position_type: PositionType::Absolute, left: Val::Px(c.x - w / 2.0), top: Val::Px(c.y - len / 2.0), width: Val::Px(w), height: Val::Px(len), border_radius: BorderRadius::all(Val::Px(2.0)), ..default() },
                        BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.12)),
                        UiTransform { rotation: Rot2::radians(PI / 2.0 - a), ..default() },
                        glow(ICE, 0.0, 10.0),
                    ));
                }
                // The speed ring inside: small dots
                for i in 0..36 {
                    let a = (210.0 - 240.0 * i as f32 / 35.0).to_radians();
                    let c = Vec2::new(DIAL / 2.0 + 100.0 * a.cos(), DIAL / 2.0 - 100.0 * a.sin());
                    d.spawn((SpeedDot(i), Node { position_type: PositionType::Absolute, left: Val::Px(c.x - 2.5), top: Val::Px(c.y - 2.5), width: Val::Px(5.0), height: Val::Px(5.0), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.1))));
                }
                // The boost / battery: a short arc at the bottom
                for i in 0..12 {
                    let a = (-62.0 - 56.0 * i as f32 / 11.0).to_radians();
                    let c = Vec2::new(DIAL / 2.0 + 100.0 * a.cos(), DIAL / 2.0 - 100.0 * a.sin());
                    d.spawn((BoostDot(i), Node { position_type: PositionType::Absolute, left: Val::Px(c.x - 5.0), top: Val::Px(c.y - 2.0), width: Val::Px(10.0), height: Val::Px(4.0), border_radius: BorderRadius::all(Val::Px(2.0)), ..default() }, BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.1)), UiTransform { rotation: Rot2::radians(-a - PI / 2.0 + PI / 2.0), ..default() }));
                }
                // Speed, units and gear, centred
                d.spawn(Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), flex_direction: FlexDirection::Column, justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() }).with_children(|c| {
                    c.spawn((T::Unit, Text::new("KM/H"), font(13.0, FontWeight::BOLD), TextColor(DIM)));
                    c.spawn((T::Speed, Text::new("0"), font(78.0, FontWeight::BOLD), TextColor(WHITE), TextShadow { offset: Vec2::ZERO, color: ICE.with_alpha(0.6) }));
                    c.spawn((
                        Node { width: Val::Px(40.0), height: Val::Px(40.0), border_radius: BorderRadius::MAX, border: UiRect::all(Val::Px(2.0)), justify_content: JustifyContent::Center, align_items: AlignItems::Center, margin: UiRect::top(Val::Px(2.0)), ..default() },
                        BorderColor::all(ICE),
                        glow(ICE, 0.55, 12.0),
                    ))
                    .with_children(|g| {
                        g.spawn((T::Gear, Text::new("N"), font(22.0, FontWeight::BOLD), TextColor(WHITE)));
                    });
                });
            });

            // ---- Place and the cars round you, top left ----
            root.spawn(Node { position_type: PositionType::Absolute, left: Val::Px(40.0), top: Val::Px(26.0), flex_direction: FlexDirection::Column, ..default() }).with_children(|c| {
                c.spawn((PlaceBlock, Node { flex_direction: FlexDirection::Row, align_items: AlignItems::FlexStart, column_gap: Val::Px(6.0), ..default() })).with_children(|p| {
                    p.spawn((T::Place, Text::new(""), font(92.0, FontWeight::BOLD), TextColor(WHITE), TextShadow { offset: Vec2::new(0.0, 2.0), color: Color::srgba(0.0, 0.0, 0.0, 0.5) }));
                    p.spawn((T::Field, Text::new(""), font(26.0, FontWeight::BOLD), TextColor(DIM), Node { margin: UiRect::top(Val::Px(14.0)), ..default() }));
                });
                for i in 0..LIST_ROWS {
                    c.spawn((ListRow(i), Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, height: Val::Px(24.0), column_gap: Val::Px(10.0), ..default() })).with_children(|r| {
                        r.spawn((ListRow(i), ListPart::Bar, Node { width: Val::Px(3.0), height: Val::Px(16.0), border_radius: BorderRadius::all(Val::Px(2.0)), ..default() }, BackgroundColor(Color::NONE)));
                        r.spawn((ListRow(i), ListPart::Pos, Text::new(""), font(16.0, FontWeight::BOLD), TextColor(DIM), Node { width: Val::Px(18.0), ..default() }));
                        r.spawn((ListRow(i), ListPart::Name, Text::new(""), font(17.0, FontWeight::BOLD), TextColor(WHITE), TextShadow { offset: Vec2::new(0.0, 1.0), color: Color::srgba(0.0, 0.0, 0.0, 0.6) }));
                        r.spawn((ListRow(i), ListPart::Gap, Text::new(""), font(15.0, FontWeight::SEMIBOLD), TextColor(DIM), TextShadow { offset: Vec2::new(0.0, 1.0), color: Color::srgba(0.0, 0.0, 0.0, 0.6) }));
                    });
                }
            });

            // ---- The lap clock, top right ----
            root.spawn(Node { position_type: PositionType::Absolute, right: Val::Px(40.0), top: Val::Px(30.0), flex_direction: FlexDirection::Column, align_items: AlignItems::FlexEnd, ..default() }).with_children(|c| {
                c.spawn((T::Clock, Text::new("0:00.000"), font(40.0, FontWeight::BOLD), TextColor(WHITE), TextShadow { offset: Vec2::new(0.0, 2.0), color: Color::srgba(0.0, 0.0, 0.0, 0.55) }));
                c.spawn((T::LapCount, Text::new(""), font(16.0, FontWeight::BOLD), TextColor(ICE), TextShadow { offset: Vec2::ZERO, color: ICE.with_alpha(0.5) }));
                c.spawn((T::Best, Text::new(""), font(14.0, FontWeight::SEMIBOLD), TextColor(DIM)));
            });

            // ---- The round map, bottom left ----
            root.spawn((
                Node { position_type: PositionType::Absolute, left: Val::Px(40.0), bottom: Val::Px(30.0), width: Val::Px(MAP_D), height: Val::Px(MAP_D), border_radius: BorderRadius::MAX, border: UiRect::all(Val::Px(2.0)), overflow: Overflow::clip(), ..default() },
                BackgroundColor(NIGHT),
                BorderColor::all(Color::srgba(0.75, 0.9, 1.0, 0.55)),
                glow(ICE, 0.35, 18.0),
            ))
            .with_children(|m| {
                let pts = fit(&circuit);
                for (i, q) in pts.iter().enumerate() {
                    m.spawn((MapTrack(i), Node { position_type: PositionType::Absolute, left: Val::Px(q.x - 2.0), top: Val::Px(q.y - 2.0), width: Val::Px(4.0), height: Val::Px(4.0), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.55))));
                }
                for i in 0..16 {
                    m.spawn((MapRival(i), Node { position_type: PositionType::Absolute, width: Val::Px(8.0), height: Val::Px(8.0), border_radius: BorderRadius::MAX, display: Display::None, ..default() }, BackgroundColor(HOT)));
                }
                m.spawn((MapMe, Node { position_type: PositionType::Absolute, width: Val::Px(12.0), height: Val::Px(12.0), border_radius: BorderRadius::MAX, border: UiRect::all(Val::Px(2.0)), ..default() }, BackgroundColor(ICE), BorderColor::all(WHITE), glow(ICE, 0.9, 10.0)));
            });
        });
}

/// The circuit fitted in the round map: its dots in map pixels, and the transform for any point
fn fit_xf(circuit: &Circuit) -> (Vec2, f32, Vec2) {
    let (min, max) = circuit.samples.iter().fold((Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)), |(a, b), s| (a.min(Vec2::new(s.p[0], s.p[2])), b.max(Vec2::new(s.p[0], s.p[2]))));
    let span = (max - min).max(Vec2::splat(1.0));
    // Inside the circle: the box's diagonal fits the inner diameter
    let inner = MAP_D - 34.0;
    let k = inner / span.length();
    let off = Vec2::splat(MAP_D / 2.0) - span * k / 2.0;
    (min, k, off)
}

fn to_map(xf: (Vec2, f32, Vec2), p: Vec3) -> Vec2 {
    // Mirrored in x so the map reads as seen from above (+X is the car's left)
    let q = xf.2 + Vec2::new(p.x - xf.0.x, p.z - xf.0.y) * xf.1;
    Vec2::new(MAP_D - q.x, q.y)
}

fn fit(circuit: &Circuit) -> Vec<Vec2> {
    let xf = fit_xf(circuit);
    let n = circuit.samples.len().max(1);
    (0..MAP_DOTS).map(|i| {
        let s = &circuit.samples[i * n / MAP_DOTS];
        to_map(xf, Vec3::new(s.p[0], s.p[1], s.p[2]))
    }).collect()
}

#[allow(clippy::type_complexity)]
fn speedo(
    settings: Res<Settings>,
    car: Res<CarState>,
    drive: Res<Drive>,
    mut ticks: Query<(&Tick, &mut BackgroundColor, &mut BoxShadow), (Without<SpeedDot>, Without<BoostDot>)>,
    mut dots: Query<(&SpeedDot, &mut BackgroundColor), (Without<Tick>, Without<BoostDot>)>,
    mut boost: Query<(&BoostDot, &mut BackgroundColor), (Without<Tick>, Without<SpeedDot>)>,
    mut texts: Query<(&T, &mut Text, &mut TextColor)>,
) {
    if !on(&settings) {
        return;
    }
    let limiter = if car.limiter_rpm > 1000.0 { car.limiter_rpm } else { 12000.0 };
    let rev = (car.rpm / limiter).clamp(0.0, 1.0);
    let lit = (rev * TICKS as f32).round() as usize;
    let at_limit = rev > 0.965;
    for (t, mut bg, mut sh) in &mut ticks {
        let k = t.0 as f32 / (TICKS - 1) as f32;
        let c = if k < 0.6 { ICE } else if k < 0.85 { mix(ICE, VIOLET, (k - 0.6) / 0.25) } else { mix(VIOLET, HOT, (k - 0.85) / 0.15) };
        let on = t.0 < lit;
        bg.0 = if on { if at_limit { HOT } else { c } } else { Color::srgba(1.0, 1.0, 1.0, 0.12) };
        if let Some(s) = sh.0.first_mut() {
            s.color = if on { c.with_alpha(0.8) } else { Color::NONE };
        }
    }
    let kmh = car.speed_ms * 3.6;
    let speed_frac = (kmh / 340.0).clamp(0.0, 1.0);
    let lit_s = (speed_frac * 36.0).round() as usize;
    for (d, mut bg) in &mut dots {
        bg.0 = if d.0 < lit_s { WHITE.with_alpha(0.85) } else { Color::srgba(1.0, 1.0, 1.0, 0.1) };
    }
    let ers = (drive.frame.ers_pct / 100.0).clamp(0.0, 1.0);
    let lit_b = (ers * 12.0).round() as usize;
    for (b, mut bg) in &mut boost {
        bg.0 = if b.0 < lit_b { LIME.with_alpha(0.9) } else { Color::srgba(1.0, 1.0, 1.0, 0.1) };
    }
    for (t, mut text, mut colour) in &mut texts {
        let s = match t {
            T::Speed => format!("{:03}", if settings.kmh { kmh } else { kmh / 1.609 }.round() as i32),
            T::Unit => (if settings.kmh { "KM/H" } else { "MPH" }).to_string(),
            T::Gear => {
                colour.0 = if at_limit { HOT } else { WHITE };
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

fn corner_texts(settings: Res<Settings>, drive: Res<Drive>, timing: Res<Timing>, race: Option<Res<Race>>, mut texts: Query<(&T, &mut Text, &mut TextColor)>, mut place: Query<&mut Node, With<PlaceBlock>>) {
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
            T::Field => race.as_ref().map(|r| format!("/{}", r.n)).unwrap_or_default(),
            T::Clock => clock(timing.lap_time(drive.elapsed).unwrap_or(0.0)),
            T::LapCount => match &race {
                Some(r) if racing => {
                    if r.lap >= r.laps && r.phase == "racing" {
                        colour.0 = HOT;
                        "ÚLTIMA VOLTA".into()
                    } else {
                        colour.0 = ICE;
                        format!("VOLTA {} / {}", r.lap.min(r.laps), r.laps)
                    }
                }
                _ => {
                    colour.0 = ICE;
                    format!("VOLTA {}", timing.laps.len() + 1)
                }
            },
            T::Best => match (timing.best_time(), timing.delta()) {
                (Some(b), Some(d)) => {
                    colour.0 = if d <= 0.0 { LIME } else { HOT };
                    format!("{}{:.3}   MELHOR {}", if d <= 0.0 { "−" } else { "+" }, d.abs(), clock(b))
                }
                (Some(b), None) => {
                    colour.0 = DIM;
                    format!("MELHOR {}", clock(b))
                }
                _ => String::new(),
            },
            _ => continue,
        };
        if text.0 != s {
            text.0 = s;
        }
    }
}

/// The cars round you: the leader, then the ones just ahead and behind
#[allow(clippy::type_complexity)]
fn list(settings: Res<Settings>, race: Option<Res<Race>>, mut rows: Query<(&ListRow, &mut Node), Without<ListPart>>, mut parts: Query<(&ListRow, &ListPart, Option<&mut Text>, Option<&mut TextColor>, Option<&mut BackgroundColor>)>) {
    if !on(&settings) {
        return;
    }
    let order = race.as_ref().map(|r| r.order.as_slice()).unwrap_or(&[]);
    let n = order.len();
    let me = order.iter().position(|s| s.me).unwrap_or(0);
    let mut picks: Vec<usize> = Vec::new();
    if n > 0 {
        picks.push(0);
        let lo = me.saturating_sub(2).max(1);
        let hi = (lo + LIST_ROWS - 1).min(n);
        let lo = hi.saturating_sub(LIST_ROWS - 1).max(1);
        picks.extend(lo..hi);
    }
    for (r, mut node) in &mut rows {
        node.display = if r.0 < picks.len() { Display::Flex } else { Display::None };
    }
    let mine = order.get(me);
    for (r, part, text, colour, bg) in &mut parts {
        let Some(&k) = picks.get(r.0) else { continue };
        let s = &order[k];
        match part {
            ListPart::Bar => {
                if let Some(mut b) = bg {
                    b.0 = if s.me { ICE } else { s.color.with_alpha(0.85) };
                }
            }
            ListPart::Pos => {
                if let Some(mut t) = text {
                    t.0 = (k + 1).to_string();
                }
            }
            ListPart::Name => {
                if let Some(mut t) = text {
                    t.0 = if s.me { "VOCÊ".into() } else { s.code.clone() };
                }
                if let Some(mut c) = colour {
                    c.0 = if s.me { ICE } else { WHITE };
                }
            }
            ListPart::Gap => {
                if let Some(mut t) = text {
                    t.0 = if s.me || s.out {
                        if s.out { "fora".into() } else { String::new() }
                    } else {
                        // Gap to you: + behind, − ahead
                        let d = s.gap - mine.map_or(0.0, |m| m.gap);
                        format!("{}{:.1}s", if d >= 0.0 { "+" } else { "−" }, d.abs())
                    };
                }
            }
        }
    }
}

#[allow(clippy::type_complexity)]
fn minimap(settings: Res<Settings>, car: Res<CarState>, circuit: Res<Circuit>, race: Option<Res<Race>>, mut me: Query<&mut Node, (With<MapMe>, Without<MapRival>)>, mut rivals: Query<(&MapRival, &mut Node, &mut BackgroundColor), Without<MapMe>>, mut xf: Local<Option<(Vec2, f32, Vec2)>>) {
    if !on(&settings) {
        return;
    }
    let xf = *xf.get_or_insert_with(|| fit_xf(&circuit));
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
struct CountLayer(u8);

/// The count's tubes, drawn in the system font at its thinnest so each stroke is a tube: a wide faint haze, a nearer
/// glow, the coloured glass round the tube, and its white-hot core
const HAZE_RING: usize = 12;
const GLOW_RING: usize = 12;
const LINE_RING: usize = 10;

#[allow(clippy::type_complexity)]
fn countdown(
    mut commands: Commands,
    time: Res<Time>,
    race: Option<Res<Race>>,
    settings: Res<Settings>,
    roots: Query<Entity, With<Count>>,
    mut root_t: Query<&mut UiTransform, (With<Count>, Without<CountLayer>)>,
    mut layers: Query<(&CountLayer, &mut Text, &mut TextColor)>,
    mut state: Local<(String, f32)>,
) {
    let neon = settings.hud_style == "neon";
    let label = match race.as_deref() {
        Some(r) if neon && r.phase == "lights" => match r.lights {
            3 => "3",
            4 => "2",
            5 => "1",
            _ => "",
        },
        Some(r) if neon && r.phase == "racing" && r.since_go < 1.2 => "VAI!",
        _ => "",
    };
    if label != state.0 {
        state.0 = label.to_string();
        state.1 = 0.0;
    } else {
        state.1 += time.delta_secs();
    }
    if label.is_empty() {
        for e in &roots {
            commands.entity(e).despawn();
        }
        return;
    }
    if roots.is_empty() {
        let size = 380.0;
        commands
            .spawn((Count, Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() }, Pickable::IGNORE, GlobalZIndex(8), UiTransform::IDENTITY))
            .with_children(|c| {
                let layer = |c: &mut ChildSpawnerCommands, kind: u8, off: Vec2| {
                    c.spawn((Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, padding: UiRect::bottom(Val::Px(90.0)), ..default() }, UiTransform::from_translation(Val2::px(off.x, off.y))))
                        .with_children(|l| {
                            l.spawn((CountLayer(kind), Text::new(""), font(size, FontWeight::THIN), TextColor(Color::NONE)));
                        });
                };
                for i in 0..HAZE_RING {
                    let a = (i as f32 + 0.5) / HAZE_RING as f32 * PI * 2.0;
                    layer(c, 0, Vec2::new(a.cos(), a.sin()) * 18.0);
                }
                for i in 0..GLOW_RING {
                    let a = i as f32 / GLOW_RING as f32 * PI * 2.0;
                    layer(c, 1, Vec2::new(a.cos(), a.sin()) * 8.0);
                }
                for i in 0..LINE_RING {
                    let a = i as f32 / LINE_RING as f32 * PI * 2.0;
                    layer(c, 2, Vec2::new(a.cos(), a.sin()) * 2.5);
                }
                layer(c, 3, Vec2::ZERO);
            });
        return;
    }
    let t = state.1;
    let colour = match label {
        "3" => HOT,
        "2" => VIOLET,
        "1" => ICE,
        _ => LIME,
    };
    // Ignition: a stutter of the tube for the first tenth of a second, then full
    let flicker = if t < 0.14 { [1.0, 0.2, 0.9, 0.35, 1.0][((t / 0.028) as usize).min(4)] } else { 1.0 };
    let go = label == "VAI!";
    // Punch in from big, settle, then sink and fade before the next
    let (scale, fade) = if go {
        (0.8 + 0.5 * (t / 1.2).min(1.0).powf(0.6), (1.0 - (t - 0.5).max(0.0) / 0.7).clamp(0.0, 1.0))
    } else {
        let k = (t / 0.22).min(1.0);
        let punch = 1.45 - 0.45 * (1.0 - (1.0 - k).powi(3));
        let sink = if t > 0.7 { 1.0 - 0.08 * ((t - 0.7) / 0.3).min(1.0) } else { 1.0 };
        (punch * sink, if t > 0.75 { (1.0 - (t - 0.75) / 0.25).clamp(0.25, 1.0) } else { 1.0 })
    };
    for mut tr in &mut root_t {
        tr.scale = Vec2::splat(scale);
    }
    let a = flicker * fade;
    for (l, mut text, mut c) in &mut layers {
        if text.0 != label {
            text.0 = label.to_string();
        }
        c.0 = match l.0 {
            0 => colour.with_alpha(0.06 * a),
            1 => colour.with_alpha(0.13 * a),
            2 => colour.with_alpha(0.75 * a),
            _ => mix(colour, Color::WHITE, 0.8).with_alpha(a),
        };
    }
}
