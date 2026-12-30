//! The menus: the title screen (drive, car, circuit, settings, quit), the car and circuit pickers with what each car
//! is and how it behaves, the settings in tabs (driving aids, the DualSense, audio and video, camera and HUD), and the
//! pause menu in a session. Mouse, keyboard (arrows, Enter, Esc) and controller (D-pad or stick, X to choose, O back,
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
    pub fullscreen: bool,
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
    pub traffic_density: i32,
    pub night: bool,
    /// The HUD's look: "neon", "classic" or "f1"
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
            fullscreen: true,
            quality: 3,
            shadow_q: 4,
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
            traffic_density: 1,
            night: false,
            hud_style: "f1".into(),
        }
    }
}

fn settings_path() -> PathBuf {
    crate::paths::settings_path()
}

impl Settings {
    pub fn load() -> Self {
        let mut s = Self::default();
        if let Some(v) = std::fs::read_to_string(settings_path()).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) {
            s.apply_json(&v);
            // A named preset is read again from its definition, so a lighter Ultra reaches saved settings too
            if (0..=4).contains(&s.quality) {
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
        // Fall back gracefully on clean installs where optional imported cars/tracks are absent
        if !cars().iter().any(|c| c.id == s.car) {
            s.car = "m3-g80".into();
        }
        if !track_list().iter().any(|t| t.id == s.track) {
            s.track = if track_list().iter().any(|t| t.id == "rodovia-anel") {
                "rodovia-anel".into()
            } else {
                "rise".into()
            };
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
            "volume": self.volume, "fullscreen": self.fullscreen, "quality": self.quality, "shadowQ": self.shadow_q, "aa": self.aa, "bloom": self.bloom,
            "motionBlur": self.motion_blur, "reflections": self.reflections, "fog": self.fog, "speedFx": self.speed_fx,
            "camera": self.camera, "fovOffset": self.fov_offset, "hud": self.hud, "help": self.help, "kmh": self.kmh,
            "hudMap": self.hud_map, "hudRadar": self.hud_radar, "hudTyres": self.hud_tyres, "hudGmeter": self.hud_gmeter,
            "hudPedals": self.hud_pedals, "hudMotion": self.hud_motion, "hudScale": self.hud_scale, "hudAccent": self.hud_accent, "hudOpacity": self.hud_opacity,
            "raceOpponents": self.race_opponents, "raceLaps": self.race_laps, "raceSkill": self.race_skill, "raceGrid": self.race_grid,
            "trafficDensity": self.traffic_density, "night": self.night, "hudPanel": self.hud_style,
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
        b("fullscreen", &mut self.fullscreen);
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
        i("trafficDensity", &mut self.traffic_density);
        b("night", &mut self.night);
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
            4 => (4, 2, true, true), // Cinema Ultra: 4K shadows, MSAA 4x, high bloom, 8-sample motion blur, 2x reflections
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
    CarInfo {
        id: "m3-g80",
        name: "M3 Competition (G80)",
        class: "Sedã esportivo",
        stats: [("510 cv", "S58 biturbo"), ("1805 kg", "com piloto"), ("300 km/h", "velocidade máxima")],
        specs: "3,0 seis cilindros em linha biturbo · tração traseira · câmbio M Steptronic 8 marchas · Active M Diff",
        behaviour: "Forte desde 2750 rpm com 650 Nm planos. Aliviar o pé ou reduzir marcha dispara os estralos reais do escapamento S58. Perfeito para costurar o tráfego da rodovia ou atacar curvas com traseira viva e ABS de rua.",
    },
    CarInfo {
        id: "gt3-296",
        name: "GT3 296",
        class: "GT3",
        stats: [("600 cv", "3,0 V6 biturbo"), ("1330 kg", "com piloto"), ("290 km/h", "velocidade máxima")],
        specs: "3,0 V6 biturbo central-traseiro · tração traseira · câmbio sequencial de 6 marchas · ABS e TC de GT3",
        behaviour: "Motor central leve e ágil na entrada de curva: aponta rápido no ápice e o biturbo enche cedo na saída. ABS e controle de tração ajudam nas freadas fortes, mas exigir demais da traseira pede correção rápida.",
    },
];

static CAR_LIST: std::sync::OnceLock<Vec<CarInfo>> = std::sync::OnceLock::new();

/// The cars: the game's own, then every converted one (user folder overrides bundled)
pub fn cars() -> &'static [CarInfo] {
    CAR_LIST.get_or_init(|| {
        let leak = |s: String| -> &'static str { Box::leak(s.into_boxed_str()) };
        let mut out: Vec<CarInfo> = OWN_CARS.iter().map(|c| CarInfo { ..*c }).collect();
        for (id, path) in crate::paths::all_car_dirs() {
            if out.iter().any(|c| c.id == id) {
                continue;
            }
            let m: Value = std::fs::read_to_string(path.join("car.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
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

/// The circuits: bundled and imported tracks (user overrides bundled), then the built-in RISE Motordrome
pub fn track_list() -> &'static [TrackInfo] {
    TRACKS.get_or_init(|| {
        let mut out = Vec::new();
        for (id, path) in crate::paths::all_track_dirs() {
            let data: Value = std::fs::read_to_string(path.join("track_data.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
            let m = &data["metadata"];
            let str_of = |k: &str| m[k].as_str().unwrap_or("").to_string();
            let name = m["shortName"].as_str().or(m["name"].as_str()).unwrap_or(&id).replace(" International Raceway", "");
            let place = [str_of("city"), str_of("country")].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" · ");
            let place = if place.is_empty() && m["highway"].as_bool() == Some(true) { "Rodovia expressa".into() } else { place };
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
    Costura,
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
            Tab::Pad => "Controle",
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
    TrafficDensity,
    Night,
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
    Fullscreen,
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
    StartCostura,
    Event(usize),
    Challenge,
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
    /// Settings opened from a tab: the focus lands on the tabs
    tab_focus: bool,
    /// Where the focus was in the title screen's buttons before it went to the challenge
    stack_focus: usize,
    /// An item just chosen (for its squash and click); `usize::MAX` for a small control
    pressed: Option<usize>,
    /// The item squashing this frame
    flash: Option<usize>,
    /// The news card showing, and how long it has shown
    news: usize,
    news_t: f32,
    /// The screenshot run's focus for the next screen
    shot_focus: Option<usize>,
}

impl Default for Menu {
    fn default() -> Self {
        Self {
            screen: Screen::Main,
            focus: 0,
            built: None,
            items: Vec::new(),
            live_changed: false,
            stick_wait: 0.0,
            mode: crate::modes::Mode::TimeAttack,
            tab_focus: false,
            stack_focus: 0,
            pressed: None,
            flash: None,
            news: 0,
            news_t: 0.0,
            shot_focus: None,
        }
    }
}

impl Menu {
    fn news_step(&mut self, dir: i32) {
        let n = news().len().max(1) as i32;
        self.news = ((self.news as i32 + dir).rem_euclid(n)) as usize;
        self.news_t = 0.0;
    }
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

mod kit;
use kit::*;

/// Shared embedded Inter font for the in-race HUD (identical on macOS, Windows and Linux).
static UI_FONT: std::sync::OnceLock<Handle<Font>> = std::sync::OnceLock::new();

fn load_font(mut fonts: ResMut<Assets<Font>>) {
    const INTER_TTF: &[u8] = include_bytes!("../assets/fonts/Inter.ttf");
    let _ = UI_FONT.set(fonts.add(Font::from_bytes(INTER_TTF.to_vec())));
}

pub fn font(size: f32, weight: FontWeight) -> TextFont {
    TextFont {
        font: FontSource::Handle(UI_FONT.get().cloned().unwrap_or_default()),
        font_size: FontSize::Px(size),
        weight,
        ..default()
    }
}

fn items_for(screen: Screen) -> Vec<Item> {
    let settings_items = |tab: Tab| -> Vec<Item> {
        let mut v: Vec<Item> = vec![Item::Back];
        v.extend(TABS.iter().map(|t| Item::Tab(*t)));
        let keys: &[Key] = match tab {
            Tab::Driving => &[Key::AutoGearbox, Key::Tc, Key::Abs, Key::BrakeBias, Key::DiffEntry, Key::DiffExit, Key::SteeringAssist],
            Tab::Pad => &[Key::AdaptiveTriggers, Key::TriggerStrength, Key::RumbleStrength, Key::HapticStrength, Key::EngineHaptics, Key::RevLeds, Key::Lightbar],
            Tab::Graphics => &[Key::Fullscreen, Key::Quality, Key::Shadows, Key::Aa, Key::Bloom, Key::MotionBlur, Key::Reflections, Key::Fog, Key::SpeedFx],
            Tab::AudioVideo => &[Key::Volume],
            Tab::CameraHud => &[Key::Camera, Key::Fov],
            Tab::Hud => &[Key::Hud, Key::HudStyle, Key::HudMap, Key::HudRadar, Key::HudTyres, Key::HudGmeter, Key::HudPedals, Key::HudMotion, Key::HudAccent, Key::HudScale, Key::HudOpacity, Key::Units, Key::Help],
        };
        v.extend(keys.iter().map(|k| Item::Setting(*k)));
        v
    };
    match screen {
        Screen::Main => vec![
            Item::Go(Screen::Costura),
            Item::Go(Screen::Race),
            Item::Drive,
            Item::Go(Screen::Career),
            Item::Go(Screen::Car),
            Item::Go(Screen::Track),
            Item::Go(Screen::Settings(Tab::Driving)),
            Item::Quit,
            Item::Challenge,
        ],
        Screen::Costura => vec![Item::Back, Item::StartCostura, Item::Setting(Key::TrafficDensity), Item::Setting(Key::Night)],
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
        Item::Drive => ("Treino livre".into(), None),
        Item::Go(Screen::Career) => ("Carreira".into(), Chevron(String::new())),
        Item::Go(Screen::Costura) => ("Rodovia".into(), Chevron(String::new())),
        Item::Go(Screen::Race) => ("Corrida".into(), Chevron(String::new())),
        Item::StartRace => ("Largar!".into(), None),
        Item::StartCostura => ("Acelerar na rodovia!".into(), None),
        Item::Event(k) => (crate::modes::EVENTS[*k].name.to_string(), None),
        Item::Challenge => ("Aceitar desafio".into(), None),
        Item::Go(Screen::Car) => ("Garagem".into(), Chevron(car_info(&s.car).name.into())),
        Item::Go(Screen::Track) => ("Pistas".into(), Chevron(track_name(&s.track))),
        Item::Go(_) => ("Ajustes".into(), Chevron(String::new())),
        Item::Quit => ("Sair".into(), None),
        Item::Resume => ("Continuar".into(), None),
        Item::Restart => ("Reiniciar do grid".into(), None),
        Item::BackToMenu => ("Trocar carro ou pista".into(), Chevron(String::new())),
        Item::PickCar(i) => (cars()[*i].name.into(), Choice(cars()[*i].class.into())),
        Item::PickTrack(id) => (track_name(id), Choice(track_info(id).place.clone())),
        Item::Tab(t) => (t.label().into(), None),
        Item::Back => ("Voltar".into(), None),
        Item::Setting(k) => {
            let slider = |v: f32, max: f32| Slider(v / max, pct(v));
            let (name, c) = match k {
                Key::RaceOpponents => ("Rivais", Choice(format!("{} carros", s.race_opponents))),
                Key::RaceLaps => ("Voltas", Choice(if s.race_laps == 1 { "1 volta".into() } else { format!("{} voltas", s.race_laps) })),
                Key::RaceSkill => ("Nível da IA", Choice(format!("{}  ·  {}", s.race_skill, match s.race_skill { 0..=40 => "iniciante", 41..=65 => "amador", 66..=85 => "profissional", _ => "lenda" }))),
                Key::RaceGrid => ("Sua largada", Choice(match s.race_grid.as_str() { "front" => "Pole position", "middle" => "Meio do grid", "random" => "Sorteada", _ => "Último lugar" }.into())),
                Key::TrafficDensity => ("Tráfego", Choice(crate::rodovia::density_name(s.traffic_density).into())),
                Key::Night => ("Rodovia à noite", Toggle(s.night)),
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
                Key::Fullscreen => ("Tela cheia (F11)", Toggle(s.fullscreen)),
                Key::Quality => ("Qualidade gráfica", Choice(["Baixa", "Média", "Alta", "Ultra", "Cinema Ultra", "Personalizada"][s.quality.clamp(0, 5) as usize].into())),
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
                Key::HudStyle => ("Estilo do painel", Choice(match s.hud_style.as_str() { "dark" => "Dark Fantasy".into(), "neon" => "Moderno".into(), "f1" => "Monoposto".into(), _ => "Clássico".into() })),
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

/// Step a setting left (−1) or right (+1); Enter / X on a toggle flips it
fn change(k: Key, s: &mut Settings, dir: i32) {
    let stepi = |v: &mut i32, lo: i32, hi: i32| *v = (*v + dir).clamp(lo, hi);
    let stepf = |v: &mut f32, step: f32, lo: f32, hi: f32| *v = (((*v + dir as f32 * step) / step).round() * step).clamp(lo, hi);
    match k {
        Key::HudStyle => s.hud_style = match s.hud_style.as_str() { "f1" => "dark".into(), "dark" => "classic".into(), "classic" => "neon".into(), _ => "f1".into() },
        Key::RaceOpponents => stepi(&mut s.race_opponents, 1, 15),
        Key::RaceLaps => stepi(&mut s.race_laps, 1, 50),
        Key::RaceSkill => s.race_skill = (s.race_skill + dir * 5).clamp(0, 100),
        Key::RaceGrid => {
            let opts = ["back", "middle", "front", "random"];
            let i = opts.iter().position(|o| *o == s.race_grid).unwrap_or(0) as i32;
            s.race_grid = opts[((i + dir).rem_euclid(4)) as usize].into();
        }
        Key::TrafficDensity => stepi(&mut s.traffic_density, 0, 3),
        Key::Night => s.night = !s.night,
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
        Key::Fullscreen => s.fullscreen = !s.fullscreen,
        Key::Quality => s.set_quality((s.quality.min(4) + dir).clamp(0, 4)),
        Key::Shadows => {
            stepi(&mut s.shadow_q, 0, 4);
            s.quality = 5;
        }
        Key::Aa => {
            stepi(&mut s.aa, 0, 2);
            s.quality = 5;
        }
        Key::Bloom => {
            s.bloom = !s.bloom;
            s.quality = 5;
        }
        Key::MotionBlur => {
            s.motion_blur = !s.motion_blur;
            s.quality = 5;
        }
        Key::Reflections => {
            s.reflections = !s.reflections;
            s.quality = 5;
        }
        Key::Fog => {
            s.fog = !s.fog;
            s.quality = 5;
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

// ---------------------------------------------------------------------------------------------------------------------
// The look: building a screen
// ---------------------------------------------------------------------------------------------------------------------

/// A focusable item: its index, how far its focus has come (0..1) and how it looks
#[derive(Component)]
struct MenuItem {
    index: usize,
    focus: f32,
    style: RowStyle,
}

#[derive(Clone, Copy, PartialEq)]
enum RowStyle {
    /// A blade with a number (the title screen, the pause menu)
    Button,
    /// The volt blade that starts something
    Primary,
    /// A setting's line in a panel
    Line,
    /// A settings tab
    Tab,
    /// The way back
    Back,
    /// A card (car, circuit, event)
    Card,
}

/// The motion of a focusable thing: a springy slide and lift on focus, a squash on press
#[derive(Component, Default)]
struct Pop {
    x: f32,
    vx: f32,
    s: f32,
    vs: f32,
    press: f32,
    was: bool,
}

#[derive(Component)]
struct ItemLabel(usize);

/// A button's number (01, 02...)
#[derive(Component)]
struct ItemNum(usize);

#[derive(Component)]
struct ValueText(usize);

#[derive(Component)]
struct ToggleTrack(usize, f32);

#[derive(Component)]
struct ToggleKnob(usize);

#[derive(Component)]
struct SliderFill(usize, f32);

/// A ‹ or › beside a choice: click it to step the setting
#[derive(Component)]
struct Stepper(usize, i32);

/// A side of the card row: click to step left (-1) or right (1)
#[derive(Component)]
struct Edge(i32);

#[derive(Component)]
pub struct MenuCamera;

#[derive(Component)]
enum Detail {
    Headline,
    Subhead,
    EventName,
    EventPlace,
    EventBlurb,
    EventTarget(usize),
    EventMine,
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

/// The circuit's big drawing on the circuit screen
#[derive(Component)]
struct TrackMap;

/// A block that slides in when a screen opens: its clock (starts below 0 for a delay) and the side it comes from
#[derive(Component)]
struct Enter(f32, f32);

/// The veil over a paused session
#[derive(Component)]
struct Backdrop(f32);

fn radius(px: f32) -> BorderRadius {
    BorderRadius::all(Val::Px(px))
}

/// The one backing the in-race HUD uses: a soft dark haze that fades out before the edge
pub fn soft_fade(alpha: f32) -> BackgroundGradient {
    let d = |a: f32| Color::srgba(0.0, 0.004, 0.012, a);
    BackgroundGradient(vec![Gradient::Radial(RadialGradient::new(
        UiPosition::CENTER,
        RadialGradientShape::Ellipse(Val::Percent(62.0), Val::Percent(62.0)),
        vec![ColorStop::auto(d(alpha)), ColorStop::new(d(alpha * 0.7), Val::Percent(55.0)), ColorStop::auto(d(0.0))],
    ))])
}

#[allow(deprecated)]
fn item_bundle(index: usize, style: RowStyle, node: Node) -> impl Bundle {
    (MenuItem { index, focus: 0.0, style }, Pop { s: 1.0, ..default() }, Interaction::default(), node, UiTransform::IDENTITY)
}

/// A block that slides in from `from` (-1 left, 1 right) after `delay` seconds
fn enter(from: f32, delay: f32) -> (Enter, UiTransform) {
    (Enter(-delay, from), UiTransform { translation: Val2::px(4000.0 * from, 0.0), ..default() })
}

/// A numbered blade: the number, the name, and a note on the right
fn menu_button(p: &mut ChildSpawnerCommands, kit: &mut Kit, i: usize, num: usize, width: f32, delay: f32) {
    p.spawn((Node::default(), enter(-1.0, delay))).with_children(|w| {
        w.spawn(item_bundle(i, RowStyle::Button, Node { width: Val::Px(width), height: Val::Px(52.0), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: Val::Px(16.0), padding: UiRect::new(Val::Px(28.0), Val::Px(28.0), Val::Px(5.0), Val::Px(0.0)), ..default() }))
            .with_children(|b| {
                blade(b, kit, 14.0, SHADE, VOLT, 5.0, 1.0, BladeOf(i));
                b.spawn((ItemNum(i), big(format!("{num:02}"), 18.0, VOLT), Node { width: Val::Px(24.0), ..default() }));
                b.spawn((ItemLabel(i), big("", 32.0, TEXT), TextLayout::no_wrap()));
                b.spawn(Node { flex_grow: 1.0, ..default() });
                b.spawn((ValueText(i), txt("", 14.0, FontWeight::SEMIBOLD, SUB), TextLayout::no_wrap()));
            });
    });
}

/// The volt blade that starts something
fn primary(p: &mut ChildSpawnerCommands, kit: &mut Kit, i: usize, width: Val) {
    p.spawn(item_bundle(i, RowStyle::Primary, Node { width, height: Val::Px(62.0), flex_direction: FlexDirection::Row, justify_content: JustifyContent::Center, align_items: AlignItems::Center, column_gap: Val::Px(14.0), padding: UiRect::top(Val::Px(6.0)), ..default() }))
        .with_children(|b| {
            blade(b, kit, 18.0, VOLT, Color::srgb(1.0, 1.0, 1.0), 0.0, 1.0, BladeOf(i));
            b.spawn((ItemLabel(i), big("", 34.0, INK), TextLayout::no_wrap()));
            b.spawn(big("›››", 34.0, INK));
        });
}

fn back_button(p: &mut ChildSpawnerCommands, kit: &mut Kit, i: usize) {
    p.spawn(item_bundle(i, RowStyle::Back, Node { height: Val::Px(40.0), align_self: AlignSelf::FlexStart, flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: Val::Px(8.0), padding: UiRect::new(Val::Px(18.0), Val::Px(22.0), Val::Px(5.0), Val::Px(0.0)), ..default() }))
        .with_children(|b| {
            blade(b, kit, 12.0, SHADE, VOLT, 0.0, 1.0, BladeOf(i));
            b.spawn((ItemNum(i), big("‹", 28.0, VOLT)));
            b.spawn((ItemLabel(i), big("", 24.0, TEXT)));
        });
}

/// A screen's name: a volt dash and where it sits, the name big under it
fn title(p: &mut ChildSpawnerCommands, crumb: &str, name: &str, size: f32) {
    p.spawn(Node { flex_direction: FlexDirection::Column, ..default() }).with_children(|t| {
        t.spawn(Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: Val::Px(10.0), ..default() }).with_children(|r| {
            r.spawn((Node { width: Val::Px(34.0), height: Val::Px(4.0), ..default() }, BackgroundColor(VOLT)));
            r.spawn(big(crumb.to_uppercase(), 18.0, VOLT));
        });
        t.spawn(big(name.to_uppercase(), size, TEXT));
    });
}

/// The top of a sub-screen: the way back and the screen's name
fn top_bar(root: &mut ChildSpawnerCommands, kit: &mut Kit, back: Option<usize>, crumb: &str, name: &str) {
    root.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(56.0), top: Val::Px(30.0), flex_direction: FlexDirection::Column, row_gap: Val::Px(14.0), ..default() }, enter(-1.0, 0.0))).with_children(|c| {
        if let Some(i) = back {
            back_button(c, kit, i);
        }
        title(c, crumb, name, 76.0);
    });
}

/// A glass panel
fn panel(node: Node) -> impl Bundle {
    glass(Node { flex_direction: FlexDirection::Column, padding: UiRect::all(Val::Px(22.0)), row_gap: Val::Px(10.0), ..node })
}

/// A small heading inside a panel: a volt word with a hairline running after it
fn section(p: &mut ChildSpawnerCommands, s: &str, colour: Color) {
    p.spawn(Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: Val::Px(10.0), margin: UiRect::top(Val::Px(4.0)), ..default() }).with_children(|r| {
        r.spawn(big(s.to_uppercase(), 18.0, colour));
        r.spawn((Node { height: Val::Px(1.0), flex_grow: 1.0, ..default() }, BackgroundColor(HAIR)));
    });
}

/// A figure in a box: the value big, what it is under it
fn chip(p: &mut ChildSpawnerCommands, value: impl Bundle, label: impl Bundle, accent: Color) {
    p.spawn((Node { flex_direction: FlexDirection::Column, padding: UiRect::new(Val::Px(12.0), Val::Px(10.0), Val::Px(8.0), Val::Px(8.0)), flex_grow: 1.0, flex_basis: Val::Px(0.0), border: UiRect::left(Val::Px(3.0)), ..default() }, BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.05)), BorderColor::all(accent))).with_children(|st| {
        st.spawn(value);
        st.spawn(label);
    });
}

/// The settings as lines in a panel: the focused line lights up with a volt edge
fn setting_lines(parent: &mut ChildSpawnerCommands, kit: &mut Kit, rows: &[(usize, Item)], s: &Settings) {
    for (i, item) in rows {
        let (_, control) = row(item, s);
        parent
            .spawn((
                item_bundle(*i, RowStyle::Line, Node { flex_direction: FlexDirection::Row, justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, min_height: Val::Px(44.0), padding: UiRect::axes(Val::Px(16.0), Val::Px(2.0)), column_gap: Val::Px(16.0), border: UiRect::left(Val::Px(3.0)), ..default() }),
                BackgroundColor(Color::NONE),
                BorderColor::all(Color::NONE),
            ))
            .with_children(|r| {
                r.spawn((ItemLabel(*i), txt("", 16.0, FontWeight::SEMIBOLD, TEXT)));
                control_view(r, kit, *i, control);
            });
    }
}

#[allow(deprecated)]
fn small_button(p: &mut ChildSpawnerCommands, extra: impl Bundle, s: &str) {
    p.spawn((extra, Interaction::default(), Node { width: Val::Px(30.0), height: Val::Px(30.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, padding: UiRect::top(Val::Px(4.0)), border: UiRect::all(Val::Px(1.0)), border_radius: radius(3.0), ..default() }, BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.06)), BorderColor::all(HAIR))).with_children(|s2| {
        s2.spawn(big(s, 24.0, TEXT));
    });
}

/// A line's value: a chevron, a ‹ choice ›, a switch or a slider
fn control_view(r: &mut ChildSpawnerCommands, _kit: &mut Kit, i: usize, control: Control) {
    r.spawn(Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: Val::Px(10.0), ..default() }).with_children(|v| match control {
        Control::None => {}
        Control::Chevron(_) => {
            v.spawn((ValueText(i), txt("", 15.0, FontWeight::MEDIUM, SUB)));
            v.spawn(big("›", 26.0, VOLT));
        }
        Control::Choice(_) => {
            small_button(v, Stepper(i, -1), "‹");
            v.spawn((ValueText(i), txt("", 15.0, FontWeight::SEMIBOLD, TEXT), Node { min_width: Val::Px(160.0), justify_content: JustifyContent::Center, ..default() }, TextLayout::justify(Justify::Center)));
            small_button(v, Stepper(i, 1), "›");
        }
        Control::Toggle(on) => {
            let t = if on { 1.0 } else { 0.0 };
            v.spawn((ToggleTrack(i, t), Node { width: Val::Px(48.0), height: Val::Px(24.0), border_radius: radius(12.0), ..default() }, BackgroundColor(if on { VOLT } else { TRACK }))).with_children(|tr| {
                tr.spawn((ToggleKnob(i), Node { position_type: PositionType::Absolute, top: Val::Px(3.0), left: Val::Px(3.0 + 24.0 * t), width: Val::Px(18.0), height: Val::Px(18.0), border_radius: radius(9.0), ..default() }, BackgroundColor(if on { INK } else { TEXT })));
            });
        }
        Control::Slider(f, _) => {
            v.spawn((Node { width: Val::Px(180.0), height: Val::Px(6.0), overflow: Overflow::clip(), ..default() }, BackgroundColor(TRACK))).with_children(|tr| {
                tr.spawn((SliderFill(i, f), Node { width: Val::Percent(f * 100.0), height: Val::Percent(100.0), ..default() }, BackgroundColor(VOLT)));
            });
            v.spawn((ValueText(i), txt("", 15.0, FontWeight::SEMIBOLD, TEXT), Node { width: Val::Px(54.0), ..default() }, TextLayout::justify(Justify::Right)));
        }
    });
}

/// The controls, small, at the bottom right
fn hints(parent: &mut ChildSpawnerCommands, screen: Screen, veil: bool) {
    let t = match screen {
        Screen::Main => "↑↓ ESCOLHER    → DESAFIO    L1 R1 NOVIDADES    ENTER / X ABRIR",
        Screen::Car | Screen::Track | Screen::Career => "‹ › TROCAR    ENTER / X ESCOLHER    ESC / O VOLTAR",
        Screen::Pause => "↑↓ ESCOLHER    ENTER / X CONFIRMAR    ESC / O VOLTAR À PISTA",
        _ => "↑↓ NAVEGAR    ‹ › AJUSTAR    L1 R1 ABAS    ESC / O VOLTAR",
    };
    parent
        .spawn(Node { position_type: PositionType::Absolute, right: Val::Px(56.0), bottom: Val::Px(if veil { 24.0 } else { 50.0 }), ..default() })
        .with_children(|h| {
            h.spawn(txt(t, 12.0, FontWeight::BOLD, DIM));
        });
}

/// The ticker along the bottom, as on a racing broadcast: a live badge and the tips running by
#[derive(Component)]
struct Ticker(f32);

#[derive(Component)]
struct LiveDot;

const TICKS: [&str; 10] = [
    "Freie em linha reta e solte o freio aos poucos ao entrar na curva",
    "Pneu frio escorrega: dê uma volta firme antes de atacar",
    "Troque de câmera com C ou Triângulo durante a corrida",
    "A zebra alta desequilibra o carro: use só a parte baixa",
    "Atrás de outro carro você ganha vácuo na reta e perde pressão na curva",
    "Na saída lenta, acelere só quando o volante já estiver voltando",
    "Sem ABS? Module o freio: roda travada não vira",
    "O desafio da semana muda toda segunda-feira",
    "Esc ou Options pausa a sessão a qualquer momento",
    "Gatilhos adaptativos endurecem com a pressão do freio",
];

fn ticker(root: &mut ChildSpawnerCommands, kit: &mut Kit) {
    root.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(0.0), right: Val::Px(0.0), bottom: Val::Px(0.0), height: Val::Px(36.0), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, border: UiRect::top(Val::Px(1.0)), ..default() }, BackgroundColor(INK.with_alpha(0.92)), BorderColor::all(VOLT.with_alpha(0.45)))).with_children(|t| {
        t.spawn(Node { flex_grow: 1.0, height: Val::Percent(100.0), margin: UiRect::left(Val::Px(170.0)), overflow: Overflow::clip(), align_items: AlignItems::Center, ..default() }).with_children(|clip| {
            clip.spawn((Ticker(0.0), Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, position_type: PositionType::Absolute, left: Val::Px(0.0), top: Val::Px(9.0), ..default() }, UiTransform::IDENTITY)).with_children(|row| {
                for _ in 0..2 {
                    for s in TICKS {
                        row.spawn((big(s.to_uppercase(), 19.0, SUB), Node { margin: UiRect::horizontal(Val::Px(16.0)), flex_shrink: 0.0, ..default() }, TextLayout::no_wrap()));
                        row.spawn((big("///", 19.0, VOLT), Node { flex_shrink: 0.0, ..default() }));
                    }
                }
            });
        });
        // The live badge over the left end
        t.spawn(Node { position_type: PositionType::Absolute, left: Val::Px(0.0), top: Val::Px(0.0), bottom: Val::Px(0.0), width: Val::Px(160.0), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, justify_content: JustifyContent::Center, column_gap: Val::Px(8.0), padding: UiRect::top(Val::Px(4.0)), ..default() }).with_children(|b| {
            blade(b, kit, 14.0, RED, RED, 0.0, 0.0, ());
            b.spawn((LiveDot, Node { width: Val::Px(9.0), height: Val::Px(9.0), margin: UiRect::bottom(Val::Px(4.0)), border_radius: radius(5.0), ..default() }, BackgroundColor(TEXT)));
            b.spawn(big("AO VIVO", 21.0, TEXT));
        });
    });
}

// ---- Novidades: the news carousel ----

#[derive(Clone)]
struct News {
    colour: Color,
    title: String,
    line: String,
}

fn colour_named(s: &str) -> Color {
    match s {
        "kerb" => KERB,
        "sky" => SKY,
        "red" => RED,
        "gold" => GOLD,
        _ => VOLT,
    }
}

/// What is new, from the repo's `assets/news.json` (a copy in the user data folder wins, for trying out a card)
fn news() -> &'static [News] {
    static NEWS: std::sync::OnceLock<Vec<News>> = std::sync::OnceLock::new();
    NEWS.get_or_init(|| {
        let own = std::fs::read_to_string(settings_path().with_file_name("news.json")).ok();
        let text = own.unwrap_or_else(|| include_str!("../assets/news.json").to_string());
        let v: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
        v.as_array()
            .map(|a| {
                a.iter()
                    .map(|n| News {
                        colour: colour_named(n["color"].as_str().unwrap_or("")),
                        title: n["title"].as_str().unwrap_or("").to_string(),
                        line: n["line"].as_str().unwrap_or("").to_string(),
                    })
                    .collect()
            })
            .unwrap_or_default()
    })
}

/// The card's changing parts
#[derive(Component)]
enum NewsPart {
    Title,
    Line,
    Count,
    Num,
    Bar,
    Dot(usize),
    Body,
}

/// An arrow on the news card: -1 back, 1 on
#[derive(Component)]
struct NewsArrow(i32);

const NEWS_EVERY: f32 = 6.0;

fn news_card(root: &mut ChildSpawnerCommands, menu: &Menu) {
    let all = news();
    if all.is_empty() {
        return;
    }
    let k = menu.news % all.len();
    let n = &all[k];
    root.spawn((panel(Node { position_type: PositionType::Absolute, right: Val::Px(56.0), top: Val::Px(40.0), width: Val::Px(440.0), padding: UiRect::new(Val::Px(22.0), Val::Px(18.0), Val::Px(16.0), Val::Px(18.0)), overflow: Overflow::clip(), ..default() }), enter(1.0, 0.05))).with_children(|p| {
        // A big ghost of the card's number behind it
        p.spawn((NewsPart::Num, big(format!("{:02}", k + 1), 150.0, Color::srgba(1.0, 1.0, 1.0, 0.045)), Node { position_type: PositionType::Absolute, right: Val::Px(16.0), bottom: Val::Px(-34.0), ..default() }));
        p.spawn(Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: Val::Px(12.0), ..default() }).with_children(|h| {
            h.spawn(big("NOVIDADES", 19.0, VOLT));
            h.spawn((NewsPart::Count, big(format!("{:02} / {:02}", k + 1, all.len()), 19.0, DIM)));
            h.spawn(Node { flex_grow: 1.0, ..default() });
            small_button(h, NewsArrow(-1), "‹");
            small_button(h, NewsArrow(1), "›");
        });
        p.spawn((NewsPart::Body, Node { flex_direction: FlexDirection::Row, column_gap: Val::Px(14.0), min_height: Val::Px(104.0), ..default() }, UiTransform::IDENTITY)).with_children(|b| {
            b.spawn((NewsPart::Bar, Node { width: Val::Px(4.0), ..default() }, BackgroundColor(n.colour)));
            b.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(4.0), flex_grow: 1.0, flex_shrink: 1.0, padding: UiRect::top(Val::Px(6.0)), ..default() }).with_children(|t| {
                t.spawn((NewsPart::Title, big(n.title.to_uppercase(), 42.0, TEXT)));
                t.spawn((NewsPart::Line, txt(n.line.clone(), 15.0, FontWeight::MEDIUM, SUB)));
            });
        });
        // How long until the next one: a bar per card, the current one filling
        p.spawn(Node { flex_direction: FlexDirection::Row, column_gap: Val::Px(6.0), ..default() }).with_children(|d| {
            for k in 0..all.len() {
                d.spawn((Node { height: Val::Px(3.0), flex_grow: 1.0, overflow: Overflow::clip(), ..default() }, BackgroundColor(TRACK))).with_children(|s| {
                    s.spawn((NewsPart::Dot(k), Node { width: Val::Percent(0.0), height: Val::Percent(100.0), ..default() }, BackgroundColor(VOLT)));
                });
            }
        });
    });
}

// ---- The weekly challenge ----

pub struct Challenge {
    pub car: &'static str,
    pub track: &'static str,
    pub target: f64,
}

const CHALLENGES: [Challenge; 6] = [
    Challenge { car: "lmh-499", track: "sebring", target: 118.0 },
    Challenge { car: "lc26", track: "rise", target: 60.0 },
    Challenge { car: "sr3-xxr", track: "sebring", target: 141.0 },
    Challenge { car: "lc26", track: "sebring", target: 106.0 },
    Challenge { car: "lmh-499", track: "rise", target: 68.0 },
    Challenge { car: "sr3-xxr", track: "rise", target: 78.0 },
];

fn days_now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// This week's: it changes every Monday, among the ones whose car and circuit are here
pub fn challenge() -> &'static Challenge {
    // 1970-01-01 was a Thursday: weeks start on Monday
    let week = (days_now() / 86_400 + 3) / 7;
    let ok: Vec<&Challenge> = CHALLENGES.iter().filter(|c| cars().iter().any(|x| x.id == c.car) && track_list().iter().any(|t| t.id == c.track)).collect();
    if ok.is_empty() {
        return &CHALLENGES[1];
    }
    ok[(week as usize) % ok.len()]
}

/// How long this week's challenge has left
fn challenge_left() -> String {
    let secs = days_now();
    let next_monday = ((secs / 86_400 + 3) / 7 + 1) * 7 * 86_400 - 3 * 86_400;
    let left = next_monday.saturating_sub(secs);
    format!("TERMINA EM {}D {}H", left / 86_400, (left % 86_400) / 3600)
}

fn challenge_card(root: &mut ChildSpawnerCommands, kit: &mut Kit, i: usize, records: &crate::modes::Records) {
    let c = challenge();
    let best = records.best(c.car, c.track).map(|l| l.time);
    let done = best.is_some_and(|b| b <= c.target);
    let mut node = glass(Node { position_type: PositionType::Absolute, right: Val::Px(56.0), top: Val::Px(300.0), width: Val::Px(440.0), flex_direction: FlexDirection::Column, row_gap: Val::Px(10.0), padding: UiRect::new(Val::Px(22.0), Val::Px(22.0), Val::Px(16.0), Val::Px(22.0)), ..default() });
    node.0.border = UiRect::new(Val::Px(1.0), Val::Px(1.0), Val::Px(3.0), Val::Px(1.0));
    node.2 = BorderColor { top: KERB, ..BorderColor::all(HAIR) };
    root.spawn((node, enter(1.0, 0.1))).with_children(|p| {
        p.spawn(Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, ..default() }).with_children(|h| {
            h.spawn(big("DESAFIO DA SEMANA", 19.0, KERB));
            h.spawn(Node { flex_grow: 1.0, ..default() });
            h.spawn(big(challenge_left(), 17.0, DIM));
        });
        p.spawn(Node { flex_direction: FlexDirection::Column, ..default() }).with_children(|t| {
            t.spawn(big(format!("VOLTA RÁPIDA EM {}", track_name(c.track).to_uppercase()), 38.0, TEXT));
            t.spawn(txt(format!("com o {}", car_info(c.car).name), 15.0, FontWeight::MEDIUM, SUB));
        });
        p.spawn(Node { flex_direction: FlexDirection::Row, column_gap: Val::Px(8.0), margin: UiRect::vertical(Val::Px(4.0)), ..default() }).with_children(|r| {
            chip(r, big(crate::fmt_time(Some(c.target)), 40.0, VOLT), txt("TEMPO-ALVO", 11.0, FontWeight::BOLD, DIM), VOLT);
            let mine = best.map_or("—".into(), |b| crate::fmt_time(Some(b)));
            chip(r, big(mine, 40.0, TEXT), txt("SEU MELHOR", 11.0, FontWeight::BOLD, DIM), if done { VOLT } else { HAIR });
        });
        primary(p, kit, i, Val::Percent(100.0));
        if done {
            p.spawn(Node { position_type: PositionType::Absolute, right: Val::Px(18.0), top: Val::Px(44.0), ..default() }).with_children(|s| tag(s, kit, "CONCLUÍDO", VOLT, INK, 18.0));
        }
    });
}

// ---- Cards ----

fn class_colour(class: &str) -> Color {
    match class {
        c if c.contains("Fórmula") => RED,
        c if c.contains("Hypercar") || c.contains("LMH") => SKY,
        c if c.contains("GT") => GOLD,
        c if c.contains("Protótipo") => KERB,
        _ => VOLT,
    }
}

/// A card: a picture on a band of colour at the top, the name, then a few bars
#[allow(clippy::too_many_arguments)]
fn card(p: &mut ChildSpawnerCommands, kit: &mut Kit, i: usize, k: usize, chosen: bool, width: f32, accent: Color, art: impl FnOnce(&mut ChildSpawnerCommands, &mut Kit), name: &str, sub: &str, stats: &[(&str, f32, Color)]) {
    p.spawn((Node::default(), enter(-1.0, 0.04 * k as f32))).with_children(|w| {
        w.spawn((
            item_bundle(i, RowStyle::Card, Node { width: Val::Px(width), flex_direction: FlexDirection::Column, border: UiRect::all(Val::Px(2.0)), border_radius: radius(4.0), overflow: Overflow::clip(), ..default() }),
            BackgroundColor(GLASS),
            BorderColor::all(HAIR),
            BoxShadow::new(Color::srgba(0.0, 0.0, 0.0, 0.5), Val::Px(0.0), Val::Px(14.0), Val::Px(0.0), Val::Px(28.0)),
        ))
        .with_children(|c| {
            let a = accent.to_srgba();
            c.spawn((
                Node { height: Val::Px(128.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, padding: UiRect::top(Val::Px(if chosen { 22.0 } else { 0.0 })), overflow: Overflow::clip(), ..default() },
                BackgroundGradient::from(LinearGradient::new(2.4, vec![ColorStop::auto(Color::srgba(a.red, a.green, a.blue, 0.55)), ColorStop::auto(Color::srgba(a.red * 0.2, a.green * 0.2, a.blue * 0.2, 0.2))])),
            ))
            .with_children(|a| art(a, kit));
            c.spawn((Node { height: Val::Px(3.0), ..default() }, BackgroundColor(accent)));
            c.spawn(Node { flex_direction: FlexDirection::Column, padding: UiRect::new(Val::Px(14.0), Val::Px(14.0), Val::Px(10.0), Val::Px(14.0)), row_gap: Val::Px(5.0), ..default() }).with_children(|b| {
                b.spawn((big(name.to_uppercase(), 28.0, TEXT), TextLayout::no_wrap()));
                b.spawn(txt(sub, 12.0, FontWeight::MEDIUM, SUB));
                for (n, (label, v, colour)) in stats.iter().enumerate() {
                    b.spawn(Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: Val::Px(8.0), margin: UiRect::top(Val::Px(if n == 0 { 6.0 } else { 0.0 })), ..default() }).with_children(|r| {
                        r.spawn((txt(label.to_uppercase(), 10.0, FontWeight::BOLD, DIM), Node { width: Val::Px(72.0), ..default() }));
                        stat_bar(r, *v, *colour, 5.0);
                    });
                }
            });
            if chosen {
                c.spawn(Node { position_type: PositionType::Absolute, left: Val::Px(10.0), top: Val::Px(10.0), ..default() }).with_children(|s| tag(s, kit, "ESCOLHIDO", VOLT, INK, 16.0));
            }
        });
    });
}

/// The row of cards along the bottom
fn card_row(root: &mut ChildSpawnerCommands, f: impl FnOnce(&mut ChildSpawnerCommands)) {
    root.spawn(Node { position_type: PositionType::Absolute, left: Val::Px(56.0), right: Val::Px(520.0), bottom: Val::Px(74.0), flex_direction: FlexDirection::Row, align_items: AlignItems::FlexEnd, column_gap: Val::Px(12.0), ..default() }).with_children(f);
}

fn car_card(p: &mut ChildSpawnerCommands, kit: &mut Kit, i: usize, k: usize, car: &CarInfo, chosen: bool) {
    let r = ratings(car);
    let kg = car.stats.iter().find_map(|(v, _)| figure(v, "kg"));
    let stats = [
        ("Potência", r.map_or(0.0, |r| r[0] / 10.0), RED),
        ("Peso", kg.map_or(0.0, |k| (k / 1200.0).clamp(0.1, 1.0)), SKY),
        ("Aderência", r.map_or(0.0, |r| r[3] / 10.0), VOLT),
    ];
    let colour = class_colour(car.class);
    let short = car.id.split('-').next().unwrap_or(car.id).to_uppercase();
    let compact = cars().len() >= 5;
    let width = if compact { 164.0 } else { 220.0 };
    let art_size = if compact { 76.0 } else { 96.0 };
    card(p, kit, i, k, chosen, width, colour, |a, _| {
        a.spawn((big(short, art_size, TEXT), TextShadow { offset: Vec2::new(4.0, 4.0), color: INK.with_alpha(0.6) }));
        a.spawn((big(format!("#{:02}", k + 1), 16.0, TEXT.with_alpha(0.7)), Node { position_type: PositionType::Absolute, right: Val::Px(12.0), bottom: Val::Px(6.0), ..default() }));
    }, car.name, car.class, &stats);
}

fn track_card(p: &mut ChildSpawnerCommands, kit: &mut Kit, i: usize, k: usize, id: &str, chosen: bool) {
    let t = track_info(id);
    let stats = [("Extensão", (t.length_km / 7.0).clamp(0.0, 1.0), KERB), ("Curvas", (t.turns as f32 / 20.0).clamp(0.0, 1.0), SKY)];
    let art = track_art(kit, id);
    let word = t.name.split_whitespace().next().unwrap_or("").to_uppercase();
    card(p, kit, i, k, chosen, 230.0, SKY, |a, _| match art {
        Some(h) => {
            a.spawn((ImageNode::new(h), Node { width: Val::Px(170.0), height: Val::Px(116.0), ..default() }));
        }
        None => {
            a.spawn(big(word, 80.0, TEXT));
        }
    }, &t.name, t.place.split(" · ").last().unwrap_or(""), &stats);
}

fn event_card(p: &mut ChildSpawnerCommands, kit: &mut Kit, i: usize, n: usize, k: usize, records: &crate::modes::Records) {
    let e = &crate::modes::EVENTS[k];
    let open = crate::modes::unlocked(records, k);
    let mine = records.career(k);
    let medal = crate::modes::medal(k, mine);
    let sub = format!("{} · {}", car_info(e.car).name, track_name(e.track));
    let best = mine.map_or(0.0, |t| (e.targets[2] / t).powi(3).clamp(0.05, 1.0) as f32);
    let stats = [("Melhor", best, VOLT)];
    let accent = match (open, medal) {
        (false, _) => DIM,
        (true, Some(m)) => crate::modes::MEDAL_COLOURS[m],
        _ => KERB,
    };
    card(p, kit, i, n, false, 176.0, accent, |a, _| {
        a.spawn(big(format!("{:02}", k + 1), 96.0, if open { TEXT } else { DIM }));
        let note = match (open, medal) {
            (false, _) => "BLOQUEADO".to_string(),
            (true, Some(m)) => crate::modes::MEDALS[m].to_uppercase(),
            _ => "ABERTO".to_string(),
        };
        a.spawn((big(note, 16.0, TEXT.with_alpha(0.8)), Node { position_type: PositionType::Absolute, right: Val::Px(10.0), bottom: Val::Px(6.0), ..default() }));
    }, e.name, &sub, &stats);
}

/// The swoosh between screens
#[derive(Resource, Default)]
struct Wipe {
    t: Option<f32>,
    dir: f32,
}

#[derive(Component)]
struct WipeNode(Handle<WipeMat>);

const WIPE_S: f32 = 0.32;
/// When the band covers the whole window: the new screen is built behind it
const WIPE_COVER: f32 = 0.42;

#[allow(clippy::too_many_arguments)]
fn build(commands: &mut Commands, kit: &mut Kit, menu: &mut Menu, s: &Settings, records: &crate::modes::Records, in_session: bool) {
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
        if let Screen::Settings(t) | Screen::PauseSettings(t) = screen {
            if menu.tab_focus {
                menu.focus = menu.items.iter().position(|i| *i == Item::Tab(t)).unwrap_or(menu.focus);
            }
        }
    }
    if let Some(f) = menu.shot_focus.take() {
        menu.focus = f;
    }
    menu.focus = menu.focus.min(menu.items.len().saturating_sub(1));
    menu.built = Some(screen);
    let items: Vec<(usize, Item)> = menu.items.iter().cloned().enumerate().collect();
    let pick = |f: &dyn Fn(&Item) -> bool| -> Vec<(usize, Item)> { items.iter().filter(|(_, it)| f(it)).cloned().collect() };

