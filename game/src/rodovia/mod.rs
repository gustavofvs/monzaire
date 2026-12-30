//! Costura: the highway mode. Flat out down a multi-lane highway, threading ("costurando") through ordinary traffic.
//!
//! - The traffic is kinematic and cheap: each car rides its lane at its own pace (an IDM car-follower: it brakes for
//!   the car ahead, the player included), now and then signals and changes lane when the gap is there, and is spawned
//!   ahead of and behind the player and dropped once out of reach. Only a crash turns a car into a free body, which
//!   slides, spins and stops with its hazards on.
//! - A crash is a real knock: the physics gets it as a car-to-car contact (`LcProcess::bump`), so the car loses speed
//!   and gets pushed.
//! - The score: points for speed, a "raspão" for every car passed close by (closer pays more, a truck or an oncoming
//!   car more still), raspões in a row build a combo and its multiplier, and the points of a combo are only banked
//!   when it ends cleanly: a crash loses them. A spool of thread ("linha") runs down with time and fills with each
//!   raspão; the run ends when it is empty. Records live in `costura.json` in the user data folder.
//!
//! The lanes come from the circuit's own data: `metadata.lanes` in its track_data.json or a `lanes.json` beside it
//! (`{ "laneWidth": 3.6, "lanes": [{ "offset": -5.4, "dir": 1 }, ...] }`, offset in metres + right of the centre line
//! looking along increasing s, dir +1 along s). A circuit with neither gets lanes laid across its width.
//! `tools/make_highway.mjs` writes a procedural highway with lanes (no model: `mundo.rs` draws it).

pub mod hud;
pub mod mundo;

use crate::lc_track::Circuit;
use crate::menu::{AppState, Settings};
use crate::modes::Mode;
use crate::{CarState, Drive};
use bevy::prelude::*;
use serde_json::{json, Value};
use std::path::PathBuf;

pub struct RodoviaPlugin;

impl Plugin for RodoviaPlugin {
    fn build(&self, app: &mut App) {
        let on = || in_state(AppState::Driving).and_then(resource_exists::<Costura>);
        app.add_systems(OnEnter(AppState::Driving), (start, mundo::spawn).chain().after(crate::setup))
            .add_systems(Update, hold_after_end.after(crate::read_input).before(crate::step_physics).run_if(on()))
            .add_systems(Update, (simulate, spawn_cars, draw_cars, hud::update, finish, shots).chain().after(crate::sync_car).run_if(on()))
            .add_systems(Update, (mundo::night, mundo::headlights).after(crate::apply_settings).run_if(in_state(AppState::Driving)));
    }
}

/// Whether this session runs the Costura mode (`MONZAIRE_COSTURA=1` forces it, for the screenshot runs)
pub fn active(menu: &crate::menu::Menu) -> bool {
    menu.mode == Mode::Costura || std::env::var("MONZAIRE_COSTURA").is_ok()
}

// ---------------------------------------------------------------------------------------------------------------
// Lanes

#[derive(Clone, Copy, Debug)]
pub struct Lane {
    /// Metres right of the centre line (looking along increasing s)
    pub offset: f32,
    /// +1 along increasing s, −1 against it
    pub dir: f32,
    /// 0: the fastest lane of its direction
    pub rank: usize,
    /// Lanes of its direction
    pub of: usize,
}

/// The circuit's lanes: its own data, else laid across the road
pub fn lanes_for(track_dir: Option<&std::path::Path>, c: &Circuit) -> (Vec<Lane>, f32) {
    let read = |v: &Value| -> Option<(Vec<(f32, f32)>, f32)> {
        let w = v["laneWidth"].as_f64().unwrap_or(3.6) as f32;
        let l: Vec<(f32, f32)> = v["lanes"].as_array()?.iter().filter_map(|x| Some((x["offset"].as_f64()? as f32, if x["dir"].as_f64().unwrap_or(1.0) < 0.0 { -1.0 } else { 1.0 }))).collect();
        (!l.is_empty()).then_some((l, w))
    };
    let mut found = None;
    if let Some(dir) = track_dir {
        if let Some(v) = std::fs::read_to_string(dir.join("lanes.json")).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) {
            found = read(&v);
        }
        if found.is_none() {
            if let Some(v) = std::fs::read_to_string(dir.join("track_data.json")).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) {
                found = read(&v["metadata"]["lanes"]);
            }
        }
    }
    let (raw, width) = found.unwrap_or_else(|| {
        // The narrowest width round the lap, in 3.6 m lanes
        let w = c.samples.iter().map(|s| s.w).fold(f32::INFINITY, f32::min).max(7.0);
        let n = ((w / 3.6).floor() as usize).clamp(2, 6);
        let lw = w / n as f32;
        ((0..n).map(|k| (-w * 0.5 + lw * (k as f32 + 0.5), 1.0)).collect(), lw)
    });
    let mut lanes: Vec<Lane> = raw.iter().map(|&(offset, dir)| Lane { offset, dir, rank: 0, of: 0 }).collect();
    // Driving on the right: the fast lane is the leftmost of each direction
    for d in [1.0f32, -1.0] {
        let mut idx: Vec<usize> = (0..lanes.len()).filter(|&i| lanes[i].dir == d).collect();
        idx.sort_by(|&a, &b| (lanes[a].offset * d).partial_cmp(&(lanes[b].offset * d)).unwrap());
        let n = idx.len();
        for (r, i) in idx.into_iter().enumerate() {
            lanes[i].rank = r;
            lanes[i].of = n;
        }
    }
    (lanes, width)
}

// ---------------------------------------------------------------------------------------------------------------
// The traffic

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Sedan,
    Hatch,
    Van,
    Truck,
}

