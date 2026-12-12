//! Game modes: Time Attack (your best laps by car and circuit, sector by sector, with a live gap to your record) and
//! Career (a ladder of timed events, each with bronze, silver and gold times; a medal opens the next). Race and
//! Championship are announced in the menu for later.
//!
//! A lap counts when it is clean: the car must not leave the track (all four wheels past the edge) during it.
//! Records and career medals live in `records.json` in the user data folder.

use crate::lc_track::Circuit;
use crate::{Drive, Settings};
use bevy::prelude::*;
use serde_json::{json, Map, Value};
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Mode {
    #[default]
    TimeAttack,
    Career(usize),
}

pub struct Event {
    pub name: &'static str,
    pub blurb: &'static str,
    pub car: &'static str,
    pub track: &'static str,
    /// Gold, silver, bronze, seconds
    pub targets: [f64; 3],
}

/// The career ladder: one car class after another, on each circuit
pub const EVENTS: [Event; 6] = [
    Event { name: "Primeira volta", blurb: "Um GT3 no oval misto do Motordrome: aprenda os pontos de frenagem.", car: "gt3-296", track: "rise", targets: [72.0, 75.0, 79.0] },
    Event { name: "Concreto da Flórida", blurb: "As placas de concreto de Sebring castigam o GT3. Tração na saída da Sunset.", car: "gt3-296", track: "sebring", targets: [128.0, 132.0, 138.0] },
    Event { name: "Hypercar", blurb: "Híbrido, 700 cv e muito downforce. O Motordrome fica pequeno.", car: "lmh-499", track: "rise", targets: [66.0, 69.0, 73.0] },
    Event { name: "Doze Horas", blurb: "Uma volta de classificação em Sebring como nas 12 Horas.", car: "lmh-499", track: "sebring", targets: [116.0, 120.0, 126.0] },
    Event { name: "Monoposto", blurb: "O F1 no Motordrome: freadas curtíssimas, curvas de alta no limite.", car: "lc26", track: "rise", targets: [58.0, 61.0, 65.0] },
    Event { name: "Rei de Sebring", blurb: "O desafio final: o F1 na pista mais ondulada do calendário.", car: "lc26", track: "sebring", targets: [104.0, 108.0, 114.0] },
];

pub const MEDALS: [&str; 3] = ["Ouro", "Prata", "Bronze"];
pub const MEDAL_COLOURS: [Color; 3] = [Color::srgb(0.85, 0.65, 0.13), Color::srgb(0.62, 0.64, 0.68), Color::srgb(0.72, 0.45, 0.24)];

/// 0 gold, 1 silver, 2 bronze
pub fn medal(event: usize, t: Option<f64>) -> Option<usize> {
    let t = t?;
    EVENTS[event].targets.iter().position(|g| t <= *g)
}

pub fn unlocked(records: &Records, event: usize) -> bool {
    event == 0 || medal(event - 1, records.career(event - 1)).is_some()
}

fn records_path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_default();
    PathBuf::from(home).join("Library/Application Support/Monzaire/records.json")
}

/// Best laps by car and circuit, and the career's best times
#[derive(Resource, Clone, Default)]
pub struct Records(Value);