    let veil = in_session || matches!(screen, Screen::Pause | Screen::PauseSettings(_));
    let mut root = commands.spawn((
        MenuRoot,
        Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() },
        GlobalZIndex(10),
    ));
    if veil {
        root.insert((Backdrop(0.0), BackgroundColor(INK.with_alpha(0.0))));
    }
    root.with_children(|root| {
        match screen {
            Screen::Main => streaks(root, kit, 0.7, 0.85, 0.75),
            Screen::Pause => streaks(root, kit, 0.6, 0.9, 0.4),
            Screen::Settings(_) | Screen::PauseSettings(_) => streaks(root, kit, 0.45, 0.7, 0.8),
            _ => streaks(root, kit, 0.6, 0.6, 0.85),
        }
        match screen {
            Screen::Main => {
                // The name, big, a volt chip under it
                root.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(56.0), top: Val::Px(34.0), flex_direction: FlexDirection::Column, ..default() }, enter(-1.0, 0.0))).with_children(|t| {
                    t.spawn((big("MONZAIRE", 108.0, TEXT), TextShadow { offset: Vec2::new(5.0, 5.0), color: INK.with_alpha(0.7) }));
                    t.spawn(Node { margin: UiRect::new(Val::Px(6.0), Val::Px(0.0), Val::Px(-14.0), Val::Px(0.0)), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: Val::Px(12.0), ..default() }).with_children(|g| {
                        tag(g, kit, "SIMULADOR DE CORRIDA", VOLT, INK, 19.0);
                        g.spawn((Node { padding: UiRect::axes(Val::Px(10.0), Val::Px(4.0)), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: Val::Px(7.0), border: UiRect::all(Val::Px(1.0)), border_radius: BorderRadius::all(Val::Px(99.0)), ..default() }, BackgroundColor(Color::srgba(0.04, 0.05, 0.08, 0.78)), BorderColor::all(HAIR))).with_children(|p| {
                            p.spawn((PadDot, Node { width: Val::Px(8.0), height: Val::Px(8.0), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(Color::srgba(0.6, 0.65, 0.75, 0.65))));
                            p.spawn((PadLabel, txt("TECLADO · CONECTE UM CONTROLE", 11.0, FontWeight::BOLD, SUB)));
                        });
                    });
                });
                // The blades down the left (sized so all 8 fit cleanly above the ticker bar)
                root.spawn(Node { position_type: PositionType::Absolute, left: Val::Px(56.0), top: Val::Px(186.0), flex_direction: FlexDirection::Column, row_gap: Val::Px(7.0), ..default() }).with_children(|c| {
                    for (k, (i, it)) in items.iter().enumerate() {
                        if matches!(it, Item::Challenge) {
                            continue;
                        }
                        menu_button(c, kit, *i, k + 1, 430.0, 0.03 + 0.035 * k as f32);
                    }
                });
                news_card(root, menu);
                if let Some((i, _)) = items.iter().find(|(_, it)| matches!(it, Item::Challenge)) {
                    challenge_card(root, kit, *i, records);
                }
                // What the focused blade does, low in the middle
                root.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(540.0), bottom: Val::Px(84.0), flex_direction: FlexDirection::Row, column_gap: Val::Px(14.0), ..default() }, enter(-1.0, 0.15))).with_children(|w| {
                    w.spawn((Node { width: Val::Px(4.0), ..default() }, BackgroundColor(VOLT)));
                    w.spawn(Node { flex_direction: FlexDirection::Column, ..default() }).with_children(|b| {
                        b.spawn((Detail::Headline, big("", 34.0, TEXT)));
                        b.spawn((Detail::Subhead, txt("", 14.0, FontWeight::MEDIUM, SUB)));
                    });
                });
            }
            Screen::Pause => {
                root.spawn(Node { position_type: PositionType::Absolute, left: Val::Px(80.0), top: Val::Px(0.0), bottom: Val::Px(0.0), justify_content: JustifyContent::Center, flex_direction: FlexDirection::Column, row_gap: Val::Px(10.0), ..default() }).with_children(|col| {
                    col.spawn(enter(-1.0, 0.0)).insert(Node { flex_direction: FlexDirection::Column, margin: UiRect::bottom(Val::Px(12.0)), ..default() }).with_children(|t| {
                        title(t, "Sessão em pausa", "Pausa", 110.0);
                        t.spawn(txt(format!("{}  ·  {}", car_info(&s.car).name, track_name(&s.track)), 16.0, FontWeight::MEDIUM, SUB));
                    });
                    for (k, (i, it)) in items.iter().enumerate() {
                        if matches!(it, Item::Resume) {
                            col.spawn((Node { width: Val::Px(440.0), ..default() }, enter(-1.0, 0.03))).with_children(|w| primary(w, kit, *i, Val::Percent(100.0)));
                        } else {
                            menu_button(col, kit, *i, k + 1, 440.0, 0.03 + 0.035 * k as f32);
                        }
                    }
                });
            }
            Screen::Career => {
                top_bar(root, kit, Some(0), "Monzaire", "Carreira");
                root.spawn((panel(Node { position_type: PositionType::Absolute, right: Val::Px(56.0), top: Val::Px(120.0), width: Val::Px(440.0), ..default() }), enter(1.0, 0.05))).with_children(|d| {
                    d.spawn((Detail::EventPlace, big("", 18.0, VOLT)));
                    d.spawn((Detail::EventName, big("", 56.0, TEXT)));
                    d.spawn((Detail::EventBlurb, txt("", 15.0, FontWeight::MEDIUM, SUB)));
                    section(d, "Tempos", VOLT);
                    for m in 0..3 {
                        d.spawn(Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: Val::Px(12.0), ..default() }).with_children(|r| {
                            r.spawn((Node { width: Val::Px(12.0), height: Val::Px(12.0), border_radius: radius(6.0), ..default() }, BackgroundColor(crate::modes::MEDAL_COLOURS[m])));
                            r.spawn((Detail::EventTarget(m), big("", 26.0, TEXT)));
                        });
                    }
                    d.spawn((Node { padding: UiRect::new(Val::Px(12.0), Val::Px(12.0), Val::Px(8.0), Val::Px(6.0)), margin: UiRect::top(Val::Px(6.0)), border: UiRect::left(Val::Px(3.0)), ..default() }, BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.05)), BorderColor::all(VOLT))).with_children(|m| {
                        m.spawn((Detail::EventMine, big("", 24.0, TEXT)));
                    });
                });
                card_row(root, |r| {
                    for (n, (i, it)) in items.iter().filter(|(_, it)| matches!(it, Item::Event(_))).enumerate() {
                        if let Item::Event(k) = it {
                            event_card(r, kit, *i, n, *k, records);
                        }
                    }
                });
            }
            Screen::Car => {
                top_bar(root, kit, Some(0), "Monzaire", "Garagem");
                root.spawn((panel(Node { position_type: PositionType::Absolute, right: Val::Px(56.0), top: Val::Px(120.0), width: Val::Px(440.0), ..default() }), enter(1.0, 0.05))).with_children(|d| {
                    d.spawn((Detail::Class, big("", 18.0, VOLT)));
                    d.spawn((Detail::Name, big("", 60.0, TEXT)));
                    d.spawn(Node { flex_direction: FlexDirection::Row, column_gap: Val::Px(8.0), ..default() }).with_children(|r| {
                        for k in 0..3 {
                            chip(r, (Detail::Stat(k, true), big("", 28.0, TEXT), TextLayout::no_wrap()), (Detail::Stat(k, false), txt("", 11.0, FontWeight::SEMIBOLD, DIM)), [RED, SKY, VOLT][k]);
                        }
                    });
                    d.spawn((Detail::Specs, txt("", 14.0, FontWeight::SEMIBOLD, TEXT)));
                    section(d, "Como se comporta", VOLT);
                    d.spawn((Detail::Behaviour, txt("", 14.0, FontWeight::MEDIUM, SUB)));
                    d.spawn((Detail::Model, txt("", 12.0, FontWeight::MEDIUM, DIM)));
                });
                card_row(root, |r| {
                    for (n, (i, it)) in items.iter().filter(|(_, it)| matches!(it, Item::PickCar(_))).enumerate() {
                        if let Item::PickCar(c) = it {
                            car_card(r, kit, *i, n, &cars()[*c], cars()[*c].id == s.car);
                        }
                    }
                });
            }
            Screen::Track => {
                top_bar(root, kit, Some(0), "Monzaire", "Pistas");
                // Draw every circuit now, so the big map can switch between them
                for (_, it) in &items {
                    if let Item::PickTrack(id) = it {
                        let _ = track_art(kit, id);
                    }
                }
                root.spawn((panel(Node { position_type: PositionType::Absolute, right: Val::Px(56.0), top: Val::Px(120.0), width: Val::Px(460.0), ..default() }), enter(1.0, 0.05))).with_children(|d| {
                    d.spawn((Detail::TrackPlace, big("", 18.0, VOLT)));
                    d.spawn((Detail::TrackName, big("", 56.0, TEXT)));
                    d.spawn((Node { height: Val::Px(200.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() }, BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.03)))).with_children(|m| {
                        m.spawn((TrackMap, ImageNode::default(), Node { width: Val::Px(280.0), height: Val::Px(191.0), ..default() }));
                    });
                    d.spawn(Node { flex_direction: FlexDirection::Row, column_gap: Val::Px(8.0), ..default() }).with_children(|r| {
                        for k in 0..3 {
                            chip(r, (Detail::TrackStat(k, true), big("", 28.0, TEXT), TextLayout::no_wrap()), (Detail::TrackStat(k, false), txt("", 11.0, FontWeight::SEMIBOLD, DIM)), [KERB, SKY, VOLT][k]);
                        }
                    });
                    d.spawn((Detail::TrackText, txt("", 14.0, FontWeight::MEDIUM, SUB)));
                    for k in 0..3 {
                        d.spawn(Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: Val::Px(10.0), ..default() }).with_children(|r| {
                            r.spawn((Node { width: Val::Px(4.0), height: Val::Px(30.0), ..default() }, BackgroundColor(SECTOR_COLOURS[k])));
                            r.spawn(Node { flex_direction: FlexDirection::Column, ..default() }).with_children(|c| {
                                c.spawn((Detail::Sector(k), txt("", 13.0, FontWeight::BOLD, TEXT)));
                                c.spawn((Detail::SectorTurns(k), txt("", 12.0, FontWeight::MEDIUM, SUB)));
                            });
                        });
                    }
                });
                card_row(root, |r| {
                    for (n, (i, it)) in items.iter().filter(|(_, it)| matches!(it, Item::PickTrack(_))).enumerate() {
                        if let Item::PickTrack(id) = it {
                            track_card(r, kit, *i, n, id, *id == s.track);
                        }
                    }
                });
            }
            Screen::Costura => {
                let hw = if track_list().iter().any(|t| t.id == "rodovia-anel") { "rodovia-anel" } else { s.track.as_str() };
                let best = crate::rodovia::load_best(hw);
                top_bar(root, kit, Some(0), "Monzaire", "Rodovia");
                root.spawn((panel(Node { position_type: PositionType::Absolute, left: Val::Px(56.0), bottom: Val::Px(84.0), width: Val::Px(500.0), ..default() }), enter(-1.0, 0.05))).with_children(|b| {
                    b.spawn(big(format!("{}  ·  {}", car_info(&s.car).name, track_name(hw)).to_uppercase(), 30.0, TEXT));
                    b.spawn(txt("Costure o tráfego em alta velocidade numa rodovia de 7 faixas (4 a favor, 3 na contramão). Raspões finos alimentam a linha e multiplicam o combo — uma batida zera a corrente.", 15.0, FontWeight::MEDIUM, SUB));
                    if best.score > 0 {
                        b.spawn(txt(format!("Recorde: {} pts  ·  melhor combo {}  ·  {:.2} km limpos", best.score, best.combo, best.clean_m / 1000.0), 14.0, FontWeight::BOLD, VOLT));
                    }
                });
                root.spawn((panel(Node { position_type: PositionType::Absolute, right: Val::Px(56.0), top: Val::Px(120.0), width: Val::Px(620.0), row_gap: Val::Px(4.0), ..default() }), enter(1.0, 0.05))).with_children(|c| {
                    section(c, "Condições da rodovia", VOLT);
                    setting_lines(c, kit, &pick(&|i| matches!(i, Item::Setting(_))), s);
                    c.spawn(Node { height: Val::Px(12.0), ..default() });
                    for (i, it) in &items {
                        if matches!(it, Item::StartCostura) {
                            primary(c, kit, *i, Val::Percent(100.0));
                        }
                    }
                });
            }
            Screen::Race => {
                top_bar(root, kit, Some(0), "Monzaire", "Corrida");
                root.spawn((panel(Node { position_type: PositionType::Absolute, left: Val::Px(56.0), bottom: Val::Px(84.0), width: Val::Px(500.0), ..default() }), enter(-1.0, 0.05))).with_children(|b| {
                    b.spawn(big(format!("{}  ·  {}", car_info(&s.car).name, track_name(&s.track)).to_uppercase(), 30.0, TEXT));
                    b.spawn(txt("Largada parada atrás das cinco luzes, contra rivais com o mesmo carro. A IA briga por posição, defende, erra sob pressão e respeita as bandeiras.", 15.0, FontWeight::MEDIUM, SUB));
                });
                root.spawn((panel(Node { position_type: PositionType::Absolute, right: Val::Px(56.0), top: Val::Px(120.0), width: Val::Px(620.0), row_gap: Val::Px(4.0), ..default() }), enter(1.0, 0.05))).with_children(|c| {
                    section(c, "Grid e regras", VOLT);
                    setting_lines(c, kit, &pick(&|i| matches!(i, Item::Setting(_))), s);
                    c.spawn(Node { height: Val::Px(12.0), ..default() });
                    for (i, it) in &items {
                        if matches!(it, Item::StartRace) {
                            primary(c, kit, *i, Val::Percent(100.0));
                        }
                    }
                });
            }
            Screen::Settings(t) | Screen::PauseSettings(t) => {
                top_bar(root, kit, Some(0), "Monzaire", "Ajustes");
                // The tabs, as a row of small blades; the open one underlined in volt
                root.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(56.0), top: Val::Px(196.0), flex_direction: FlexDirection::Row, column_gap: Val::Px(6.0), ..default() }, enter(-1.0, 0.04))).with_children(|r| {
                    for (i, it) in &items {
                        if let Item::Tab(tab) = it {
                            let on = *tab == t;
                            r.spawn(item_bundle(*i, RowStyle::Tab, Node { padding: UiRect::new(Val::Px(22.0), Val::Px(22.0), Val::Px(9.0), Val::Px(3.0)), ..default() })).with_children(|c| {
                                blade(c, kit, 10.0, if on { Color::srgba(1.0, 1.0, 1.0, 0.16) } else { SHADE }, VOLT, 0.0, 1.0, BladeOf(*i));
                                c.spawn((ItemLabel(*i), big("", 21.0, TEXT)));
                                if on {
                                    c.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(14.0), right: Val::Px(14.0), bottom: Val::Px(-7.0), height: Val::Px(3.0), ..default() }, BackgroundColor(VOLT)));
                                }
                            });
                        }
                    }
                });
                root.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(56.0), bottom: Val::Px(if veil { 70.0 } else { 96.0 }), width: Val::Px(420.0), flex_direction: FlexDirection::Column, row_gap: Val::Px(8.0), ..default() }, enter(-1.0, 0.08))).with_children(|c| {
                    c.spawn(big(t.label().to_uppercase(), 96.0, TEXT.with_alpha(0.92)));
                    c.spawn(txt(t.footer(), 15.0, FontWeight::MEDIUM, SUB));
                });
                root.spawn((panel(Node { position_type: PositionType::Absolute, right: Val::Px(56.0), top: Val::Px(196.0), width: Val::Px(720.0), row_gap: Val::Px(2.0), padding: UiRect::all(Val::Px(10.0)), ..default() }), enter(1.0, 0.06))).with_children(|c| {
                    setting_lines(c, kit, &pick(&|i| matches!(i, Item::Setting(_))), s);
                });
            }
        }
        if !veil {
            ticker(root, kit);
        }
        hints(root, screen, veil);
    });
}