impl Kind {
    /// Width, height, length (m)
    pub fn dims(self) -> Vec3 {
        match self {
            Kind::Sedan => Vec3::new(1.82, 1.45, 4.65),
            Kind::Hatch => Vec3::new(1.74, 1.5, 3.95),
            Kind::Van => Vec3::new(2.0, 2.35, 5.3),
            Kind::Truck => Vec3::new(2.5, 3.6, 9.2),
        }
    }
    fn mass(self) -> f32 {
        match self {
            Kind::Sedan => 1400.0,
            Kind::Hatch => 1150.0,
            Kind::Van => 2600.0,
            Kind::Truck => 9000.0,
        }
    }
    /// Cruising speed (km/h) in the slowest lane
    fn cruise(self) -> f32 {
        match self {
            Kind::Sedan => 92.0,
            Kind::Hatch => 88.0,
            Kind::Van => 84.0,
            Kind::Truck => 72.0,
        }
    }
    fn accel(self) -> f32 {
        match self {
            Kind::Truck => 0.9,
            Kind::Van => 1.5,
            _ => 2.2,
        }
    }
}

/// A crashed car: a free body until it stops
#[derive(Clone, Copy)]
struct Knock {
    vel: Vec2,
    yaw_rate: f32,
}

pub struct Car {
    pub kind: Kind,
    pub colour: usize,
    pub lane: usize,
    from_lane: usize,
    /// Lane change progress 0..1 (1: settled in `lane`)
    change: f32,
    change_time: f32,
    /// Seconds of blinking left before the move, and which way (−1 left, +1 right as the car sees it)
    pub signal: f32,
    pub signal_side: f32,
    think: f32,
    pub s: f32,
    pub lat: f32,
    pub v: f32,
    want: f32,
    accel: f32,
    pub braking: bool,
    /// Whether it ignores the player when it changes lane
    careless: bool,
    knock: Option<Knock>,
    // World pose (the drawing and the contact use it)
    pub pos: Vec3,
    pub yaw: f32,
    /// The raspão watch: which side of the player along its heading it was, and the closest it came
    side: f32,
    closest: f32,
    touched: bool,
    cool: f32,
    pub entity: Option<Entity>,
}

impl Car {
    pub fn hazards(&self) -> bool {
        self.knock.is_some()
    }
    fn fwd(&self) -> Vec2 {
        Vec2::new(self.yaw.sin(), self.yaw.cos())
    }
    fn velocity(&self) -> Vec2 {
        match self.knock {
            Some(k) => k.vel,
            None => self.fwd() * self.v,
        }
    }
}

/// A small deterministic random source (no new dependency)
pub struct Rng(u64);

impl Rng {
    pub fn f(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
    fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
}

/// What happened, for the HUD's pop-ups
#[derive(Clone)]
pub enum Pop {
    Raspao { points: i64, close: bool, oncoming: bool },
    Crash,
    Scrape,
    CleanKm(i64),
    ComboBanked(i64),
}

/// The run's score
#[derive(Default, Clone)]
pub struct Score {
    pub banked: f64,
    /// The points of the combo under way (lost on a crash)
    pub chain: f64,
    pub combo: u32,
    pub best_combo: u32,
    /// Seconds left before the combo ends and banks
    pub combo_t: f32,
    pub raspoes: u32,
    pub crashes: u32,
    pub distance: f32,
    pub clean: f32,
    pub best_clean: f32,
    pub top_kmh: f32,
    pub time: f32,
    next_km: f32,
}

impl Score {
    pub fn mult(&self) -> f32 {
        (1.0 + 0.25 * self.combo as f32).min(5.0)
    }
    pub fn total(&self) -> i64 {
        (self.banked + self.chain) as i64
    }
}

/// A best run on one circuit
#[derive(Clone, Copy, Default)]
pub struct Best {
    pub score: i64,
    pub combo: u32,
    pub clean_m: f32,
}

#[derive(Resource)]
pub struct Costura {
    pub lanes: Vec<Lane>,
    pub lane_width: f32,
    pub cars: Vec<Car>,
    pub rng: Rng,
    /// Cars per km per lane
    pub density: f32,
    pub night: bool,
    pub track: String,
    pub score: Score,
    /// The spool of thread, 0..1: the run ends when it runs out
    pub linha: f32,
    pub ended: bool,
    pub new_record: bool,
    pub best: Best,
    pub pops: Vec<(Pop, f32)>,
    /// The player's half extents (width, length) and mass
    half: Vec2,
    mass: f32,
    last_pos: Option<Vec3>,
    vel: Vec2,
    pub player_s: f32,
    pub player_lat: f32,
    filled: bool,
    pub shake: f32,
    /// Seconds since the run (re)started
    pub t: f32,
}

pub const DENSITY: [(&str, f32); 4] = [("Leve", 2.2), ("Normal", 4.0), ("Intenso", 6.5), ("Caótico", 9.5)];

pub fn density_name(k: i32) -> &'static str {
    DENSITY[k.clamp(0, 3) as usize].0
}

fn records_path() -> PathBuf {
    crate::paths::costura_records_path()
}

