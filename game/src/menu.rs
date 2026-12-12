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
    pub shadows: bool,
    pub bloom: bool,
    pub fog: bool,
    // Camera and HUD
    pub camera: String,
    pub fov_offset: f32,
    pub hud: bool,
    pub help: bool,
    pub kmh: bool,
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
            shadows: true,
            bloom: true,
            fog: true,
            camera: "chase".into(),
            fov_offset: 0.0,
            hud: true,
            help: true,
            kmh: true,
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
        }
        // The environment still picks, for scripts and the screenshot run
        if let Ok(c) = std::env::var("MONZAIRE_CAR") {
            s.car = c;
        }
        if let Ok(t) = std::env::var("MONZAIRE_TRACK") {
            s.track = t;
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
            "volume": self.volume, "shadows": self.shadows, "bloom": self.bloom, "fog": self.fog,
            "camera": self.camera, "fovOffset": self.fov_offset, "hud": self.hud, "help": self.help, "kmh": self.kmh,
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
        b("shadows", &mut self.shadows);
        b("bloom", &mut self.bloom);
        b("fog", &mut self.fog);
        s("camera", &mut self.camera);
        f("fovOffset", &mut self.fov_offset);
        b("hud", &mut self.hud);
        b("help", &mut self.help);
        b("kmh", &mut self.kmh);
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

pub struct CarInfo {
    pub id: &'static str,
    pub name: &'static str,
    pub class: &'static str,
    /// Three headline figures: value, caption
    pub stats: [(&'static str, &'static str); 3],
    pub specs: &'static str,
    pub behaviour: &'static str,
}

pub const CARS: &[CarInfo] = &[
    CarInfo {
        id: "lc26",
        name: "F1 2026",
        class: "Fórmula 1",
        stats: [("750 kW", "motor + híbrido"), ("768 kg", "com piloto"), ("345 km/h", "velocidade máxima")],
        specs: "1,6 V6 turbo híbrido · tração traseira · aerodinâmica ativa (modo reta)",
        behaviour: "Muita pressão aerodinâmica: quanto mais rápido, mais grudado. Em curva lenta a traseira escorrega fácil na saída com o torque do híbrido. Freia de 300 a 0 em uns 100 m. A bateria acaba nas retas longas: gerencie o boost.",
    },
    CarInfo {
        id: "gt3-296",
        name: "GT3 296",
        class: "GT3",
        stats: [("420 kW", "com BoP"), ("1330 kg", "com piloto"), ("285 km/h", "velocidade máxima")],
        specs: "3,0 V6 biturbo · motor central · tração traseira · ABS e controle de tração",
        behaviour: "Motor central: entra rápido na curva e, passando do limite, a traseira gira mais depressa que num GT3 de motor dianteiro. O turbo chega com um pequeno atraso na saída: dose o pé. Bem menos aerodinâmica que um F1: as curvas lentas se decidem no pneu.",
    },
    CarInfo {
        id: "lmh-499",
        name: "Hypercar 499",
        class: "Le Mans Hypercar",
        stats: [("500 kW", "no total"), ("1110 kg", "com piloto"), ("340 km/h", "velocidade máxima")],
        specs: "2,9 V6 biturbo + motor elétrico dianteiro de 200 kW · 4x4 acima de 190 km/h",
        behaviour: "Abaixo de 190 km/h é tração traseira: cuidado com o pé na saída das curvas lentas. Acima disso o motor dianteiro puxa junto, e o carro sai firme das curvas rápidas, com menos patinada. Sem ABS, como no regulamento: você modula o freio.",
    },
];

pub fn car_info(id: &str) -> &'static CarInfo {
    CARS.iter().find(|c| c.id == id).unwrap_or(&CARS[0])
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
}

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
                    description: str_of("description"),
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
        });
        out
    })
}

pub fn tracks() -> Vec<(String, String)> {
    track_list().iter().map(|t| (t.id.clone(), t.name.clone())).collect()
}

fn track_info(id: &str) -> &'static TrackInfo {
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
    AudioVideo,
    CameraHud,
}

