//! The menus: the title screen (drive, car, circuit, settings, quit), the car and circuit pickers with what each car
//! is and how it behaves, the settings in tabs (driving aids, the DualSense, audio and video, camera and HUD), and the
//! pause menu in a session. Mouse, keyboard (arrows, Enter, Esc) and controller (D-pad or stick, ✕ to choose, ○ back,
//! ← → to change a value, L1/R1 to change tab) all work. Settings are saved to your user data folder.

use bevy::prelude::*;
use serde_json::{json, Value};
use std::path::PathBuf;

#[derive(States, Default, Debug, Clone, PartialEq, Eq, Hash)]
pub enum AppState {
    #[default]
    Menu,
    Driving,
}

/// A session is paused (its pause menu open)
#[derive(Resource, Default)]
pub struct Paused(pub bool);

// ---------------------------------------------------------------------------------------------------------------------
// Settings
// ---------------------------------------------------------------------------------------------------------------------

#[derive(Resource, Clone, PartialEq)]
pub struct Settings {
    pub car: String,
    pub track: String,
    // Driving
    pub auto_gearbox: bool,
    pub tc_level: i32,
    pub abs_level: i32,
    /// 0: the car's own bias
    pub brake_bias: f32,
    pub steering_assist: bool,
    pub diff_entry: i32,
    pub diff_exit: i32,
    // DualSense
    pub adaptive_triggers: bool,
    pub trigger_strength: f32,
    pub rumble_strength: f32,
    pub haptic_strength: f32,
    pub engine_haptics: f32,
    pub rev_leds: bool,
    pub lightbar: String,
    // Audio and video
    pub volume: f32,
    // Graphics: a preset (0 low .. 3 ultra, 4 custom) and what it sets
    pub quality: i32,
    /// 0 off, 1 low, 2 medium, 3 high, 4 ultra
    pub shadow_q: i32,
    /// 0 off, 1 FXAA, 2 MSAA 4×
    pub aa: i32,
    pub bloom: bool,
    pub motion_blur: bool,
    pub reflections: bool,
    pub fog: bool,
    pub speed_fx: bool,
    // Camera and HUD
    pub camera: String,
    pub fov_offset: f32,
    pub hud: bool,
    pub help: bool,
    pub kmh: bool,
    // HUD: what it shows and how it looks
    /// 0 off, 1 tilted 3D, 2 flat from above
    pub hud_map: i32,
    pub hud_radar: bool,
    pub hud_tyres: bool,
    pub hud_gmeter: bool,
    pub hud_pedals: bool,
    /// Panels glide in, the gear pops, the radar sweeps; off for a still HUD
    pub hud_motion: bool,
    pub hud_scale: f32,
    /// Index into `hud::ACCENTS`
    pub hud_accent: i32,
    /// The panels' glass, 0.2 (clear) .. 1 (solid)
    pub hud_opacity: f32,
    /// A race: AI rivals, laps, their skill (0..100), where you start ('back', 'middle', 'front', 'random')
    pub race_opponents: i32,
    pub race_laps: i32,
    pub race_skill: i32,
    pub race_grid: String,
    /// The HUD's look: "neon" or "classic"
    pub hud_style: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            car: "lc26".into(),
            track: "sebring".into(),
            auto_gearbox: true,
            tc_level: -1,
            abs_level: -1,
            brake_bias: 0.0,
            steering_assist: true,
            diff_entry: -1,
            diff_exit: -1,
            adaptive_triggers: true,
            trigger_strength: 1.0,
            rumble_strength: 1.3,
            haptic_strength: 1.35,
            engine_haptics: 0.45,
            rev_leds: true,
            lightbar: "revs".into(),
            volume: 0.9,
            quality: 1,
            shadow_q: 2,
            aa: 1,
            bloom: true,
            motion_blur: true,
            reflections: true,
            fog: true,
            speed_fx: true,
            camera: "chase".into(),
            fov_offset: 0.0,
            hud: true,
            help: true,
            kmh: true,
            hud_map: 1,
            hud_radar: true,
            hud_tyres: true,
            hud_gmeter: true,
            hud_pedals: true,
            hud_motion: true,
            hud_scale: 1.0,
            hud_accent: 0,
            hud_opacity: 0.6,
            race_opponents: 9,
            race_laps: 3,
            race_skill: 80,
            race_grid: "back".into(),
            hud_style: "f1".into(),
        }
    }
}

fn settings_path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_default();
    PathBuf::from(home).join("Library/Application Support/Monzaire/settings.json")
}

impl Settings {
    pub fn load() -> Self {
        let mut s = Self::default();
        if let Some(v) = std::fs::read_to_string(settings_path()).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) {
            s.apply_json(&v);
            // A named preset is read again from its definition, so a lighter Ultra reaches saved settings too
            if (0..=3).contains(&s.quality) {
                let q = s.quality;
                s.set_quality(q);
            }
        }
        // The environment still picks, for scripts and the screenshot run
        if let Ok(c) = std::env::var("MONZAIRE_CAR") {
            s.car = c;
        }
        if let Ok(t) = std::env::var("MONZAIRE_TRACK") {
            s.track = t;
        }
        if let Some(q) = std::env::var("MONZAIRE_QUALITY").ok().and_then(|q| q.parse().ok()) {
            s.set_quality(q);
        }
        // A car no longer in the garage (the GT3 296 was taken out): back to the club prototype
        if !cars().iter().any(|c| c.id == s.car) {
            s.car = "sr3-xxr".into();
        }
        s
    }

    pub fn save(&self) {
        let _ = std::fs::create_dir_all(settings_path().parent().unwrap());
        let _ = std::fs::write(settings_path(), serde_json::to_string_pretty(&self.to_json()).unwrap_or_default());
    }

    fn to_json(&self) -> Value {
        json!({
            "car": self.car, "track": self.track, "autoGearbox": self.auto_gearbox, "tcLevel": self.tc_level,
            "absLevel": self.abs_level, "brakeBias": self.brake_bias, "steeringAssist": self.steering_assist,
            "diffEntry": self.diff_entry, "diffExit": self.diff_exit,
            "adaptiveTriggers": self.adaptive_triggers, "triggerStrength": self.trigger_strength,
            "rumbleStrength": self.rumble_strength, "hapticStrength": self.haptic_strength,
            "engineHaptics": self.engine_haptics, "revLeds": self.rev_leds, "lightbar": self.lightbar,
            "volume": self.volume, "quality": self.quality, "shadowQ": self.shadow_q, "aa": self.aa, "bloom": self.bloom,
            "motionBlur": self.motion_blur, "reflections": self.reflections, "fog": self.fog, "speedFx": self.speed_fx,
            "camera": self.camera, "fovOffset": self.fov_offset, "hud": self.hud, "help": self.help, "kmh": self.kmh,
            "hudMap": self.hud_map, "hudRadar": self.hud_radar, "hudTyres": self.hud_tyres, "hudGmeter": self.hud_gmeter,
            "hudPedals": self.hud_pedals, "hudMotion": self.hud_motion, "hudScale": self.hud_scale, "hudAccent": self.hud_accent, "hudOpacity": self.hud_opacity,
            "raceOpponents": self.race_opponents, "raceLaps": self.race_laps, "raceSkill": self.race_skill, "raceGrid": self.race_grid, "hudPanel": self.hud_style,
        })
    }

    fn apply_json(&mut self, v: &Value) {
        let s = |k: &str, d: &mut String| {
            if let Some(x) = v[k].as_str() {
                *d = x.into();
            }
        };
        let b = |k: &str, d: &mut bool| {
            if let Some(x) = v[k].as_bool() {
                *d = x;
            }
        };
        let f = |k: &str, d: &mut f32| {
            if let Some(x) = v[k].as_f64() {
                *d = x as f32;
            }
        };
        let i = |k: &str, d: &mut i32| {
            if let Some(x) = v[k].as_i64() {
                *d = x as i32;
            }
        };
        s("car", &mut self.car);
        s("track", &mut self.track);
        b("autoGearbox", &mut self.auto_gearbox);
        i("tcLevel", &mut self.tc_level);
        i("absLevel", &mut self.abs_level);
        f("brakeBias", &mut self.brake_bias);
        b("steeringAssist", &mut self.steering_assist);
        i("diffEntry", &mut self.diff_entry);
        i("diffExit", &mut self.diff_exit);
        b("adaptiveTriggers", &mut self.adaptive_triggers);
        f("triggerStrength", &mut self.trigger_strength);
        f("rumbleStrength", &mut self.rumble_strength);
        f("hapticStrength", &mut self.haptic_strength);
        f("engineHaptics", &mut self.engine_haptics);
        b("revLeds", &mut self.rev_leds);
        s("lightbar", &mut self.lightbar);
        f("volume", &mut self.volume);
        i("quality", &mut self.quality);
        i("shadowQ", &mut self.shadow_q);
        i("aa", &mut self.aa);
        b("bloom", &mut self.bloom);
        b("motionBlur", &mut self.motion_blur);
        b("reflections", &mut self.reflections);
        b("fog", &mut self.fog);
        b("speedFx", &mut self.speed_fx);
        if v["shadows"].as_bool() == Some(false) && v["shadowQ"].is_null() {
            self.shadow_q = 0;
        }
        s("camera", &mut self.camera);
        f("fovOffset", &mut self.fov_offset);
        b("hud", &mut self.hud);
        b("help", &mut self.help);
        b("kmh", &mut self.kmh);
        i("hudMap", &mut self.hud_map);
        b("hudRadar", &mut self.hud_radar);
        b("hudTyres", &mut self.hud_tyres);
        b("hudGmeter", &mut self.hud_gmeter);
        b("hudPedals", &mut self.hud_pedals);
        b("hudMotion", &mut self.hud_motion);
        f("hudScale", &mut self.hud_scale);
        i("hudAccent", &mut self.hud_accent);
        f("hudOpacity", &mut self.hud_opacity);
        i("raceOpponents", &mut self.race_opponents);
        i("raceLaps", &mut self.race_laps);
        i("raceSkill", &mut self.race_skill);
        s("raceGrid", &mut self.race_grid);
        s("hudPanel", &mut self.hud_style);
    }

    /// A graphics preset sets everything under it
    pub fn set_quality(&mut self, q: i32) {
        self.quality = q;
        let (sh, aa, bloom, blur) = match q {
            0 => (1, 1, false, false),
            1 => (2, 1, true, false),
            2 => (3, 1, true, true),
            3 => (4, 1, true, true),
            _ => return,
        };
        self.shadow_q = sh;
        self.aa = aa;
        self.bloom = bloom;
        self.motion_blur = blur;
        self.reflections = true;
        self.fog = true;
        self.speed_fx = true;
    }

    /// What the physics process takes (`C` in server.cjs): the aids and the DualSense. −1 keeps the car's own value
    pub fn physics_json(&self) -> String {
        let mut o = json!({
            "steeringAssist": self.steering_assist,
            "adaptiveTriggers": self.adaptive_triggers,
            "triggerStrength": self.trigger_strength,
            "rumbleStrength": self.rumble_strength,
            "hapticStrength": self.haptic_strength,
            "engineHaptics": self.engine_haptics,
            "revLeds": self.rev_leds,
            "lightbar": self.lightbar,
        });
        if self.tc_level >= 0 {
            o["tcLevel"] = json!(self.tc_level);
        }
        if self.abs_level >= 0 {
            o["absLevel"] = json!(self.abs_level);
        }
        if self.brake_bias > 0.0 {
            o["brakeBiasPct"] = json!(self.brake_bias);
        }
        if self.diff_entry > 0 {
            o["diffEntry"] = json!(self.diff_entry);
        }
        if self.diff_exit > 0 {
            o["diffExit"] = json!(self.diff_exit);
        }
        o.to_string()
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// The cars and circuits
// ---------------------------------------------------------------------------------------------------------------------

#[derive(Clone, Copy)]
pub struct CarInfo {
    pub id: &'static str,
    pub name: &'static str,
    pub class: &'static str,
    /// Three headline figures: value, caption
    pub stats: [(&'static str, &'static str); 3],
    pub specs: &'static str,
    pub behaviour: &'static str,
}

/// The game's own cars
const OWN_CARS: &[CarInfo] = &[
    CarInfo {
        id: "lc26",
        name: "F1 2026",
        class: "Fórmula 1",
        stats: [("750 kW", "motor + híbrido"), ("768 kg", "com piloto"), ("345 km/h", "velocidade máxima")],
        specs: "1,6 V6 turbo híbrido · tração traseira · aerodinâmica ativa (modo reta)",
        behaviour: "Muita pressão aerodinâmica: quanto mais rápido, mais grudado. Em curva lenta a traseira escorrega fácil na saída com o torque do híbrido. Freia de 300 a 0 em uns 100 m. A bateria acaba nas retas longas: gerencie o boost.",
    },
    CarInfo {
        id: "lmh-499",
        name: "Hypercar 499",
        class: "Le Mans Hypercar",
        stats: [("500 kW", "no total"), ("1110 kg", "com piloto"), ("340 km/h", "velocidade máxima")],
        specs: "2,9 V6 biturbo + motor elétrico dianteiro de 200 kW · 4x4 acima de 190 km/h",
        behaviour: "Abaixo de 190 km/h é tração traseira: cuidado com o pé na saída das curvas lentas. Acima disso o motor dianteiro puxa junto, e o carro sai firme das curvas rápidas, com menos patinada. Sem ABS, como no regulamento: você modula o freio.",
    },
    CarInfo {
        id: "sr3-xxr",
        name: "SR3 XXR",
        class: "Protótipo de clube",
        stats: [("232 cv", "1,5 aspirado"), ("742 kg", "com piloto"), ("245 km/h", "velocidade máxima")],
        specs: "1,5 quatro cilindros a 10.500 rpm · câmbio sequencial de 6 marchas · cockpit aberto · sem ABS",
        behaviour: "Leve como um kart grande: freia tarde e muda de direção num instante. O motor só acorda acima de 6500 rpm, então mantenha o giro alto. Pouca pressão aerodinâmica: nas curvas lentas o pneu decide. Sem ABS, module o freio.",
    },
];

static CAR_LIST: std::sync::OnceLock<Vec<CarInfo>> = std::sync::OnceLock::new();

/// The cars: the game's own, then every converted one in the cars folder whose car.json names it (read once)
pub fn cars() -> &'static [CarInfo] {
    CAR_LIST.get_or_init(|| {
        let leak = |s: String| -> &'static str { Box::leak(s.into_boxed_str()) };
        let mut out: Vec<CarInfo> = OWN_CARS.iter().map(|c| CarInfo { ..*c }).collect();
        if let Ok(rd) = std::fs::read_dir(crate::car_model::cars_dir()) {
            let mut v: Vec<_> = rd.flatten().filter(|e| e.path().join("car.json").exists()).collect();
            v.sort_by_key(|e| e.file_name());
            for e in v {
                let id = e.file_name().to_string_lossy().into_owned();
                if out.iter().any(|c| c.id == id) {
                    continue;
                }
                let m: Value = std::fs::read_to_string(e.path().join("car.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
                let Some(name) = m["name"].as_str() else { continue };
                let year = m["year"].as_u64().map(|y| y.to_string()).unwrap_or_default();
                out.push(CarInfo {
                    id: leak(id),
                    name: leak(name.to_string()),
                    class: leak(m["class"].as_str().unwrap_or("Carro importado").to_string()),
                    stats: [(leak(year), "ano"), (leak(m["base"].as_str().unwrap_or("").to_string()), "física base"), ("", "")],
                    specs: leak(m["sub"].as_str().unwrap_or("Carro convertido de um mod").to_string()),
                    behaviour: leak(m["credit"].as_str().map(|c| format!("Mod de {c}. Só para uso pessoal.")).unwrap_or_else(|| "Mod convertido. Só para uso pessoal.".into())),
                });
            }
        }
        out
    })
}

pub fn car_info(id: &str) -> &'static CarInfo {
    cars().iter().find(|c| c.id == id).unwrap_or(&cars()[0])
}

/// A circuit and what the menu says about it
#[derive(Clone)]
pub struct TrackInfo {
    pub id: String,
    pub name: String,
    pub place: String,
    pub length_km: f32,
    pub turns: usize,
    pub direction: String,
    pub description: String,
    /// Each sector's length (m)
    pub sectors: Vec<f32>,
    /// Each sector's corners: "curvas 5 a 14 · Hairpin, Cunningham"
    pub sector_turns: Vec<String>,
}

/// The corners in each sector, from the samples (each knows its sector and corner) and the corners' names
fn sector_turns(data: &Value) -> Vec<String> {
    let names: Vec<String> = data["turns"].as_array().map_or(Vec::new(), |a| {
        a.iter().map(|t| t["complexName"].as_str().or(t["name"].as_str()).unwrap_or("").to_string()).collect()
    });
    let mut per: Vec<Vec<usize>> = vec![Vec::new(); 3];
    for x in data["samples"].as_array().map_or(&[][..], |a| a.as_slice()) {
        let (sec, turn) = (x["sec"].as_u64().unwrap_or(0) as usize, x["turn"].as_u64().unwrap_or(0) as usize);
        if (1..=3).contains(&sec) && turn > 0 && !per[sec - 1].contains(&turn) {
            per[sec - 1].push(turn);
        }
    }
    per.iter()
        .map(|t| {
            let (Some(a), Some(b)) = (t.iter().min(), t.iter().max()) else { return String::new() };
            let range = if a == b { format!("curva {a}") } else { format!("curvas {a} a {b}") };
            let mut named: Vec<String> = Vec::new();
            for i in t {
                if let Some(n) = names.get(i - 1).and_then(|n| n.split('—').nth(1)) {
                    let n = n.trim().replace("Hairpin", "Grampo");
                    if !named.contains(&n) {
                        named.push(n);
                    }
                }
            }
            if named.is_empty() { range } else { format!("{range}  ·  {}", named.join(", ")) }
        })
        .collect()
}

/// A description in Portuguese for the circuits we know; others keep the one they came with
fn description_pt(id: &str, fallback: String) -> String {
    match id {
        "sebring" => "Na Flórida, sobre as pistas de um antigo aeródromo militar: 5,85 km de concreto e asfalto emendados, \
                       famosos pelas ondulações na curva 1 e na Sunset Bend. Casa das 12 Horas de Sebring."
            .into(),
        _ => fallback,
    }
}

/// The sectors' colours, on the map and in its key
pub const SECTOR_COLOURS: [Color; 3] = [Color::srgb(0.9, 0.12, 0.09), Color::srgb(0.12, 0.38, 0.92), Color::srgb(0.98, 0.68, 0.08)];

static TRACKS: std::sync::OnceLock<Vec<TrackInfo>> = std::sync::OnceLock::new();

/// The circuits: every one you imported, then the built-in RISE Motordrome (read once)
pub fn track_list() -> &'static [TrackInfo] {
    TRACKS.get_or_init(|| {
        let mut out = Vec::new();
        if let Ok(rd) = std::fs::read_dir(crate::track_model::tracks_dir()) {
            let mut v: Vec<_> = rd.flatten().filter(|e| e.path().join("track_data.json").exists()).collect();
            v.sort_by_key(|e| e.file_name());
            for e in v {
                let id = e.file_name().to_string_lossy().into_owned();
                let data: Value = std::fs::read_to_string(e.path().join("track_data.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
                let m = &data["metadata"];
                let str_of = |k: &str| m[k].as_str().unwrap_or("").to_string();
                let name = m["shortName"].as_str().or(m["name"].as_str()).unwrap_or(&id).replace(" International Raceway", "");
                let place = [str_of("city"), str_of("country")].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" · ");
                out.push(TrackInfo {
                    id: id.clone(),
                    name,
                    place,
                    length_km: m["lengthMeters"].as_f64().unwrap_or(0.0) as f32 / 1000.0,
                    turns: data["turns"].as_array().map_or(0, |t| t.len()),
                    direction: match m["direction"].as_str() {
                        Some("clockwise") => "Sentido horário".into(),
                        Some(_) => "Sentido anti-horário".into(),
                        None => String::new(),
                    },
                    description: description_pt(&id, str_of("description")),
                    sector_turns: sector_turns(&data),
                    sectors: data["sectors"].as_array().map_or(Vec::new(), |a| a.iter().map(|x| (x["endS"].as_f64().unwrap_or(0.0) - x["startS"].as_f64().unwrap_or(0.0)) as f32).collect()),
                });
            }
        }
        out.push(TrackInfo {
            id: "rise".into(),
            name: "RISE Motordrome".into(),
            place: "Circuito procedural".into(),
            length_km: 0.0,
            turns: 0,
            direction: String::new(),
            description: "O circuito embutido, gerado pelo jogo.".into(),
            sectors: Vec::new(),
            sector_turns: Vec::new(),
        });
        out
    })
}

pub fn tracks() -> Vec<(String, String)> {
    track_list().iter().map(|t| (t.id.clone(), t.name.clone())).collect()
}

pub fn track_info(id: &str) -> &'static TrackInfo {
    let l = track_list();
    l.iter().find(|t| t.id == id).unwrap_or(&l[l.len() - 1])
}