pub fn load_best(track: &str) -> Best {
    let v: Value = std::fs::read_to_string(records_path()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    let r = &v[track];
    Best { score: r["score"].as_i64().unwrap_or(0), combo: r["combo"].as_u64().unwrap_or(0) as u32, clean_m: r["cleanM"].as_f64().unwrap_or(0.0) as f32 }
}

fn save_best(track: &str, b: &Best) {
    let p = records_path();
    let mut v: Value = std::fs::read_to_string(&p).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_else(|| json!({}));
    if !v.is_object() {
        v = json!({});
    }
    v[track] = json!({ "score": b.score, "combo": b.combo, "cleanM": b.clean_m });
    let _ = std::fs::create_dir_all(p.parent().unwrap());
    let _ = std::fs::write(p, serde_json::to_string_pretty(&v).unwrap_or_default());
}

fn start(mut commands: Commands, menu: Res<crate::menu::Menu>, settings: Res<Settings>, circuit: Res<Circuit>, model: Option<Res<crate::car_model::CarModel>>) {
    if !active(&menu) {
        return;
    }
    let dir = crate::track_model::dir_for(&settings.track);
    let (lanes, lane_width) = lanes_for(dir.as_deref(), &circuit);
    // The player's car: an open-wheeler is longer and wider than a road car
    let half = match settings.car.as_str() {
        "lc26" => Vec2::new(1.0, 2.8),
        _ => match &model {
            Some(_) => Vec2::new(0.98, 2.35),
            None => Vec2::new(0.98, 2.4),
        },
    };
    let env_i = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<i32>().ok());
    let density = env_i("MONZAIRE_COSTURA_DENSITY").unwrap_or(settings.traffic_density);
    let night = env_i("MONZAIRE_COSTURA_NIGHT").map(|v| v != 0).unwrap_or(settings.night);
    let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(7) | 1;
    commands.insert_resource(Costura {
        lanes,
        lane_width,
        cars: Vec::new(),
        rng: Rng(if std::env::var("MONZAIRE_COSTURA_SHOTS").is_ok() { 0x9e37_79b9_7f4a_7c15 } else { seed }),
        density: DENSITY[density.clamp(0, 3) as usize].1,
        night,
        track: settings.track.clone(),
        score: Score::default(),
        linha: 1.0,
        ended: false,
        new_record: false,
        best: load_best(&settings.track),
        pops: Vec::new(),
        half,
        mass: if settings.car == "lc26" { 800.0 } else { 1250.0 },
        last_pos: None,
        vel: Vec2::ZERO,
        player_s: 0.0,
        player_lat: 0.0,
        filled: false,
        shake: 0.0,
        t: 0.0,
    });
    hud::spawn(&mut commands);
}

impl Costura {
    /// Back to the start of a run (the restart, the grid)
    fn restart(&mut self, commands: &mut Commands) {
        for c in self.cars.drain(..) {
            if let Some(e) = c.entity {
                commands.entity(e).despawn();
            }
        }
        self.score = Score::default();
        self.linha = 1.0;
        self.ended = false;
        self.new_record = false;
        self.best = load_best(&self.track);
        self.pops.clear();
        self.filled = false;
        self.last_pos = None;
        self.t = 0.0;
    }

    fn pop(&mut self, p: Pop) {
        self.pops.push((p, 0.0));
        if self.pops.len() > 5 {
            self.pops.remove(0);
        }
    }

    fn new_car(&mut self, lane: usize, s: f32, circuit: &Circuit) -> Car {
        let l = self.lanes[lane];
        let r = self.rng.f();
        // Trucks keep to the two slowest lanes
        let slow_lane = l.rank + 2 >= l.of;
        let kind = if slow_lane && r < 0.22 {
            Kind::Truck
        } else if r < 0.36 {
            Kind::Van
        } else if r < 0.66 {
            Kind::Hatch
        } else {
            Kind::Sedan
        };
        let lane_bonus = 1.0 + 0.13 * (l.of - 1 - l.rank) as f32;
        let want = kind.cruise() * lane_bonus * self.rng.range(0.9, 1.1) / 3.6;
        let mut c = Car {
            kind,
            colour: (self.rng.f() * 8.0) as usize % 8,
            lane,
            from_lane: lane,
            change: 1.0,
            change_time: 3.0,
            signal: 0.0,
            signal_side: 0.0,
            think: self.rng.range(1.0, 6.0),
            s,
            lat: l.offset,
            v: want * self.rng.range(0.85, 1.0),
            want,
            accel: 0.0,
            braking: false,
            careless: self.rng.f() < 0.15,
            knock: None,
            pos: Vec3::ZERO,
            yaw: 0.0,
            side: 0.0,
            closest: f32::INFINITY,
            touched: false,
            cool: 0.0,
            entity: None,
        };
        place(&mut c, &self.lanes, circuit);
        c
    }
}

/// The track position at `s`, `lat` right of the centre: the point and the forward direction (interpolated)
pub fn track_pose(c: &Circuit, s: f32, lat: f32) -> (Vec3, Vec3) {
    let s = s.rem_euclid(c.length);
    let i = c.index_at(s);
    let n = c.samples.len();
    let j = (i + 1) % n;
    let s0 = c.samples[i].s;
    let s1 = if j == 0 { c.length } else { c.samples[j].s };
    let a = ((s - s0) / (s1 - s0).max(1e-3)).clamp(0.0, 1.0);
    let p = c.point(i, lat).lerp(c.point(j, lat), a);
    let f = c.forward(i).lerp(c.forward(j), a).normalize_or(Vec3::Z);
    (p, f)
}

/// Signed distance from `a` to `b` along the lap (shortest way round)
fn wrap(d: f32, len: f32) -> f32 {
    (d + len * 0.5).rem_euclid(len) - len * 0.5
}

/// A car on its lane: where it is and which way it points
fn place(car: &mut Car, lanes: &[Lane], c: &Circuit) {
    if car.knock.is_some() {
        return;
    }
    let dir = lanes[car.lane].dir;
    let (p, f) = track_pose(c, car.s, car.lat);
    // Leaning into a lane change: the heading turns by the lateral speed over the forward speed
    let lat_rate = if car.change < 1.0 {
        let a = lanes[car.from_lane].offset;
        let b = lanes[car.lane].offset;
        let k = car.change;
        (b - a) * 6.0 * k * (1.0 - k) / car.change_time
    } else {
        0.0
    };
    let base = (f.x * dir).atan2(f.z * dir);
    // + lat is to the right of the track's forward; for a car going against it the same move is to its left
    car.yaw = base - (lat_rate * dir / car.v.max(3.0)).atan();
    car.pos = p;
}

