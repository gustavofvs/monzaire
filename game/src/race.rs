//! A race against LibreCorsa's AI field (AGPL-3.0, `src/lib/sim/ai-opponents.ts`, run in the physics process): the
//! same cars as yours, driven by its racing-line AI, a standing start behind the five lights, traffic, contact, flags,
//! race control and the classification. This side draws it:
//!  - the rivals on the track (your car's model, at the poses the physics gives each frame), on the radar and the map
//!  - the start lights, the timing tower (place, gap, interval), race control's messages and the flags
//!  - the classification once you take the flag
use crate::lc_track::Circuit;
use crate::menu::Settings;
use crate::modes::Mode;
use crate::{CarState, Drive};
use bevy::prelude::*;
use serde_json::{json, Value};

const VOID: Color = Color::srgb(0.031, 0.035, 0.051);
const TITANIUM: Color = Color::srgb(0.106, 0.122, 0.169);
const SLATE: Color = Color::srgb(0.557, 0.588, 0.667);
const CHALK: Color = Color::srgb(0.961, 0.969, 0.98);
const VOLT: Color = Color::srgb(0.8, 1.0, 0.0);
const CRIMSON: Color = Color::srgb(1.0, 0.165, 0.235);
const GREEN: Color = Color::srgb(0.0, 0.902, 0.463);
const AMBER: Color = Color::srgb(1.0, 0.702, 0.0);
const BLUE: Color = Color::srgb(0.2, 0.55, 1.0);
const PURPLE: Color = Color::srgb(0.722, 0.271, 1.0);
const LIGHT_OFF: Color = Color::srgb(0.13, 0.03, 0.04);

/// Rows the tower shows: the top three, then the cars round yours
const TOWER_ROWS: usize = 10;

/// One car in the order
#[derive(Clone, Default)]
pub struct Standing {
    pub code: String,
    pub color: Color,
    pub me: bool,
    pub lap: i64,
    pub gap: f64,
    pub interval: Option<f64>,
    pub best_ms: Option<f64>,
    pub finished: bool,
    pub out: bool,
    pub pit: bool,
}

/// One line of the classification
#[derive(Clone, Default)]
pub struct Classified {
    pub pos: i64,
    pub code: String,
    pub name: String,
    pub color: Color,
    pub me: bool,
    pub time: Option<f64>,
    pub gap: Option<f64>,
    pub laps_down: i64,
    pub best_ms: Option<f64>,
}

/// The race, as the physics answered this frame
#[derive(Resource, Default)]
pub struct Race {
    /// The settings it started with (a restart runs the same race)
    pub json: String,
    pub phase: String,
    pub lights: i64,
    pub pos: i64,
    pub n: i64,
    pub lap: i64,
    pub laps: i64,
    pub order: Vec<Standing>,
    pub results: Vec<Classified>,
    pub final_results: bool,
    pub yellow: i64,
    pub blue: Option<String>,
    pub cars: Vec<(String, Color, Vec3, Quat)>,
    /// What each car in `cars` sounds from (same order)
    pub sounds: Vec<RivalSound>,
    /// Race control's messages (text, colour, seconds left on screen)
    pub messages: Vec<(String, Color, f32)>,
    /// Seconds since the lights went out (the green "go" shows for a moment)
    pub since_go: f32,
}

/// A rival as LibreCorsa's opponent sound hears it
#[derive(Clone, Copy, Default)]
pub struct RivalSound {
    pub position: Vec3,
    pub rotation: Quat,
    pub velocity: Vec3,
    /// Engine revs (0: not reported) and gear
    pub rpm: f32,
    pub gear: i32,
    pub throttle: f32,
    /// Wheel speeds (rpm), FL, FR, RL, RR
    pub wheel_rpm: [f32; 4],
    pub contact: bool,
}

fn hex(s: &str) -> Color {
    Srgba::hex(s.trim_start_matches('#')).map(Color::from).unwrap_or(CHALK)
}