fn track_name(id: &str) -> String {
    track_info(id).name.clone()
}

// ---------------------------------------------------------------------------------------------------------------------
// Screens and items
// ---------------------------------------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Main,
    Career,
    Race,
    Car,
    Track,
    Settings(Tab),
    Pause,
    PauseSettings(Tab),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tab {
    Driving,
    Pad,
    Graphics,
    AudioVideo,
    CameraHud,
    Hud,
}

const TABS: [Tab; 6] = [Tab::Driving, Tab::Pad, Tab::Graphics, Tab::AudioVideo, Tab::CameraHud, Tab::Hud];

impl Tab {
    fn label(self) -> &'static str {
        match self {
            Tab::Driving => "Pilotagem",
            Tab::Pad => "DualSense",
            Tab::Graphics => "Gráficos",
            Tab::AudioVideo => "Áudio",
            Tab::CameraHud => "Câmera",
            Tab::Hud => "HUD",
        }
    }
    fn footer(self) -> &'static str {
        match self {
            Tab::Driving => "“Padrão do carro” usa o que a equipe usaria. Desligar o controle de tração e o ABS deixa o carro como ele é: derrapa, trava roda, sai de frente e de traseira.",
            Tab::Pad => "Os gatilhos endurecem com a pressão do freio e vibram quando a roda trava ou patina. Os hápticos HD funcionam com o controle no cabo USB.",
            Tab::Graphics => "Baixa roda bem em computadores fracos; Ultra quer uma placa de vídeo forte. Mudar uma opção abaixo deixa a qualidade como Personalizada.",
            Tab::AudioVideo => "O som do motor vem gravado de cada carro.",
            Tab::CameraHud => "Troque a câmera durante a corrida com C ou Triângulo. A câmera de capacete segue a cabeça do piloto: ela olha para a curva e sente as forças G.",
            Tab::Hud => "Monte o seu painel: escolha o que aparece, a cor de destaque, o tamanho e a transparência. O radar só aparece quando há outro carro perto de você.",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Key {
    HudStyle,
    RaceOpponents,
    RaceLaps,
    RaceSkill,
    RaceGrid,
    AutoGearbox,
    Tc,
    Abs,
    BrakeBias,
    SteeringAssist,
    DiffEntry,
    DiffExit,
    AdaptiveTriggers,
    TriggerStrength,
    RumbleStrength,
    HapticStrength,
    EngineHaptics,
    RevLeds,
    Lightbar,
    Volume,
    Quality,
    Shadows,
    Aa,
    Bloom,
    MotionBlur,
    Reflections,
    Fog,
    SpeedFx,
    Camera,
    Fov,
    Hud,
    Help,
    Units,
    HudMap,
    HudRadar,
    HudTyres,
    HudGmeter,
    HudPedals,
    HudMotion,
    HudAccent,
    HudScale,
    HudOpacity,
}

#[derive(Clone, PartialEq, Debug)]
enum Item {
    Go(Screen),
    Drive,
    StartRace,
    Event(usize),
    Soon(&'static str),
    Quit,
    Resume,
    Restart,
    BackToMenu,
    PickCar(usize),
    PickTrack(String),
    Setting(Key),
    Tab(Tab),
    Back,
}

/// How a row shows its value
enum Control {
    None,
    /// Grey text and a chevron: opens a screen
    Chevron(String),
    /// Grey text: a choice, stepped with ◀ ▶
    Choice(String),
    Toggle(bool),
    /// 0..1 and its text
    Slider(f32, String),
    /// The chosen one in a list
    Check(bool, String),
}

/// The menu's state: the screen and the focused item
#[derive(Resource)]
pub struct Menu {
    pub screen: Screen,
    focus: usize,
    built: Option<Screen>,
    items: Vec<Item>,
    pub live_changed: bool,
    stick_wait: f32,
    /// The mode the next session runs in
    pub mode: crate::modes::Mode,
}

impl Default for Menu {
    fn default() -> Self {
        Self { screen: Screen::Main, focus: 0, built: None, items: Vec::new(), live_changed: false, stick_wait: 0.0, mode: crate::modes::Mode::TimeAttack }
    }
}

impl Menu {
    pub fn focus_index(&self) -> usize {
        self.focus
    }
    /// The car the list's focus is on (the showroom shows it)
    pub fn previewed_car(&self) -> Option<String> {
        match (self.screen, self.items.get(self.focus)) {
            (Screen::Car, Some(Item::PickCar(i))) => Some(cars()[*i].id.to_string()),
            (Screen::Career, Some(Item::Event(k))) => Some(crate::modes::EVENTS[*k].car.to_string()),
            _ => None,
        }
    }
    pub fn previewed_track(&self) -> Option<String> {
        match (self.screen, self.items.get(self.focus)) {
            (Screen::Track, Some(Item::PickTrack(t))) => Some(t.clone()),
            _ => None,
        }
    }
}

#[derive(Component)]
struct MenuRoot;

/// A focusable item, and how far its focus highlight has come in (0..1)
#[derive(Component)]
struct MenuItem {
    index: usize,
    focus: f32,
    style: RowStyle,
}

#[derive(Clone, Copy, PartialEq)]
enum RowStyle {
    /// A settings line
    Line,
    /// In a grouped list
    Row,
    /// The big filled button
    Primary,
    /// A segment of the tab control
    Segment,
    /// The ‹ Voltar link
    Link,
    /// A big slanted entry on the title screen
    Big,
    /// A name in the bar along the bottom of the screen
    Strip,
}

/// The red line over the focused name in the bottom bar
#[derive(Component)]
struct Underline(usize);

#[derive(Component)]
struct StripLabel(usize);
/// A section tab along the top of the garage: 0 race, 1 garage, 2 settings
#[derive(Component)]
struct TopTab(usize);
/// The garage panel's parts
#[derive(Component)]
enum Garage {
    Class,
    Name,
    Rating,
    Bar(usize),
    Value(usize),
    Specs,
}

/// A side of the screen: click it to step left (-1) or right (1)
#[derive(Component)]
struct Edge(i32);

#[derive(Component)]
struct ItemLabel(usize);

#[derive(Component)]
struct ValueText(usize);

#[derive(Component)]
struct ToggleTrack(usize, f32);

#[derive(Component)]
struct ToggleKnob(usize);

#[derive(Component)]
struct SliderFill(usize, f32);

#[derive(Component)]
pub struct MenuCamera;

#[derive(Component)]
enum Detail {
    Headline,
    EventName,
    EventPlace,
    EventBlurb,
    EventTarget(usize),
    EventMine,
    Subhead,
    TrackName,
    TrackPlace,
    TrackStat(usize, bool),
    TrackText,
    Sector(usize),
    SectorTurns(usize),
    Class,
    Name,
    Stat(usize, bool),
    Specs,
    Behaviour,
    Model,
}

/// The screen sliding and fading in: 0..1
#[derive(Component)]
struct Enter(f32);

#[derive(Component)]
struct Backdrop(f32);

/// A streak's progress across the screen (starts below 0: a delay)
#[derive(Component)]
struct Streak(f32);

// The palette: Apple's dark system colours
const ACCENT: Color = Color::srgb(0.25, 0.8, 1.0); // the one accent: neon ice blue
const GREEN: Color = ACCENT;
const RED: Color = Color::srgb(1.0, 0.271, 0.227); // systemRed
const LABEL: Color = Color::srgb(0.97, 0.98, 1.0);
const SECONDARY: Color = Color::srgba(0.92, 0.95, 1.0, 0.66);
const TERTIARY: Color = Color::srgba(0.92, 0.95, 1.0, 0.4);
const ROW_FOCUS: Color = Color::srgba(1.0, 1.0, 1.0, 0.09);
const SEPARATOR: Color = Color::srgba(1.0, 1.0, 1.0, 0.16);
/// A menu block at rest: dark glass
const STRIP_IDLE: Color = Color::NONE;
const FILL: Color = Color::srgba(1.0, 1.0, 1.0, 0.2);

/// San Francisco, the Mac's own system font, read from the system at start (never shipped with the game)
static UI_FONT: std::sync::OnceLock<Handle<Font>> = std::sync::OnceLock::new();
/// The display face: condensed and slanted, the look of speed (DIN Condensed, also from the system)
static DISPLAY_FONT: std::sync::OnceLock<Handle<Font>> = std::sync::OnceLock::new();
/// Pictograms for the menu's blocks (Apple Symbols, from the system)
static ICON_FONT: std::sync::OnceLock<Handle<Font>> = std::sync::OnceLock::new();

fn load_font(mut fonts: ResMut<Assets<Font>>) {
    if let Ok(bytes) = std::fs::read("/System/Library/Fonts/Apple Symbols.ttf") {
        let _ = ICON_FONT.set(fonts.add(Font::from_bytes(bytes)));
    }
    if let Ok(bytes) = std::fs::read("/System/Library/Fonts/Supplemental/DIN Condensed Bold.ttf") {
        let _ = DISPLAY_FONT.set(fonts.add(Font::from_bytes(bytes)));
    }
    for path in ["/System/Library/Fonts/SFNS.ttf", "/System/Library/Fonts/HelveticaNeue.ttc"] {
        if let Ok(bytes) = std::fs::read(path) {
            let _ = UI_FONT.set(fonts.add(Font::from_bytes(bytes)));
            return;
        }
    }
}

pub fn font(size: f32, weight: FontWeight) -> TextFont {
    TextFont {
        font: FontSource::Handle(UI_FONT.get().cloned().unwrap_or_default()),
        font_size: FontSize::Px(size),
        weight,
        ..default()
    }
}

/// Condensed, slanted, upper case: titles, the big menu, the numbers
fn display(t: impl Into<String>, size: f32, color: Color) -> (Text, TextFont, TextColor) {
    (Text::new(t.into()), font(size, FontWeight::BOLD), TextColor(color))
}

fn text(t: impl Into<String>, size: f32, weight: FontWeight, color: Color) -> (Text, TextFont, TextColor) {
    (Text::new(t), font(size, weight), TextColor(color))
}

fn items_for(screen: Screen) -> Vec<Item> {
    let settings_items = |tab: Tab| -> Vec<Item> {
        let mut v: Vec<Item> = vec![Item::Back];
        v.extend(TABS.iter().map(|t| Item::Tab(*t)));
        let keys: &[Key] = match tab {
            Tab::Driving => &[Key::AutoGearbox, Key::Tc, Key::Abs, Key::BrakeBias, Key::DiffEntry, Key::DiffExit, Key::SteeringAssist],
            Tab::Pad => &[Key::AdaptiveTriggers, Key::TriggerStrength, Key::RumbleStrength, Key::HapticStrength, Key::EngineHaptics, Key::RevLeds, Key::Lightbar],
            Tab::Graphics => &[Key::Quality, Key::Shadows, Key::Aa, Key::Bloom, Key::MotionBlur, Key::Reflections, Key::Fog, Key::SpeedFx],
            Tab::AudioVideo => &[Key::Volume],
            Tab::CameraHud => &[Key::Camera, Key::Fov],
            Tab::Hud => &[Key::Hud, Key::HudStyle, Key::HudMap, Key::HudRadar, Key::HudTyres, Key::HudGmeter, Key::HudPedals, Key::HudMotion, Key::HudAccent, Key::HudScale, Key::HudOpacity, Key::Units, Key::Help],
        };
        v.extend(keys.iter().map(|k| Item::Setting(*k)));
        v
    };
    match screen {
        Screen::Main => vec![
            Item::Drive,
            Item::Go(Screen::Career),
            Item::Go(Screen::Race),
            Item::Soon("Campeonato"),
            Item::Go(Screen::Car),
            Item::Go(Screen::Track),
            Item::Go(Screen::Settings(Tab::Driving)),
            Item::Quit,
        ],
        Screen::Race => vec![Item::Back, Item::StartRace, Item::Setting(Key::RaceOpponents), Item::Setting(Key::RaceLaps), Item::Setting(Key::RaceSkill), Item::Setting(Key::RaceGrid)],
        Screen::Career => {
            let mut v = vec![Item::Back];
            v.extend((0..crate::modes::EVENTS.len()).map(Item::Event));
            v
        }
        Screen::Car => {
            let mut v = vec![Item::Back];
            v.extend((0..cars().len()).map(Item::PickCar));
            v
        }
        Screen::Track => {
            let mut v = vec![Item::Back];
            v.extend(tracks().into_iter().map(|(id, _)| Item::PickTrack(id)));
            v
        }
        Screen::Settings(t) | Screen::PauseSettings(t) => settings_items(t),
        Screen::Pause => vec![Item::Resume, Item::Restart, Item::Go(Screen::PauseSettings(Tab::Driving)), Item::BackToMenu, Item::Quit],
    }
}

fn level(v: i32) -> String {
    match v {
        x if x < 0 => "Padrão do carro".into(),
        0 => "Desligado".into(),
        x => format!("{x}"),
    }
}

fn pct(v: f32) -> String {
    format!("{:.0}%", v * 100.0)
}

const CAMERAS: [&str; 9] = ["cockpit", "dash", "tcam", "chase", "tv", "shoulder", "nose", "helicopter", "tyre"];

fn camera_name(c: &str) -> &'static str {
    match c {
        "tcam" => "T-cam",
        "cockpit" => "Capacete",
        "nose" => "Bico",
        "tv" => "TV",
        "tyre" => "Pneu",
        "dash" => "Painel",
        "shoulder" => "Ombro",
        "helicopter" => "Helicóptero",
        _ => "Perseguição",
    }
}

/// A row's name and control
fn row(item: &Item, s: &Settings) -> (String, Control) {
    use Control::*;
    match item {
        Item::Drive => ("Time Attack".into(), None),
        Item::Go(Screen::Career) => ("Carreira".into(), Chevron(String::new())),
        Item::Go(Screen::Race) => ("Corrida".into(), Chevron(String::new())),
        Item::StartRace => ("Largar".into(), None),
        Item::Event(k) => (crate::modes::EVENTS[*k].name.to_string(), None),
        Item::Soon(name) => (name.to_string(), Choice("em breve".into())),
        Item::Go(Screen::Car) => ("Carro".into(), Chevron(car_info(&s.car).name.into())),
        Item::Go(Screen::Track) => ("Pista".into(), Chevron(track_name(&s.track))),
        Item::Go(_) => ("Ajustes".into(), Chevron(String::new())),
        Item::Quit => ("Sair".into(), None),
        Item::Resume => ("Continuar".into(), None),
        Item::Restart => ("Reiniciar do grid".into(), None),
        Item::BackToMenu => ("Trocar carro ou pista".into(), Chevron(String::new())),
        Item::PickCar(i) => (cars()[*i].name.into(), Check(cars()[*i].id == s.car, cars()[*i].class.into())),
        Item::PickTrack(id) => (track_name(id), Check(*id == s.track, track_info(id).place.split(" · ").last().unwrap_or("").to_string())),
        Item::Tab(t) => (t.label().into(), None),
        Item::Back => ("Voltar".into(), None),
        Item::Setting(k) => {
            let slider = |v: f32, max: f32| Slider(v / max, pct(v));
            let (name, c) = match k {
                Key::RaceOpponents => ("Rivais", Choice(format!("{} carros", s.race_opponents))),
                Key::RaceLaps => ("Voltas", Choice(if s.race_laps == 1 { "1 volta".into() } else { format!("{} voltas", s.race_laps) })),
                Key::RaceSkill => ("Nível da IA", Choice(format!("{}  ·  {}", s.race_skill, match s.race_skill { 0..=40 => "iniciante", 41..=65 => "amador", 66..=85 => "profissional", _ => "lenda" }))),
                Key::RaceGrid => ("Sua largada", Choice(match s.race_grid.as_str() { "front" => "Pole position", "middle" => "Meio do grid", "random" => "Sorteada", _ => "Último lugar" }.into())),
                Key::AutoGearbox => ("Câmbio automático", Toggle(s.auto_gearbox)),
                Key::Tc => ("Controle de tração", Choice(level(s.tc_level))),
                Key::Abs => ("ABS", Choice(level(s.abs_level))),
                Key::BrakeBias => ("Balanço de freio", Choice(if s.brake_bias > 0.0 { format!("{:.1}% na frente", s.brake_bias) } else { "Padrão do carro".into() })),
                Key::DiffEntry => ("Diferencial na entrada", Choice(level(s.diff_entry))),
                Key::DiffExit => ("Diferencial na saída", Choice(level(s.diff_exit))),
                Key::SteeringAssist => ("Ajuda de direção no analógico", Toggle(s.steering_assist)),
                Key::AdaptiveTriggers => ("Gatilhos adaptativos", Toggle(s.adaptive_triggers)),
                Key::TriggerStrength => ("Força dos gatilhos", slider(s.trigger_strength, 1.5)),
                Key::RumbleStrength => ("Vibração", slider(s.rumble_strength, 1.5)),
                Key::HapticStrength => ("Hápticos HD", slider(s.haptic_strength, 1.5)),
                Key::EngineHaptics => ("Vibração do motor", slider(s.engine_haptics, 1.5)),
                Key::RevLeds => ("LEDs de troca de marcha", Toggle(s.rev_leds)),
                Key::Lightbar => (
                    "Barra de luz",
                    Choice(
                        match s.lightbar.as_str() {
                            "revs" => "Giro do motor",
                            "driver" => "Cor do piloto",
                            _ => "Apagada",
                        }
                        .into(),
                    ),
                ),
                Key::Volume => ("Volume do motor", slider(s.volume, 1.0)),
                Key::Quality => ("Qualidade gráfica", Choice(["Baixa", "Média", "Alta", "Ultra", "Personalizada"][s.quality.clamp(0, 4) as usize].into())),
                Key::Shadows => ("Sombras", Choice(["Desligadas", "Baixas", "Médias", "Altas", "Ultra"][s.shadow_q.clamp(0, 4) as usize].into())),
                Key::Aa => ("Anti-serrilhado", Choice(["Desligado", "FXAA (leve)", "MSAA 4×"][s.aa.clamp(0, 2) as usize].into())),
                Key::Bloom => ("Brilho das luzes", Toggle(s.bloom)),
                Key::MotionBlur => ("Desfoque de movimento", Toggle(s.motion_blur)),
                Key::Reflections => ("Reflexos do céu", Toggle(s.reflections)),
                Key::Fog => ("Neblina de distância", Toggle(s.fog)),
                Key::SpeedFx => ("Efeitos de velocidade", Toggle(s.speed_fx)),
                Key::Camera => ("Câmera inicial", Choice(camera_name(&s.camera).into())),
                Key::Fov => ("Campo de visão", Slider((s.fov_offset + 15.0) / 35.0, format!("{:+.0}°", s.fov_offset))),
                Key::Hud => ("Painel na tela", Toggle(s.hud)),
                Key::HudStyle => ("Estilo do painel", Choice(match s.hud_style.as_str() { "neon" => "Moderno".into(), "f1" => "Monoposto".into(), _ => "Clássico".into() })),
                Key::Help => ("Ajuda dos controles", Toggle(s.help)),
                Key::Units => ("Velocidade em", Choice(if s.kmh { "km/h".into() } else { "mph".into() })),
                Key::HudMap => ("Mapa do circuito", Toggle(s.hud_map > 0)),
                Key::HudRadar => ("Radar de proximidade", Toggle(s.hud_radar)),
                Key::HudTyres => ("Pneus", Toggle(s.hud_tyres)),
                Key::HudGmeter => ("Traço dos pedais", Toggle(s.hud_gmeter)),
                Key::HudPedals => ("Barra de delta", Toggle(s.hud_pedals)),
                Key::HudMotion => ("Animações", Toggle(s.hud_motion)),
                Key::HudAccent => ("Cor de destaque", Choice(crate::hud::ACCENTS[s.hud_accent.rem_euclid(crate::hud::ACCENTS.len() as i32) as usize].0.into())),
                Key::HudScale => ("Tamanho", Slider((s.hud_scale - 0.7) / 0.6, pct(s.hud_scale))),
                Key::HudOpacity => ("Opacidade dos painéis", Slider((s.hud_opacity - 0.2) / 0.8, pct(s.hud_opacity))),
            };
            (name.into(), c)
        }
    }
}

/// Step a setting left (−1) or right (+1); Enter / ✕ on a toggle flips it
fn change(k: Key, s: &mut Settings, dir: i32) {
    let stepi = |v: &mut i32, lo: i32, hi: i32| *v = (*v + dir).clamp(lo, hi);
    let stepf = |v: &mut f32, step: f32, lo: f32, hi: f32| *v = (((*v + dir as f32 * step) / step).round() * step).clamp(lo, hi);
    match k {
        Key::HudStyle => s.hud_style = match s.hud_style.as_str() { "f1" => "classic".into(), "classic" => "neon".into(), _ => "f1".into() },
        Key::RaceOpponents => stepi(&mut s.race_opponents, 1, 15),
        Key::RaceLaps => stepi(&mut s.race_laps, 1, 50),
        Key::RaceSkill => s.race_skill = (s.race_skill + dir * 5).clamp(0, 100),
        Key::RaceGrid => {
            let opts = ["back", "middle", "front", "random"];
            let i = opts.iter().position(|o| *o == s.race_grid).unwrap_or(0) as i32;
            s.race_grid = opts[((i + dir).rem_euclid(4)) as usize].into();
        }
        Key::AutoGearbox => s.auto_gearbox = !s.auto_gearbox,
        Key::Tc => stepi(&mut s.tc_level, -1, 12),
        Key::Abs => stepi(&mut s.abs_level, -1, 12),
        Key::BrakeBias => {
            if s.brake_bias <= 0.0 {
                if dir > 0 {
                    s.brake_bias = 50.0;
                }
            } else {
                s.brake_bias += dir as f32 * 0.5;
                if s.brake_bias < 45.0 {
                    s.brake_bias = 0.0;
                }
                s.brake_bias = s.brake_bias.min(78.0);
            }
        }
        Key::DiffEntry => stepi(&mut s.diff_entry, -1, 12),
        Key::DiffExit => stepi(&mut s.diff_exit, -1, 12),
        Key::SteeringAssist => s.steering_assist = !s.steering_assist,
        Key::AdaptiveTriggers => s.adaptive_triggers = !s.adaptive_triggers,
        Key::TriggerStrength => stepf(&mut s.trigger_strength, 0.1, 0.0, 1.5),
        Key::RumbleStrength => stepf(&mut s.rumble_strength, 0.1, 0.0, 1.5),
        Key::HapticStrength => stepf(&mut s.haptic_strength, 0.05, 0.0, 1.5),
        Key::EngineHaptics => stepf(&mut s.engine_haptics, 0.05, 0.0, 1.5),
        Key::RevLeds => s.rev_leds = !s.rev_leds,
        Key::Lightbar => {
            let opts = ["revs", "driver", "off"];
            let i = opts.iter().position(|o| *o == s.lightbar).unwrap_or(0) as i32;
            s.lightbar = opts[((i + dir).rem_euclid(3)) as usize].into();
        }
        Key::Volume => stepf(&mut s.volume, 0.05, 0.0, 1.0),
        Key::Quality => s.set_quality((s.quality.min(3) + dir).clamp(0, 3)),
        Key::Shadows => {
            stepi(&mut s.shadow_q, 0, 4);
            s.quality = 4;
        }
        Key::Aa => {
            stepi(&mut s.aa, 0, 2);
            s.quality = 4;
        }
        Key::Bloom => {
            s.bloom = !s.bloom;
            s.quality = 4;
        }
        Key::MotionBlur => {
            s.motion_blur = !s.motion_blur;
            s.quality = 4;
        }
        Key::Reflections => {
            s.reflections = !s.reflections;
            s.quality = 4;
        }
        Key::Fog => {
            s.fog = !s.fog;
            s.quality = 4;
        }
        Key::SpeedFx => s.speed_fx = !s.speed_fx,
        Key::Camera => {
            let i = CAMERAS.iter().position(|c| *c == s.camera).unwrap_or(0) as i32;
            s.camera = CAMERAS[((i + dir).rem_euclid(CAMERAS.len() as i32)) as usize].into();
        }
        Key::Fov => stepf(&mut s.fov_offset, 1.0, -15.0, 20.0),
        Key::Hud => s.hud = !s.hud,
        Key::Help => s.help = !s.help,
        Key::Units => s.kmh = !s.kmh,
        Key::HudMap => s.hud_map = if s.hud_map > 0 { 0 } else { 1 },
        Key::HudRadar => s.hud_radar = !s.hud_radar,
        Key::HudTyres => s.hud_tyres = !s.hud_tyres,
        Key::HudGmeter => s.hud_gmeter = !s.hud_gmeter,
        Key::HudPedals => s.hud_pedals = !s.hud_pedals,
        Key::HudMotion => s.hud_motion = !s.hud_motion,
        Key::HudAccent => s.hud_accent = (s.hud_accent + dir).rem_euclid(crate::hud::ACCENTS.len() as i32),
        Key::HudScale => stepf(&mut s.hud_scale, 0.05, 0.7, 1.3),
        Key::HudOpacity => stepf(&mut s.hud_opacity, 0.05, 0.2, 1.0),
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// Building a screen
// ---------------------------------------------------------------------------------------------------------------------

fn radius(px: f32) -> BorderRadius {
    BorderRadius::all(Val::Px(px))
}

/// The wallpaper: deep black with a red glow low on the left and a blue one high on the right
fn wallpaper() -> BackgroundGradient {
    let glow = |x: f32, y: f32, c: Color| {
        Gradient::Radial(RadialGradient::new(
            UiPosition::new(Vec2::new(-0.5, -0.5), Val::Percent(x), Val::Percent(y)),
            RadialGradientShape::Circle(Val::Vh(75.0)),
            vec![ColorStop::auto(c), ColorStop::auto(c.with_alpha(0.0))],
        ))
    };
    BackgroundGradient(vec![
        glow(8.0, 100.0, Color::srgba(0.95, 0.14, 0.08, 0.55)),
        glow(95.0, 0.0, Color::srgba(0.1, 0.35, 1.0, 0.5)),
        glow(60.0, 65.0, Color::srgba(0.5, 0.12, 0.6, 0.22)),
        Gradient::Linear(LinearGradient::to_bottom(vec![ColorStop::auto(Color::srgb(0.03, 0.03, 0.05)), ColorStop::auto(Color::srgb(0.0, 0.0, 0.0))])),
    ])
}

/// Liquid glass: a dark tint, a sheen of light across it that drifts as you look, a bright rim
#[derive(Component)]
struct LiquidGlass(f32);

/// The one backing the interface uses: no box, a soft dark haze that fades out to nothing before the edge, just
/// enough to read over the picture
pub fn soft_fade(alpha: f32) -> BackgroundGradient {
    let d = |a: f32| Color::srgba(0.0, 0.004, 0.012, a);
    BackgroundGradient(vec![Gradient::Radial(RadialGradient::new(
        UiPosition::CENTER,
        RadialGradientShape::Ellipse(Val::Percent(62.0), Val::Percent(62.0)),
        vec![ColorStop::auto(d(alpha)), ColorStop::new(d(alpha * 0.7), Val::Percent(55.0)), ColorStop::auto(d(0.0))],
    ))])
}

/// The same haze along one side: strongest at `from`, gone at the far side
pub fn side_fade(alpha: f32, angle: f32) -> BackgroundGradient {
    let d = |a: f32| Color::srgba(0.0, 0.004, 0.012, a);
    BackgroundGradient(vec![Gradient::Linear(LinearGradient::new(angle, vec![ColorStop::auto(d(alpha)), ColorStop::new(d(alpha * 0.55), Val::Percent(60.0)), ColorStop::auto(d(0.0))]))])
}

fn glass_fill(tint: f32, angle: f32) -> BackgroundGradient {
    let _ = angle;
    return soft_fade((tint * 0.8).clamp(0.25, 0.5));
    #[allow(unreachable_code)]
    let w = |a: f32| Color::srgba(1.0, 1.0, 1.0, a * 0.35);
    BackgroundGradient(vec![
        Gradient::Linear(LinearGradient::new(angle, vec![ColorStop::auto(w(0.35)), ColorStop::new(w(0.0), Val::Percent(45.0)), ColorStop::auto(w(0.15))])),
        Gradient::Linear(LinearGradient::to_bottom(vec![ColorStop::auto(Color::srgba(0.04, 0.045, 0.07, tint + 0.35)), ColorStop::auto(Color::srgba(0.02, 0.022, 0.04, tint + 0.45))])),
    ])
}

fn glass(px: f32) -> impl Bundle {
    (
        LiquidGlass(0.6),
        glass_fill(0.5, 0.6),
        BorderColor::all(Color::NONE),
        Node { padding: UiRect::all(Val::Px(px)), border: UiRect::all(Val::Px(1.0)), border_radius: radius(28.0), flex_direction: FlexDirection::Column, ..default() },
    )
}

#[allow(deprecated)]
fn item_bundle(index: usize, style: RowStyle, node: Node, bg: Color) -> impl Bundle {
    (MenuItem { index, focus: 0.0, style }, Interaction::default(), node, BackgroundColor(bg), UiTransform::IDENTITY)
}

/// A grouped list (iOS Settings): rows with a hairline between them
fn group(parent: &mut ChildSpawnerCommands, rows: &[(usize, Item)], s: &Settings, width: Val) {
    parent
        .spawn((
            Node { flex_direction: FlexDirection::Column, width, border_radius: radius(16.0), border: UiRect::all(Val::Px(1.0)), overflow: Overflow::clip(), ..default() },
            BackgroundColor(Color::srgba(0.03, 0.035, 0.06, 0.72)),
            BorderColor::all(Color::srgba(0.0, 0.0, 0.0, 0.06)),
        ))
        .with_children(|g| {
            let n = rows.len();
            for (k, (i, item)) in rows.iter().enumerate() {
                let (_, control) = row(item, s);
                let destructive = matches!(item, Item::Quit);
                g.spawn(item_bundle(
                    *i,
                    RowStyle::Row,
                    Node {
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        min_height: Val::Px(54.0),
                        padding: UiRect::axes(Val::Px(20.0), Val::Px(10.0)),
                        column_gap: Val::Px(16.0),
                        ..default()
                    },
                    Color::NONE,
                ))
                .with_children(|r| {
                    r.spawn((ItemLabel(*i), text("", 18.0, FontWeight::NORMAL, if destructive { RED } else { LABEL })));
                    control_view(r, *i, control);
                });
                if k + 1 < n {
                    // The hairline, inset like iOS's
                    g.spawn(Node { height: Val::Px(1.0), margin: UiRect::left(Val::Px(20.0)), ..default() }).insert(BackgroundColor(SEPARATOR));
                }
            }
        });
}

/// A row's value: a chevron, a ‹ choice ›, a switch or a slider
fn control_view(r: &mut ChildSpawnerCommands, i: usize, control: Control) {
    r.spawn(Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: Val::Px(12.0), ..default() }).with_children(|v| match control {
                        Control::None => {}
                        Control::Chevron(_) => {
                            v.spawn((ValueText(i), text("", 18.0, FontWeight::NORMAL, SECONDARY)));
                            v.spawn(text("›", 24.0, FontWeight::MEDIUM, TERTIARY));
                        }
                        Control::Choice(_) => {
                            v.spawn(text("‹", 20.0, FontWeight::MEDIUM, TERTIARY));
                            v.spawn((ValueText(i), text("", 18.0, FontWeight::NORMAL, SECONDARY), Node { min_width: Val::Px(150.0), justify_content: JustifyContent::Center, ..default() }, TextLayout::justify(Justify::Center)));
                            v.spawn(text("›", 20.0, FontWeight::MEDIUM, TERTIARY));
                        }
                        Control::Check(_, _) => {
                            v.spawn((ValueText(i), text("", 16.0, FontWeight::NORMAL, SECONDARY)));
                        }
                        Control::Toggle(on) => {
                            // The iOS switch: a pill, the knob slides across it
                            let t = if on { 1.0 } else { 0.0 };
                            v.spawn((
                                ToggleTrack(i, t),
                                Node { width: Val::Px(51.0), height: Val::Px(31.0), border_radius: radius(15.5), ..default() },
                                BackgroundColor(if on { GREEN } else { FILL }),
                            ))
                            .with_children(|tr| {
                                tr.spawn((
                                    ToggleKnob(i),
                                    Node { position_type: PositionType::Absolute, top: Val::Px(2.0), left: Val::Px(2.0 + 20.0 * t), width: Val::Px(27.0), height: Val::Px(27.0), border_radius: radius(13.5), ..default() },
                                    BackgroundColor(Color::WHITE),
                                    BoxShadow::new(Color::srgba(0.0, 0.0, 0.0, 0.3), Val::Px(0.0), Val::Px(3.0), Val::Px(0.0), Val::Px(8.0)),
                                ));
                            });
                        }
                        Control::Slider(f, _) => {
                            v.spawn((Node { width: Val::Px(190.0), height: Val::Px(6.0), border_radius: radius(3.0), ..default() }, BackgroundColor(FILL))).with_children(|tr| {
                                tr.spawn((SliderFill(i, f), Node { width: Val::Percent(f * 100.0), height: Val::Percent(100.0), border_radius: radius(3.0), ..default() }, BackgroundColor(ACCENT)));
                            });
                            v.spawn((ValueText(i), text("", 16.0, FontWeight::MEDIUM, SECONDARY), Node { width: Val::Px(52.0), ..default() }, TextLayout::justify(Justify::Right)));
                        }
                    });
}

/// The settings as lines on the page, like the rest of the menu: no card, a hairline between rows, the focused
/// row nudged right with a red bar at its left
fn setting_lines(parent: &mut ChildSpawnerCommands, rows: &[(usize, Item)], s: &Settings) {
    parent.spawn(Node { flex_direction: FlexDirection::Column, width: Val::Percent(100.0), ..default() }).with_children(|g| {
        g.spawn((Node { height: Val::Px(1.0), ..default() }, BackgroundColor(SEPARATOR)));
        for (i, item) in rows {
            let (_, control) = row(item, s);
            g.spawn(item_bundle(
                *i,
                RowStyle::Line,
                Node { flex_direction: FlexDirection::Row, justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, min_height: Val::Px(58.0), padding: UiRect::new(Val::Px(22.0), Val::Px(8.0), Val::Px(8.0), Val::Px(8.0)), column_gap: Val::Px(16.0), ..default() },
                Color::NONE,
            ))
            .with_children(|r| {
                r.spawn(Node { position_type: PositionType::Absolute, left: Val::Px(0.0), top: Val::Px(14.0), bottom: Val::Px(14.0), width: Val::Px(4.0), ..default() }).with_children(|b| {
                    b.spawn((Underline(*i), Node { width: Val::Percent(0.0), height: Val::Percent(100.0), ..default() }, BackgroundColor(ACCENT)));
                });
                r.spawn((ItemLabel(*i), text("", 19.0, FontWeight::MEDIUM, LABEL)));
                control_view(r, *i, control);
            });
            g.spawn((Node { height: Val::Px(1.0), ..default() }, BackgroundColor(SEPARATOR)));
        }
    });
}

fn primary(parent: &mut ChildSpawnerCommands, i: usize, width: Val) {
    parent
        .spawn(item_bundle(
            i,
            RowStyle::Primary,
            Node { width, height: Val::Px(60.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border_radius: radius(30.0), ..default() },
            ACCENT,
        ))
        .insert(BoxShadow::new(Color::srgba(0.93, 0.13, 0.1, 0.0), Val::Px(0.0), Val::Px(8.0), Val::Px(0.0), Val::Px(30.0)))
        .with_children(|b| {
            b.spawn((ItemLabel(i), text("", 21.0, FontWeight::SEMIBOLD, Color::WHITE)));
        });
}

fn back_link(parent: &mut ChildSpawnerCommands, i: usize) {
    parent
        .spawn(item_bundle(
            i,
            RowStyle::Link,
            Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: Val::Px(4.0), padding: UiRect::axes(Val::Px(10.0), Val::Px(6.0)), margin: UiRect::left(Val::Px(-10.0)), border_radius: radius(10.0), align_self: AlignSelf::FlexStart, ..default() },
            Color::NONE,
        ))
        .with_children(|b| {
            b.spawn(text("‹", 28.0, FontWeight::MEDIUM, ACCENT));
            b.spawn((ItemLabel(i), text("", 18.0, FontWeight::NORMAL, ACCENT)));
        });
}

/// A title-screen entry: big, slanted, a red bar slides in behind it when focused
fn big_entry(parent: &mut ChildSpawnerCommands, i: usize, item: &Item) {
    let small = matches!(item, Item::Quit);
    parent
        .spawn(item_bundle(
            i,
            RowStyle::Big,
            Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: Val::Px(18.0), padding: UiRect::new(Val::Px(22.0), Val::Px(22.0), Val::Px(if small { 6.0 } else { 8.0 }), Val::Px(2.0)), border_radius: radius(4.0), ..default() },
            Color::NONE,
        ))
        .with_children(|b| {
            b.spawn((ItemLabel(i), display("", if small { 30.0 } else { 52.0 }, if small { SECONDARY } else { LABEL })));
            b.spawn((ValueText(i), text("", 16.0, FontWeight::MEDIUM, SECONDARY)));
        });
}

/// The bar along the bottom: a hairline and the names, the focused one dark with a red line over it
fn strip(parent: &mut ChildSpawnerCommands, rows: &[(usize, Item)], spread: bool) {
    strip_with(parent, rows, spread, None);
}

/// The blocks along the bottom; with pictograms they are tall tiles, the picture above the name
fn strip_with(parent: &mut ChildSpawnerCommands, rows: &[(usize, Item)], spread: bool, icons: Option<&[&str]>) {
    let tall = icons.is_some();
    parent
        .spawn(Node { position_type: PositionType::Absolute, left: Val::Px(90.0), right: Val::Px(90.0), bottom: Val::Px(64.0), flex_direction: FlexDirection::Column, ..default() })
        .with_children(|b| {
            // Big blocks of dark glass side by side; the chosen one lights up solid white and rises
            b.spawn(Node { flex_direction: FlexDirection::Row, justify_content: JustifyContent::FlexStart, align_items: AlignItems::FlexEnd, column_gap: Val::Px(10.0), ..default() }).with_children(|r| {
                for (i, _) in rows {
                    r.spawn((
                        item_bundle(*i, RowStyle::Strip, Node { flex_direction: FlexDirection::Column, justify_content: JustifyContent::FlexEnd, flex_grow: if spread { 1.0 } else { 0.0 }, flex_basis: Val::Px(0.0), min_width: Val::Px(150.0), height: Val::Px(if tall { 128.0 } else { 78.0 }), align_items: if tall { AlignItems::Center } else { AlignItems::FlexStart }, padding: UiRect::new(Val::Px(16.0), Val::Px(16.0), Val::Px(10.0), Val::Px(12.0)), border: UiRect::all(Val::Px(1.0)), ..default() }, STRIP_IDLE),
                        BorderColor::all(Color::NONE),
                    ))
                    .with_children(|c| {
                        c.spawn((Underline(*i), Node { position_type: PositionType::Absolute, top: Val::Px(0.0), left: Val::Px(0.0), width: Val::Percent(0.0), height: Val::Px(3.0), ..default() }, BackgroundColor(ACCENT)));
                        if let Some(icon) = icons.and_then(|v| v.get(*i)) {
                            c.spawn((StripLabel(*i), Text::new(*icon), TextFont { font: FontSource::Handle(ICON_FONT.get().cloned().unwrap_or_default()), font_size: FontSize::Px(44.0), ..default() }, TextColor(SECONDARY), Node { margin: UiRect::bottom(Val::Px(12.0)), ..default() }));
                        }
                        c.spawn((ItemLabel(*i), StripLabel(*i), text("", if tall { 17.0 } else { 20.0 }, FontWeight::BOLD, SECONDARY)));
                    });
                }
            });
        });
}

/// Click the left or right of the screen to step; a faint chevron shows it
#[allow(deprecated)]
fn edges(parent: &mut ChildSpawnerCommands) {
    for (dir, left) in [(-1, true), (1, false)] {
        let mut n = Node { position_type: PositionType::Absolute, top: Val::Percent(18.0), bottom: Val::Percent(30.0), width: Val::Percent(9.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() };
        if left {
            n.left = Val::Px(0.0);
        } else {
            n.right = Val::Px(0.0);
        }
        parent.spawn((Edge(dir), Interaction::default(), n)).with_children(|e| {
            e.spawn(text(if left { "‹" } else { "›" }, 64.0, FontWeight::NORMAL, TERTIARY));
        });
    }
}

fn header(parent: &mut ChildSpawnerCommands, title: &str, subtitle: &str) {
    parent.spawn(display(title, 60.0, LABEL));
    if !subtitle.is_empty() {
        parent.spawn(text(subtitle, 17.0, FontWeight::NORMAL, SECONDARY));
    }
}

const GARAGE_STATS: [&str; 4] = ["Potência", "Velocidade máxima", "Aceleração", "Aderência"];

/// The chosen car's figures, on a dark panel at the left
fn garage_panel(root: &mut ChildSpawnerCommands) {
    root.spawn((
        Node { position_type: PositionType::Absolute, left: Val::Px(90.0), top: Val::Px(116.0), width: Val::Px(360.0), flex_direction: FlexDirection::Column, row_gap: Val::Px(12.0), padding: UiRect::all(Val::Px(22.0)), border: UiRect::left(Val::Px(3.0)), ..default() },
        side_fade(0.62, std::f32::consts::FRAC_PI_2),
        BorderColor::all(ACCENT),
        Enter(0.0),
        UiTransform::IDENTITY,
    ))
    .with_children(|p| {
        p.spawn(Node { flex_direction: FlexDirection::Row, justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::FlexEnd, ..default() }).with_children(|h| {
            h.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(2.0), ..default() }).with_children(|n| {
                n.spawn((Garage::Class, text("", 13.0, FontWeight::BOLD, ACCENT)));
                n.spawn((Garage::Name, text("", 30.0, FontWeight::BOLD, LABEL)));
            });
            h.spawn((Node { flex_direction: FlexDirection::Column, align_items: AlignItems::FlexEnd, padding: UiRect::axes(Val::Px(10.0), Val::Px(4.0)), border: UiRect::all(Val::Px(1.0)), ..default() }, BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.3)))).with_children(|r| {
                r.spawn(text("NÍVEL", 10.0, FontWeight::BOLD, TERTIARY));
                r.spawn((Garage::Rating, text("", 24.0, FontWeight::BOLD, LABEL)));
            });
        });
        p.spawn((Node { height: Val::Px(1.0), margin: UiRect::vertical(Val::Px(4.0)), ..default() }, BackgroundColor(SEPARATOR)));
        for (k, name) in GARAGE_STATS.iter().enumerate() {
            p.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(6.0), ..default() }).with_children(|r| {
                r.spawn(Node { flex_direction: FlexDirection::Row, justify_content: JustifyContent::SpaceBetween, ..default() }).with_children(|l| {
                    l.spawn(text(*name, 14.0, FontWeight::SEMIBOLD, SECONDARY));
                    l.spawn((Garage::Value(k), text("", 14.0, FontWeight::BOLD, LABEL)));
                });
                // Ten notches; the bar fills them
                r.spawn((Node { height: Val::Px(8.0), width: Val::Percent(100.0), ..default() }, BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.1)))).with_children(|b| {
                    b.spawn((Garage::Bar(k), Node { height: Val::Percent(100.0), width: Val::Percent(0.0), ..default() }, BackgroundColor(LABEL)));
                    for n in 1..10 {
                        b.spawn((Node { position_type: PositionType::Absolute, left: Val::Percent(n as f32 * 10.0), width: Val::Px(2.0), height: Val::Percent(100.0), ..default() }, BackgroundColor(Color::srgba(0.02, 0.022, 0.03, 0.9))));
                    }
                });
            });
        }
        p.spawn((Garage::Specs, text("", 12.0, FontWeight::MEDIUM, TERTIARY), Node { margin: UiRect::top(Val::Px(4.0)), ..default() }));
    });
}