fn smooth(k: f32) -> f32 {
    k * k * (3.0 - 2.0 * k)
}

/// The rectangles' overlap (2D SAT): the push-out direction (from `b` to `a`) and the depth
fn overlap(pa: Vec2, ya: f32, ha: Vec2, pb: Vec2, yb: f32, hb: Vec2) -> Option<(Vec2, f32)> {
    let axes = |y: f32| [Vec2::new(y.cos(), -y.sin()), Vec2::new(y.sin(), y.cos())];
    let (aa, ab) = (axes(ya), axes(yb));
    let d = pa - pb;
    let mut best = (Vec2::ZERO, f32::INFINITY);
    for ax in aa.iter().chain(ab.iter()) {
        let ra = ha.x * aa[0].dot(*ax).abs() + ha.y * aa[1].dot(*ax).abs();
        let rb = hb.x * ab[0].dot(*ax).abs() + hb.y * ab[1].dot(*ax).abs();
        let dist = d.dot(*ax);
        let o = ra + rb - dist.abs();
        if o <= 0.0 {
            return None;
        }
        if o < best.1 {
            best = (if dist >= 0.0 { *ax } else { -*ax }, o);
        }
    }
    Some(best)
}

/// The run: the player on the track, the traffic's driving, the contact, the raspões and the score
#[allow(clippy::too_many_arguments)]
fn simulate(mut commands: Commands, time: Res<Time>, paused: Res<crate::menu::Paused>, loading: Res<crate::loading::Loading>, car: Res<CarState>, circuit: Res<Circuit>, mut drive: ResMut<Drive>, mut co: ResMut<Costura>, mut rivals: ResMut<crate::hud::Rivals>) {
    if paused.0 || loading.on {
        return;
    }
    let dt = time.delta_secs().min(0.05);
    let co = &mut *co;
    co.t += dt;
    for p in &mut co.pops {
        p.1 += dt;
    }
    co.pops.retain(|p| p.1 < 1.8);
    co.shake = (co.shake - dt * 2.5).max(0.0);

    // The player
    let pos = car.position;
    if let Some(last) = co.last_pos {
        let jump = (pos - last).length();
        if jump > 40.0 {
            // Back on the grid (the restart): a new run
            co.restart(&mut commands);
        } else if dt > 0.0 {
            let v = Vec2::new(pos.x - last.x, pos.z - last.z) / dt;
            co.vel = co.vel.lerp(v, (dt * 12.0).min(1.0));
        }
    }
    co.last_pos = Some(pos);
    let at = circuit.locate(pos);
    co.player_s = at.s;
    co.player_lat = at.lateral;
    let pf3 = car.rotation * Vec3::Z;
    let pyaw = pf3.x.atan2(pf3.z);
    let pfwd = Vec2::new(pyaw.sin(), pyaw.cos());
    let pright = Vec2::new(pfwd.y, -pfwd.x);
    let pxz = Vec2::new(pos.x, pos.z);
    let kmh = car.speed_ms * 3.6;
    let len = circuit.length;
    // Which way along the lap the player drives
    let tf = circuit.forward(at.index);
    let pdir = if Vec2::new(tf.x, tf.z).dot(pfwd) >= 0.0 { 1.0 } else { -1.0 };

    // The traffic's driving: each car follows the one ahead in its lane (the player too)
    let n = co.cars.len();
    let lanes = co.lanes.clone();
    let lw = co.lane_width;
    // Lane, position along its direction, speed, length, whether it counts (cars, then the player)
    let mut slots: Vec<(usize, Option<usize>, f32, f32, f32, f32)> = Vec::with_capacity(n * 2 + 2);
    for c in &co.cars {
        let near_lane = |lat: f32| {
            (0..lanes.len()).min_by(|&a, &b| (lanes[a].offset - lat).abs().partial_cmp(&(lanes[b].offset - lat).abs()).unwrap()).unwrap_or(0)
        };
        let l = if c.knock.is_some() { near_lane(lane_lat(&circuit, c)) } else { c.lane };
        let v = if c.knock.is_some() { c.velocity().length() * 0.2 } else { c.v };
        slots.push((l, None, c.s, v, c.kind.dims().z, c.lat));
        if c.change < 1.0 && c.from_lane != c.lane {
            slots.push((c.from_lane, None, c.s, v, c.kind.dims().z, c.lat));
        }
    }
    for (li, l) in lanes.iter().enumerate() {
        if (at.lateral - l.offset).abs() < lw * 0.5 + co.half.x {
            slots.push((li, Some(usize::MAX), at.s, (co.vel.dot(Vec2::new(tf.x, tf.z)) * l.dir).max(0.0), co.half.y * 2.0, at.lateral));
        }
    }
    let gap_ahead = |lane: usize, s: f32, me_len: f32, skip_s: f32| -> (f32, f32) {
        let d = lanes[lane].dir;
        let mut best = (f32::INFINITY, 0.0f32);
        for &(l, _, os, ov, olen, _) in &slots {
            if l != lane || (os - skip_s).abs() < 1e-4 {
                continue;
            }
            let ahead = wrap((os - s) * d, len);
            if ahead > 0.0 && ahead < 250.0 {
                let gap = ahead - (me_len + olen) * 0.5;
                if gap < best.0 {
                    best = (gap, ov);
                }
            }
        }
        best
    };
    // Room in a lane round `s` for a car of speed v: nothing alongside or just behind coming faster
    let room = |lane: usize, s: f32, v: f32, me_len: f32, careless: bool, skip_s: f32| -> bool {
        let d = lanes[lane].dir;
        for &(l, who, os, ov, olen, _) in &slots {
            if l != lane || (os - skip_s).abs() < 1e-4 {
                continue;
            }
            if careless && who.is_some() {
                continue;
            }
            let rel = wrap((os - s) * d, len);
            let need_behind = 8.0 + (ov - v).max(0.0) * 3.0;
            if rel > -(need_behind + (me_len + olen) * 0.5) && rel < 14.0 + (me_len + olen) * 0.5 {
                return false;
            }
        }
        true
    };

    let mut events: Vec<Pop> = Vec::new();
    for idx in 0..n {
        let c = &mut co.cars[idx];
        c.cool = (c.cool - dt).max(0.0);
        if let Some(k) = &mut c.knock {
            // A free body: slides to a stop, spinning down
            let p = Vec2::new(c.pos.x, c.pos.z) + k.vel * dt;
            k.vel *= (-1.6 * dt).exp();
            if k.vel.length() < 1.0 {
                k.vel *= (-4.0 * dt).exp();
            }
            c.yaw += k.yaw_rate * dt;
            k.yaw_rate *= (-2.0 * dt).exp();
            let a = circuit.locate(Vec3::new(p.x, c.pos.y, p.y));
            c.s = a.s;
            // Kept on the deck
            let lim = lanes.iter().map(|l| l.offset.abs()).fold(0.0, f32::max) + lw * 0.5;
            let lat = a.lateral.clamp(-lim, lim);
            c.lat = lat;
            let (gp, _) = track_pose(&circuit, a.s, lat);
            c.pos = gp;
            c.braking = true;
            continue;
        }
        let d = lanes[c.lane].dir;
        let dims = c.kind.dims();
        // IDM: free road towards its speed, braking to keep its time gap
        let (gap, lead_v) = gap_ahead(c.lane, c.s, dims.z, c.s);
        let (gap2, lead_v2) = if c.change < 1.0 { gap_ahead(c.from_lane, c.s, dims.z, c.s) } else { (f32::INFINITY, 0.0) };
        let (gap, lead_v) = if gap2 < gap { (gap2, lead_v2) } else { (gap, lead_v) };
        let a_max = c.kind.accel();
        let b = 3.0;
        let s0 = 4.0;
        let t_gap = 1.3;
        let free = 1.0 - (c.v / c.want.max(1.0)).powi(4);
        let inter = if gap.is_finite() {
            let ss = s0 + c.v * t_gap + c.v * (c.v - lead_v) / (2.0 * (a_max * b).sqrt());
            (ss.max(s0) / gap.max(0.5)).powi(2)
        } else {
            0.0
        };
        let acc = (a_max * (free - inter)).clamp(-9.0, a_max);
        c.accel = acc;
        c.v = (c.v + acc * dt).max(0.0);
        c.braking = acc < -1.2 || c.v < 2.0;
        c.s = (c.s + c.v * d * dt).rem_euclid(len);

        // Lane changes: think now and then, signal, look again, move over
        if c.change < 1.0 {
            c.change = (c.change + dt / c.change_time).min(1.0);
            // The player cut into the lane beside it: back where it came from
            let target = c.lane;
            let pl = at.lateral;
            let close_long = wrap((at.s - c.s) * d, len).abs() < (dims.z * 0.5 + co.half.y + 3.0);
            if close_long && c.change < 0.6 && !c.careless && (pl - lanes[target].offset).abs() < lw * 0.6 {
                std::mem::swap(&mut c.lane, &mut c.from_lane);
                c.change = 1.0 - c.change;
            }
            let k = smooth(c.change);
            c.lat = lanes[c.from_lane].offset + (lanes[c.lane].offset - lanes[c.from_lane].offset) * k;
        } else if c.signal > 0.0 {
            c.signal -= dt;
            if c.signal <= 0.0 {
                let l = &lanes[c.lane];
                let want_rank = l.rank as i32 + if c.signal_side * l.dir < 0.0 { -1 } else { 1 };
                let target = (0..lanes.len()).find(|&i| lanes[i].dir == l.dir && lanes[i].rank as i32 == want_rank);
                match target {
                    Some(t) if room(t, c.s, c.v, dims.z, c.careless, c.s) => {
                        c.from_lane = c.lane;
                        c.lane = t;
                        c.change = 0.0;
                        c.change_time = if c.kind == Kind::Truck { 4.5 } else { co.rng.range(2.4, 3.6) };
                    }
                    _ => {}
                }
                c.signal = 0.0;
            }
        } else {
            c.think -= dt;
            if c.think <= 0.0 {
                c.think = co.rng.range(2.0, 6.0);
                let l = lanes[c.lane];
                let faster = (0..lanes.len()).find(|&i| lanes[i].dir == l.dir && lanes[i].rank + 1 == l.rank);
                let slower = (0..lanes.len()).find(|&i| lanes[i].dir == l.dir && lanes[i].rank == l.rank + 1);
                let blocked = gap < 60.0 && lead_v < c.want - 2.5;
                let roll = co.rng.f();
                let pick = if blocked && faster.is_some() && c.kind != Kind::Truck {
                    faster
                } else if !blocked && slower.is_some() && (roll < 0.25 || c.kind == Kind::Truck) {
                    slower
                } else if roll > 0.96 {
                    if co.rng.f() < 0.5 { faster } else { slower }
                } else {
                    None
                };
                if let Some(t) = pick {
                    // Signal first: which way the car sees it (+ right)
                    let side = (lanes[t].offset - l.offset).signum() * l.dir;
                    c.signal = co.rng.range(1.1, 2.0);
                    c.signal_side = side;
                }
            }
        }
        place(c, &lanes, &circuit);
    }

    // The contact with the player and the raspões
    if !co.ended {
        let (mp, hp) = (co.mass, co.half);
        let ip = mp * (hp.x * hp.x + hp.y * hp.y) * 4.0 / 12.0;
        let mut knock_player = (Vec2::ZERO, Vec2::ZERO, 0.0f32);
        for c in co.cars.iter_mut() {
            let cxz = Vec2::new(c.pos.x, c.pos.z);
            let dvec = cxz - pxz;
            if dvec.length_squared() > 30.0 * 30.0 || (c.pos.y - pos.y).abs() > 4.0 {
                c.side = 0.0;
                c.closest = f32::INFINITY;
                continue;
            }
            let dims = c.kind.dims();
            let hc = Vec2::new(dims.x * 0.5, dims.z * 0.5);
            if let Some((normal, depth)) = overlap(pxz, pyaw, hp, cxz, c.yaw, hc) {
                // normal: from the traffic car to the player
                let rel = co.vel - c.velocity();
                let vn = rel.dot(normal);
                let mc = c.kind.mass();
                let mut j = 0.0;
                if vn < 0.0 {
                    j = -(1.25) * vn / (1.0 / mp + 1.0 / mc);
                }
                let share = mc / (mp + mc);
                let push = normal * (depth * share + 0.02);
                let dv_p = normal * (j / mp);
                // Where they touch, for the spin
                let contact = (pxz + cxz) * 0.5;
                let rp = contact - pxz;
                let jv = normal * j;
                let spin_p = (rp.y * jv.x - rp.x * jv.y) / ip * 0.5;
                knock_player.0 += push;
                knock_player.1 += dv_p;
                knock_player.2 += spin_p;
                // The traffic car takes the other half
                let ic = mc * (hc.x * hc.x + hc.y * hc.y) * 4.0 / 12.0;
                let rc = contact - cxz;
                let spin_c = (rc.y * -jv.x - rc.x * -jv.y) / ic;
                let vel = c.velocity() - normal * (j / mc);
                let hard = -vn > 2.5;
                if hard || c.knock.is_some() {
                    let yr = c.knock.map_or(0.0, |k| k.yaw_rate);
                    c.knock = Some(Knock { vel, yaw_rate: yr + spin_c + if hard { co.rng.range(-0.6, 0.6) } else { 0.0 } });
                } else {
                    // A scrape: it gets nudged over and lifts off
                    c.lat -= push.dot(Vec2::new(circuit.right(at.index).x, circuit.right(at.index).z)) * 0.5;
                    c.v *= 0.97;
                }
                c.touched = true;
                if c.cool <= 0.0 {
                    c.cool = 0.8;
                    if hard {
                        events.push(Pop::Crash);
                    } else if -vn > 0.6 {
                        events.push(Pop::Scrape);
                    }
                }
                continue;
            }
            if c.knock.is_some() {
                continue;
            }
            // The raspão: the car goes from ahead of the player to behind, close by, untouched
            let along = dvec.dot(pfwd);
            let side_gap = dvec.dot(pright).abs() - hp.x - hc.x * (c.yaw - pyaw).cos().abs() - hc.y * (c.yaw - pyaw).sin().abs();
            let reach = hp.y + hc.y + 1.5;
            if along.abs() < reach {
                c.closest = c.closest.min(side_gap);
            }
            let side = along.signum();
            let rel_speed = (co.vel - c.velocity()).dot(pfwd);
            if c.side > 0.0 && side < 0.0 && !c.touched && c.closest < 1.25 && c.closest > -0.05 && rel_speed > 6.0 {
                let close = c.closest < 0.45;
                let oncoming = c.velocity().dot(pfwd) < 0.0;
                let kind_k = match c.kind {
                    Kind::Truck => 1.5,
                    Kind::Van => 1.2,
                    _ => 1.0,
                };
                let speed_k = (1.0 + (kmh - 150.0) / 200.0).clamp(0.8, 2.2);
                let base = 60.0 + 190.0 * (1.0 - c.closest.max(0.0) / 1.25);
                let pts = (base * kind_k * speed_k * if oncoming { 2.0 } else { 1.0 }) as i64;
                events.push(Pop::Raspao { points: pts, close, oncoming });
            }
            if side != 0.0 {
                if side > 0.0 && c.side <= 0.0 {
                    // Ahead again (it overtook, or a new approach): a fresh watch
                    c.closest = f32::INFINITY;
                    c.touched = false;
                }
                c.side = side;
            }
        }
        if knock_player.0 != Vec2::ZERO || knock_player.1 != Vec2::ZERO {
            let (p, v, w) = knock_player;
            drive.sim.bump(p.x, p.y, v.x, v.y, w.clamp(-1.5, 1.5));
        }
    }

    // The score
    if !co.ended {
        let s = &mut co.score;
        let moved = co.vel.length() * dt;
        s.time += dt;
        s.distance += moved;
        s.clean += moved;
        s.best_clean = s.best_clean.max(s.clean);
        s.top_kmh = s.top_kmh.max(kmh);
        let mult = s.mult();
        if kmh > 110.0 {
            s.banked += ((kmh - 110.0) / 10.0 * dt * mult) as f64;
        }
        if s.clean >= s.next_km + 1000.0 {
            s.next_km += 1000.0;
            let b = (250.0 * mult) as i64;
            s.banked += b as f64;
            events.push(Pop::CleanKm(b));
        }
        if s.combo > 0 {
            s.combo_t -= dt;
            if s.combo_t <= 0.0 {
                let chain = s.chain;
                s.banked += chain;
                s.chain = 0.0;
                s.combo = 0;
                if chain > 0.0 {
                    events.push(Pop::ComboBanked(chain as i64));
                }
            }
        }
        // The thread: slow costs it, a raspão gives it back; a grace at the start
        let drain = if co.t < 8.0 && kmh < 80.0 { 0.0 } else { 1.0 / 95.0 + if kmh < 100.0 { 1.0 / 40.0 } else { 0.0 } };
        co.linha = (co.linha - drain * dt).max(0.0);
        for e in &events {
            let s = &mut co.score;
            match e {
                Pop::Raspao { points, .. } => {
                    s.raspoes += 1;
                    s.combo += 1;
                    s.best_combo = s.best_combo.max(s.combo);
                    s.combo_t = 4.5;
                    s.chain += *points as f64 * s.mult() as f64;
                    co.linha = (co.linha + 0.075).min(1.0);
                }
                Pop::Crash => {
                    s.crashes += 1;
                    s.chain = 0.0;
                    s.combo = 0;
                    s.combo_t = 0.0;
                    s.clean = 0.0;
                    s.next_km = 0.0;
                    co.linha = (co.linha - 0.3).max(0.0);
                    co.shake = 1.0;
                }
                Pop::Scrape => {
                    s.chain *= 0.5;
                    co.linha = (co.linha - 0.04).max(0.0);
                    co.shake = co.shake.max(0.4);
                }
                _ => {}
            }
        }
        for e in events {
            let e = match e {
                Pop::Raspao { points, close, oncoming } => Pop::Raspao { points: (points as f32 * co.score.mult()) as i64, close, oncoming },
                e => e,
            };
            co.pop(e);
        }
        if co.linha <= 0.0 {
            end_run(co);
        }
    }

    // The radar shows the traffic close by
    rivals.0 = co.cars.iter().filter(|c| c.pos.distance_squared(pos) < 60.0 * 60.0).map(|c| (c.pos, Quat::from_rotation_y(c.yaw))).collect();
    let _ = pdir;
}