impl Race {
    fn read(&mut self, v: &Value) {
        let was = std::mem::take(&mut self.phase);
        self.phase = v["phase"].as_str().unwrap_or("none").to_string();
        if was == "lights" && self.phase == "racing" {
            self.since_go = 0.0;
        }
        self.lights = v["lights"].as_i64().unwrap_or(0);
        self.pos = v["pos"].as_i64().unwrap_or(0);
        self.n = v["n"].as_i64().unwrap_or(0);
        self.lap = v["lap"].as_i64().unwrap_or(1);
        self.laps = v["laps"].as_i64().unwrap_or(1);
        self.yellow = v["yellow"].as_i64().unwrap_or(0);
        self.blue = v["blue"].as_str().map(str::to_string);
        self.final_results = v["final"].as_bool().unwrap_or(false);
        let empty = Vec::new();
        self.order = v["order"]
            .as_array()
            .unwrap_or(&empty)
            .iter()
            .map(|c| Standing {
                code: c["code"].as_str().unwrap_or("").into(),
                color: hex(c["color"].as_str().unwrap_or("#ffffff")),
                me: c["me"].as_bool().unwrap_or(false),
                lap: c["lap"].as_i64().unwrap_or(1),
                gap: c["gap"].as_f64().unwrap_or(0.0),
                interval: c["int"].as_f64(),
                best_ms: c["best"].as_f64(),
                finished: c["fin"].as_bool().unwrap_or(false),
                out: c["out"].as_bool().unwrap_or(false),
                pit: c["pit"].as_bool().unwrap_or(false),
            })
            .collect();
        self.results = v["results"]
            .as_array()
            .unwrap_or(&empty)
            .iter()
            .map(|r| Classified {
                pos: r["pos"].as_i64().unwrap_or(0),
                code: r["code"].as_str().unwrap_or("").into(),
                name: r["name"].as_str().unwrap_or("").into(),
                color: hex(r["color"].as_str().unwrap_or("#ffffff")),
                me: r["me"].as_bool().unwrap_or(false),
                time: r["time"].as_f64(),
                gap: r["gap"].as_f64(),
                laps_down: r["down"].as_i64().unwrap_or(0),
                best_ms: r["best"].as_f64(),
            })
            .collect();
        let f = |x: &Value| x.as_f64().unwrap_or(0.0) as f32;
        self.cars = v["cars"]
            .as_array()
            .unwrap_or(&empty)
            .iter()
            .map(|c| {
                let p = &c["p"];
                let q = &c["q"];
                (
                    c["code"].as_str().unwrap_or("").to_string(),
                    hex(c["color"].as_str().unwrap_or("#ffffff")),
                    Vec3::new(f(&p[0]), f(&p[1]), f(&p[2])),
                    Quat::from_xyzw(f(&q[0]), f(&q[1]), f(&q[2]), f(&q[3])).normalize(),
                )
            })
            .collect();
        self.sounds = v["cars"]
            .as_array()
            .unwrap_or(&empty)
            .iter()
            .map(|c| RivalSound {
                position: Vec3::new(f(&c["p"][0]), f(&c["p"][1]), f(&c["p"][2])),
                rotation: Quat::from_xyzw(f(&c["q"][0]), f(&c["q"][1]), f(&c["q"][2]), f(&c["q"][3])).normalize(),
                velocity: Vec3::new(f(&c["v"][0]), f(&c["v"][1]), f(&c["v"][2])),
                rpm: f(&c["er"]),
                gear: c["g"].as_i64().unwrap_or(0) as i32,
                throttle: f(&c["thr"]),
                wheel_rpm: std::array::from_fn(|k| f(&c["rpm"][k])),
                contact: c["ct"].as_i64().unwrap_or(0) != 0,
            })
            .collect();
        for m in v["rc"].as_array().unwrap_or(&empty) {
            let colour = match m["kind"].as_str().unwrap_or("") {
                "yellow" => AMBER,
                "green" => GREEN,
                "penalty" | "retired" => CRIMSON,
                "warning" | "investigation" => AMBER,
                _ => CHALK,
            };
            let text = m["text"].as_str().unwrap_or("").to_string();
            let detail = m["detail"].as_str().unwrap_or("");
            let line = if detail.is_empty() { text } else { format!("{text}  ·  {detail}") };
            self.messages.push((line, colour, 6.0));
        }
        if self.messages.len() > 3 {
            let drop = self.messages.len() - 3;
            self.messages.drain(..drop);
        }
    }
}

pub struct RacePlugin;