/// A number out of a figure such as "750 kW", "232 cv", "1330 kg" or "345 km/h"
fn figure(s: &str, unit: &str) -> Option<f32> {
    let t = s.trim();
    let v = t.strip_suffix(unit)?.trim().replace('.', "").replace(',', ".");
    v.parse().ok()
}

/// The car's four ratings out of ten, from its figures and its kind
fn ratings(car: &CarInfo) -> Option<[f32; 4]> {
    let mut cv = None;
    let mut kg = None;
    let mut kmh = None;
    for (v, _) in car.stats {
        cv = cv.or(figure(v, "kW").map(|k| k * 1.36)).or(figure(v, "cv"));
        kg = kg.or(figure(v, "kg"));
        kmh = kmh.or(figure(v, "km/h"));
    }
    let (cv, kg, kmh) = (cv?, kg?, kmh?);
    let grip = match car.class {
        c if c.contains("Fórmula") => 9.6,
        c if c.contains("Hypercar") || c.contains("LMH") => 8.2,
        c if c.contains("GT3") => 6.8,
        c if c.contains("Protótipo") => 6.4,
        _ => 5.0,
    };
    let f = |x: f32| (x * 10.0).round().clamp(5.0, 100.0) / 10.0;
    Some([f(cv / 100.0), f((kmh - 150.0) / 20.0), f(cv / kg * 1000.0 / 140.0), grip])
}