/// A crashed car's distance off the centre line
fn lane_lat(_c: &Circuit, car: &Car) -> f32 {
    car.lat
}

fn end_run(co: &mut Costura) {
    if co.ended {
        return;
    }
    co.ended = true;
    // The combo under way banks at the end
    co.score.banked += co.score.chain;
    co.score.chain = 0.0;
    let score = co.score.total();
    let mut best = co.best;
    co.new_record = score > best.score;
    best.score = best.score.max(score);
    best.combo = best.combo.max(co.score.best_combo);
    best.clean_m = best.clean_m.max(co.score.best_clean);
    save_best(&co.track, &best);
}

    /// Traffic in and out round the player: each lane kept at its density from 400 m behind to 1 km ahead
    fn spawn_cars(mut commands: Commands, mut co: ResMut<Costura>, circuit: Res<Circuit>, assets: Option<Res<mundo::TrafficAssets>>) {
        let Some(assets) = assets else { return };
    let co = &mut *co;
    let len = circuit.length;
    let ps = co.player_s;
    let (behind, ahead) = (400.0f32.min(len * 0.25), 1000.0f32.min(len * 0.45));
    // Out of reach: gone
    let mut k = 0;
    while k < co.cars.len() {
        let c = &co.cars[k];
        let rel = wrap(c.s - ps, len);
        if rel < -behind - 60.0 || rel > ahead + 80.0 {
            if let Some(e) = c.entity {
                commands.entity(e).despawn();
            }
            co.cars.swap_remove(k);
        } else {
            k += 1;
        }
    }
    let per_lane = co.density * (behind + ahead) / 1000.0;
    let mut budget = if co.filled { 3 } else { 400 };
    for lane in 0..co.lanes.len() {
        let have = co.cars.iter().filter(|c| c.lane == lane).count();
        let want = per_lane.round() as usize;
        for _ in have..want {
            if budget == 0 {
                break;
            }
            let dir = co.lanes[lane].dir;
            // At the start the whole stretch; later out of sight: far ahead, or behind for a lane that comes up on
            // the player (the oncoming lanes always from ahead)
            let rel = if !co.filled {
                let r = co.rng.range(-behind, ahead);
                if r.abs() < 70.0 { continue } else { r }
            } else if dir > 0.0 && co.rng.f() < 0.25 && co.vel.length() < 28.0 {
                co.rng.range(-behind - 40.0, -behind + 20.0)
            } else {
                co.rng.range(ahead - 250.0, ahead + 40.0)
            };
            let s = (ps + rel).rem_euclid(len);
            // Room on the lane
            let clear = co.cars.iter().all(|c| c.lane != lane || wrap(c.s - s, len).abs() > 22.0);
            if !clear {
                continue;
            }
            let mut car = co.new_car(lane, s, &circuit);
            car.entity = Some(mundo::spawn_car(&mut commands, &assets, &car));
            co.cars.push(car);
            budget -= 1;
        }
    }
    co.filled = true;
}