impl Plugin for RacePlugin {
    fn build(&self, app: &mut App) {
        let driving = || in_state(crate::menu::AppState::Driving).and_then(resource_exists::<Race>);
        app.add_systems(OnEnter(crate::menu::AppState::Driving), start.after(crate::setup))
            .add_systems(Update, (follow, spawn_rivals, place_rivals, rival_shadows, rig_rival_wheels, roll_rival_wheels, spawn_hud, update_hud, map_dots).chain().after(crate::step_physics).run_if(driving()));
    }
}

/// The race this session runs, from the menu's race settings
pub fn race_json(s: &Settings) -> String {
    json!({ "opponents": s.race_opponents, "laps": s.race_laps, "skill": s.race_skill, "grid": s.race_grid }).to_string()
}

fn start(mut commands: Commands, menu: Res<crate::menu::Menu>, settings: Res<Settings>, mut drive: ResMut<Drive>) {
    let race = menu.mode == Mode::Race || std::env::var("MONZAIRE_RACE").is_ok();
    if !race {
        return;
    }
    let json = race_json(&settings);
    drive.sim.start_race(&json);
    // The field takes over the car on the grid: the autopilot (the screenshot run, P) goes back on after it
    if drive.autopilot {
        drive.sim.set_autopilot(true);
    }
    commands.insert_resource(Race { json, phase: "lights".into(), ..default() });
}

/// This frame's race from the physics
fn follow(time: Res<Time>, drive: Res<Drive>, mut race: ResMut<Race>, mut rivals: ResMut<crate::hud::Rivals>) {
    // The race frame comes back with each step (see `step_ahead`)
    let v: Value = serde_json::from_str(drive.sim.race_line()).unwrap_or_default();
    race.read(&v);
    let dt = time.delta_secs();
    race.since_go += dt;
    for m in &mut race.messages {
        m.2 -= dt;
    }
    race.messages.retain(|m| m.2 > 0.0);
    rivals.0 = race.cars.iter().map(|c| (c.2, c.3)).collect();
}

#[derive(Component)]
struct RivalCar(usize);

/// The rivals' cars, once your own model is rigged (the rig looks the model's parts up by name, once)
fn spawn_rivals(
    mut commands: Commands,
    race: Res<Race>,
    rigged: Res<crate::car_model::Rigged>,
    model: Option<Res<crate::car_model::CarModel>>,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    have: Query<&RivalCar>,
    time: Res<Time>,
    mut wait: Local<f32>,
) {
    if race.cars.is_empty() || have.iter().next().is_some() {
        return;
    }
    if model.is_some() && !rigged.0 {
        return;
    }
    // The wheel screen rigs the steering wheel by name a moment after the car: let it finish first
    *wait += time.delta_secs();
    if *wait < 1.5 {
        return;
    }
    for (i, (_, colour, p, q)) in race.cars.iter().enumerate() {
        let mut e = commands.spawn((crate::SessionEntity, RivalCar(i), Transform::from_translation(*p).with_rotation(*q), Visibility::default()));
        match &model {
            Some(m) => {
                let scene = assets.load(GltfAssetLabel::Scene(0).from_asset(format!("user://{}/car.glb", m.id)));
                e.with_children(|c| {
                    c.spawn((WorldAssetRoot(scene), Transform::default()));
                });
            }
            None => {
                let body = meshes.add(Cuboid::new(1.9, 0.9, 4.8));
                let mat = materials.add(StandardMaterial { base_color: *colour, perceptual_roughness: 0.35, ..default() });
                e.with_children(|c| {
                    c.spawn((Mesh3d(body), MeshMaterial3d(mat), Transform::from_xyz(0.0, 0.55, 0.0)));
                });
            }
        }
    }
}

/// Past this a rival is not drawn: a speck at that distance, and each one is a whole car model
const RIVAL_DRAW_M: f32 = 260.0;

fn place_rivals(race: Res<Race>, car: Res<crate::CarState>, mut cars: Query<(&RivalCar, &mut Transform, &mut Visibility)>) {
    for (r, mut t, mut v) in &mut cars {
        let want = match race.cars.get(r.0) {
            Some((_, _, p, q)) => {
                t.translation = *p;
                t.rotation = *q;
                if p.distance(car.position) < RIVAL_DRAW_M { Visibility::Inherited } else { Visibility::Hidden }
            }
            None => Visibility::Hidden,
        };
        if *v != want {
            *v = want;
        }
    }
}

/// A rival's wheel (its rim or tyre node), turned about its axle; `base` is how the model put it
#[derive(Component)]
struct RivalSpin {
    car: usize,
    base: Quat,
}