#[allow(clippy::type_complexity)]
fn garage(menu: Res<Menu>, settings: Res<Settings>, mut texts: Query<(&Garage, Option<&mut Text>, Option<&mut Node>)>, mut tabs: Query<(&TopTab, Option<&mut TextColor>, Option<&mut BackgroundColor>), Without<Garage>>) {
    if !matches!(menu.screen, Screen::Main | Screen::Car) {
        return;
    }
    let car = match menu.items.get(menu.focus) {
        Some(Item::PickCar(i)) => &cars()[*i],
        _ => car_info(&settings.car),
    };
    let r = ratings(car);
    let section = match menu.focus {
        0..=3 => 0,
        4 | 5 => 1,
        _ => 2,
    };
    for (t, colour, bg) in &mut tabs {
        let on = t.0 == section;
        if let Some(mut c) = colour {
            c.0 = if on { LABEL } else { TERTIARY };
        }
        if let Some(mut b) = bg {
            b.0 = if on { Color::srgba(1.0, 1.0, 1.0, 0.07) } else { Color::NONE };
        }
    }
    for (g, text, node) in &mut texts {
        let s = match g {
            Garage::Class => car.class.to_uppercase(),
            Garage::Name => car.name.into(),
            Garage::Rating => r.map(|v| format!("{:.0}", v.iter().sum::<f32>() * 10.0)).unwrap_or_else(|| "—".into()),
            Garage::Value(k) => r.map(|v| format!("{:.1}", v[*k])).unwrap_or_else(|| "—".into()),
            // The car screen has the full sheet on its right
            Garage::Specs => if menu.screen == Screen::Car { String::new() } else { car.specs.into() },
            Garage::Bar(k) => {
                if let Some(mut n) = node {
                    let want = r.map_or(0.0, |v| v[*k] * 10.0);
                    let now = if let Val::Percent(p) = n.width { p } else { 0.0 };
                    n.width = Val::Percent(now + (want - now) * 0.15);
                }
                continue;
            }
        };
        if let Some(mut t) = text {
            if t.0 != s {
                t.0 = s;
            }
        }
    }
}