// ---------------------------------------------------------------------------------------------------------------------
// Systems
// ---------------------------------------------------------------------------------------------------------------------

#[derive(Component)]
struct PadDot;

#[derive(Component)]
struct PadLabel;

pub fn plugin(app: &mut App) {
    app.init_resource::<Menu>()
        .init_resource::<Paused>()
        .init_resource::<Wipe>()
        .add_plugins(kit::plugin)
        .add_systems(PreStartup, load_font)
        .add_systems(OnEnter(AppState::Menu), enter_menu)
        .add_systems(Update, (rebuild, navigate, refresh, pad_status, animate, motion, news_tick, wipe, menu_shots).chain());
}

fn pad_status(
    pads: Query<Option<&Name>, With<Gamepad>>,
    mut dots: Query<&mut BackgroundColor, With<PadDot>>,
    mut labels: Query<&mut Text, With<PadLabel>>,
) {
    let first = pads.iter().next();
    let (colour, text) = match first {
        Some(name_opt) => {
            let short = name_opt
                .map(|n| {
                    let s = n.as_str();
                    if s.to_lowercase().contains("dualsense") {
                        "DUALSENSE"
                    } else if s.to_lowercase().contains("dualshock") {
                        "DUALSHOCK"
                    } else if s.to_lowercase().contains("xbox") {
                        "XBOX"
                    } else {
                        "CONTROLE"
                    }
                })
                .unwrap_or("CONTROLE");
            (VOLT, format!("{short} CONECTADO"))
        }
        None => (Color::srgba(0.58, 0.62, 0.72, 0.65), "TECLADO · F11 TELA CHEIA".to_string()),
    };
    for mut d in &mut dots {
        d.0 = colour;
    }
    for mut t in &mut labels {
        if t.0 != text {
            t.0 = text.clone();
        }
    }
}