/// Finds each rival's rims and tyres by name as its model comes in, once per node
fn rig_rival_wheels(mut commands: Commands, nodes: Query<(Entity, &Name, &Transform), Added<Name>>, parents: Query<&ChildOf>, rivals: Query<&RivalCar>) {
    for (e, name, t) in &nodes {
        let n = name.as_str();
        if !(n.starts_with("WHEEL_") && (n.ends_with("_RIM") || n.ends_with("_TYRE"))) {
            continue;
        }
        if let Some(car) = parents.iter_ancestors(e).find_map(|a| rivals.get(a).ok()) {
            commands.entity(e).insert(RivalSpin { car: car.0, base: t.rotation });
        }
    }
}

/// Past this a turning wheel cannot be told from a still one, so it is left alone
const RIVAL_SPIN_M: f32 = 90.0;

/// Rolls the rivals' wheels by how far each car moved along its own nose since the last frame. Cheap: one angle
/// per car, and only the wheels of the cars near you are touched
fn roll_rival_wheels(
    race: Res<Race>,
    car: Res<crate::CarState>,
    model: Option<Res<crate::car_model::CarModel>>,
    mut roll: Local<Vec<(f32, Vec3, bool)>>,
    mut wheels: Query<(&RivalSpin, &mut Transform)>,
) {
    let radius = model.map(|m| m.tyre_radius[0]).filter(|r| *r > 0.2).unwrap_or(0.34);
    roll.resize(race.cars.len(), (0.0, Vec3::ZERO, false));
    for (i, (_, _, p, q)) in race.cars.iter().enumerate() {
        let (angle, last, near) = &mut roll[i];
        let moved = (*p - *last).dot(*q * Vec3::Z);
        // A teleport (the grid, a reset) is not a roll
        if moved.abs() < 5.0 {
            *angle = (*angle + moved / radius).rem_euclid(std::f32::consts::TAU);
        }
        *last = *p;
        *near = p.distance(car.position) < RIVAL_SPIN_M;
    }
    for (w, mut t) in &mut wheels {
        if let Some((angle, _, true)) = roll.get(w.car) {
            t.rotation = w.base * Quat::from_rotation_x(*angle);
        }
    }
}