impl Records {
    pub fn load() -> Self {
        let v = std::fs::read_to_string(records_path()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_else(|| json!({}));
        Self(v)
    }
    fn save(&self) {
        let _ = std::fs::create_dir_all(records_path().parent().unwrap());
        let _ = std::fs::write(records_path(), serde_json::to_string_pretty(&self.0).unwrap_or_default());
    }
    fn obj(&mut self, key: &str) -> &mut Map<String, Value> {
        if !self.0.is_object() {
            self.0 = json!({});
        }
        let root = self.0.as_object_mut().unwrap();
        root.entry(key).or_insert_with(|| json!({})).as_object_mut().unwrap()
    }
    pub fn best(&self, car: &str, track: &str) -> Option<Lap> {
        let v = &self.0["laps"][format!("{car}@{track}")];
        Some(Lap {
            time: v["time"].as_f64()?,
            sectors: v["sectors"].as_array().map(|a| a.iter().filter_map(|x| x.as_f64()).collect()).unwrap_or_default(),
            trace: v["trace"].as_array().map(|a| a.iter().filter_map(|x| x.as_f64()).collect()).unwrap_or_default(),
        })
    }
    fn set_best(&mut self, car: &str, track: &str, lap: &Lap) {
        self.obj("laps").insert(format!("{car}@{track}"), json!({ "time": lap.time, "sectors": lap.sectors, "trace": lap.trace }));
        self.save();
    }
    pub fn career(&self, event: usize) -> Option<f64> {
        self.0["career"][event.to_string()].as_f64()
    }
    fn set_career(&mut self, event: usize, t: f64) {
        self.obj("career").insert(event.to_string(), json!(t));
        self.save();
    }
}

#[derive(Clone, Default)]
pub struct Lap {
    pub time: f64,
    pub sectors: Vec<f64>,
    /// The lap time at each of `TRACE` steps round the lap: the live gap reads it
    pub trace: Vec<f64>,
}

const TRACE: usize = 200;

/// The lap in progress
#[derive(Resource, Default)]
pub struct Timing {
    pub mode: Mode,
    car: String,
    track: String,
    /// Where each sector ends, as a share of the lap
    splits: Vec<f32>,
    running: bool,
    start: f64,
    clean: bool,
    sector: usize,
    sector_start: f64,
    sectors: Vec<f64>,
    trace: Vec<f64>,
    last_p: f32,
    /// The record and the best of each sector this session
    best: Option<Lap>,
    best_sectors: Vec<Option<f64>>,
    pub last: Option<(f64, bool)>,
    /// (text, colour, seconds left)
    banner: Option<(String, Color, f32)>,
    gap: Option<f64>,
}

impl Timing {
    pub fn new(mode: Mode, car: &str, track: &str, records: &Records) -> Self {
        let lengths = crate::menu::track_info(track).sectors.clone();
        let total: f32 = lengths.iter().sum();
        let splits = if lengths.len() >= 2 && total > 0.0 {
            let mut acc = 0.0;
            lengths.iter().map(|l| {
                acc += l;
                acc / total
            }).collect()
        } else {
            vec![1.0 / 3.0, 2.0 / 3.0, 1.0]
        };
        let n = splits.len();
        Self { mode, car: car.into(), track: track.into(), splits, best: records.best(car, track), best_sectors: vec![None; n], clean: true, ..default() }
    }
    fn lap_name(&self) -> String {
        match self.mode {
            Mode::TimeAttack => "TIME ATTACK".into(),
            Mode::Career(k) => format!("CARREIRA  ·  {}", EVENTS[k].name.to_uppercase()),
        }
    }
}

/// Follow the lap: sectors, the live gap, track limits; at the line, the result
pub fn track_lap(drive: Res<Drive>, circuit: Res<Circuit>, mut timing: ResMut<Timing>, mut records: ResMut<Records>, time: Res<Time>) {
    let f = &drive.frame;
    let now = drive.elapsed;
    let p = f.progress;
    if let Some(b) = timing.banner.as_mut() {
        b.2 -= time.delta_secs();
        if b.2 <= 0.0 {
            timing.banner = None;
        }
    }
    if p < 0.0 {
        return;
    }
    let last = timing.last_p;
    timing.last_p = p;
    // A jump that is not the line (back to the grid, back on track): the lap is lost
    if timing.running && (p - last).abs() > 0.05 && !(last > 0.9 && p < 0.1) {
        timing.running = false;
        timing.banner = Some(("Volta cancelada".into(), Color::srgb(0.95, 0.75, 0.2), 2.5));
        return;
    }
    // Track limits: the car's centre more than a car's half width past the edge
    let at = circuit.locate(Vec3::from(f.position));
    let half = circuit.samples[at.index].w * 0.5;
    if timing.running && timing.clean && at.lateral.abs() > half + 1.1 {
        timing.clean = false;
        timing.banner = Some(("Limite de pista: volta inválida".into(), Color::srgb(1.0, 0.3, 0.25), 2.5));
    }
    let crossed = last > 0.9 && p < 0.1;
    if timing.running {
        let t = now - timing.start;
        // The trace for the gap
        let k = ((p * TRACE as f32) as usize).min(TRACE - 1);
        while timing.trace.len() <= k {
            timing.trace.push(t);
        }
        timing.gap = timing.best.as_ref().and_then(|b| b.trace.get(k)).map(|b| t - b);
        // Sectors
        let s = timing.sector;
        if s + 1 < timing.splits.len() && p >= timing.splits[s] && !crossed {
            let st = now - timing.sector_start;
            timing.sectors.push(st);
            timing.sector += 1;
            timing.sector_start = now;
            sector_banner(&mut timing, s, st);
        }
    }
    if crossed {
        if timing.running {
            let lap_time = now - timing.start;
            let st = now - timing.sector_start;
            let s = timing.sector;
            timing.sectors.push(st);
            sector_banner(&mut timing, s, st);
            let clean = timing.clean;
            timing.last = Some((lap_time, clean));
            let mut trace = std::mem::take(&mut timing.trace);
            trace.resize(TRACE, lap_time);
            let lap = Lap { time: lap_time, sectors: timing.sectors.clone(), trace };
            let (car, track) = (timing.car.clone(), timing.track.clone());
            if clean {
                let record = timing.best.as_ref().is_none_or(|b| lap_time < b.time);
                if record {
                    records.set_best(&car, &track, &lap);
                    timing.best = Some(lap);
                }
                let mut text = format!("{}{}", crate::fmt_time(Some(lap_time)), if record { "   Novo recorde!" } else { "" });
                let mut colour = if record { Color::srgb(0.7, 0.35, 1.0) } else { Color::WHITE };
                if let Mode::Career(e) = timing.mode {
                    let before = records.career(e);
                    if before.is_none_or(|b| lap_time < b) {
                        records.set_career(e, lap_time);
                    }
                    match medal(e, Some(lap_time)) {
                        Some(m) => {
                            text = format!("{}   {}!", crate::fmt_time(Some(lap_time)), MEDALS[m]);
                            colour = MEDAL_COLOURS[m];
                        }
                        None => text = format!("{}   Bronze em {}", crate::fmt_time(Some(lap_time)), crate::fmt_time(Some(EVENTS[e].targets[2]))),
                    }
                }
                timing.banner = Some((text, colour, 5.0));
            } else {
                timing.banner = Some((format!("{}   inválida", crate::fmt_time(Some(lap_time))), Color::srgb(1.0, 0.3, 0.25), 4.0));
            }
        }
        timing.running = true;
        timing.start = now;
        timing.sector_start = now;
        timing.sector = 0;
        timing.sectors.clear();
        timing.trace.clear();
        timing.clean = true;
        timing.gap = None;
    }
}

fn sector_banner(timing: &mut Timing, s: usize, t: f64) {
    let clean = timing.clean;
    if clean && timing.best_sectors.get(s).is_some_and(|b| b.is_none_or(|b| t < b)) {
        timing.best_sectors[s] = Some(t);
    }
}

#[derive(Component)]
pub struct TimingHud;

#[derive(Component)]
pub enum Field {
    Mode,
    Lap,
    Gap,
    Best,
    Target,
    Sector(usize),
    SectorBox(usize),
    Banner,
}

pub fn spawn_hud(commands: &mut Commands) {
    let ink = Color::WHITE;
    commands
        .spawn((
            TimingHud,
            Node { position_type: PositionType::Absolute, top: Val::Px(24.0), right: Val::Px(24.0), width: Val::Px(250.0), flex_direction: FlexDirection::Column, row_gap: Val::Px(4.0), padding: UiRect::new(Val::Px(14.0), Val::Px(14.0), Val::Px(10.0), Val::Px(12.0)), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(16.0)), ..default() },
            crate::hud::glass(0.62),
        ))
        .with_children(|p| {
            let t = |s: &str, size: f32, c: Color| (Text::new(s), crate::menu::font(size, FontWeight::SEMIBOLD), TextColor(c));
            p.spawn((Field::Mode, t("", 11.0, Color::srgba(1.0, 1.0, 1.0, 0.55))));
            p.spawn(Node { flex_direction: FlexDirection::Row, justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Baseline, ..default() }).with_children(|r| {
                r.spawn((Field::Lap, t("", 28.0, ink)));
                r.spawn((Field::Gap, t("", 16.0, ink)));
            });
            p.spawn(Node { flex_direction: FlexDirection::Row, column_gap: Val::Px(6.0), margin: UiRect::vertical(Val::Px(4.0)), ..default() }).with_children(|r| {
                for k in 0..3 {
                    r.spawn((Field::SectorBox(k), Node { flex_grow: 1.0, flex_direction: FlexDirection::Column, padding: UiRect::axes(Val::Px(7.0), Val::Px(4.0)), border_radius: BorderRadius::all(Val::Px(8.0)), ..default() }, BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.07)))).with_children(|b| {
                        b.spawn(t(&format!("S{}", k + 1), 9.0, Color::srgba(1.0, 1.0, 1.0, 0.5)));
                        b.spawn((Field::Sector(k), t("--.---", 13.0, ink)));
                    });
                }
            });
            p.spawn((Field::Best, t("", 11.0, Color::srgba(1.0, 1.0, 1.0, 0.85))));
            p.spawn((Field::Target, t("", 10.0, Color::srgba(1.0, 1.0, 1.0, 0.6))));
        });
    commands.spawn((
        TimingHud,
        Node { position_type: PositionType::Absolute, top: Val::Percent(22.0), width: Val::Percent(100.0), justify_content: JustifyContent::Center, ..default() },
    )).with_children(|c| {
        c.spawn((Field::Banner, Text::new(""), crate::menu::font(44.0, FontWeight::BOLD), TextColor(Color::WHITE), TextShadow::default()));
    });
}