fn enter_menu(mut menu: ResMut<Menu>, mut paused: ResMut<Paused>) {
    menu.screen = Screen::Main;
    menu.built = None;
    menu.tab_focus = false;
    menu.pressed = None;
    menu.flash = None;
    paused.0 = false;
}

fn open_screen(state: &AppState, paused: &Paused, menu: &Menu) -> Option<Screen> {
    match state {
        AppState::Menu => Some(menu.screen),
        AppState::Driving => paused.0.then_some(menu.screen),
    }
}

#[allow(clippy::too_many_arguments)]
fn rebuild(
    mut commands: Commands,
    time: Res<Time>,
    state: Res<State<AppState>>,
    paused: Res<Paused>,
    mut menu: ResMut<Menu>,
    settings: Res<Settings>,
    records: Res<crate::modes::Records>,
    mut kit: Kit,
    mut wipes: ResMut<Assets<WipeMat>>,
    mut swoosh: ResMut<Wipe>,
    roots: Query<Entity, With<MenuRoot>>,
) {
    let want = open_screen(state.get(), &paused, &menu);
    let shown = roots.iter().next().is_some();
    if want.is_none() {
        for e in &roots {
            commands.entity(e).despawn();
        }
        menu.built = None;
        return;
    }
    if shown && menu.built == want {
        return;
    }
    // From one screen to another: the swoosh first, the new screen built while it covers the window
    if shown && menu.built.is_some() {
        match swoosh.t {
            None => {
                swoosh.t = Some(0.0);
                swoosh.dir = if matches!(want, Some(Screen::Main | Screen::Pause)) { -1.0 } else { 1.0 };
                let h = wipes.add(WipeMat { a: Vec4::new(0.0, swoosh.dir, 0.0, 0.0) });
                commands.spawn((WipeNode(h.clone()), MaterialNode(h), Node { position_type: PositionType::Absolute, width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() }, GlobalZIndex(90)));
                return;
            }
            Some(t) if t < WIPE_COVER * WIPE_S => return,
            _ => {}
        }
    }
    let _ = time;
    for e in &roots {
        commands.entity(e).despawn();
    }
    build(&mut commands, &mut kit, &mut menu, &settings, &records, *state.get() == AppState::Driving);
}