fn hints(parent: &mut ChildSpawnerCommands, screen: Screen) {
    let t = match screen {
        Screen::Main => "◀ ▶  navegar     Enter / X  abrir",
        Screen::Car | Screen::Track => "◀ ▶  trocar     Enter / X  escolher     Esc / O  voltar",
        Screen::Career => "◀ ▶  trocar de evento     Enter / X  correr     Esc / O  voltar",
        _ => "↑ ↓  navegar     ◀ ▶  ajustar     Enter / X  escolher     Esc / O  voltar     L1 R1  abas",
    };
    parent.spawn((
        text(t, 13.0, FontWeight::MEDIUM, TERTIARY),
        Node { position_type: PositionType::Absolute, bottom: Val::Px(26.0), ..default() },
    ));
}

fn build(commands: &mut Commands, menu: &mut Menu, s: &Settings, in_session: bool) {
    let screen = menu.screen;
    let first_build = menu.built != Some(screen);
    menu.items = items_for(screen);
    if first_build {
        // The first row that is not navigation, or the chosen car / circuit
        menu.focus = menu.items.iter().position(|i| !matches!(i, Item::Tab(_) | Item::Back)).unwrap_or(0);
        if let Some(k) = menu.items.iter().position(|i| match i {
            Item::PickCar(c) => cars()[*c].id == s.car,
            Item::PickTrack(t) => *t == s.track,
            _ => false,
        }) {
            menu.focus = k;
        }
    }
    menu.focus = menu.focus.min(menu.items.len().saturating_sub(1));
    menu.built = Some(screen);
    let items: Vec<(usize, Item)> = menu.items.iter().cloned().enumerate().collect();
    let pick = |f: &dyn Fn(&Item) -> bool| -> Vec<(usize, Item)> { items.iter().filter(|(_, it)| f(it)).cloned().collect() };

    let mut root = commands.spawn((
        MenuRoot,
        Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
        GlobalZIndex(10),
    ));
    if in_session && matches!(screen, Screen::PauseSettings(_)) {
        // Dark type on a light veil over the paused race
        root.insert((Backdrop(0.0), BackgroundColor(Color::srgba(0.01, 0.012, 0.02, 0.0))));
    } else if in_session {
        root.insert((Backdrop(0.0), BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.0))));
    } else {
        // A soft white wash low on the left, so the type reads over the car
        root.insert(BackgroundGradient(vec![Gradient::Linear(LinearGradient::new(0.9, vec![ColorStop::auto(Color::srgba(0.0, 0.0, 0.01, 0.7)), ColorStop::new(Color::srgba(0.0, 0.0, 0.01, 0.0), Val::Percent(50.0)), ColorStop::auto(Color::srgba(0.0, 0.0, 0.01, 0.0))]))]));
    }
    root.with_children(|root| {
        let content = Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(18.0), ..default() };
        let enter = (Enter(0.0), UiTransform::IDENTITY);
        match screen {
            Screen::Main => {
                // The garage: the name and three section tabs along the top, the car's figures on a panel at the left, the
                // car in the middle of the room and the choices as tall blocks along the bottom
                root.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(90.0), top: Val::Px(48.0), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: Val::Px(10.0), ..default() }, enter)).with_children(|t| {
                    t.spawn((Node { width: Val::Px(4.0), height: Val::Px(20.0), ..default() }, BackgroundColor(ACCENT)));
                    t.spawn(text("MONZAIRE", 19.0, FontWeight::BOLD, LABEL));
                    t.spawn(Node { width: Val::Px(36.0), ..default() });
                    for (k, name) in ["Correr", "Garagem", "Ajustes"].iter().enumerate() {
                        t.spawn((TopTab(k), Node { padding: UiRect::axes(Val::Px(16.0), Val::Px(7.0)), ..default() }, BackgroundColor(Color::NONE))).with_children(|c| {
                            c.spawn((TopTab(k), text(*name, 16.0, FontWeight::BOLD, SECONDARY)));
                        });
                    }
                });
                garage_panel(root);
                root.spawn((Node { position_type: PositionType::Absolute, right: Val::Px(90.0), top: Val::Px(56.0), ..default() }, Enter(0.0), UiTransform::IDENTITY)).with_children(|t| {
                    t.spawn(text(format!("{}   ·   {}", car_info(&s.car).name, track_name(&s.track)), 16.0, FontWeight::MEDIUM, SECONDARY));
                });
                root.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(90.0), bottom: Val::Px(212.0), flex_direction: FlexDirection::Row, align_items: AlignItems::Baseline, column_gap: Val::Px(14.0), ..default() }, Enter(0.0), UiTransform::IDENTITY)).with_children(|c| {
                    c.spawn((Detail::Headline, text("", 26.0, FontWeight::BOLD, LABEL)));
                    c.spawn((Detail::Subhead, text("", 17.0, FontWeight::MEDIUM, SECONDARY)));
                });
                edges(root);
                strip_with(root, &items, true, Some(&["⧗", "★", "⚑", "♛", "⬢", "⟲", "⚙", "⎋"]));
            }
            Screen::Pause => {
                root.spawn((glass(64.0), enter)).insert(Node { position_type: PositionType::Absolute, left: Val::Px(0.0), top: Val::Px(0.0), bottom: Val::Px(0.0), width: Val::Px(560.0), row_gap: Val::Px(18.0), padding: UiRect::all(Val::Px(64.0)), justify_content: JustifyContent::Center, flex_direction: FlexDirection::Column, ..default() }).with_children(|c| {
                    header(c, "Pausa", &format!("{}  ·  {}", car_info(&s.car).name, track_name(&s.track)));
                    c.spawn(Node { height: Val::Px(4.0), ..default() });
                    primary(c, 0, Val::Percent(100.0));
                    group(c, &pick(&|i| matches!(i, Item::Restart | Item::Go(_) | Item::BackToMenu)), s, Val::Percent(100.0));
                    group(c, &pick(&|i| matches!(i, Item::Quit)), s, Val::Percent(100.0));
                });
            }
            Screen::Career => {
                root.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(90.0), top: Val::Px(46.0), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: Val::Px(18.0), ..default() }, enter)).with_children(|c| {
                    back_link(c, 0);
                    c.spawn(text("Carreira", 19.0, FontWeight::BOLD, LABEL));
                });
                root.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(86.0), bottom: Val::Px(178.0), flex_direction: FlexDirection::Column, ..default() }, Enter(0.0), UiTransform::IDENTITY)).with_children(|d| {
                    d.spawn((Detail::EventPlace, text("", 15.0, FontWeight::SEMIBOLD, ACCENT), Node { margin: UiRect::left(Val::Px(4.0)), ..default() }));
                    d.spawn((Detail::EventName, text("", 96.0, FontWeight::BOLD, LABEL)));
                    d.spawn((Detail::EventMine, text("", 20.0, FontWeight::MEDIUM, SECONDARY), Node { margin: UiRect::left(Val::Px(6.0)), ..default() }));
                });
                root.spawn((Node { position_type: PositionType::Absolute, right: Val::Px(90.0), top: Val::Px(110.0), width: Val::Px(380.0), flex_direction: FlexDirection::Column, row_gap: Val::Px(12.0), ..default() }, Enter(0.0), UiTransform::IDENTITY)).with_children(|d| {
                    d.spawn((Detail::EventBlurb, text("", 15.0, FontWeight::NORMAL, SECONDARY)));
                    d.spawn(Node { height: Val::Px(6.0), ..default() });
                    for m in 0..3 {
                        d.spawn(Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: Val::Px(12.0), ..default() }).with_children(|r| {
                            r.spawn((Node { width: Val::Px(14.0), height: Val::Px(14.0), border_radius: radius(7.0), ..default() }, BackgroundColor(crate::modes::MEDAL_COLOURS[m])));
                            r.spawn((Detail::EventTarget(m), text("", 16.0, FontWeight::SEMIBOLD, LABEL)));
                        });
                    }
                });
                edges(root);
                strip(root, &pick(&|i| matches!(i, Item::Event(_))), false);
            }
            Screen::Car | Screen::Track => {
                let car = screen == Screen::Car;
                root.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(90.0), top: Val::Px(46.0), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: Val::Px(18.0), ..default() }, enter)).with_children(|c| {
                    back_link(c, 0);
                    c.spawn(text(if car { "Carro" } else { "Pista" }, 19.0, FontWeight::BOLD, LABEL));
                });
                // A car's figures on the garage panel; a circuit's sheet low left
                if car {
                    garage_panel(root);
                }
                if !car { root.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(86.0), bottom: Val::Px(178.0), flex_direction: FlexDirection::Column, ..default() }, Enter(0.0), UiTransform::IDENTITY)).with_children(|d| {
                    if car {
                        d.spawn((Detail::Class, text("", 15.0, FontWeight::SEMIBOLD, ACCENT), Node { margin: UiRect::left(Val::Px(4.0)), ..default() }));
                        d.spawn((Detail::Name, text("", 96.0, FontWeight::BOLD, LABEL)));
                    } else {
                        d.spawn((Detail::TrackPlace, text("", 15.0, FontWeight::SEMIBOLD, ACCENT), Node { margin: UiRect::left(Val::Px(4.0)), ..default() }));
                        d.spawn((Detail::TrackName, text("", 96.0, FontWeight::BOLD, LABEL)));
                    }
                    d.spawn(Node { flex_direction: FlexDirection::Row, column_gap: Val::Px(48.0), margin: UiRect::new(Val::Px(4.0), Val::Px(0.0), Val::Px(6.0), Val::Px(0.0)), ..default() }).with_children(|r| {
                        for k in 0..3 {
                            r.spawn(Node { flex_direction: FlexDirection::Column, ..default() }).with_children(|st| {
                                st.spawn((if car { Detail::Stat(k, true) } else { Detail::TrackStat(k, true) }, text("", 34.0, FontWeight::SEMIBOLD, LABEL)));
                                st.spawn((if car { Detail::Stat(k, false) } else { Detail::TrackStat(k, false) }, text("", 14.0, FontWeight::MEDIUM, SECONDARY)));
                            });
                        }
                    });
                }); }
                // What it is, small: top right for a car; for a circuit, top left, so nothing lies over its map
                let side = if car { Node { position_type: PositionType::Absolute, right: Val::Px(90.0), top: Val::Px(116.0), width: Val::Px(400.0), flex_direction: FlexDirection::Column, row_gap: Val::Px(10.0), padding: UiRect::all(Val::Px(22.0)), ..default() } } else { Node { position_type: PositionType::Absolute, left: Val::Px(90.0), top: Val::Px(120.0), width: Val::Px(520.0), flex_direction: FlexDirection::Column, row_gap: Val::Px(10.0), ..default() } };
                root.spawn((side, if car { side_fade(0.55, -std::f32::consts::FRAC_PI_2) } else { BackgroundGradient::default() }, Enter(0.0), UiTransform::IDENTITY)).with_children(|d| {
                    if car {
                        d.spawn((Detail::Specs, text("", 15.0, FontWeight::SEMIBOLD, LABEL)));
                        d.spawn((Detail::Behaviour, text("", 15.0, FontWeight::NORMAL, SECONDARY)));
                        d.spawn((Detail::Model, text("", 13.0, FontWeight::MEDIUM, TERTIARY)));
                    } else {
                        d.spawn((Detail::TrackText, text("", 15.0, FontWeight::NORMAL, SECONDARY)));
                        // The key to the sectors drawn on the map
                        d.spawn(Node { height: Val::Px(8.0), ..default() });
                        for k in 0..3 {
                            d.spawn(Node { flex_direction: FlexDirection::Row, align_items: AlignItems::FlexStart, column_gap: Val::Px(14.0), ..default() }).with_children(|r| {
                                r.spawn((Node { width: Val::Px(5.0), height: Val::Px(38.0), border_radius: radius(2.5), margin: UiRect::top(Val::Px(2.0)), ..default() }, BackgroundColor(SECTOR_COLOURS[k])));
                                r.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(3.0), ..default() }).with_children(|c| {
                                    c.spawn((Detail::Sector(k), text("", 15.0, FontWeight::SEMIBOLD, LABEL)));
                                    c.spawn((Detail::SectorTurns(k), text("", 13.0, FontWeight::NORMAL, SECONDARY)));
                                });
                            });
                        }
                    }
                });
                edges(root);
                strip(root, &pick(&|i| matches!(i, Item::PickCar(_) | Item::PickTrack(_))), false);
            }
            Screen::Race => {
                root.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(90.0), top: Val::Px(48.0), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: Val::Px(26.0), ..default() }, Enter(0.0), UiTransform::IDENTITY)).with_children(|c| {
                    back_link(c, 0);
                    c.spawn(text(format!("{}   ·   {}", car_info(&s.car).name, track_name(&s.track)), 16.0, FontWeight::MEDIUM, SECONDARY));
                });
                root.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(84.0), bottom: Val::Px(186.0), width: Val::Px(600.0), flex_direction: FlexDirection::Column, row_gap: Val::Px(14.0), ..default() }, Enter(0.0), UiTransform::IDENTITY)).with_children(|c| {
                    c.spawn(text("Corrida", 96.0, FontWeight::BOLD, LABEL));
                    c.spawn((text("Largada parada atrás das cinco luzes, contra rivais com o mesmo carro. A IA briga por posição, defende, erra sob pressão e respeita as bandeiras.", 16.0, FontWeight::NORMAL, SECONDARY), Node { margin: UiRect::left(Val::Px(6.0)), ..default() }));
                });
                root.spawn((Node { position_type: PositionType::Absolute, right: Val::Px(90.0), top: Val::Px(140.0), width: Val::Px(640.0), flex_direction: FlexDirection::Column, row_gap: Val::Px(28.0), ..default() }, Enter(0.0), UiTransform::IDENTITY)).with_children(|c| {
                    setting_lines(c, &pick(&|i| matches!(i, Item::Setting(_))), s);
                    for (i, it) in &items {
                        if matches!(it, Item::StartRace) {
                            primary(c, *i, Val::Percent(100.0));
                        }
                    }
                });
            }
            Screen::Settings(t) | Screen::PauseSettings(t) => {
                // Laid out like the other screens: the way back top left, the tab's name big low on the left with a
                // word on what it does, the settings as lines down the right, the tabs along the bottom
                root.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(90.0), top: Val::Px(48.0), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: Val::Px(26.0), ..default() }, Enter(0.0), UiTransform::IDENTITY)).with_children(|c| {
                    back_link(c, 0);
                    c.spawn(text("Ajustes", 19.0, FontWeight::SEMIBOLD, LABEL));
                });
                root.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(84.0), bottom: Val::Px(186.0), width: Val::Px(560.0), flex_direction: FlexDirection::Column, row_gap: Val::Px(14.0), ..default() }, Enter(0.0), UiTransform::IDENTITY)).with_children(|c| {
                    c.spawn(text(t.label(), 96.0, FontWeight::BOLD, LABEL));
                    c.spawn((text(t.footer(), 16.0, FontWeight::NORMAL, SECONDARY), Node { margin: UiRect::left(Val::Px(6.0)), ..default() }));
                });
                root.spawn((Node { position_type: PositionType::Absolute, right: Val::Px(90.0), top: Val::Px(120.0), width: Val::Px(720.0), flex_direction: FlexDirection::Column, ..default() }, Enter(0.0), UiTransform::IDENTITY)).with_children(|c| {
                    setting_lines(c, &pick(&|i| matches!(i, Item::Setting(_))), s);
                });
                // The tabs: the chosen one dark under a red line, like the title screen's bar
                root.spawn(Node { position_type: PositionType::Absolute, left: Val::Px(90.0), right: Val::Px(90.0), bottom: Val::Px(64.0), flex_direction: FlexDirection::Column, ..default() }).with_children(|b| {
                    b.spawn((Node { height: Val::Px(1.0), ..default() }, BackgroundColor(SEPARATOR)));
                    b.spawn(Node { flex_direction: FlexDirection::Row, column_gap: Val::Px(48.0), ..default() }).with_children(|r| {
                        for (i, it) in &items {
                            if let Item::Tab(tab) = it {
                                let on = *tab == t;
                                r.spawn(item_bundle(*i, RowStyle::Segment, Node { flex_direction: FlexDirection::Column, padding: UiRect::new(Val::Px(4.0), Val::Px(4.0), Val::Px(16.0), Val::Px(6.0)), border_radius: radius(4.0), ..default() }, Color::NONE)).with_children(|c| {
                                    c.spawn((Node { position_type: PositionType::Absolute, top: Val::Px(-2.0), left: Val::Px(0.0), width: Val::Percent(if on { 100.0 } else { 0.0 }), height: Val::Px(3.0), ..default() }, BackgroundColor(ACCENT)));
                                    c.spawn((ItemLabel(*i), text("", 18.0, FontWeight::SEMIBOLD, if on { LABEL } else { TERTIARY })));
                                });
                            }
                        }
                    });
                });
            }
        }
        if !in_session {
            hints(root, screen);
        }
    });
}