/// Each car's drawing at its pose, its brake lights and blinkers
fn draw_cars(time: Res<Time>, co: Res<Costura>, mut q: Query<&mut Transform, With<mundo::TrafficCar>>, mut lamps: Query<(&mundo::Lamp, &ChildOf, &mut Visibility)>, mut map: Local<std::collections::HashMap<Entity, usize>>) {
    let blink = (time.elapsed_secs() * 2.6).fract() < 0.5;
    map.clear();
    for (idx, c) in co.cars.iter().enumerate() {
        let Some(e) = c.entity else { continue };
        map.insert(e, idx);
        if let Ok(mut t) = q.get_mut(e) {
            t.translation = c.pos;
            t.rotation = Quat::from_rotation_y(c.yaw);
        }
    }
    for (lamp, parent, mut vis) in &mut lamps {
        let Some(&idx) = map.get(&parent.parent()) else { continue };
        let c = &co.cars[idx];
        let on = match lamp {
            mundo::Lamp::Brake => c.braking,
            mundo::Lamp::Left => blink && ((c.signal > 0.0 && c.signal_side < 0.0) || c.hazards() || (c.change < 1.0 && c.signal_side < 0.0)),
            mundo::Lamp::Right => blink && ((c.signal > 0.0 && c.signal_side > 0.0) || c.hazards() || (c.change < 1.0 && c.signal_side > 0.0)),
            mundo::Lamp::Head => co.night,
        };
        let want = if on { Visibility::Inherited } else { Visibility::Hidden };
        if *vis != want {
            *vis = want;
        }
    }
}