/// The rivals cast no shadows: each shadow cascade would draw every one of them again
fn rival_shadows(mut commands: Commands, meshes: Query<Entity, (Added<Mesh3d>, Without<bevy::light::NotShadowCaster>)>, parents: Query<&ChildOf>, rivals: Query<(), With<RivalCar>>) {
    for e in &meshes {
        if parents.iter_ancestors(e).any(|a| rivals.contains(a)) {
            commands.entity(e).insert(bevy::light::NotShadowCaster);
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// The race HUD
// ---------------------------------------------------------------------------------------------------------------------

#[derive(Component)]
struct RaceHud;
#[derive(Component)]
struct Lights;
#[derive(Component)]
struct Light(usize);
#[derive(Component)]
struct Go;
#[derive(Component)]
struct Tower;
#[derive(Component)]
struct TowerHead;
#[derive(Component)]
struct TowerRow(usize);
#[derive(Component)]
enum RowPart {
    Pos,
    Stripe,
    Code,
    Gap,
}
#[derive(Component)]
struct Message(usize);
#[derive(Component)]
struct Flag;
#[derive(Component)]
struct Results;

fn font(size: f32, w: FontWeight) -> TextFont {
    crate::menu::font(size, w)
}

fn glass() -> impl Bundle {
    (
        BackgroundColor(VOID.with_alpha(0.78)),
        BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.07)),
        BoxShadow::new(Color::srgba(0.0, 0.0, 0.0, 0.45), Val::Px(0.0), Val::Px(10.0), Val::Px(0.0), Val::Px(30.0)),
    )
}

fn spawn_hud(mut commands: Commands, have: Query<(), With<RaceHud>>) {
    if !have.is_empty() {
        return;
    }
    commands
        .spawn((crate::SessionEntity, RaceHud, Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() }, Pickable::IGNORE, GlobalZIndex(5)))
        .with_children(|root| {
            // The start lights: five columns of two lamps, high in the middle
            root.spawn((Lights, Node { position_type: PositionType::Absolute, top: Val::Px(84.0), width: Val::Percent(100.0), justify_content: JustifyContent::Center, ..default() })).with_children(|w| {
                w.spawn((Node { flex_direction: FlexDirection::Row, column_gap: Val::Px(12.0), padding: UiRect::all(Val::Px(14.0)), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(18.0)), ..default() }, glass())).with_children(|b| {
                    for k in 0..5 {
                        b.spawn((Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(8.0), padding: UiRect::all(Val::Px(7.0)), border_radius: BorderRadius::all(Val::Px(12.0)), ..default() }, BackgroundColor(Color::srgb(0.02, 0.02, 0.03)))).with_children(|c| {
                            for _ in 0..2 {
                                c.spawn((Light(k), Node { width: Val::Px(34.0), height: Val::Px(34.0), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(LIGHT_OFF)));
                            }
                        });
                    }
                });
            });
            root.spawn((Go, Text::new("LARGADA"), font(54.0, FontWeight::BOLD), TextColor(GREEN), Node { position_type: PositionType::Absolute, top: Val::Px(96.0), width: Val::Percent(100.0), ..default() }, TextLayout::justify(Justify::Center), Visibility::Hidden));

            // The timing tower, on the left under the lap panel
            root.spawn((Tower, Node { position_type: PositionType::Absolute, left: Val::Px(16.0), top: Val::Px(262.0), width: Val::Px(236.0), flex_direction: FlexDirection::Column, padding: UiRect::all(Val::Px(8.0)), row_gap: Val::Px(2.0), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(14.0)), ..default() }, glass())).with_children(|t| {
                t.spawn((TowerHead, Text::new(""), font(12.0, FontWeight::BOLD), TextColor(CHALK), Node { margin: UiRect::new(Val::Px(4.0), Val::Px(4.0), Val::Px(2.0), Val::Px(6.0)), ..default() }));
                for i in 0..TOWER_ROWS {
                    t.spawn((TowerRow(i), Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, height: Val::Px(22.0), padding: UiRect::horizontal(Val::Px(6.0)), column_gap: Val::Px(8.0), border_radius: BorderRadius::all(Val::Px(6.0)), ..default() }, BackgroundColor(Color::NONE))).with_children(|r| {
                        r.spawn((TowerRow(i), RowPart::Pos, Text::new(""), font(12.0, FontWeight::BOLD), TextColor(SLATE), Node { width: Val::Px(20.0), ..default() }));
                        r.spawn((TowerRow(i), RowPart::Stripe, Node { width: Val::Px(4.0), height: Val::Px(14.0), border_radius: BorderRadius::all(Val::Px(2.0)), ..default() }, BackgroundColor(CHALK)));
                        r.spawn((TowerRow(i), RowPart::Code, Text::new(""), font(13.0, FontWeight::BOLD), TextColor(CHALK), Node { width: Val::Px(54.0), ..default() }));
                        r.spawn((TowerRow(i), RowPart::Gap, Text::new(""), font(12.0, FontWeight::SEMIBOLD), TextColor(SLATE), Node { flex_grow: 1.0, ..default() }, TextLayout::justify(Justify::Right)));
                    });
                }
            });

            // Race control and the flags: under the delta ribbon
            root.spawn(Node { position_type: PositionType::Absolute, top: Val::Px(74.0), width: Val::Percent(100.0), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: Val::Px(6.0), ..default() }).with_children(|c| {
                c.spawn((Flag, Text::new(""), font(14.0, FontWeight::BOLD), TextColor(VOID), Node { padding: UiRect::axes(Val::Px(14.0), Val::Px(5.0)), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(AMBER), Visibility::Hidden));
                for k in 0..3 {
                    c.spawn((Message(k), Text::new(""), font(13.0, FontWeight::SEMIBOLD), TextColor(CHALK), Node { padding: UiRect::axes(Val::Px(14.0), Val::Px(5.0)), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::MAX, ..default() }, glass(), Visibility::Hidden));
                }
            });

            // The classification, in the middle once you take the flag
            root.spawn((Results, Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() }, Visibility::Hidden));
        });
}

fn gap_text(s: &Standing, leader_lap: i64, i: usize) -> String {
    if s.out {
        return "FORA".into();
    }
    if s.pit {
        return "BOX".into();
    }
    if i == 0 {
        return if s.finished { "🏁".into() } else { format!("V{}", s.lap) };
    }
    let down = leader_lap - s.lap;
    if down >= 1 && s.gap > 0.0 && !s.finished {
        return format!("+{down} V");
    }
    format!("+{:.1}", s.gap)
}