/// The car's spec sheet: class, name, three big figures, what it is and how it drives
fn detail(d: &mut ChildSpawnerCommands, full: bool) {
    d.spawn(Node { flex_direction: FlexDirection::Row, ..default() }).with_children(|r| {
        r.spawn((Node { padding: UiRect::axes(Val::Px(12.0), Val::Px(5.0)), border_radius: radius(20.0), ..default() }, BackgroundColor(ACCENT.with_alpha(0.2))))
            .with_children(|p| {
                p.spawn((Detail::Class, text("", 14.0, FontWeight::SEMIBOLD, Color::srgb(1.0, 0.42, 0.36))));
            });
    });
    d.spawn((Detail::Name, display("", if full { 56.0 } else { 48.0 }, LABEL), Node { margin: UiRect::top(Val::Px(10.0)), ..default() }));
    d.spawn(Node { flex_direction: FlexDirection::Row, column_gap: Val::Px(40.0), margin: UiRect::vertical(Val::Px(20.0)), ..default() }).with_children(|r| {
        for k in 0..3 {
            r.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(2.0), ..default() }).with_children(|st| {
                st.spawn((Detail::Stat(k, true), display("", 38.0, LABEL)));
                st.spawn((Detail::Stat(k, false), text("", 13.0, FontWeight::MEDIUM, SECONDARY)));
            });
        }
    });
    d.spawn((Detail::Specs, text("", 16.0, FontWeight::NORMAL, SECONDARY)));
    if full {
        d.spawn(Node { height: Val::Px(1.0), margin: UiRect::vertical(Val::Px(22.0)), ..default() }).insert(BackgroundColor(SEPARATOR));
        d.spawn(text("Como se comporta", 19.0, FontWeight::SEMIBOLD, LABEL));
        d.spawn((Detail::Behaviour, text("", 16.0, FontWeight::NORMAL, Color::srgba(1.0, 1.0, 1.0, 0.85)), Node { margin: UiRect::top(Val::Px(8.0)), ..default() }));
        d.spawn((Detail::Model, text("", 13.0, FontWeight::MEDIUM, TERTIARY), Node { margin: UiRect::top(Val::Px(22.0)), ..default() }));
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// Systems
// ---------------------------------------------------------------------------------------------------------------------

pub fn plugin(app: &mut App) {
    app.init_resource::<Menu>()
        .init_resource::<Paused>()
        .add_systems(PreStartup, load_font)
        .add_systems(OnEnter(AppState::Menu), enter_menu)
        .add_systems(Update, (rebuild, navigate, refresh, animate, shimmer, garage, menu_shots).chain());
}

fn enter_menu(mut commands: Commands, mut menu: ResMut<Menu>) {
    menu.screen = Screen::Main;
    menu.built = None;
    let _ = &mut commands;
}

fn open_screen(state: &AppState, paused: &Paused, menu: &Menu) -> Option<Screen> {
    match state {
        AppState::Menu => Some(menu.screen),
        AppState::Driving => paused.0.then_some(menu.screen),
    }
}

fn rebuild(mut commands: Commands, state: Res<State<AppState>>, paused: Res<Paused>, mut menu: ResMut<Menu>, settings: Res<Settings>, roots: Query<Entity, With<MenuRoot>>) {
    let want = open_screen(state.get(), &paused, &menu);
    let shown = roots.iter().next().is_some();
    if want.is_none() {
        for e in &roots {
            commands.entity(e).despawn();
        }
        menu.built = None;
        return;
    }
    if !shown || menu.built != want {
        for e in &roots {
            commands.entity(e).despawn();
        }
        build(&mut commands, &mut menu, &settings, *state.get() == AppState::Driving);
    }
}

#[allow(clippy::too_many_arguments)]
fn activate(item: &Item, menu: &mut Menu, settings: &mut Settings, next: &mut NextState<AppState>, paused: &mut Paused, exit: &mut MessageWriter<AppExit>, drive_cmd: &mut crate::SessionCommand) {
    match item {
        Item::Go(s) => menu.screen = *s,
        Item::StartRace => {
            menu.mode = crate::modes::Mode::Race;
            settings.save();
            next.set(AppState::Driving);
        }
        Item::Drive => {
            menu.mode = crate::modes::Mode::TimeAttack;
            settings.save();
            next.set(AppState::Driving);
        }
        Item::Soon(_) => {}
        Item::Event(k) => {
            let records = crate::modes::Records::load();
            if crate::modes::unlocked(&records, *k) {
                let e = &crate::modes::EVENTS[*k];
                menu.mode = crate::modes::Mode::Career(*k);
                settings.car = e.car.into();
                settings.track = e.track.into();
                settings.save();
                next.set(AppState::Driving);
            }
        }
        Item::Quit => {
            settings.save();
            exit.write(AppExit::Success);
        }
        Item::Resume => paused.0 = false,
        Item::Restart => {
            *drive_cmd = crate::SessionCommand::Restart;
            paused.0 = false;
        }
        Item::BackToMenu => {
            settings.save();
            *drive_cmd = crate::SessionCommand::BackToMenu;
        }
        Item::PickCar(i) => {
            settings.car = cars()[*i].id.into();
            settings.save();
            menu.screen = Screen::Main;
        }
        Item::PickTrack(id) => {
            settings.track = id.clone();
            settings.save();
            menu.screen = Screen::Main;
        }
        Item::Tab(t) => {
            menu.screen = match menu.screen {
                Screen::PauseSettings(_) => Screen::PauseSettings(*t),
                _ => Screen::Settings(*t),
            }
        }
        Item::Setting(k) => {
            change(*k, settings, 1);
            menu.live_changed = true;
        }
        Item::Back => back(menu, paused),
    }
}

fn back(menu: &mut Menu, paused: &mut Paused) {
    menu.screen = match menu.screen {
        Screen::Main => Screen::Main,
        Screen::Pause => {
            paused.0 = false;
            Screen::Pause
        }
        Screen::PauseSettings(_) => Screen::Pause,
        _ => Screen::Main,
    };
}

#[allow(deprecated, clippy::too_many_arguments)]
fn navigate(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    pads: Query<&Gamepad>,
    state: Res<State<AppState>>,
    mut paused: ResMut<Paused>,
    mut menu: ResMut<Menu>,
    mut settings: ResMut<Settings>,
    mut next: ResMut<NextState<AppState>>,
    mut exit: MessageWriter<AppExit>,
    mut drive_cmd: ResMut<crate::SessionCommand>,
    buttons: Query<(&Interaction, &MenuItem), Changed<Interaction>>,
    sides: Query<(&Interaction, &Edge), Changed<Interaction>>,
) {
    let pause_key = keys.just_pressed(KeyCode::Escape) || pads.iter().any(|p| p.just_pressed(GamepadButton::Start));
    if *state.get() == AppState::Driving && !paused.0 {
        if pause_key && std::env::var("MONZAIRE_SHOTS").is_err() {
            paused.0 = true;
            menu.screen = Screen::Pause;
            menu.built = None;
        }
        return;
    }
    if open_screen(state.get(), &paused, &menu).is_none() || menu.items.is_empty() || menu.built != Some(menu.screen) {
        return;
    }
    let n = menu.items.len();
    let mut up = keys.just_pressed(KeyCode::ArrowUp) || keys.just_pressed(KeyCode::KeyW);
    let mut down = keys.just_pressed(KeyCode::ArrowDown) || keys.just_pressed(KeyCode::KeyS);
    let mut left = keys.just_pressed(KeyCode::ArrowLeft) || keys.just_pressed(KeyCode::KeyA);
    let mut right = keys.just_pressed(KeyCode::ArrowRight) || keys.just_pressed(KeyCode::KeyD);
    let mut ok = keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::Space);
    let mut cancel = keys.just_pressed(KeyCode::Escape) || keys.just_pressed(KeyCode::Backspace);
    let mut tab_dir = 0;
    menu.stick_wait -= time.delta_secs();
    for p in &pads {
        up |= p.just_pressed(GamepadButton::DPadUp);
        down |= p.just_pressed(GamepadButton::DPadDown);
        left |= p.just_pressed(GamepadButton::DPadLeft);
        right |= p.just_pressed(GamepadButton::DPadRight);
        ok |= p.just_pressed(GamepadButton::South);
        cancel |= p.just_pressed(GamepadButton::East) || p.just_pressed(GamepadButton::Start);
        if p.just_pressed(GamepadButton::LeftTrigger) {
            tab_dir = -1;
        }
        if p.just_pressed(GamepadButton::RightTrigger) {
            tab_dir = 1;
        }
        let st = p.left_stick();
        if menu.stick_wait <= 0.0 && st.length() > 0.6 {
            if st.y.abs() > st.x.abs() {
                if st.y > 0.0 { up = true } else { down = true }
            } else if st.x < 0.0 {
                left = true
            } else {
                right = true
            }
            // Held: repeats, quicker after the first step
            menu.stick_wait = if menu.stick_wait < -0.05 { 0.32 } else { 0.11 };
        }
        if st.length() < 0.3 {
            menu.stick_wait = -1.0;
        }
    }
    let mut clicked = None;
    for (inter, item) in &buttons {
        match inter {
            Interaction::Hovered => menu.focus = item.index,
            Interaction::Pressed => {
                menu.focus = item.index;
                clicked = Some(item.index);
            }
            _ => {}
        }
    }
    let skip = |i: usize, m: &Menu| matches!(m.items[i], Item::Tab(_));
    // The title, car and circuit screens step sideways through what the bar shows
    let carousel = matches!(menu.screen, Screen::Main | Screen::Career | Screen::Car | Screen::Track);
    let mut step = 0;
    for (inter, e) in &sides {
        if *inter == Interaction::Pressed {
            step = e.0;
        }
    }
    if carousel && step == 0 {
        if left || up {
            step = -1;
        } else if right || down {
            step = 1;
        }
    }
    if carousel {
        if step != 0 {
            let mut f = menu.focus;
            for _ in 0..n {
                f = (f as i32 + step).rem_euclid(n as i32) as usize;
                if !matches!(menu.items[f], Item::Back | Item::Tab(_)) {
                    break;
                }
            }
            menu.focus = f;
        }
        up = false;
        down = false;
        left = false;
        right = false;
    }
    if up || down {
        let mut f = menu.focus;
        for _ in 0..n {
            f = if up { (f + n - 1) % n } else { (f + 1) % n };
            if !skip(f, &menu) {
                break;
            }
        }
        menu.focus = f;
    }
    if let Screen::Settings(t) | Screen::PauseSettings(t) = menu.screen {
        let i = TABS.iter().position(|x| *x == t).unwrap_or(0) as i32;
        let dir = if tab_dir != 0 {
            tab_dir
        } else if matches!(menu.items[menu.focus], Item::Back | Item::Tab(_)) && (left || right) {
            if left { -1 } else { 1 }
        } else {
            0
        };
        if dir != 0 {
            let nt = TABS[((i + dir).rem_euclid(4)) as usize];
            menu.screen = match menu.screen {
                Screen::PauseSettings(_) => Screen::PauseSettings(nt),
                _ => Screen::Settings(nt),
            };
            return;
        }
    }
    if left || right {
        if let Item::Setting(k) = menu.items[menu.focus] {
            change(k, &mut settings, if left { -1 } else { 1 });
            menu.live_changed = true;
        }
    }
    let chosen = if ok { Some(menu.focus) } else { clicked };
    if let Some(i) = chosen {
        let item = menu.items[i].clone();
        activate(&item, &mut menu, &mut settings, &mut next, &mut paused, &mut exit, &mut drive_cmd);
    } else if cancel {
        back(&mut menu, &mut paused);
    }
    if menu.live_changed {
        menu.live_changed = false;
        settings.save();
    }
}