/// The run ended: the car rolls to a stop, Enter (or ✕) starts again
fn hold_after_end(co: Option<Res<Costura>>, mut drive: ResMut<Drive>) {
    if co.is_some_and(|c| c.ended) {
        drive.controls.throttle = 0.0;
        drive.controls.brake = 0.5;
    }
}

fn finish(mut commands: Commands, keys: Res<ButtonInput<KeyCode>>, pads: Query<&Gamepad>, mut co: ResMut<Costura>, mut cmd: ResMut<crate::SessionCommand>) {
    if !co.ended || co.t < 0.5 {
        return;
    }
    let again = keys.just_pressed(KeyCode::Enter) || pads.iter().any(|p| p.just_pressed(GamepadButton::South));
    if again {
        co.restart(&mut commands);
        *cmd = crate::SessionCommand::Restart;
    }
}

/// `MONZAIRE_COSTURA_SHOTS=<folder>`: on the autopilot, a picture of the traffic, a raspão set up beside the car, a
/// crash into a car put in its way and the result screen, then quit
fn shots(mut commands: Commands, mut co: ResMut<Costura>, circuit: Res<Circuit>, car: Res<CarState>, mut drive: ResMut<Drive>, assets: Option<Res<mundo::TrafficAssets>>, mut step: Local<(u32, f32, f32)>, mut exit: MessageWriter<AppExit>, mut cam: ResMut<crate::CameraMode>) {
    let Some(assets) = assets else { return };
    let Ok(dir) = std::env::var("MONZAIRE_COSTURA_SHOTS") else { return };
    let dir = PathBuf::from(dir);
    let tag = if co.night { "noite" } else { "dia" };
    let shot = |commands: &mut Commands, name: &str| {
        let _ = std::fs::create_dir_all(&dir);
        println!("costura shot {name}");
        commands.spawn(bevy::render::view::screenshot::Screenshot::primary_window()).observe(bevy::render::view::screenshot::save_to_disk(dir.join(format!("{name}-{tag}.png"))));
    };
    let (phase, t, mark) = &mut *step;
    *t = co.t;
    let put = |co: &mut Costura, commands: &mut Commands, ahead: f32, side: f32, v: f32| {
        // A car `ahead` m up the road at `side` m from the player's line, at speed v
        let s = (co.player_s + ahead).rem_euclid(circuit.length);
        let lane = (0..co.lanes.len()).filter(|&i| co.lanes[i].dir > 0.0).min_by(|&a, &b| (co.lanes[a].offset - co.player_lat - side).abs().partial_cmp(&(co.lanes[b].offset - co.player_lat - side).abs()).unwrap()).unwrap_or(0);
        // Clear the stretch first
        co.cars.retain(|c| {
            let keep = wrap(c.s - s, circuit.length).abs() > 60.0 || c.lanes_dir_negative(&co.lanes);
            if !keep {
                if let Some(e) = c.entity {
                    commands.entity(e).despawn();
                }
            }
            keep
        });
        let mut c = co.new_car(lane, s, &circuit);
        c.kind = Kind::Van;
        c.lat = co.player_lat + side;
        c.v = v;
        c.want = v;
        c.think = 99.0;
        c.careless = true;
        place(&mut c, &co.lanes, &circuit);
        c.entity = Some(mundo::spawn_car(commands, &assets, &c));
        co.cars.push(c);
    };
    match *phase {
        0 => {
            if !drive.autopilot {
                drive.sim.set_autopilot(true);
                drive.autopilot = true;
            }
            *cam = crate::CameraMode::Chase;
            if co.t > 14.0 && car.speed_ms > 35.0 {
                shot(&mut commands, "transito");
                *phase = 1;
            }
        }
        1 => {
            if co.t > 15.0 {
                put(&mut co, &mut commands, 90.0, 2.85, 15.0);
                *mark = co.score.raspoes as f32;
                *phase = 2;
            }
        }
        2 => {
            if co.score.raspoes as f32 > *mark && co.pops.iter().any(|p| p.1 > 0.12 && matches!(p.0, Pop::Raspao { .. })) {
                shot(&mut commands, "raspao");
                *phase = 3;
                *mark = co.t;
            } else if co.t > 30.0 {
                println!("costura shots: no raspão");
                *phase = 3;
                *mark = co.t;
            }
        }
        3 => {
            if co.t > *mark + 2.0 {
                put(&mut co, &mut commands, 70.0, 0.0, 12.0);
                *mark = co.score.crashes as f32;
                *phase = 4;
            }
        }
        4 => {
            if co.score.crashes as f32 > *mark && co.pops.iter().any(|p| p.1 > 0.2 && matches!(p.0, Pop::Crash)) {
                shot(&mut commands, "batida");
                *phase = 5;
                *mark = co.t;
            } else if co.t > 60.0 {
                println!("costura shots: no crash");
                *phase = 5;
                *mark = co.t;
            }
        }
        5 => {
            if co.t > *mark + 1.5 {
                end_run(&mut co);
                *phase = 6;
                *mark = co.t;
            }
        }
        6 => {
            if co.t > *mark + 1.2 {
                shot(&mut commands, "resultado");
                *phase = 7;
                *mark = co.t;
            }
        }
        _ => {
            if co.t > *mark + 1.0 {
                exit.write(AppExit::Success);
            }
        }
    }
}

impl Car {
    fn lanes_dir_negative(&self, lanes: &[Lane]) -> bool {
        lanes[self.lane].dir < 0.0
    }
}