fn time_text(t: f64) -> String {
    let ms = (t * 1000.0).round() as u64;
    format!("{}:{:02}.{:03}", ms / 60000, (ms / 1000) % 60, ms % 1000)
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn update_hud(
    mut commands: Commands,
    race: Res<Race>,
    settings: Res<Settings>,
    mut lights: Query<(&Light, &mut BackgroundColor), (Without<TowerRow>, Without<Flag>)>,
    mut lights_box: Query<&mut Visibility, (With<Lights>, Without<Go>, Without<Tower>, Without<Flag>, Without<Message>, Without<Results>)>,
    mut go: Query<(&mut Visibility, &mut TextColor), (With<Go>, Without<Lights>, Without<Tower>, Without<Flag>, Without<Message>, Without<Results>, Without<RowPart>)>,
    mut tower: Query<&mut Visibility, (With<Tower>, Without<Lights>, Without<Go>, Without<Flag>, Without<Message>, Without<Results>)>,
    mut head: Query<&mut Text, (With<TowerHead>, Without<RowPart>, Without<Flag>, Without<Message>)>,
    mut rows: Query<(&TowerRow, &mut BackgroundColor, &mut Node), (Without<RowPart>, Without<Light>, Without<Flag>)>,
    mut parts: Query<(&TowerRow, &RowPart, Option<&mut Text>, Option<&mut TextColor>, Option<&mut BackgroundColor>), (Without<Light>, Without<Flag>, Without<TowerHead>, Without<Message>)>,
    mut flag: Query<(&mut Text, &mut BackgroundColor, &mut Visibility), (With<Flag>, Without<RowPart>, Without<Light>, Without<TowerRow>, Without<Message>, Without<Lights>, Without<Go>, Without<Tower>, Without<Results>)>,
    mut msgs: Query<(&Message, &mut Text, &mut TextColor, &mut Visibility), (Without<Flag>, Without<RowPart>, Without<TowerHead>, Without<Lights>, Without<Go>, Without<Tower>, Without<Results>)>,
    mut results: Query<(Entity, &mut Visibility, Option<&Children>), (With<Results>, Without<Lights>, Without<Go>, Without<Tower>, Without<Flag>, Without<Message>)>,
    mut shown: Local<usize>,
) {
    let hud_on = settings.hud;
    // The neon look draws its own 3-2-1 and list of places
    let neon = settings.hud_style == "neon";
    // The single-seater HUD keeps the start lights but draws its own running order
    let own_tower = neon || settings.hud_style == "f1";
    // LibreCorsa's own HUD page (crate::webhud) draws its start lights
    let in_lights = race.phase == "lights" && !neon && !crate::webhud::on(&settings);
    // Lights: red one by one, all out at the start
    for mut v in &mut lights_box {
        *v = if in_lights { Visibility::Inherited } else { Visibility::Hidden };
    }
    for (l, mut c) in &mut lights {
        let on = (l.0 as i64) < race.lights;
        c.0 = if on { CRIMSON } else { LIGHT_OFF };
    }
    let go_on = race.phase == "racing" && race.since_go < 2.0 && !neon;
    for (mut v, mut c) in &mut go {
        *v = if go_on { Visibility::Inherited } else { Visibility::Hidden };
        c.0 = GREEN.with_alpha((2.0 - race.since_go).clamp(0.0, 1.0));
    }

    // The tower: the top three, then the cars round yours
    let show_tower = hud_on && !own_tower && !race.order.is_empty();
    for mut v in &mut tower {
        *v = if show_tower { Visibility::Inherited } else { Visibility::Hidden };
    }
    for mut t in &mut head {
        let s = format!("P{} / {}     VOLTA {} / {}", race.pos, race.n, race.lap.min(race.laps), race.laps);
        if t.0 != s {
            t.0 = s;
        }
    }
    let n = race.order.len();
    let me = race.order.iter().position(|s| s.me).unwrap_or(0);
    let mut picks: Vec<usize> = (0..n.min(3)).collect();
    if n > TOWER_ROWS {
        let rest = TOWER_ROWS - picks.len();
        let lo = me.saturating_sub(rest / 2).max(3).min(n - rest);
        picks.extend(lo..lo + rest);
    } else {
        picks.extend(3..n);
    }
    let leader_lap = race.order.first().map_or(1, |s| s.lap);
    let fastest = race.order.iter().filter_map(|s| s.best_ms).fold(f64::INFINITY, f64::min);
    for (r, mut bg, mut node) in &mut rows {
        match picks.get(r.0).map(|&k| &race.order[k]) {
            Some(s) => {
                node.display = Display::Flex;
                bg.0 = if s.me { VOLT.with_alpha(0.16) } else { Color::NONE };
            }
            None => node.display = Display::None,
        }
    }
    for (r, part, text, colour, bg) in &mut parts {
        let Some(&k) = picks.get(r.0) else { continue };
        let Some(s) = race.order.get(k) else { continue };
        match part {
            RowPart::Pos => {
                if let Some(mut t) = text {
                    t.0 = format!("{}", k + 1);
                }
            }
            RowPart::Stripe => {
                if let Some(mut b) = bg {
                    b.0 = s.color;
                }
            }
            RowPart::Code => {
                if let Some(mut t) = text {
                    t.0 = if s.me { "VOCÊ".into() } else { s.code.clone() };
                }
                if let Some(mut c) = colour {
                    c.0 = if s.me { VOLT } else if s.out { SLATE } else { CHALK };
                }
            }
            RowPart::Gap => {
                if let Some(mut t) = text {
                    t.0 = gap_text(s, leader_lap, k);
                }
                if let Some(mut c) = colour {
                    let best = s.best_ms.is_some_and(|b| b <= fastest);
                    c.0 = if s.out { CRIMSON } else if best && race.lap > 1 { PURPLE } else { SLATE };
                }
            }
        }
    }

    // Flags
    for (mut t, mut bg, mut v) in &mut flag {
        let (s, c) = if race.yellow == 2 {
            ("BANDEIRA AMARELA DUPLA  ·  diminua, sem ultrapassar".to_string(), AMBER)
        } else if race.yellow == 1 {
            ("BANDEIRA AMARELA  ·  sem ultrapassar".to_string(), AMBER)
        } else if let Some(b) = &race.blue {
            (format!("BANDEIRA AZUL  ·  deixe {b} passar"), BLUE)
        } else {
            (String::new(), AMBER)
        };
        *v = if s.is_empty() || !hud_on { Visibility::Hidden } else { Visibility::Inherited };
        if t.0 != s {
            t.0 = s;
        }
        bg.0 = c;
    }
    for (m, mut t, mut c, mut v) in &mut msgs {
        match race.messages.get(m.0) {
            Some((s, col, left)) if hud_on => {
                if t.0 != *s {
                    t.0 = s.clone();
                }
                c.0 = col.with_alpha(left.clamp(0.0, 1.0));
                *v = Visibility::Inherited;
            }
            _ => *v = Visibility::Hidden,
        }
    }

    // The classification: rebuilt as it fills in
    let want = if race.results.is_empty() { 0 } else { race.results.len() * 2 + race.final_results as usize };
    for (e, mut v, kids) in &mut results {
        *v = if want > 0 { Visibility::Inherited } else { Visibility::Hidden };
        if *shown == want {
            continue;
        }
        *shown = want;
        if let Some(kids) = kids {
            for k in kids.iter() {
                commands.entity(k).despawn();
            }
        }
        if want == 0 {
            continue;
        }
        let winner = race.results.first().and_then(|r| r.time);
        let fastest = race.results.iter().filter_map(|r| r.best_ms).fold(f64::INFINITY, f64::min);
        let mine = race.results.iter().find(|r| r.me).map(|r| r.pos).unwrap_or(0);
        commands.entity(e).with_children(|c| {
            c.spawn((Node { flex_direction: FlexDirection::Column, width: Val::Px(560.0), padding: UiRect::all(Val::Px(24.0)), row_gap: Val::Px(4.0), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(20.0)), ..default() }, glass())).with_children(|p| {
                p.spawn((Text::new(if race.final_results { "RESULTADO FINAL" } else { "RESULTADO PARCIAL" }), font(11.0, FontWeight::BOLD), TextColor(SLATE)));
                let headline = match mine {
                    1 => "Vitória!".to_string(),
                    2 | 3 => format!("Pódio: {mine}º lugar"),
                    0 => "Corrida encerrada".to_string(),
                    p => format!("{p}º lugar"),
                };
                p.spawn((Text::new(headline), font(38.0, FontWeight::BOLD), TextColor(if mine == 1 { VOLT } else { CHALK }), Node { margin: UiRect::bottom(Val::Px(10.0)), ..default() }));
                for r in &race.results {
                    p.spawn((Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, height: Val::Px(26.0), padding: UiRect::horizontal(Val::Px(8.0)), column_gap: Val::Px(10.0), border_radius: BorderRadius::all(Val::Px(6.0)), ..default() }, BackgroundColor(if r.me { VOLT.with_alpha(0.16) } else { Color::NONE }))).with_children(|row| {
                        row.spawn((Text::new(format!("{}", r.pos)), font(14.0, FontWeight::BOLD), TextColor(SLATE), Node { width: Val::Px(24.0), ..default() }));
                        row.spawn((Node { width: Val::Px(4.0), height: Val::Px(16.0), border_radius: BorderRadius::all(Val::Px(2.0)), ..default() }, BackgroundColor(r.color)));
                        let name = if r.me { "VOCÊ".to_string() } else if r.name.is_empty() || r.name == r.code { r.code.clone() } else { r.name.clone() };
                        row.spawn((Text::new(name), font(15.0, FontWeight::BOLD), TextColor(if r.me { VOLT } else { CHALK }), Node { width: Val::Px(150.0), ..default() }));
                        let t = match (r.time, winner, r.laps_down) {
                            (_, _, d) if d > 0 => format!("+{d} volta{}", if d > 1 { "s" } else { "" }),
                            (Some(t), Some(w), _) if r.pos > 1 => format!("+{:.3}", t - w),
                            (Some(t), _, _) => time_text(t),
                            _ => "correndo".into(),
                        };
                        row.spawn((Text::new(t), font(14.0, FontWeight::SEMIBOLD), TextColor(CHALK), Node { width: Val::Px(120.0), ..default() }));
                        let best = r.best_ms.map(|b| time_text(b / 1000.0)).unwrap_or_else(|| "-".into());
                        let purple = r.best_ms.is_some_and(|b| b <= fastest);
                        row.spawn((Text::new(best), font(13.0, FontWeight::MEDIUM), TextColor(if purple { PURPLE } else { SLATE })));
                    });
                }
                p.spawn((Text::new("Esc  pausa: reiniciar a corrida ou voltar ao menu"), font(12.0, FontWeight::MEDIUM), TextColor(SLATE), Node { margin: UiRect::top(Val::Px(12.0)), ..default() }));
            });
        });
    }
}