/// The text: names, values and the car's sheet
#[allow(clippy::type_complexity)]
fn refresh(
    menu: Res<Menu>,
    settings: Res<Settings>,
    records: Res<crate::modes::Records>,
    mut labels: Query<(&ItemLabel, &mut Text), (Without<ValueText>, Without<Detail>)>,
    mut values: Query<(&ValueText, &mut Text), (Without<ItemLabel>, Without<Detail>)>,
    mut details: Query<(&Detail, &mut Text), (Without<ItemLabel>, Without<ValueText>)>,
) {
    let set = |t: &mut Text, s: String| {
        if t.0 != s {
            t.0 = s;
        }
    };
    let big = false;
    for (l, mut t) in &mut labels {
        if let Some(it) = menu.items.get(l.0) {
            let name = row(it, &settings).0;
            set(&mut t, if big { name.to_uppercase() } else { name });
        }
    }
    for (v, mut t) in &mut values {
        if let Some(it) = menu.items.get(v.0) {
            let s = match row(it, &settings).1 {
                Control::Chevron(s) | Control::Choice(s) | Control::Slider(_, s) => s,
                Control::Check(on, s) => {
                    if on {
                        format!("{s}   ✓")
                    } else {
                        s
                    }
                }
                _ => String::new(),
            };
            set(&mut t, s);
        }
    }
    let car = match menu.items.get(menu.focus) {
        Some(Item::PickCar(i)) => &cars()[*i],
        _ => car_info(&settings.car),
    };
    let track = track_info(&menu.previewed_track().unwrap_or_else(|| settings.track.clone()));
    for (d, mut t) in &mut details {
        let s = match d {
            Detail::Headline => match menu.items.get(menu.focus) {
                Some(Item::Drive) => "Time Attack".into(),
                Some(Item::Go(Screen::Career)) => "Carreira".into(),
                Some(Item::Soon(n)) => n.to_string(),
                Some(Item::Go(Screen::Car)) => "Carro".into(),
                Some(Item::Go(Screen::Track)) => "Pista".into(),
                Some(Item::Go(_)) => "Ajustes".into(),
                _ => "Sair".into(),
            },
            Detail::Subhead => match menu.items.get(menu.focus) {
                Some(Item::Drive) => {
                    let rec = records.best(&settings.car, &settings.track).map(|l| format!("   ·   recorde {}", crate::fmt_time(Some(l.time)))).unwrap_or_default();
                    format!("{} em {}{}", car_info(&settings.car).name, track_name(&settings.track), rec)
                }
                Some(Item::Go(Screen::Career)) => {
                    let medals = (0..crate::modes::EVENTS.len()).filter(|k| crate::modes::medal(*k, records.career(*k)).is_some()).count();
                    format!("{} eventos   ·   {} medalhas", crate::modes::EVENTS.len(), medals)
                }
                Some(Item::Soon(_)) => "Em breve, numa próxima versão".into(),
                Some(Item::Go(Screen::Car)) => format!("{}  ·  {}", car_info(&settings.car).name, car_info(&settings.car).class),
                Some(Item::Go(Screen::Track)) => track_name(&settings.track),
                Some(Item::Go(_)) => "Pilotagem, DualSense, áudio, vídeo e câmera".into(),
                _ => "Fechar o jogo".into(),
            },
            Detail::EventName | Detail::EventPlace | Detail::EventBlurb | Detail::EventTarget(_) | Detail::EventMine => {
                let k = match menu.items.get(menu.focus) {
                    Some(Item::Event(k)) => *k,
                    _ => 0,
                };
                let e = &crate::modes::EVENTS[k];
                let mine = records.career(k);
                let open = crate::modes::unlocked(&records, k);
                match d {
                    Detail::EventName => e.name.into(),
                    Detail::EventPlace => format!("EVENTO {}   ·   {}   ·   {}", k + 1, car_info(e.car).name.to_uppercase(), track_name(e.track).to_uppercase()),
                    Detail::EventBlurb => if open { e.blurb.into() } else { format!("Bloqueado: ganhe uma medalha em “{}” para abrir.", crate::modes::EVENTS[k - 1].name) },
                    Detail::EventTarget(m) => format!("{}   {}", crate::modes::MEDALS[*m], crate::fmt_time(Some(e.targets[*m]))),
                    _ => match (mine, crate::modes::medal(k, mine)) {
                        (Some(t), Some(m)) => format!("Seu melhor  {}   ·   {}", crate::fmt_time(Some(t)), crate::modes::MEDALS[m]),
                        (Some(t), None) => format!("Seu melhor  {}   ·   sem medalha", crate::fmt_time(Some(t))),
                        _ => if open { "Ainda não corrido".into() } else { "Bloqueado".into() },
                    },
                }
            }
            Detail::Class => car.class.to_uppercase(),
            Detail::Name => car.name.into(),
            Detail::Stat(k, true) => car.stats[*k].0.into(),
            Detail::Stat(k, false) => car.stats[*k].1.into(),
            Detail::Specs => car.specs.into(),
            Detail::Behaviour => car.behaviour.into(),
            Detail::TrackName => track.name.clone(),
            Detail::TrackPlace => track.place.to_uppercase(),
            Detail::TrackStat(0, true) => if track.length_km > 0.0 { format!("{:.2} km", track.length_km).replace('.', ",") } else { "—".into() },
            Detail::TrackStat(0, false) => "extensão".into(),
            Detail::TrackStat(1, true) => if track.turns > 0 { track.turns.to_string() } else { "—".into() },
            Detail::TrackStat(1, false) => "curvas".into(),
            Detail::TrackStat(_, true) => if track.direction.is_empty() { "—".into() } else if track.direction.contains("anti") { "anti-horário".into() } else { "horário".into() },
            Detail::TrackStat(_, false) => "sentido".into(),
            Detail::TrackText => track.description.clone(),
            Detail::Sector(k) => match track.sectors.get(*k) {
                Some(m) => format!("Setor {}   {:.2} km", k + 1, m / 1000.0).replace('.', ","),
                None => String::new(),
            },
            Detail::SectorTurns(k) => track.sector_turns.get(*k).cloned().unwrap_or_default(),
            Detail::Model => {
                if crate::car_model::cars_dir().join(car.id).join("car.json").exists() {
                    "Modelo 3D importado".into()
                } else {
                    "Modelo 3D ainda não importado: usa um corpo provisório".into()
                }
            }
        };
        set(&mut t, s);
    }
}