fn secs(t: f64) -> String {
    format!("{:.3}", t)
}

pub fn update_hud(drive: Res<Drive>, timing: Res<Timing>, records: Res<Records>, settings: Res<Settings>, mut q: Query<(&Field, Option<&mut Text>, Option<&mut TextColor>, Option<&mut BackgroundColor>)>, mut vis: Query<&mut Visibility, With<TimingHud>>) {
    for mut v in &mut vis {
        *v = if settings.hud { Visibility::Inherited } else { Visibility::Hidden };
    }
    let lap_now = timing.running.then(|| drive.elapsed - timing.start);
    for (field, text, colour, bg) in &mut q {
        match field {
            Field::SectorBox(k) => {
                if let Some(mut bg) = bg {
                    let done = timing.running && *k < timing.sectors.len();
                    let shown = if done { timing.sectors.get(*k).copied() } else if !timing.running { None } else { None };
                    let rec = timing.best.as_ref().and_then(|b| b.sectors.get(*k).copied());
                    bg.0 = match (shown, rec) {
                        (Some(t), Some(r)) if t < r => Color::srgba(0.72, 0.64, 1.0, 0.85),
                        (Some(t), _) if timing.best_sectors.get(*k).copied().flatten().is_some_and(|b| t <= b) => crate::hud::MINT.with_alpha(0.85),
                        (Some(_), _) => Color::srgba(1.0, 0.8, 0.35, 0.8),
                        _ if timing.running && *k == timing.sector => Color::srgba(1.0, 1.0, 1.0, 0.2),
                        _ => Color::srgba(1.0, 1.0, 1.0, 0.07),
                    };
                }
                continue;
            }
            _ => {}
        }
        let (Some(mut text), Some(mut colour)) = (text, colour) else { continue };
        match field {
            Field::Mode => text.0 = timing.lap_name(),
            Field::Lap => {
                text.0 = crate::fmt_time(lap_now);
                colour.0 = if timing.running && !timing.clean { Color::srgb(1.0, 0.4, 0.35) } else { Color::WHITE };
            }
            Field::Gap => match timing.gap.filter(|_| timing.running) {
                Some(g) => {
                    text.0 = format!("{}{:.2}", if g >= 0.0 { "+" } else { "−" }, g.abs());
                    colour.0 = if g < 0.0 { Color::srgb(0.3, 0.92, 0.6) } else { Color::srgb(1.0, 0.4, 0.35) };
                }
                None => text.0 = String::new(),
            },
            Field::Sector(k) => {
                text.0 = match timing.sectors.get(*k).filter(|_| timing.running) {
                    Some(t) => secs(*t),
                    None if timing.running && *k == timing.sector => secs(drive.elapsed - timing.sector_start),
                    None => "--.---".into(),
                };
            }
            Field::Best => {
                let best = timing.best.as_ref().map(|b| b.time);
                let last = timing.last.map(|(t, ok)| format!("{}{}", crate::fmt_time(Some(t)), if ok { "" } else { " ✕" })).unwrap_or_else(|| "-:--.---".into());
                text.0 = format!("Recorde {}    Última {}", crate::fmt_time(best), last);
            }
            Field::Target => {
                text.0 = match timing.mode {
                    Mode::Career(e) => {
                        let ev = &EVENTS[e];
                        let mine = records.career(e);
                        let m = medal(e, mine).map(|m| format!("   ·   sua medalha: {}", MEDALS[m])).unwrap_or_default();
                        format!("Ouro {}  Prata {}  Bronze {}{}", crate::fmt_time(Some(ev.targets[0])), crate::fmt_time(Some(ev.targets[1])), crate::fmt_time(Some(ev.targets[2])), m)
                    }
                    Mode::TimeAttack => "Voltas limpas contam para o recorde".into(),
                };
            }
            Field::Banner => match &timing.banner {
                Some((s, c, left)) => {
                    text.0 = s.clone();
                    colour.0 = c.with_alpha((*left / 0.4).clamp(0.0, 1.0));
                }
                None => text.0 = String::new(),
            },
            Field::SectorBox(_) => {}
        }
    }
}

/// Text spawned before the system font was read gets it as soon as it is there
pub fn late_font(mut done: Local<bool>, mut fonts: Query<&mut TextFont>) {
    if *done {
        return;
    }
    let Some(h) = crate::menu::ui_font() else { return };
    for mut f in &mut fonts {
        if matches!(&f.font, FontSource::Handle(x) if *x == Handle::default()) {
            f.font = FontSource::Handle(h.clone());
        }
    }
    *done = true;
}