const TABS: [Tab; 4] = [Tab::Driving, Tab::Pad, Tab::AudioVideo, Tab::CameraHud];

impl Tab {
    fn label(self) -> &'static str {
        match self {
            Tab::Driving => "Pilotagem",
            Tab::Pad => "DualSense",
            Tab::AudioVideo => "Áudio e vídeo",
            Tab::CameraHud => "Câmera e HUD",
        }
    }
    fn footer(self) -> &'static str {
        match self {
            Tab::Driving => "“Padrão do carro” usa o que a equipe usaria. Desligar o controle de tração e o ABS deixa o carro como ele é: derrapa, trava roda, sai de frente e de traseira.",
            Tab::Pad => "Os gatilhos endurecem com a pressão do freio e vibram quando a roda trava ou patina. Os hápticos HD funcionam com o controle no cabo USB.",
            Tab::AudioVideo => "Desligar sombras e neblina deixa o jogo mais leve em computadores mais fracos.",
            Tab::CameraHud => "Troque a câmera durante a corrida com C ou Triângulo.",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Key {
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
    Shadows,
    Bloom,
    Fog,
    Camera,
    Fov,
    Hud,
    Help,
    Units,
}

#[derive(Clone, PartialEq, Debug)]
enum Item {
    Go(Screen),
    Drive,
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
}

impl Default for Menu {
    fn default() -> Self {
        Self { screen: Screen::Main, focus: 0, built: None, items: Vec::new(), live_changed: false, stick_wait: 0.0 }
    }
}

impl Menu {
    /// The car the list's focus is on (the showroom shows it)
    pub fn previewed_car(&self) -> Option<String> {
        match (self.screen, self.items.get(self.focus)) {
            (Screen::Car, Some(Item::PickCar(i))) => Some(CARS[*i].id.to_string()),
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
}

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
    TrackName,
    TrackPlace,
    TrackStat(usize, bool),
    TrackText,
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
const ACCENT: Color = Color::srgb(0.93, 0.13, 0.1); // the one accent: racing red
const GREEN: Color = ACCENT;
const RED: Color = Color::srgb(1.0, 0.271, 0.227); // systemRed
const LABEL: Color = Color::srgb(1.0, 1.0, 1.0);
const SECONDARY: Color = Color::srgba(0.922, 0.922, 0.961, 0.6);
const TERTIARY: Color = Color::srgba(0.922, 0.922, 0.961, 0.3);
const GROUP: Color = Color::srgba(0.1, 0.1, 0.11, 0.72);
const ROW_FOCUS: Color = Color::srgba(0.35, 0.35, 0.38, 0.9);
const SEPARATOR: Color = Color::srgba(0.33, 0.33, 0.35, 0.6);
const FILL: Color = Color::srgba(0.47, 0.47, 0.5, 0.32);
const CARD: Color = Color::srgba(0.06, 0.06, 0.07, 0.62);

/// San Francisco, the Mac's own system font, read from the system at start (never shipped with the game)
static UI_FONT: std::sync::OnceLock<Handle<Font>> = std::sync::OnceLock::new();
/// The display face: condensed and slanted, the look of speed (DIN Condensed, also from the system)
static DISPLAY_FONT: std::sync::OnceLock<Handle<Font>> = std::sync::OnceLock::new();

fn load_font(mut fonts: ResMut<Assets<Font>>) {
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

fn font(size: f32, weight: FontWeight) -> TextFont {
    TextFont {
        font: FontSource::Handle(UI_FONT.get().cloned().unwrap_or_default()),
        font_size: FontSize::Px(size),
        weight,
        ..default()
    }
}

/// Condensed, slanted, upper case: titles, the big menu, the numbers
fn display(t: impl Into<String>, size: f32, color: Color) -> (Text, TextFont, TextColor) {
    let font = match DISPLAY_FONT.get() {
        Some(h) => TextFont { font: FontSource::Handle(h.clone()), font_size: FontSize::Px(size), style: FontStyle::Oblique(Some(12.0)), ..default() },
        None => TextFont { style: FontStyle::Oblique(Some(12.0)), ..font(size, FontWeight::BOLD) },
    };
    (Text::new(t.into().to_uppercase()), font, TextColor(color))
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
            Tab::AudioVideo => &[Key::Volume, Key::Shadows, Key::Bloom, Key::Fog],
            Tab::CameraHud => &[Key::Camera, Key::Fov, Key::Hud, Key::Help, Key::Units],
        };
        v.extend(keys.iter().map(|k| Item::Setting(*k)));
        v
    };
    match screen {
        Screen::Main => vec![Item::Drive, Item::Go(Screen::Car), Item::Go(Screen::Track), Item::Go(Screen::Settings(Tab::Driving)), Item::Quit],
        Screen::Car => {
            let mut v = vec![Item::Back];
            v.extend((0..CARS.len()).map(Item::PickCar));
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

const CAMERAS: [&str; 6] = ["chase", "tcam", "cockpit", "nose", "tv", "tyre"];

fn camera_name(c: &str) -> &'static str {
    match c {
        "tcam" => "T-cam",
        "cockpit" => "Piloto",
        "nose" => "Bico",
        "tv" => "TV",
        "tyre" => "Pneu",
        _ => "Perseguição",
    }
}

/// A row's name and control
fn row(item: &Item, s: &Settings) -> (String, Control) {
    use Control::*;
    match item {
        Item::Drive => ("Correr".into(), None),
        Item::Go(Screen::Car) => ("Carro".into(), Chevron(car_info(&s.car).name.into())),
        Item::Go(Screen::Track) => ("Pista".into(), Chevron(track_name(&s.track))),
        Item::Go(_) => ("Ajustes".into(), Chevron(String::new())),
        Item::Quit => ("Sair do jogo".into(), None),
        Item::Resume => ("Continuar".into(), None),
        Item::Restart => ("Reiniciar do grid".into(), None),
        Item::BackToMenu => ("Trocar carro ou pista".into(), Chevron(String::new())),
        Item::PickCar(i) => (CARS[*i].name.into(), Check(CARS[*i].id == s.car, CARS[*i].class.into())),
        Item::PickTrack(id) => (track_name(id), Check(*id == s.track, track_info(id).place.split(" · ").last().unwrap_or("").to_string())),
        Item::Tab(t) => (t.label().into(), None),
        Item::Back => ("Voltar".into(), None),
        Item::Setting(k) => {
            let slider = |v: f32, max: f32| Slider(v / max, pct(v));
            let (name, c) = match k {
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
                Key::Shadows => ("Sombras", Toggle(s.shadows)),
                Key::Bloom => ("Brilho (bloom)", Toggle(s.bloom)),
                Key::Fog => ("Neblina de distância", Toggle(s.fog)),
                Key::Camera => ("Câmera inicial", Choice(camera_name(&s.camera).into())),
                Key::Fov => ("Campo de visão", Slider((s.fov_offset + 15.0) / 35.0, format!("{:+.0}°", s.fov_offset))),
                Key::Hud => ("Painel na tela", Toggle(s.hud)),
                Key::Help => ("Ajuda dos controles", Toggle(s.help)),
                Key::Units => ("Velocidade em", Choice(if s.kmh { "km/h".into() } else { "mph".into() })),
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
        Key::Shadows => s.shadows = !s.shadows,
        Key::Bloom => s.bloom = !s.bloom,
        Key::Fog => s.fog = !s.fog,
        Key::Camera => {
            let i = CAMERAS.iter().position(|c| *c == s.camera).unwrap_or(0) as i32;
            s.camera = CAMERAS[((i + dir).rem_euclid(CAMERAS.len() as i32)) as usize].into();
        }
        Key::Fov => stepf(&mut s.fov_offset, 1.0, -15.0, 20.0),
        Key::Hud => s.hud = !s.hud,
        Key::Help => s.help = !s.help,
        Key::Units => s.kmh = !s.kmh,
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

fn glass_fill(tint: f32, angle: f32) -> BackgroundGradient {
    let w = |a: f32| Color::srgba(1.0, 1.0, 1.0, a);
    BackgroundGradient(vec![
        Gradient::Linear(LinearGradient::new(angle, vec![ColorStop::auto(w(0.15)), ColorStop::new(w(0.035), Val::Percent(30.0)), ColorStop::new(w(0.0), Val::Percent(55.0)), ColorStop::new(w(0.02), Val::Percent(80.0)), ColorStop::auto(w(0.08))])),
        Gradient::Linear(LinearGradient::to_bottom(vec![ColorStop::auto(Color::srgba(0.09, 0.09, 0.11, tint)), ColorStop::auto(Color::srgba(0.03, 0.03, 0.04, tint + 0.1))])),
    ])
}

fn glass(px: f32) -> impl Bundle {
    (
        LiquidGlass(0.6),
        glass_fill(0.5, 0.6),
        BorderColor { top: Color::srgba(1.0, 1.0, 1.0, 0.28), left: Color::srgba(1.0, 1.0, 1.0, 0.16), right: Color::srgba(1.0, 1.0, 1.0, 0.08), bottom: Color::srgba(1.0, 1.0, 1.0, 0.05) },
        BoxShadow::new(Color::srgba(0.0, 0.0, 0.0, 0.55), Val::Px(0.0), Val::Px(24.0), Val::Px(0.0), Val::Px(64.0)),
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
            LiquidGlass(2.2),
            glass_fill(0.55, 2.2),
            BorderColor { top: Color::srgba(1.0, 1.0, 1.0, 0.22), left: Color::srgba(1.0, 1.0, 1.0, 0.12), right: Color::srgba(1.0, 1.0, 1.0, 0.06), bottom: Color::srgba(1.0, 1.0, 1.0, 0.04) },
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
                    r.spawn(Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: Val::Px(12.0), ..default() }).with_children(|v| match control {
                        Control::None => {}
                        Control::Chevron(_) => {
                            v.spawn((ValueText(*i), text("", 18.0, FontWeight::NORMAL, SECONDARY)));
                            v.spawn(text("›", 24.0, FontWeight::MEDIUM, TERTIARY));
                        }
                        Control::Choice(_) => {
                            v.spawn(text("‹", 20.0, FontWeight::MEDIUM, TERTIARY));
                            v.spawn((ValueText(*i), text("", 18.0, FontWeight::NORMAL, SECONDARY), Node { min_width: Val::Px(150.0), justify_content: JustifyContent::Center, ..default() }, TextLayout::justify(Justify::Center)));
                            v.spawn(text("›", 20.0, FontWeight::MEDIUM, TERTIARY));
                        }
                        Control::Check(_, _) => {
                            v.spawn((ValueText(*i), text("", 16.0, FontWeight::NORMAL, SECONDARY)));
                        }
                        Control::Toggle(on) => {
                            // The iOS switch: a pill, the knob slides across it
                            let t = if on { 1.0 } else { 0.0 };
                            v.spawn((
                                ToggleTrack(*i, t),
                                Node { width: Val::Px(51.0), height: Val::Px(31.0), border_radius: radius(15.5), ..default() },
                                BackgroundColor(if on { GREEN } else { FILL }),
                            ))
                            .with_children(|tr| {
                                tr.spawn((
                                    ToggleKnob(*i),
                                    Node { position_type: PositionType::Absolute, top: Val::Px(2.0), left: Val::Px(2.0 + 20.0 * t), width: Val::Px(27.0), height: Val::Px(27.0), border_radius: radius(13.5), ..default() },
                                    BackgroundColor(Color::WHITE),
                                    BoxShadow::new(Color::srgba(0.0, 0.0, 0.0, 0.3), Val::Px(0.0), Val::Px(3.0), Val::Px(0.0), Val::Px(8.0)),
                                ));
                            });
                        }
                        Control::Slider(f, _) => {
                            v.spawn((Node { width: Val::Px(190.0), height: Val::Px(6.0), border_radius: radius(3.0), ..default() }, BackgroundColor(FILL))).with_children(|tr| {
                                tr.spawn((SliderFill(*i, f), Node { width: Val::Percent(f * 100.0), height: Val::Percent(100.0), border_radius: radius(3.0), ..default() }, BackgroundColor(ACCENT)));
                            });
                            v.spawn((ValueText(*i), text("", 16.0, FontWeight::MEDIUM, SECONDARY), Node { width: Val::Px(52.0), ..default() }, TextLayout::justify(Justify::Right)));
                        }
                    });
                });
                if k + 1 < n {
                    // The hairline, inset like iOS's
                    g.spawn(Node { height: Val::Px(1.0), margin: UiRect::left(Val::Px(20.0)), ..default() }).insert(BackgroundColor(SEPARATOR));
                }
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

fn header(parent: &mut ChildSpawnerCommands, title: &str, subtitle: &str) {
    parent.spawn(display(title, 60.0, LABEL));
    if !subtitle.is_empty() {
        parent.spawn(text(subtitle, 17.0, FontWeight::NORMAL, SECONDARY));
    }
}

fn hints(parent: &mut ChildSpawnerCommands) {
    parent.spawn((
        text("↑ ↓  navegar     ◀ ▶  ajustar     Enter / X  escolher     Esc / O  voltar     L1 R1  abas", 13.0, FontWeight::MEDIUM, TERTIARY),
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
            Item::PickCar(c) => CARS[*c].id == s.car,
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
        Backdrop(0.0),
    ));
    if in_session {
        root.insert(BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.0)));
    } else {
        root.insert(BackgroundGradient(vec![
            Gradient::Linear(LinearGradient::new(LinearGradient::TO_RIGHT, vec![ColorStop::auto(Color::srgba(0.0, 0.0, 0.0, 0.82)), ColorStop::new(Color::srgba(0.0, 0.0, 0.0, 0.25), Val::Percent(48.0)), ColorStop::auto(Color::srgba(0.0, 0.0, 0.0, 0.0))])),
            Gradient::Linear(LinearGradient::to_bottom(vec![ColorStop::auto(Color::srgba(0.0, 0.0, 0.0, 0.0)), ColorStop::new(Color::srgba(0.0, 0.0, 0.0, 0.0), Val::Percent(60.0)), ColorStop::auto(Color::srgba(0.0, 0.0, 0.0, 0.75))])),
        ]));
    }
    root.with_children(|root| {
        let content = Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(18.0), ..default() };
        let enter = (Enter(0.0), UiTransform::IDENTITY);
        match screen {
            Screen::Main => {
                // Floating over the car: the name top left, the big menu low left, the car's card low right
                root.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(90.0), top: Val::Px(70.0), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: Val::Px(16.0), ..default() }, enter)).with_children(|t| {
                    t.spawn((Node { width: Val::Px(10.0), height: Val::Px(54.0), ..default() }, BackgroundColor(ACCENT), UiTransform { rotation: Rot2::degrees(12.0), ..default() }));
                    t.spawn(display("Monzaire", 74.0, LABEL));
                });
                root.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(90.0), top: Val::Px(150.0), ..default() }, Enter(0.0), UiTransform::IDENTITY))
                    .with_children(|t| {
                        t.spawn(text("Física de verdade. Do jeito que o carro é.", 19.0, FontWeight::MEDIUM, SECONDARY));
                    });
                root.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(70.0), bottom: Val::Px(90.0), flex_direction: FlexDirection::Column, row_gap: Val::Px(4.0), width: Val::Px(560.0), ..default() }, Enter(0.0), UiTransform::IDENTITY))
                    .with_children(|c| {
                        for (i, it) in &items {
                            big_entry(c, *i, it);
                        }
                    });
                root.spawn((glass(30.0), Enter(0.0), UiTransform::IDENTITY))
                    .insert(Node { position_type: PositionType::Absolute, right: Val::Px(70.0), bottom: Val::Px(90.0), width: Val::Px(500.0), padding: UiRect::all(Val::Px(28.0)), border: UiRect::all(Val::Px(1.0)), border_radius: radius(22.0), flex_direction: FlexDirection::Column, ..default() })
                    .with_children(|d| detail(d, false));
                // Where you will race
                root.spawn((Node { position_type: PositionType::Absolute, right: Val::Px(70.0), top: Val::Px(78.0), flex_direction: FlexDirection::Row, column_gap: Val::Px(10.0), align_items: AlignItems::Center, padding: UiRect::axes(Val::Px(18.0), Val::Px(10.0)), border_radius: radius(22.0), border: UiRect::all(Val::Px(1.0)), ..default() }, LiquidGlass(1.0), glass_fill(0.45, 1.0), BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.16)), Enter(0.0), UiTransform::IDENTITY))
                    .with_children(|t| {
                        t.spawn((Node { width: Val::Px(8.0), height: Val::Px(8.0), border_radius: radius(4.0), ..default() }, BackgroundColor(ACCENT)));
                        let info = track_info(&s.track);
                        let km = if info.length_km > 0.0 { format!("   {:.2} km", info.length_km).replace('.', ",") } else { String::new() };
                        t.spawn(text(format!("{}{km}", info.name), 16.0, FontWeight::SEMIBOLD, LABEL));
                    });
            }
            Screen::Pause => {
                root.spawn((glass(36.0), enter)).insert(Node { width: Val::Px(520.0), row_gap: Val::Px(18.0), padding: UiRect::all(Val::Px(36.0)), border: UiRect::all(Val::Px(1.0)), border_radius: radius(28.0), flex_direction: FlexDirection::Column, ..default() }).with_children(|c| {
                    header(c, "Pausa", &format!("{}  ·  {}", car_info(&s.car).name, track_name(&s.track)));
                    c.spawn(Node { height: Val::Px(4.0), ..default() });
                    primary(c, 0, Val::Percent(100.0));
                    group(c, &pick(&|i| matches!(i, Item::Restart | Item::Go(_) | Item::BackToMenu)), s, Val::Percent(100.0));
                    group(c, &pick(&|i| matches!(i, Item::Quit)), s, Val::Percent(100.0));
                });
            }
            Screen::Car => {
                root.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(90.0), top: Val::Px(60.0), flex_direction: FlexDirection::Column, row_gap: Val::Px(14.0), ..default() }, enter)).with_children(|c| {
                    back_link(c, 0);
                    c.spawn(display("Carro", 60.0, LABEL));
                    c.spawn(text("Cada um com a física do carro de verdade.", 17.0, FontWeight::NORMAL, SECONDARY));
                    c.spawn(Node { height: Val::Px(6.0), ..default() });
                    group(c, &pick(&|i| matches!(i, Item::PickCar(_))), s, Val::Px(440.0));
                });
                root.spawn((glass(30.0), Enter(0.0), UiTransform::IDENTITY))
                    .insert(Node { position_type: PositionType::Absolute, right: Val::Px(70.0), bottom: Val::Px(80.0), width: Val::Px(620.0), padding: UiRect::all(Val::Px(30.0)), border: UiRect::all(Val::Px(1.0)), border_radius: radius(26.0), flex_direction: FlexDirection::Column, ..default() })
                    .with_children(|d| detail(d, true));
            }
            Screen::Track => {
                root.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(90.0), top: Val::Px(60.0), flex_direction: FlexDirection::Column, row_gap: Val::Px(14.0), ..default() }, enter)).with_children(|c| {
                    back_link(c, 0);
                    c.spawn(display("Pista", 60.0, LABEL));
                    c.spawn(Node { height: Val::Px(6.0), ..default() });
                    group(c, &pick(&|i| matches!(i, Item::PickTrack(_))), s, Val::Px(460.0));
                });
                root.spawn((glass(30.0), Enter(0.0), UiTransform::IDENTITY))
                    .insert(Node { position_type: PositionType::Absolute, right: Val::Px(70.0), bottom: Val::Px(90.0), width: Val::Px(600.0), padding: UiRect::all(Val::Px(30.0)), border: UiRect::all(Val::Px(1.0)), border_radius: radius(22.0), flex_direction: FlexDirection::Column, ..default() })
                    .with_children(|d| {
                        d.spawn((Detail::TrackPlace, text("", 14.0, FontWeight::SEMIBOLD, Color::srgb(1.0, 0.42, 0.36))));
                        d.spawn((Detail::TrackName, display("", 46.0, LABEL), Node { margin: UiRect::top(Val::Px(6.0)), ..default() }));
                        d.spawn(Node { flex_direction: FlexDirection::Row, column_gap: Val::Px(40.0), margin: UiRect::vertical(Val::Px(16.0)), ..default() }).with_children(|r| {
                            for k in 0..3 {
                                r.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(2.0), ..default() }).with_children(|st| {
                                    st.spawn((Detail::TrackStat(k, true), display("", 36.0, LABEL)));
                                    st.spawn((Detail::TrackStat(k, false), text("", 13.0, FontWeight::MEDIUM, SECONDARY)));
                                });
                            }
                        });
                        d.spawn((Detail::TrackText, text("", 15.0, FontWeight::NORMAL, SECONDARY)));
                    });
            }
            Screen::Settings(t) | Screen::PauseSettings(t) => {
                let mut panel = root.spawn((content, enter));
                if in_session {
                    panel.insert((LiquidGlass(0.4), glass_fill(0.6, 0.4), Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(18.0), padding: UiRect::all(Val::Px(36.0)), border_radius: radius(28.0), ..default() }));
                }
                panel.with_children(|c| {
                    back_link(c, 0);
                    header(c, "Ajustes", "");
                    // The segmented control
                    c.spawn((
                        Node { flex_direction: FlexDirection::Row, padding: UiRect::all(Val::Px(3.0)), border_radius: radius(11.0), width: Val::Px(720.0), ..default() },
                        BackgroundColor(FILL),
                    ))
                    .with_children(|seg| {
                        for (i, it) in &items {
                            if let Item::Tab(tab) = it {
                                seg.spawn(item_bundle(
                                    *i,
                                    RowStyle::Segment,
                                    Node { flex_grow: 1.0, flex_basis: Val::Px(0.0), height: Val::Px(36.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border_radius: radius(8.0), ..default() },
                                    if *tab == t { Color::srgb(0.39, 0.39, 0.4) } else { Color::NONE },
                                ))
                                .with_children(|b| {
                                    b.spawn((ItemLabel(*i), text("", 15.0, if *tab == t { FontWeight::SEMIBOLD } else { FontWeight::MEDIUM }, LABEL)));
                                });
                            }
                        }
                    });
                    c.spawn(Node { height: Val::Px(2.0), ..default() });
                    group(c, &pick(&|i| matches!(i, Item::Setting(_))), s, Val::Px(720.0));
                    c.spawn((text(t.footer(), 14.0, FontWeight::NORMAL, SECONDARY), Node { width: Val::Px(700.0), margin: UiRect::left(Val::Px(20.0)), ..default() }));
                });
            }
        }
        if !in_session {
            hints(root);
        }
        // Light streaks across the screen on every change, like a car flashing past
        for (k, (y, w, delay)) in [(22.0, 46.0, 0.0), (61.0, 30.0, 0.06), (83.0, 38.0, 0.11)].into_iter().enumerate() {
            root.spawn((
                Streak(-delay - k as f32 * 0.0),
                Node { position_type: PositionType::Absolute, top: Val::Percent(y), left: Val::Percent(0.0), width: Val::Percent(w), height: Val::Px(if k == 0 { 3.0 } else { 2.0 }), ..default() },
                BackgroundGradient(vec![Gradient::Linear(LinearGradient::new(LinearGradient::TO_RIGHT, vec![ColorStop::auto(ACCENT.with_alpha(0.0)), ColorStop::new(ACCENT.with_alpha(0.9), Val::Percent(80.0)), ColorStop::auto(Color::srgba(1.0, 0.85, 0.8, 1.0))]))]),
                UiTransform::from_translation(Val2::percent(-120.0, 0.0)),
            ));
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
        .add_systems(Update, (rebuild, navigate, refresh, animate, shimmer, menu_shots).chain());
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
        Item::Drive => {
            settings.save();
            next.set(AppState::Driving);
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
            settings.car = CARS[*i].id.into();
            settings.save();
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
    mut labels: Query<(&ItemLabel, &mut Text), (Without<ValueText>, Without<Detail>)>,
    mut values: Query<(&ValueText, &mut Text), (Without<ItemLabel>, Without<Detail>)>,
    mut details: Query<(&Detail, &mut Text), (Without<ItemLabel>, Without<ValueText>)>,
) {
    let set = |t: &mut Text, s: String| {
        if t.0 != s {
            t.0 = s;
        }
    };
    let big = matches!(menu.screen, Screen::Main);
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
        Some(Item::PickCar(i)) => &CARS[*i],
        _ => car_info(&settings.car),
    };
    let track = track_info(&menu.previewed_track().unwrap_or_else(|| settings.track.clone()));
    for (d, mut t) in &mut details {
        let s = match d {
            Detail::Class => car.class.to_uppercase(),
            Detail::Name => car.name.to_uppercase(),
            Detail::Stat(k, true) => car.stats[*k].0.to_uppercase(),
            Detail::Stat(k, false) => car.stats[*k].1.into(),
            Detail::Specs => car.specs.into(),
            Detail::Behaviour => car.behaviour.into(),
            Detail::TrackName => track.name.to_uppercase(),
            Detail::TrackPlace => track.place.to_uppercase(),
            Detail::TrackStat(0, true) => if track.length_km > 0.0 { format!("{:.2} KM", track.length_km).replace('.', ",") } else { "—".into() },
            Detail::TrackStat(0, false) => "extensão".into(),
            Detail::TrackStat(1, true) => if track.turns > 0 { track.turns.to_string() } else { "—".into() },
            Detail::TrackStat(1, false) => "curvas".into(),
            Detail::TrackStat(_, true) => if track.direction.is_empty() { "—".into() } else if track.direction.contains("anti") { "ANTI-HORÁRIO".into() } else { "HORÁRIO".into() },
            Detail::TrackStat(_, false) => "sentido".into(),
            Detail::TrackText => track.description.clone(),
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
    mut knobs: Query<(&ToggleKnob, &mut Node), Without<SliderFill>>,
    mut fills: Query<(&mut SliderFill, &mut Node), Without<ToggleKnob>>,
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
                bg.0 = mix(ACCENT, Color::srgb(1.0, 0.3, 0.24), f);
                tr.scale = Vec2::splat(1.0 + 0.035 * f);
                if let Some(mut sh) = shadow {
                    if let Some(s) = sh.0.first_mut() {
                        s.color = Color::srgba(0.93, 0.13, 0.1, 0.55 * f);
                    }
                }
            }
            RowStyle::Segment => {
                let selected = matches!(menu.items.get(it.index), Some(Item::Tab(t)) if Some(*t) == current_tab);
                let base = if selected { Color::srgb(0.39, 0.39, 0.4) } else { Color::NONE };
                bg.0 = mix(base, Color::srgba(0.93, 0.13, 0.1, 0.55), f * 0.8);
            }
            RowStyle::Link => {
                bg.0 = mix(Color::NONE, ACCENT.with_alpha(0.16), f);
            }
            RowStyle::Big => {
                // The bar sweeps in from the left and the entry slides right, like a car passing
                bg.0 = mix(Color::NONE, ACCENT.with_alpha(0.92), f);
                tr.translation = Val2::px(18.0 * f, 0.0);
            }
        }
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
        Screen::Main,
        Screen::Car,
        Screen::Track,
        Screen::Settings(Tab::Driving),
        Screen::Settings(Tab::Pad),
        Screen::Settings(Tab::AudioVideo),
        Screen::Settings(Tab::CameraHud),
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
        menu.screen = screens[k];
    }
    step.0 += 1;
    step.1 = now + 1.2;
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