fn mix(a: Color, b: Color, t: f32) -> Color {
    let (a, b) = (a.to_srgba(), b.to_srgba());
    Color::srgba(a.red + (b.red - a.red) * t, a.green + (b.green - a.green) * t, a.blue + (b.blue - a.blue) * t, a.alpha + (b.alpha - a.alpha) * t)
}

/// Everything eases: the screen slides up and fades in, the focus glides, switches slide, sliders fill
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn animate(
    time: Res<Time>,
    menu: Res<Menu>,
    settings: Res<Settings>,
    mut items: Query<(&mut MenuItem, &mut BackgroundColor, &mut UiTransform, Option<&mut BoxShadow>), (Without<Enter>, Without<ToggleTrack>, Without<Backdrop>)>,
    mut enter: Query<(&mut Enter, &mut UiTransform), Without<MenuItem>>,
    mut backdrop: Query<(&mut Backdrop, &mut BackgroundColor), (Without<MenuItem>, Without<ToggleTrack>)>,
    mut tracks: Query<(&mut ToggleTrack, &mut BackgroundColor), (Without<MenuItem>, Without<Backdrop>)>,
    mut knobs: Query<(&ToggleKnob, &mut Node), (Without<SliderFill>, Without<Underline>)>,
    mut fills: Query<(&mut SliderFill, &mut Node), (Without<ToggleKnob>, Without<Underline>)>,
    mut lines: Query<(&Underline, &mut Node), (Without<ToggleKnob>, Without<SliderFill>)>,
    mut strip_labels: Query<(&StripLabel, &mut TextColor)>,
) {
    let dt = time.delta_secs();
    // A critically damped spring's feel: fast to start, soft to land
    let ease = |rate: f32| 1.0 - (-dt * rate).exp();
    let current_tab = match menu.screen {
        Screen::Settings(t) | Screen::PauseSettings(t) => Some(t),
        _ => None,
    };
    for (mut it, mut bg, mut tr, shadow) in &mut items {
        let target = if it.index == menu.focus { 1.0 } else { 0.0 };
        it.focus += (target - it.focus) * ease(18.0);
        let f = it.focus;
        match it.style {
            RowStyle::Row => {
                bg.0 = mix(Color::NONE, ROW_FOCUS, f);
            }
            RowStyle::Primary => {
                bg.0 = mix(ACCENT, Color::srgb(0.6, 0.92, 1.0), f);
                tr.scale = Vec2::splat(1.0 + 0.035 * f);
                if let Some(mut sh) = shadow {
                    if let Some(s) = sh.0.first_mut() {
                        s.color = Color::srgba(0.25, 0.8, 1.0, 0.6 * f);
                    }
                }
            }
            RowStyle::Segment => {
                let _ = current_tab;
                bg.0 = mix(Color::NONE, Color::srgba(1.0, 1.0, 1.0, 0.08), f);
            }
            RowStyle::Link => {
                bg.0 = mix(Color::NONE, ACCENT.with_alpha(0.16), f);
            }
            RowStyle::Strip => {
                bg.0 = mix(STRIP_IDLE, Color::srgba(1.0, 1.0, 1.0, 0.07), f);
                tr.translation = Val2::px(0.0, -10.0 * f);
            }
            RowStyle::Line => {
                bg.0 = mix(Color::NONE, Color::srgba(1.0, 1.0, 1.0, 0.07), f);
                tr.translation = Val2::px(10.0 * f, 0.0);
            }
            RowStyle::Big => {
                // The bar sweeps in from the left and the entry slides right, like a car passing
                bg.0 = mix(Color::NONE, ACCENT.with_alpha(0.92), f);
                tr.translation = Val2::px(18.0 * f, 0.0);
            }
        }
    }
    let focus: std::collections::HashMap<usize, f32> = items.iter().map(|(it, ..)| (it.index, it.focus)).collect();
    for (u, mut n) in &mut lines {
        n.width = Val::Percent(focus.get(&u.0).copied().unwrap_or(0.0) * 100.0);
    }
    for (l, mut c) in &mut strip_labels {
        c.0 = mix(TERTIARY, LABEL, focus.get(&l.0).copied().unwrap_or(0.0));
    }
    for (mut e, mut tr) in &mut enter {
        e.0 = (e.0 + dt / 0.3).min(1.0);
        let k = 1.0 - (1.0 - e.0).powi(4);
        tr.translation = Val2::px((1.0 - k) * -70.0, 0.0);
        tr.scale = Vec2::ONE;
    }
    for (mut b, mut bg) in &mut backdrop {
        b.0 = (b.0 + dt / 0.3).min(1.0);
        let a = bg.0.alpha();
        if a < 0.999 {
            bg.0 = bg.0.with_alpha(0.62 * b.0);
        }
    }
    let on = |i: usize| -> Option<(bool, f32)> {
        match menu.items.get(i).map(|it| row(it, &settings).1) {
            Some(Control::Toggle(b)) => Some((b, 0.0)),
            Some(Control::Slider(f, _)) => Some((false, f)),
            _ => None,
        }
    };
    for (mut t, mut bg) in &mut tracks {
        if let Some((b, _)) = on(t.0) {
            let target = if b { 1.0 } else { 0.0 };
            t.1 += (target - t.1) * ease(16.0);
            bg.0 = mix(FILL, GREEN, t.1);
        }
    }
    let toggles: std::collections::HashMap<usize, f32> = tracks.iter().map(|(t, _)| (t.0, t.1)).collect();
    for (k, mut n) in &mut knobs {
        if let Some(t) = toggles.get(&k.0) {
            n.left = Val::Px(2.0 + 20.0 * t);
        }
    }
    for (mut s, mut n) in &mut fills {
        if let Some((_, f)) = on(s.0) {
            s.1 += (f.clamp(0.0, 1.0) - s.1) * ease(20.0);
            n.width = Val::Percent(s.1 * 100.0);
        }
    }
}

/// `MONZAIRE_MENU_SHOTS=<folder>`: a picture of every screen, then quit
fn menu_shots(mut commands: Commands, time: Res<Time>, mut menu: ResMut<Menu>, mut step: Local<(u32, f64)>, mut exit: MessageWriter<AppExit>) {
    let Ok(dir) = std::env::var("MONZAIRE_MENU_SHOTS") else { return };
    let screens = [
        (Screen::Main, 0),
        (Screen::Main, 1),
        (Screen::Main, 2),
        (Screen::Career, 9),
        (Screen::Car, 9),
        (Screen::Track, 9),
        (Screen::Settings(Tab::Driving), 9),
        (Screen::Settings(Tab::Graphics), 9),
    ];
    let now = time.elapsed_secs_f64();
    if step.1 == 0.0 {
        step.1 = now + 2.0;
        return;
    }
    if now < step.1 {
        return;
    }
    let k = step.0 as usize;
    if k > 0 {
        let _ = std::fs::create_dir_all(&dir);
        let path = std::path::Path::new(&dir).join(format!("menu-{:02}.png", k - 1));
        commands.spawn(bevy::render::view::screenshot::Screenshot::primary_window()).observe(bevy::render::view::screenshot::save_to_disk(path));
    }
    if k > screens.len() {
        exit.write(AppExit::Success);
        return;
    }
    if k < screens.len() {
        menu.screen = screens[k].0;
        if screens[k].1 < 9 && menu.built == Some(screens[k].0) {
            menu.focus = screens[k].1;
        }
    }
    step.0 += 1;
    step.1 = now + 2.5;
}

/// The menu's 2D camera goes when a session starts
pub fn leave_menu(mut commands: Commands, cams: Query<Entity, With<MenuCamera>>) {
    for e in &cams {
        commands.entity(e).despawn();
    }
}

/// The glass sheen drifts; the streaks fly across and go
fn shimmer(mut commands: Commands, time: Res<Time>, mut glass: Query<(&LiquidGlass, &mut BackgroundGradient), Without<Streak>>, mut streaks: Query<(Entity, &mut Streak, &mut UiTransform)>) {
    let t = time.elapsed_secs();
    for (g, mut bg) in &mut glass {
        if let Some(Gradient::Linear(l)) = bg.0.first_mut() {
            l.angle = g.0 + (t * 0.35 + g.0).sin() * 0.35;
        }
    }
    for (e, mut s, mut tr) in &mut streaks {
        s.0 += time.delta_secs() / 0.55;
        let k = s.0.clamp(0.0, 1.0);
        let eased = 1.0 - (1.0 - k).powi(3);
        tr.translation = Val2::percent(-120.0 + eased * 420.0, 0.0);
        if s.0 >= 1.0 {
            commands.entity(e).despawn();
        }
    }
}

/// The system UI face once it is read (start-up order can spawn text before it)
pub fn ui_font() -> Option<Handle<Font>> {
    UI_FONT.get().cloned()
}