/// The swoosh runs its course and goes
fn wipe(mut commands: Commands, time: Res<Time>, mut swoosh: ResMut<Wipe>, mut mats: ResMut<Assets<WipeMat>>, nodes: Query<(Entity, &WipeNode)>) {
    let Some(t) = swoosh.t.as_mut() else {
        for (e, _) in &nodes {
            commands.entity(e).despawn();
        }
        return;
    };
    // Never more than a frame's worth at once, so a slow frame cannot skip the cover
    *t += time.delta_secs().min(1.0 / 30.0);
    let k = (*t / WIPE_S).min(1.0);
    for (_, n) in &nodes {
        if let Some(mut m) = mats.get_mut(&n.0) {
            m.a.x = k;
        }
    }
    if k >= 1.0 {
        swoosh.t = None;
        for (e, _) in &nodes {
            commands.entity(e).despawn();
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn activate(item: &Item, menu: &mut Menu, settings: &mut Settings, next: &mut NextState<AppState>, paused: &mut Paused, exit: &mut MessageWriter<AppExit>, drive_cmd: &mut crate::SessionCommand) {
    match item {
        Item::Go(s) => {
            menu.tab_focus = false;
            menu.screen = *s
        }
        Item::StartRace => {
            menu.mode = crate::modes::Mode::Race;
            settings.save();
            next.set(AppState::Driving);
        }
        Item::StartCostura => {
            menu.mode = crate::modes::Mode::Costura;
            if track_list().iter().any(|t| t.id == "rodovia-anel") {
                settings.track = "rodovia-anel".into();
            }
            settings.save();
            next.set(AppState::Driving);
        }
        Item::Drive => {
            menu.mode = crate::modes::Mode::TimeAttack;
            settings.save();
            next.set(AppState::Driving);
        }
        Item::Challenge => {
            let c = challenge();
            menu.mode = crate::modes::Mode::TimeAttack;
            settings.car = c.car.into();
            settings.track = c.track.into();
            settings.save();
            next.set(AppState::Driving);
        }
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
            menu.tab_focus = true;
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
    menu.tab_focus = false;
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

#[allow(deprecated, clippy::too_many_arguments, clippy::type_complexity)]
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
    swoosh: Res<Wipe>,
    buttons: Query<(&Interaction, &MenuItem), Changed<Interaction>>,
    sides: Query<(&Interaction, &Edge), Changed<Interaction>>,
    steppers: Query<(&Interaction, &Stepper), Changed<Interaction>>,
    arrows: Query<(&Interaction, &NewsArrow), Changed<Interaction>>,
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
    if open_screen(state.get(), &paused, &menu).is_none() || menu.items.is_empty() || menu.built != Some(menu.screen) || swoosh.t.is_some() {
        return;
    }
    let n = menu.items.len();
    let mut up = keys.just_pressed(KeyCode::ArrowUp) || keys.just_pressed(KeyCode::KeyW);
    let mut down = keys.just_pressed(KeyCode::ArrowDown) || keys.just_pressed(KeyCode::KeyS);
    let mut left = keys.just_pressed(KeyCode::ArrowLeft) || keys.just_pressed(KeyCode::KeyA);
    let mut right = keys.just_pressed(KeyCode::ArrowRight) || keys.just_pressed(KeyCode::KeyD);
    let mut ok = keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::Space);
    let mut cancel = keys.just_pressed(KeyCode::Escape) || keys.just_pressed(KeyCode::Backspace);
    let mut tab_dir = if keys.just_pressed(KeyCode::KeyQ) || keys.just_pressed(KeyCode::PageUp) {
        -1
    } else if keys.just_pressed(KeyCode::KeyE) || keys.just_pressed(KeyCode::PageDown) {
        1
    } else {
        0
    };
    menu.stick_wait -= time.delta_secs();
    let mut best_stick = Vec2::ZERO;
    for p in &pads {
        up |= p.just_pressed(GamepadButton::DPadUp);
        down |= p.just_pressed(GamepadButton::DPadDown);
        left |= p.just_pressed(GamepadButton::DPadLeft);
        right |= p.just_pressed(GamepadButton::DPadRight);
        ok |= p.just_pressed(GamepadButton::South);
        cancel |= p.just_pressed(GamepadButton::East) || p.just_pressed(GamepadButton::Start);
        if p.just_pressed(GamepadButton::LeftTrigger) || p.just_pressed(GamepadButton::LeftTrigger2) {
            tab_dir = -1;
        }
        if p.just_pressed(GamepadButton::RightTrigger) || p.just_pressed(GamepadButton::RightTrigger2) {
            tab_dir = 1;
        }
        let st = p.left_stick();
        if st.length_squared() > best_stick.length_squared() {
            best_stick = st;
        }
    }
    if menu.stick_wait <= 0.0 && best_stick.length() > 0.55 {
        if best_stick.y.abs() > best_stick.x.abs() {
            if best_stick.y > 0.0 { up = true } else { down = true }
        } else if best_stick.x < 0.0 {
            left = true
        } else {
            right = true
        }
        // Held: repeats, quicker after the first step
        menu.stick_wait = if menu.stick_wait < -0.05 { 0.32 } else { 0.11 };
    }
    if best_stick.length() < 0.3 {
        menu.stick_wait = -1.0;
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
    // The news card: its arrows, the bumpers, Q / E
    for (inter, a) in &arrows {
        if *inter == Interaction::Pressed {
            menu.news_step(a.0);
            menu.pressed = Some(usize::MAX);
        }
    }
    if menu.screen == Screen::Main && tab_dir != 0 {
        menu.news_step(tab_dir);
        tab_dir = 0;
    }
    // A ◀ ▶ beside a choice
    for (inter, st) in &steppers {
        if *inter == Interaction::Pressed {
            if let Some(Item::Setting(k)) = menu.items.get(st.0).cloned() {
                menu.focus = st.0;
                change(k, &mut settings, st.1);
                menu.live_changed = true;
                menu.pressed = Some(usize::MAX);
            }
        }
    }
    let skip = |i: usize, m: &Menu| matches!(m.items[i], Item::Tab(_));
    if menu.screen == Screen::Main {
        // Up and down the buttons; right to the challenge and left back
        let stack: Vec<usize> = (0..n).filter(|i| !matches!(menu.items[*i], Item::Challenge)).collect();
        let challenge_at = menu.items.iter().position(|i| matches!(i, Item::Challenge));
        let on_challenge = Some(menu.focus) == challenge_at;
        if right && !on_challenge {
            menu.stack_focus = menu.focus;
            if let Some(c) = challenge_at {
                menu.focus = c;
            }
        } else if (left || up || down) && on_challenge {
            menu.focus = menu.stack_focus.min(n - 1);
        } else if up || down {
            let k = stack.iter().position(|i| *i == menu.focus).unwrap_or(0) as i32;
            let m = stack.len() as i32;
            menu.focus = stack[((k + if up { -1 } else { 1 }).rem_euclid(m)) as usize];
        }
        up = false;
        down = false;
        left = false;
        right = false;
    }
    // The card screens step sideways (and up and down) through their cards
    let carousel = matches!(menu.screen, Screen::Career | Screen::Car | Screen::Track);
    let mut step = 0;
    for (inter, e) in &sides {
        if *inter == Interaction::Pressed {
            step = e.0;
        }
    }
    if carousel {
        if step == 0 {
            if left || up {
                step = -1;
            } else if right || down {
                step = 1;
            }
        }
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
        let on_tabs = matches!(menu.items[menu.focus], Item::Back | Item::Tab(_));
        let dir = if tab_dir != 0 {
            tab_dir
        } else if on_tabs && (left || right) {
            if left { -1 } else { 1 }
        } else {
            0
        };
        if dir != 0 {
            let nt = TABS[((i + dir).rem_euclid(TABS.len() as i32)) as usize];
            menu.tab_focus = on_tabs && tab_dir == 0;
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
        menu.pressed = Some(i);
        activate(&item, &mut menu, &mut settings, &mut next, &mut paused, &mut exit, &mut drive_cmd);
    } else if cancel {
        back(&mut menu, &mut paused);
    }
    if menu.live_changed {
        menu.live_changed = false;
        settings.save();
    }
}

/// The text: names, values and the sheets
#[allow(clippy::type_complexity)]
fn refresh(
    menu: Res<Menu>,
    settings: Res<Settings>,
    records: Res<crate::modes::Records>,
    art: Res<kit::TrackArt>,
    mut labels: Query<(&ItemLabel, &mut Text), (Without<ValueText>, Without<Detail>)>,
    mut values: Query<(&ValueText, &mut Text), (Without<ItemLabel>, Without<Detail>)>,
    mut details: Query<(&Detail, &mut Text), (Without<ItemLabel>, Without<ValueText>)>,
    mut maps: Query<&mut ImageNode, With<TrackMap>>,
) {
    let set = |t: &mut Text, s: String| {
        if t.0 != s {
            t.0 = s;
        }
    };
    for (l, mut t) in &mut labels {
        if let Some(it) = menu.items.get(l.0) {
            let name = row(it, &settings).0;
            let big = matches!(it, Item::Tab(_) | Item::Back) || !matches!(it, Item::Setting(_));
            set(&mut t, if big { name.to_uppercase() } else { name });
        }
    }
    for (v, mut t) in &mut values {
        if let Some(it) = menu.items.get(v.0) {
            let s = match row(it, &settings).1 {
                Control::Chevron(s) | Control::Choice(s) | Control::Slider(_, s) => s,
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
    for mut m in &mut maps {
        if let Some(h) = art.get(&track.id) {
            if m.image != h {
                m.image = h;
            }
        }
    }
    for (d, mut t) in &mut details {
        let s = match d {
            Detail::Headline => match menu.items.get(menu.focus) {
                Some(it) => row(it, &settings).0,
                None => String::new(),
            },
            Detail::Subhead => match menu.items.get(menu.focus) {
                Some(Item::Drive) => {
                    let rec = records.best(&settings.car, &settings.track).map(|l| format!("  ·  recorde {}", crate::fmt_time(Some(l.time)))).unwrap_or_default();
                    format!("Volta livre: {} em {}{}", car_info(&settings.car).name, track_name(&settings.track), rec)
                }
                Some(Item::Go(Screen::Costura)) => format!("Costura no tráfego  ·  {}  ·  {}", car_info(&settings.car).name, if settings.night { "Noite" } else { "Dia" }),
                Some(Item::Go(Screen::Race)) => format!("{} rivais  ·  {} voltas  ·  {} em {}", settings.race_opponents, settings.race_laps, car_info(&settings.car).name, track_name(&settings.track)),
                Some(Item::Go(Screen::Career)) => {
                    let medals = (0..crate::modes::EVENTS.len()).filter(|k| crate::modes::medal(*k, records.career(*k)).is_some()).count();
                    format!("{} eventos  ·  {} medalhas", crate::modes::EVENTS.len(), medals)
                }
                Some(Item::Go(Screen::Car)) => format!("{}  ·  {}", car_info(&settings.car).name, car_info(&settings.car).class),
                Some(Item::Go(Screen::Track)) => format!("{}  ·  {}", track_name(&settings.track), track_info(&settings.track).place),
                Some(Item::Go(_)) => "Pilotagem, DualSense, gráficos, áudio, câmera e HUD".into(),
                Some(Item::Challenge) => "Aceite e bata o tempo-alvo numa volta rápida".into(),
                _ => "Fechar o jogo (os ajustes ficam salvos)".into(),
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
                    Detail::EventPlace => format!("EVENTO {}  ·  {}  ·  {}", k + 1, car_info(e.car).name.to_uppercase(), track_name(e.track).to_uppercase()),
                    Detail::EventBlurb => if open { e.blurb.into() } else { format!("Bloqueado: ganhe uma medalha em “{}” para abrir.", crate::modes::EVENTS[k - 1].name) },
                    Detail::EventTarget(m) => format!("{}   {}", crate::modes::MEDALS[*m], crate::fmt_time(Some(e.targets[*m]))),
                    _ => match (mine, crate::modes::medal(k, mine)) {
                        (Some(t), Some(m)) => format!("Seu melhor  {}  ·  {}", crate::fmt_time(Some(t)), crate::modes::MEDALS[m]),
                        (Some(t), None) => format!("Seu melhor  {}  ·  sem medalha", crate::fmt_time(Some(t))),
                        _ => if open { "Ainda não corrido".into() } else { "Bloqueado".into() },
                    },
                }
            }
            Detail::Class => car.class.to_uppercase(),
            Detail::Name => car.name.into(),
            Detail::Stat(k, true) => if car.stats[*k].0.is_empty() { "—".into() } else { car.stats[*k].0.into() },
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
                None => format!("Setor {}", k + 1),
            },
            Detail::SectorTurns(k) => track.sector_turns.get(*k).cloned().filter(|s| !s.is_empty()).unwrap_or_else(|| "—".into()),
            Detail::Model => {
                if crate::paths::find_car_model_dir(car.id).is_some() {
                    "Modelo 3D pronto".into()
                } else {
                    "Modelo 3D procedural".into()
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

/// Focus and colour: blades light up volt, switches slide, sliders and bars fill; a tick on focus, a click on choose
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn animate(
    mut commands: Commands,
    time: Res<Time>,
    mut menu: ResMut<Menu>,
    settings: Res<Settings>,
    art: Res<kit::Art>,
    mut last: Local<(Option<Screen>, usize)>,
    mut items: Query<(&mut MenuItem, &mut BackgroundColor, &mut BorderColor), (Without<ToggleTrack>, Without<Backdrop>, Without<ToggleKnob>)>,
    mut backdrop: Query<(&mut Backdrop, &mut BackgroundColor), (Without<MenuItem>, Without<ToggleTrack>, Without<ToggleKnob>)>,
    mut tracks: Query<(&mut ToggleTrack, &mut BackgroundColor), (Without<MenuItem>, Without<Backdrop>, Without<ToggleKnob>)>,
    mut knobs: Query<(&ToggleKnob, &mut Node, &mut BackgroundColor), (Without<SliderFill>, Without<StatFill>, Without<MenuItem>, Without<ToggleTrack>, Without<Backdrop>)>,
    mut fills: Query<(&mut SliderFill, &mut Node), (Without<ToggleKnob>, Without<StatFill>)>,
    mut stats: Query<(&StatFill, &mut Node), (Without<ToggleKnob>, Without<SliderFill>)>,
    mut labels: Query<(&ItemLabel, &mut TextColor), (Without<ItemNum>, Without<ValueText>)>,
    (mut nums, mut values): (Query<(&ItemNum, &mut TextColor), (Without<ItemLabel>, Without<ValueText>)>, Query<(&ValueText, &mut TextColor), (Without<ItemLabel>, Without<ItemNum>)>),
    blades: Query<(&BladeOf, &MaterialNode<BladeMat>)>,
    mut blade_mats: ResMut<Assets<BladeMat>>,
) {
    let dt = time.delta_secs();
    let ease = |rate: f32| 1.0 - (-dt * rate).exp();
    if last.0 == menu.built && last.1 != menu.focus && menu.built.is_some() {
        kit::play(&mut commands, &art, false, settings.volume);
    }
    *last = (menu.built, menu.focus);
    let pressed = menu.pressed.take();
    if pressed.is_some() {
        kit::play(&mut commands, &art, true, settings.volume);
    }
    menu.flash = pressed;
    let mut focus_of = std::collections::HashMap::new();
    for (mut it, mut bg, mut border) in &mut items {
        let target = if it.index == menu.focus { 1.0 } else { 0.0 };
        it.focus += (target - it.focus) * ease(18.0);
        let f = it.focus;
        focus_of.insert(it.index, (f, it.style));
        match it.style {
            RowStyle::Line => {
                bg.0 = mix(Color::NONE, Color::srgba(1.0, 1.0, 1.0, 0.07), f);
                *border = BorderColor::all(VOLT.with_alpha(f));
            }
            RowStyle::Card => *border = BorderColor::all(mix(HAIR, VOLT, f)),
            _ => {}
        }
    }
    let dark_when_lit = |i: usize| focus_of.get(&i).filter(|(_, s)| matches!(s, RowStyle::Button | RowStyle::Back | RowStyle::Tab)).map(|(f, _)| *f);
    for (l, mut c) in &mut labels {
        if let Some(f) = dark_when_lit(l.0) {
            c.0 = mix(TEXT, INK, f);
        }
    }
    for (n, mut c) in &mut nums {
        if let Some(f) = dark_when_lit(n.0) {
            c.0 = mix(VOLT, INK, f);
        }
    }
    for (v, mut c) in &mut values {
        if let Some((f, RowStyle::Button)) = focus_of.get(&v.0) {
            c.0 = mix(SUB, INK, *f);
        }
    }
    // The blades follow their item's focus (only touched when it moves)
    for (b, m) in &blades {
        let f = focus_of.get(&b.0).map_or(0.0, |(f, _)| *f);
        if blade_mats.get(&m.0).is_some_and(|x| (x.a.y - f).abs() > 0.002) {
            if let Some(mut x) = blade_mats.get_mut(&m.0) {
                x.a.y = f;
            }
        }
    }
    for (mut b, mut bg) in &mut backdrop {
        b.0 = (b.0 + dt / 0.25).min(1.0);
        bg.0 = INK.with_alpha(0.55 * b.0);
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
            bg.0 = mix(TRACK, VOLT, t.1);
        }
    }
    let toggles: std::collections::HashMap<usize, f32> = tracks.iter().map(|(t, _)| (t.0, t.1)).collect();
    for (k, mut n, mut bg) in &mut knobs {
        if let Some(t) = toggles.get(&k.0) {
            n.left = Val::Px(3.0 + 24.0 * t);
            bg.0 = mix(TEXT, INK, *t);
        }
    }
    for (mut s, mut n) in &mut fills {
        if let Some((_, f)) = on(s.0) {
            s.1 += (f.clamp(0.0, 1.0) - s.1) * ease(20.0);
            n.width = Val::Percent(s.1 * 100.0);
        }
    }
    for (s, mut n) in &mut stats {
        let now = if let Val::Percent(p) = n.width { p } else { 0.0 };
        n.width = Val::Percent(now + (s.0 * 100.0 - now) * ease(5.0));
    }
}

/// The motion: springy slides on focus, a squash on press, blocks sliding in, the ticker running
#[allow(clippy::type_complexity)]
fn motion(
    time: Res<Time>,
    menu: Res<Menu>,
    mut pops: Query<(&MenuItem, &mut Pop, &mut UiTransform), Without<Enter>>,
    mut enter: Query<(&mut Enter, &mut UiTransform), (Without<MenuItem>, Without<Ticker>)>,
    mut tickers: Query<(&mut Ticker, &mut UiTransform, &ComputedNode), (Without<MenuItem>, Without<Enter>)>,
    mut dots: Query<&mut BackgroundColor, With<LiveDot>>,
) {
    let dt = time.delta_secs().min(1.0 / 20.0);
    for (it, mut p, mut tr) in &mut pops {
        let on = it.index == menu.focus;
        if menu.flash == Some(it.index) {
            p.press = 1.0;
        }
        p.was = on;
        let f = if on { 1.0 } else { 0.0 };
        let (slide, lift, grow) = match it.style {
            RowStyle::Button => (26.0, 0.0, 0.0),
            RowStyle::Back => (6.0, 0.0, 0.0),
            RowStyle::Primary => (0.0, 0.0, 0.025),
            RowStyle::Card => (0.0, -20.0, 0.05),
            RowStyle::Tab => (0.0, -3.0, 0.0),
            RowStyle::Line => (6.0, 0.0, 0.0),
        };
        // Springs that overshoot a little
        let ax = (slide * f - p.x) * 380.0 - p.vx * 26.0;
        p.vx += ax * dt;
        let vx = p.vx;
        p.x += vx * dt;
        let s_target = 1.0 + grow * f;
        let as_ = (s_target - p.s) * 420.0 - p.vs * 22.0;
        p.vs += as_ * dt;
        let vs = p.vs;
        p.s += vs * dt;
        p.press = (p.press - dt / 0.18).max(0.0);
        let squash = (p.press * std::f32::consts::PI).sin().max(0.0);
        let k = it.focus;
        let (x, y) = match it.style {
            RowStyle::Card | RowStyle::Tab => (0.0, lift * k),
            _ => (p.x, 0.0),
        };
        tr.scale = Vec2::new(p.s * (1.0 - 0.04 * squash), p.s * (1.0 - 0.07 * squash));
        tr.translation = Val2::px(x + 8.0 * squash, y);
    }
    for (mut e, mut tr) in &mut enter {
        e.0 += dt / 0.34;
        let k = e.0.clamp(0.0, 1.0);
        // Fast in, settling: an exponential ease
        let out = 1.0 - (1.0 - k).powi(4);
        tr.translation = Val2::px((1.0 - out) * 140.0 * e.1, 0.0);
    }
    for (mut t, mut tr, node) in &mut tickers {
        let half = node.size().x * node.inverse_scale_factor() / 2.0;
        t.0 += dt * 60.0;
        if half > 1.0 {
            t.0 %= half;
        }
        tr.translation = Val2::px(-t.0, 0.0);
    }
    let blink = (time.elapsed_secs() * 3.0).sin() > 0.0;
    for mut d in &mut dots {
        d.0 = if blink { TEXT } else { TEXT.with_alpha(0.2) };
    }
}

/// The news card turns over every few seconds, or when asked; its bar shows how long until the next
#[allow(clippy::type_complexity)]
fn news_tick(
    time: Res<Time>,
    mut menu: ResMut<Menu>,
    mut shown: Local<Option<usize>>,
    mut swap: Local<f32>,
    mut parts: Query<(&NewsPart, Option<&mut Text>, Option<&mut BackgroundColor>, Option<&mut UiTransform>, Option<&mut Node>)>,
) {
    let all = news();
    if all.is_empty() || menu.screen != Screen::Main {
        *shown = None;
        return;
    }
    menu.news_t += time.delta_secs();
    if menu.news_t >= NEWS_EVERY {
        menu.news_step(1);
    }
    let k = menu.news % all.len();
    let n = &all[k];
    if *shown != Some(k) {
        *swap = if shown.is_some() { 0.0 } else { 1.0 };
        *shown = Some(k);
        for (part, text, bg, _, _) in &mut parts {
            match (part, text, bg) {
                (NewsPart::Title, Some(mut t), _) => t.0 = n.title.to_uppercase(),
                (NewsPart::Line, Some(mut t), _) => t.0 = n.line.clone(),
                (NewsPart::Count, Some(mut t), _) => t.0 = format!("{:02} / {:02}", k + 1, all.len()),
                (NewsPart::Num, Some(mut t), _) => t.0 = format!("{:02}", k + 1),
                (NewsPart::Bar, _, Some(mut b)) => b.0 = n.colour,
                _ => {}
            }
        }
    }
    *swap = (*swap + time.delta_secs() / 0.35).min(1.0);
    let s = 1.0 - (1.0 - *swap).powi(3);
    let progress = (menu.news_t / NEWS_EVERY).clamp(0.0, 1.0);
    for (part, _, _, tr, node) in &mut parts {
        match part {
            NewsPart::Dot(d) => {
                if let Some(mut nd) = node {
                    let w = if *d < k { 1.0 } else if *d == k { progress } else { 0.0 };
                    nd.width = Val::Percent(w * 100.0);
                }
            }
            NewsPart::Body | NewsPart::Num => {
                if let Some(mut t) = tr {
                    let far = if matches!(part, NewsPart::Num) { 120.0 } else { 50.0 };
                    t.translation = Val2::px(far * (1.0 - s), 0.0);
                }
            }
            _ => {}
        }
    }
}

/// `MONZAIRE_MENU_SHOTS=<folder>`: a picture of every screen, then quit
fn menu_shots(mut commands: Commands, time: Res<Time>, mut menu: ResMut<Menu>, mut step: Local<(u32, f64)>, mut exit: MessageWriter<AppExit>) {
    let Ok(dir) = std::env::var("MONZAIRE_MENU_SHOTS") else { return };
    // (screen, focus: 99 leaves it where it lands, news card)
    let screens = [
        (Screen::Main, 0usize, 0usize),
        (Screen::Car, 1, 0),
        (Screen::Car, 2, 0),
        (Screen::Car, 3, 0),
        (Screen::Car, 4, 0),
        (Screen::Car, 5, 0),
        (Screen::Track, 99, 0),
        (Screen::Race, 99, 0),
        (Screen::Settings(Tab::Driving), 99, 0),
        (Screen::Pause, 0, 0),
    ];
    let now = time.elapsed_secs_f64();
    if step.1 == 0.0 {
        step.1 = now + 3.0;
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
        menu.news = screens[k].2;
        menu.news_t = 0.0;
        if screens[k].1 < 99 {
            menu.focus = screens[k].1;
            menu.shot_focus = Some(screens[k].1);
        } else {
            menu.shot_focus = None;
        }
    }
    step.0 += 1;
    let wait = if k < screens.len() && screens[k].0 == Screen::Car { 4.0 } else { 2.0 };
    step.1 = now + wait;
}

/// The menu's cameras go when a session starts
pub fn leave_menu(mut commands: Commands, cams: Query<Entity, With<MenuCamera>>) {
    for e in &cams {
        commands.entity(e).despawn();
    }
}

/// The system UI face once it is read (start-up order can spawn text before it)
pub fn ui_font() -> Option<Handle<Font>> {
    UI_FONT.get().cloned()
}