/// The rivals on the circuit map: a dot each in its team colour, beside your own
#[derive(Component)]
struct MapDot(usize);

fn map_dots(
    mut commands: Commands,
    race: Res<Race>,
    circuit: Res<Circuit>,
    settings: Res<Settings>,
    me: Query<&ChildOf, With<crate::hud::MapCar>>,
    mut dots: Query<(&MapDot, &mut Node, &mut BackgroundColor, &ChildOf)>,
    car: Res<CarState>,
) {
    let Ok(parent) = me.single() else { return };
    let have = dots.iter().filter(|(_, _, _, p)| p.parent() == parent.parent()).count();
    if have < race.cars.len() {
        for i in have..race.cars.len() {
            commands.entity(parent.parent()).with_children(|c| {
                c.spawn((MapDot(i), Node { position_type: PositionType::Absolute, width: Val::Px(7.0), height: Val::Px(7.0), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(CHALK)));
            });
        }
        return;
    }
    let _ = car;
    let s = settings.hud_scale;
    for (d, mut n, mut bg, p) in &mut dots {
        if p.parent() != parent.parent() {
            continue;
        }
        let Some((_, colour, pos, _)) = race.cars.get(d.0) else {
            n.display = Display::None;
            continue;
        };
        let q = crate::hud::map_point(&circuit, *pos);
        n.display = Display::Flex;
        n.left = Val::Px((q.x - 3.5) * s);
        n.top = Val::Px((q.y - 3.5) * s);
        n.width = Val::Px(7.0 * s);
        n.height = Val::Px(7.0 * s);
        bg.0 = *colour;
    }
}

/// Unused colour kept for the tower's empty state
#[allow(dead_code)]
const EMPTY: Color = TITANIUM;
