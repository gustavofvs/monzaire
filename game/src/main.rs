//! Monzaire: a racing simulator on LibreCorsa's own car physics. It opens on its menu: pick the car (an F1, a GT3,
//! a Le Mans Hypercar), the circuit and the settings, then drive; Esc or Options pauses.
//!
//! The physics is LibreCorsa's (MIT, commit 70b4bf7fb), unchanged, in `sim-js/` (see `lc_sim.rs`). The controls are
//! its defaults: W/↑ throttle, S/↓ brake, A/D or ←/→ steer, E/Q gear up/down, X straight-line mode, Space/Shift boost,
//! C camera, P autopilot, T auto/manual gearbox, R back on track, Backspace back to the grid, Esc quit. A controller:
//! left stick, R2/L2, R1/L1 gears, ✕ boost, □ straight-line mode, △ camera, Share/View back to the grid.
//!
//! A car imported with `tools/import_car.mjs` (your own model and sound, kept in your user data folder) is drawn:
//! `MONZAIRE_CAR=<id>` / `MONZAIRE_TRACK=<id>` override the menu's choice.
//!
//! `MONZAIRE_SHOTS=<folder>` drives a lap on the autopilot, saves screenshots along it from every camera and quits.

mod car_model;
mod car_visual;
mod engine_audio;
mod haptics;
mod lc_sim;
mod lc_track;
mod menu;
mod modes;
mod scenery;
mod showroom;
#[allow(dead_code)]
mod track;
mod track_model;
mod tyre_visual;

use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::light::CascadeShadowConfigBuilder;
use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use bevy::render::view::screenshot::{save_to_disk, Screenshot};
use bevy::window::{PresentMode, WindowResolution};
use car_visual::{CarBody, CarWheel, Livery, WheelSpin};
use lc_sim::{Controls, Frame, LcProcess};
use lc_track::Circuit;
use menu::{AppState, Paused, Settings};

/// The physics process and the lap clock
#[derive(Resource)]
struct Drive {
    sim: LcProcess,
    controls: Controls,
    frame: Frame,
    lap_start: f64,
    last_lap: Option<f64>,
    best_lap: Option<f64>,
    last_progress: f32,
    elapsed: f64,
    autopilot: bool,
    timing: bool,
}

/// What the drawing, sound and cameras need of the car, whichever physics moves it
#[derive(Resource, Default)]
pub struct CarState {
    pub position: Vec3,
    pub rotation: Quat,
    pub speed_ms: f32,
    pub rpm: f32,
    pub limiter_rpm: f32,
    pub gear: i32,
    pub throttle: f32,
    /// −1..1, + right
    pub steering: f32,
    pub straight_mode: bool,
    pub wheels: [WheelState; 4],
}

/// One corner (FL, FR, RL, RR)
#[derive(Clone, Copy, Default)]
pub struct WheelState {
    /// Hub, world
    pub hub: Vec3,
    /// The upright's orientation, world: the car's, steered (no spin)
    pub carrier: Quat,
    /// Rolled angle (rad)
    pub spin: f32,
    pub loaded_radius: f32,
    pub deflection: f32,
    pub fy: f32,
    pub grounded: bool,
    pub combined_slip: f32,
    /// 0..1
    pub wear: f32,
    pub temp_c: f32,
    pub grain: f32,
    pub blister: f32,
    /// Flat spots by sector around the tyre (16), shaved where the tyre was when it locked
    pub flat_sectors: [f32; 16],
    flat_seen: f32,
}

/// The wheel centres the car is drawn on, in its frame (FL, FR, RL, RR)
#[derive(Resource)]
struct DrawnCentres([Vec3; 4]);

/// The automatic screenshot run
#[derive(Resource)]
struct ShotRun {
    dir: std::path::PathBuf,
    next: f64,
    count: u32,
}

#[derive(Resource, Default, PartialEq, Clone, Copy)]
pub enum CameraMode {
    #[default]
    Chase,
    /// The broadcast camera on the roll hoop, over the helmet
    TCam,
    /// The driver's eye: the halo, the wheel and the mirrors in shot
    Cockpit,
    /// On the nose, low
    Nose,
    TV,
    /// Low beside the front-left tyre, looking back along the car: the tyre at work
    Tyre,
}

#[derive(Component)]
struct MainCamera;

#[derive(Component)]
struct Hud;

#[derive(Component)]
struct RpmBar;

#[derive(Component)]
struct ErsBar;

#[derive(Component)]
struct HudPanel;

#[derive(Component)]
struct HelpText;

#[derive(Component)]
struct Sun;

/// What the pause menu asked of the session
#[derive(Resource, Default, PartialEq)]
pub enum SessionCommand {
    #[default]
    None,
    Restart,
    BackToMenu,
}

fn main() {
    let settings = Settings::load();
    let shots = std::env::var("MONZAIRE_SHOTS").is_ok();
    // The DualSense's HD haptics on its USB audio, when it is plugged in
    let pad = haptics::Pad { haptics: haptics::Haptics::start(), ..default() };
    let mut app = App::new();
    app.insert_non_send(pad);
    // `user://` reads the cars you imported; it has to exist before the asset plugin starts
    car_model::register_source(&mut app);
    track_model::register_source(&mut app);
    let driving = in_state(AppState::Driving);
    let running = |p: Res<Paused>| !p.0;
    app.insert_resource(Livery::navy_bull())
        .insert_resource(settings)
        .init_resource::<SessionCommand>()
        .init_resource::<CarState>()
        .init_resource::<car_model::Rigged>()
        .init_resource::<track_model::Prepared>()
        .insert_resource(ClearColor(Color::srgb(0.52, 0.7, 0.92)))
        .insert_resource(GlobalAmbientLight { color: Color::srgb(0.75, 0.82, 1.0), brightness: 900.0, ..default() })
        .init_resource::<CameraMode>()
        .insert_resource(modes::Records::load())
        .init_resource::<modes::Timing>()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Monzaire".into(),
                resolution: WindowResolution::new(1600, 900),
                present_mode: PresentMode::AutoVsync,
                ..default()
            }),
            ..default()
        }))
        // The screenshot run skips the menu
        .insert_state(if shots { AppState::Driving } else { AppState::Menu })
        .add_plugins((menu::plugin, showroom::plugin))
        .add_systems(OnEnter(AppState::Driving), (menu::leave_menu, start_session, setup).chain())
        .add_systems(Update, (read_input, step_physics).chain().run_if(driving.clone()).run_if(running))
        .add_systems(Update, (sync_car, suspension_arms, follow_camera, update_hud, modes::track_lap, modes::update_hud, modes::late_font, shot_run, apply_settings, session_command).chain().after(step_physics).run_if(driving.clone()))
        .add_systems(Update, (track_model::prepare, car_model::rig, car_model::animate, update_tyres, tyre_visual::fly_marbles, engine_audio::update).chain().after(sync_car).run_if(driving))
        .run();
}

/// Start the physics process with the chosen car and circuit
fn start_session(mut commands: Commands, settings: Res<Settings>, menu: Res<menu::Menu>, records: Res<modes::Records>, pad: NonSend<haptics::Pad>, mut mode: ResMut<CameraMode>) {
    let track_dir = track_model::dir_for(&settings.track);
    let mut sim = match LcProcess::start(track_dir.as_deref(), &settings.car) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Monzaire: {e}");
            std::process::exit(1);
        }
    };
    sim.set_hd_haptics(pad.haptics.is_some());
    commands.insert_resource(modes::Timing::new(menu.mode, &settings.car, &settings.track, &records));
    commands.insert_resource(Circuit::new(sim.track()));
    if let Some(dir) = &track_dir {
        commands.insert_resource(track_model::TrackModel { id: dir.file_name().unwrap().to_string_lossy().into_owned() });
    }
    if let Some(model) = car_model::find(&settings.car) {
        commands.insert_resource(model);
    }
    commands.insert_resource(Drive {
        sim,
        controls: Controls::default(),
        frame: Frame::default(),
        lap_start: 0.0,
        last_lap: None,
        best_lap: None,
        last_progress: -1.0,
        elapsed: 0.0,
        autopilot: false,
        timing: false,
    });
    *mode = match settings.camera.as_str() {
        "tcam" => CameraMode::TCam,
        "cockpit" => CameraMode::Cockpit,
        "nose" => CameraMode::Nose,
        "tv" => CameraMode::TV,
        "tyre" => CameraMode::Tyre,
        _ => CameraMode::Chase,
    };
}

/// The settings into the session: the physics' aids and the DualSense, the HUD, the picture, the sound
#[allow(clippy::too_many_arguments)]
fn apply_settings(
    mut commands: Commands,
    settings: Res<Settings>,
    paused: Res<Paused>,
    mut drive: ResMut<Drive>,
    sound: Option<ResMut<engine_audio::EngineSound>>,
    mut was_paused: Local<bool>,
    cam: Query<Entity, With<MainCamera>>,
    mut sun: Query<&mut DirectionalLight, With<Sun>>,
    mut hud: Query<&mut Visibility, (With<HudPanel>, Without<HelpText>)>,
    mut help: Query<&mut Visibility, (With<HelpText>, Without<HudPanel>)>,
) {
    let muted = std::env::var("MONZAIRE_SHOTS").is_ok() || std::env::var("MONZAIRE_MUTE").is_ok();
    if let Some(mut s) = sound {
        let want = if muted || paused.0 { 0.0 } else { settings.volume };
        if s.master != want {
            s.master = want;
        }
    }
    if paused.0 != *was_paused {
        *was_paused = paused.0;
        drive.sim.set_driving(!paused.0);
        if paused.0 {
            drive.sim.quiet_pad();
        }
    }
    if !settings.is_changed() {
        return;
    }
    drive.sim.configure(&settings.physics_json());
    drive.sim.set_auto_gearbox(settings.auto_gearbox);
    if let Ok(e) = cam.single() {
        let mut e = commands.entity(e);
        if settings.bloom {
            e.insert(Bloom { intensity: 0.06, ..Bloom::NATURAL });
        } else {
            e.remove::<Bloom>();
        }
        if settings.fog {
            e.insert(DistanceFog {
                color: Color::srgba(0.62, 0.74, 0.9, 1.0),
                directional_light_color: Color::srgba(1.0, 0.92, 0.75, 0.5),
                directional_light_exponent: 24.0,
                falloff: FogFalloff::from_visibility_colors(2200.0, Color::srgb(0.4, 0.5, 0.65), Color::srgb(0.8, 0.85, 0.95)),
            });
        } else {
            e.remove::<DistanceFog>();
        }
    }
    for mut l in &mut sun {
        l.shadow_maps_enabled = settings.shadows;
    }
    let vis = |on: bool| if on { Visibility::Inherited } else { Visibility::Hidden };
    for mut v in &mut hud {
        *v = vis(settings.hud);
    }
    for mut v in &mut help {
        *v = vis(settings.help);
    }
}

/// The pause menu's restart and back-to-menu
fn session_command(mut cmd: ResMut<SessionCommand>, mut drive: ResMut<Drive>, mut exit: MessageWriter<AppExit>) {
    match std::mem::take(&mut *cmd) {
        SessionCommand::None => {}
        SessionCommand::Restart => {
            drive.sim.reset();
            drive.timing = false;
            drive.last_progress = -1.0;
            drive.last_lap = None;
        }
        SessionCommand::BackToMenu => {
            // A fresh start is the clean way to swap the car and circuit: the physics process, the models and the
            // sound all go with this one
            drive.sim.quiet_pad();
            if let Ok(exe) = std::env::current_exe() {
                let _ = std::process::Command::new(exe).env_remove("MONZAIRE_CAR").env_remove("MONZAIRE_TRACK").spawn();
            }
            exit.write(AppExit::Success);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    assets: Res<AssetServer>,
    model: Option<Res<car_model::CarModel>>,
    livery: Res<Livery>,
    circuit: Res<Circuit>,
    track: Option<Res<track_model::TrackModel>>,
    mut drive: ResMut<Drive>,
) {
    match &track {
        Some(t) => track_model::spawn(&mut commands, &assets, t),
        None => lc_track::spawn_world(&circuit, &mut commands, &mut meshes, &mut materials, &mut images),
    }
    // The car at rest on the grid gives where its wheels are
    let rest = drive.sim.step(1e-4, &Controls::default());
    let (fr, rr) = (rest.wheels[0].loaded_radius.max(0.3), rest.wheels[2].loaded_radius.max(0.3));
    let body = car_visual::spawn_car(&mut commands, &mut meshes, &mut materials, &livery, fr, rr, model.is_none());
    let centres = if let Some(model) = &model {
        // LibreCorsa draws its car with the model's origin at the physics' ground-level origin
        car_model::spawn(&mut commands, &assets, model, body, model.wheel_centres);
        if model.sound.is_some() {
            let dir = car_model::cars_dir().join(&model.id).join("audio");
            if let Some(sound) = engine_audio::start(&mut commands, &assets, &format!("user://{}/audio", model.id), &dir) {
                commands.insert_resource(sound);
            }
        }
        model.wheel_centres
    } else {
        rest.wheels.map(|w| Vec3::new(w.contact[0], w.contact[1] + w.loaded_radius, w.contact[2]))
    };
    commands.insert_resource(DrawnCentres(centres));
    commands.insert_resource(tyre_visual::Marbles::new(&mut meshes, &mut materials));

    // Sun with three shadow cascades over the near 300 m: sharp at the car, cheap on a weak GPU
    commands.spawn((
        Sun,
        DirectionalLight { illuminance: 11_000.0, shadow_maps_enabled: true, color: Color::srgb(1.0, 0.96, 0.9), ..default() },
        Transform::from_rotation(Quat::from_euler(EulerRot::YXZ, 0.9, -0.85, 0.0)),
        CascadeShadowConfigBuilder { num_cascades: 3, first_cascade_far_bound: 18.0, maximum_distance: 300.0, ..default() }.build(),
    ));

    let start = Vec3::from(rest.position);
    commands.spawn((
        Camera3d::default(),
        MainCamera,
        Projection::Perspective(PerspectiveProjection { fov: 62f32.to_radians(), far: 4000.0, ..default() }),
        Tonemapping::AgX,
        Bloom { intensity: 0.06, ..Bloom::NATURAL },
        DistanceFog {
            color: Color::srgba(0.62, 0.74, 0.9, 1.0),
            directional_light_color: Color::srgba(1.0, 0.92, 0.75, 0.5),
            directional_light_exponent: 24.0,
            falloff: FogFalloff::from_visibility_colors(2200.0, Color::srgb(0.4, 0.5, 0.65), Color::srgb(0.8, 0.85, 0.95)),
        },
        Transform::from_translation(start + Vec3::new(0.0, 3.0, -8.0)).looking_at(start, Vec3::Y),
    ));

    spawn_hud(&mut commands);
    modes::spawn_hud(&mut commands);
    if let Ok(dir) = std::env::var("MONZAIRE_SHOTS") {
        let dir = std::path::PathBuf::from(dir);
        let _ = std::fs::create_dir_all(&dir);
        commands.insert_resource(ShotRun { dir, next: 3.0, count: 0 });
        drive.sim.set_autopilot(true);
        drive.autopilot = true;
    }
}

fn shot_run(mut commands: Commands, drive: Res<Drive>, circuit: Res<Circuit>, run: Option<ResMut<ShotRun>>, mut mode: ResMut<CameraMode>, mut exit: MessageWriter<AppExit>) {
    let Some(mut run) = run else { return };
    if drive.elapsed < run.next {
        return;
    }
    let f = &drive.frame;
    let at = circuit.locate(Vec3::from(f.position));
    println!(
        "shot {:02}: t {:5.1}s  s {:6.0} m  lat {:5.1} m  {:3.0} km/h  g{} {:5.0} rpm  {:4.1} g  tyres {:3.0}/{:3.0}/{:3.0}/{:3.0}C wear {:.2}%  best {}",
        run.count, drive.elapsed, at.s, at.lateral, f.speed_ms * 3.6, f.gear, f.rpm, f.lat_g,
        f.tyre_temp_c[0], f.tyre_temp_c[1], f.tyre_temp_c[2], f.tyre_temp_c[3], f.tyre_wear_pct[2], fmt_time(drive.best_lap)
    );
    let path = run.dir.join(format!("shot-{:02}.png", run.count));
    commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
    run.count += 1;
    run.next += 5.0;
    *mode = match run.count % 6 {
        0 => CameraMode::Chase,
        1 => CameraMode::Cockpit,
        2 => CameraMode::TCam,
        3 => CameraMode::Tyre,
        4 => CameraMode::Nose,
        _ => CameraMode::TV,
    };
    if run.count >= 24 {
        exit.write(AppExit::Success);
    }
}

fn spawn_hud(commands: &mut Commands) {
    let panel = Color::srgba(0.02, 0.03, 0.08, 0.72);
    commands
        .spawn(Node { position_type: PositionType::Absolute, bottom: Val::Px(24.0), left: Val::Percent(50.0), margin: UiRect::left(Val::Px(-390.0)), width: Val::Px(780.0), flex_direction: FlexDirection::Column, padding: UiRect::all(Val::Px(12.0)), row_gap: Val::Px(6.0), ..default() })
        .insert((BackgroundColor(panel), HudPanel))
        .with_children(|p| {
            p.spawn((Text::new(""), TextFont { font_size: FontSize::Px(18.0), ..default() }, TextColor(Color::WHITE), Hud));
            // Rev bar
            p.spawn((Node { width: Val::Percent(100.0), height: Val::Px(8.0), ..default() }, BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.12))))
                .with_children(|b| {
                    b.spawn((Node { width: Val::Percent(0.0), height: Val::Percent(100.0), ..default() }, BackgroundColor(Color::srgb(1.0, 0.78, 0.0)), RpmBar));
                });
            // Energy store
            p.spawn((Node { width: Val::Percent(100.0), height: Val::Px(5.0), ..default() }, BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.12))))
                .with_children(|b| {
                    b.spawn((Node { width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() }, BackgroundColor(Color::srgb(0.2, 0.75, 1.0)), ErsBar));
                });
        });
    commands.spawn((
        HelpText,
        Text::new("W/S acelerar/frear | A/D virar | E/Q marchas | X modo reta | Espaco boost | T auto/manual | C camera | R volta a pista | Backspace grid | P piloto automatico | Esc pausa\nControle: analogico, R2/L2, R1/L1 marchas, X boost, Quadrado modo reta, Triangulo camera, Options pausa"),
        TextFont { font_size: FontSize::Px(14.0), ..default() },
        TextColor(Color::srgba(1.0, 1.0, 1.0, 0.75)),
        Node { position_type: PositionType::Absolute, top: Val::Px(12.0), left: Val::Px(14.0), ..default() },
    ));
}

fn read_input(keys: Res<ButtonInput<KeyCode>>, pads: Query<&Gamepad>, mut drive: ResMut<Drive>, mut cam: ResMut<CameraMode>, mut settings: ResMut<Settings>) {
    let down = |k: &[KeyCode]| k.iter().any(|k| keys.pressed(*k));
    let hit = |k: &[KeyCode]| k.iter().any(|k| keys.just_pressed(*k));
    let mut c = Controls {
        throttle: if down(&[KeyCode::KeyW, KeyCode::ArrowUp]) { 1.0 } else { 0.0 },
        brake: if down(&[KeyCode::KeyS, KeyCode::ArrowDown]) { 1.0 } else { 0.0 },
        stick: None,
        keys: (if down(&[KeyCode::KeyD, KeyCode::ArrowRight]) { 1.0 } else { 0.0 }) - (if down(&[KeyCode::KeyA, KeyCode::ArrowLeft]) { 1.0 } else { 0.0 }),
        shift_up: hit(&[KeyCode::KeyE]),
        shift_down: hit(&[KeyCode::KeyQ]),
        aero: hit(&[KeyCode::KeyX]),
        boost: down(&[KeyCode::Space, KeyCode::ShiftLeft, KeyCode::ShiftRight]),
    };
    let mut camera = hit(&[KeyCode::KeyC]);
    let mut restart = hit(&[KeyCode::Backspace]);
    for pad in &pads {
        // The raw stick: LibreCorsa's dead zone, curve and steering assist shape it in the physics process
        c.stick = Some(pad.left_stick().x);
        c.throttle = c.throttle.max(pad.get(GamepadButton::RightTrigger2).unwrap_or(0.0));
        c.brake = c.brake.max(pad.get(GamepadButton::LeftTrigger2).unwrap_or(0.0));
        c.shift_up |= pad.just_pressed(GamepadButton::RightTrigger);
        c.shift_down |= pad.just_pressed(GamepadButton::LeftTrigger);
        c.aero |= pad.just_pressed(GamepadButton::West);
        c.boost |= pad.pressed(GamepadButton::South);
        camera |= pad.just_pressed(GamepadButton::North);
        restart |= pad.just_pressed(GamepadButton::Select);
    }
    drive.controls = c;
    // The driver takes the car back from the autopilot with a pedal or the stick, as in LibreCorsa
    if drive.autopilot && (c.throttle > 0.15 || c.brake > 0.15 || c.stick.is_some_and(|s| s.abs() > 0.3) || c.keys != 0.0) {
        drive.autopilot = false;
        drive.sim.set_autopilot(false);
    }
    if keys.just_pressed(KeyCode::KeyP) {
        drive.autopilot = !drive.autopilot;
        let on = drive.autopilot;
        drive.sim.set_autopilot(on);
    }
    if keys.just_pressed(KeyCode::KeyT) {
        // Through the settings, so the menu shows it and it is kept
        settings.auto_gearbox = !drive.frame.auto_gearbox;
    }
    if camera {
        *cam = match *cam {
            CameraMode::Chase => CameraMode::TCam,
            CameraMode::TCam => CameraMode::Cockpit,
            CameraMode::Cockpit => CameraMode::Nose,
            CameraMode::Nose => CameraMode::TV,
            CameraMode::TV => CameraMode::Tyre,
            CameraMode::Tyre => CameraMode::Chase,
        };
    }
    if keys.just_pressed(KeyCode::KeyR) {
        drive.sim.recover();
    }
    if restart {
        drive.sim.reset();
        drive.timing = false;
        drive.last_progress = -1.0;
    }
}

fn step_physics(time: Res<Time>, mut drive: ResMut<Drive>, mut pad: NonSendMut<haptics::Pad>) {
    let dt = time.delta_secs();
    let c = drive.controls;
    drive.frame = drive.sim.step(dt, &c);
    let had = pad.haptics.is_some();
    let usb = drive.frame.pad == 2;
    let now = time.elapsed_secs_f64();
    let running = pad.get(now, usb).is_some();
    if running != had {
        drive.sim.set_hd_haptics(running);
    }
    if let Some(pad) = pad.haptics.as_ref() {
        if usb {
            pad.set(&drive.frame.haptics);
            if drive.frame.shift {
                // LibreCorsa's gear-change knock, at the player's haptics strength
                pad.pulse(0.035, 110.0, 0.5 * 1.35);
            }
        } else {
            pad.silence();
        }
    }
    drive.elapsed += dt as f64;
    // Laps: crossing the line forwards
    let p = drive.frame.progress;
    if p >= 0.0 && drive.last_progress > 0.9 && p < 0.1 {
        // The first crossing starts the clock; a lap after that is timed
        if drive.timing {
            let lap = drive.elapsed - drive.lap_start;
            drive.last_lap = Some(lap);
            drive.best_lap = Some(drive.best_lap.map_or(lap, |b: f64| b.min(lap)));
        }
        drive.timing = true;
        drive.lap_start = drive.elapsed;
    }
    if p >= 0.0 {
        drive.last_progress = p;
    }
}

fn sync_car(
    time: Res<Time>,
    drive: Res<Drive>,
    circuit: Res<Circuit>,
    centres: Res<DrawnCentres>,
    mut car: ResMut<CarState>,
    mut body: Query<&mut Transform, (With<CarBody>, Without<CarWheel>, Without<WheelSpin>)>,
    mut wheels: Query<(&CarWheel, &mut Transform), (Without<CarBody>, Without<WheelSpin>)>,
    mut spins: Query<(&WheelSpin, &mut Transform), (Without<CarBody>, Without<CarWheel>)>,
) {
    let f = &drive.frame;
    let dt = time.delta_secs();
    let pos = Vec3::from(f.position);
    let rot = Quat::from_xyzw(f.rotation[0], f.rotation[1], f.rotation[2], f.rotation[3]).normalize();
    car.position = pos;
    car.rotation = rot;
    car.speed_ms = f.speed_ms;
    car.rpm = f.rpm;
    car.limiter_rpm = f.limiter_rpm;
    car.gear = f.gear;
    car.throttle = f.throttle;
    car.steering = f.steering;
    car.straight_mode = f.x_mode;
    // Road-wheel angle: the rack over the lock; + right is a turn about −Y
    let steer_rad = -f.steering * circuit.lock_deg.to_radians();
    for i in 0..4 {
        let w = &f.wheels[i];
        let c = centres.0[i];
        // LibreCorsa seats the wheels on the road under the model's own corners: no drawn wheel travel
        let hub_local = Vec3::new(c.x, w.contact[1] + w.loaded_radius, c.z);
        let s = &mut car.wheels[i];
        s.hub = pos + rot * hub_local;
        s.carrier = rot * Quat::from_rotation_y(if i < 2 { steer_rad } else { 0.0 });
        s.spin = (s.spin + w.spin_vel * dt).rem_euclid(std::f32::consts::TAU);
        s.loaded_radius = w.loaded_radius;
        s.deflection = w.deflection.max(0.0);
        s.fy = w.fy;
        s.grounded = w.fz > 1.0;
        s.combined_slip = w.combined_slip;
        s.wear = f.tyre_wear_pct[i] / 100.0;
        s.temp_c = f.tyre_temp_c[i];
        s.grain = f.grain[i];
        s.blister = f.blister[i];
        // The physics' flat-spot severity grows while a wheel locks: the growth is shaved into the sector on the road
        let grown = f.flat_spot[i] - s.flat_seen;
        if grown > 0.0 {
            let k = ((s.spin.rem_euclid(std::f32::consts::TAU) / std::f32::consts::TAU * 16.0) as usize).min(15);
            s.flat_sectors[k] = (s.flat_sectors[k] + grown * 4.0).min(1.0);
            s.flat_sectors[(k + 1) % 16] = (s.flat_sectors[(k + 1) % 16] + grown * 1.5).min(1.0);
            s.flat_sectors[(k + 15) % 16] = (s.flat_sectors[(k + 15) % 16] + grown * 1.5).min(1.0);
        } else if f.flat_spot[i] < s.flat_seen - 0.01 {
            // fresh tyres
            s.flat_sectors = [0.0; 16];
        }
        s.flat_seen = f.flat_spot[i];
    }
    if let Ok(mut t) = body.single_mut() {
        t.translation = pos;
        t.rotation = rot;
    }
    // The carrier is steered; the rim spins under it, the tyre rolls in its own mesh
    for (w, mut t) in &mut wheels {
        t.translation = car.wheels[w.0].hub;
        t.rotation = car.wheels[w.0].carrier;
    }
    for (w, mut t) in &mut spins {
        t.rotation = Quat::from_rotation_x(car.wheels[w.0].spin);
    }
}

/// Deform each tyre from its load and paint its wear; shed rubber where it slides
fn update_tyres(mut commands: Commands, car: Res<CarState>, mut tyres: Query<&mut tyre_visual::DeformableTyre>, mut meshes: ResMut<Assets<Mesh>>, mut marbles: ResMut<tyre_visual::Marbles>) {
    for mut tyre in &mut tyres {
        let w = &car.wheels[tyre.index];
        let load = tyre_visual::TyreLoad {
            rotation: w.spin,
            deflection: if w.grounded { w.deflection } else { 0.0 },
            road_normal: w.carrier.inverse() * (car.rotation * Vec3::Y),
            fy: if w.grounded { w.fy } else { 0.0 },
            fx: 0.0,
            wear: w.wear,
            sector_wear: w.flat_sectors,
            grain: w.grain,
            blister: w.blister,
            compound: monzaire_physics::Compound::Soft,
        };
        tyre.update(&load, &mut meshes);
    }
    let velocity = car.rotation * Vec3::Z * car.speed_ms;
    for (i, w) in car.wheels.iter().enumerate() {
        let patch = w.hub - car.rotation * Vec3::Y * w.loaded_radius;
        let across = w.carrier * Vec3::X;
        let half = if i < 2 { 0.17 } else { 0.21 };
        if w.grounded {
            marbles.shed(&mut commands, i, w.wear, patch, velocity, half, across);
        } else {
            marbles.reset_wear(car.wheels.each_ref().map(|w| w.wear));
        }
    }
}

/// A camera bolted to the car at one of the model's anchors (car frame: +X left, +Y up, +Z forward), pitched down
fn onboard(car: &CarState, model: Option<&car_model::CarModel>, name: &str, fallback: (Vec3, f32, f32)) -> (Transform, f32) {
    let (pos, pitch, fov) = model.and_then(|m| m.cameras.get(name).copied()).unwrap_or(fallback);
    // A Bevy camera looks down −Z: turned to the car's +Z, then pitched
    let rot = car.rotation * Quat::from_rotation_y(std::f32::consts::PI) * Quat::from_rotation_x(pitch);
    (Transform::from_translation(car.position + car.rotation * pos).with_rotation(rot), fov)
}

fn follow_camera(time: Res<Time>, car: Res<CarState>, circuit: Res<Circuit>, mode: Res<CameraMode>, settings: Res<Settings>, model: Option<Res<car_model::CarModel>>, mut cam: Query<(&mut Transform, &mut Projection), With<MainCamera>>) {
    let model = model.as_deref();
    let Ok((mut t, mut proj)) = cam.single_mut() else { return };
    let pos = car.position;
    let rot = car.rotation;
    let fwd = rot * Vec3::Z;
    let flat_fwd = Vec3::new(fwd.x, 0.0, fwd.z).normalize_or(Vec3::Z);
    let dt = time.delta_secs();
    let fov = match *mode {
        CameraMode::Chase => {
            let speed = car.speed_ms;
            let want = pos - flat_fwd * (6.2 + speed * 0.012) + Vec3::Y * 1.9;
            let k = 1.0 - (-dt * 9.0).exp();
            t.translation = t.translation.lerp(want, k);
            *t = t.looking_at(pos + flat_fwd * 2.5 + Vec3::Y * 0.6, Vec3::Y);
            62.0 + speed * 0.06
        }
        CameraMode::Cockpit => {
            // LibreCorsa's driver's-eye anchor, a touch wider with speed as it does
            let (tr, fov) = onboard(&car, model, "cockpit", (Vec3::new(0.0, 0.74, 0.0), -5.9f32.to_radians(), 55.0));
            *t = tr;
            fov + (car.speed_ms / 90.0).min(1.0) * 4.0
        }
        CameraMode::TCam => {
            let (tr, fov) = onboard(&car, model, "tcam", (Vec3::new(0.09, 1.06, -0.36), -12.3f32.to_radians(), 55.0));
            *t = tr;
            fov + (car.speed_ms / 90.0).min(1.0) * 5.0
        }
        CameraMode::Nose => {
            let (tr, fov) = onboard(&car, model, "bumper", (Vec3::new(0.0, 0.71, 2.38), 0.0, 55.0));
            *t = tr;
            fov + 10.0
        }
        CameraMode::Tyre => {
            // Bolted to the car ahead of and outside the front-left wheel, at hub height
            let eye = pos + rot * Vec3::new(1.55, 0.3, 2.6);
            let target = pos + rot * Vec3::new(0.75, 0.15, 1.5);
            *t = Transform::from_translation(eye).looking_at(target, rot * Vec3::Y);
            50.0
        }
        CameraMode::TV => {
            // The nearest of the trackside cameras, every 250 m
            let at = circuit.locate(pos);
            let slot = ((at.s + 125.0) / 250.0).floor() * 250.0;
            let i = circuit.index_at(slot);
            let lat = -(circuit.samples[i].wall[0] + 4.0);
            t.translation = circuit.point(i, lat) + Vec3::Y * 6.0;
            *t = t.looking_at(pos, Vec3::Y);
            let dist = t.translation.distance(pos);
            (2400.0 / dist.max(20.0)).clamp(10.0, 60.0)
        }
    };
    if let Projection::Perspective(p) = &mut *proj {
        p.fov = (fov + settings.fov_offset).clamp(10.0, 110.0).to_radians();
    }
}

fn fmt_time(t: Option<f64>) -> String {
    match t {
        Some(t) => format!("{}:{:06.3}", (t / 60.0) as u32, t % 60.0),
        None => "-:--.---".into(),
    }
}

fn update_hud(drive: Res<Drive>, settings: Res<Settings>, mut text: Query<&mut Text, With<Hud>>, mut rpm: Query<&mut Node, (With<RpmBar>, Without<ErsBar>)>, mut ers: Query<&mut Node, (With<ErsBar>, Without<RpmBar>)>) {
    let f = &drive.frame;
    let gear = match f.gear {
        -1 => "R".to_string(),
        0 => "N".to_string(),
        g => g.to_string(),
    };
    if let Ok(mut txt) = text.single_mut() {
        txt.0 = format!(
            "{gear}  {:>3} {}  {:>5.0} rpm  {}{}{}\nVolta {}  Melhor {}  Ultima {}\nPneus C  {:>3.0} {:>3.0} / {:>3.0} {:>3.0}   Desgaste {:>4.1}% {:>4.1}% / {:>4.1}% {:>4.1}%   G {:>4.1} lat {:>4.1} long",
            (f.speed_ms * if settings.kmh { 3.6 } else { 2.236_94 }).round(),
            if settings.kmh { "km/h" } else { "mph" },
            f.rpm,
            if f.auto_gearbox { "AUTO" } else { "MANUAL" },
            if f.x_mode { "  MODO X" } else { "" },
            if drive.autopilot { "  PILOTO AUTO" } else { "" },
            fmt_time(drive.timing.then(|| drive.elapsed - drive.lap_start)),
            fmt_time(drive.best_lap),
            fmt_time(drive.last_lap),
            f.tyre_temp_c[0], f.tyre_temp_c[1], f.tyre_temp_c[2], f.tyre_temp_c[3],
            f.tyre_wear_pct[0], f.tyre_wear_pct[1], f.tyre_wear_pct[2], f.tyre_wear_pct[3],
            f.lat_g, f.long_g,
        );
    }
    if let Ok(mut n) = rpm.single_mut() {
        let lim = f.limiter_rpm.max(1.0);
        n.width = Val::Percent(((f.rpm - 0.35 * lim) / (0.65 * lim) * 100.0).clamp(0.0, 100.0));
    }
    if let Ok(mut n) = ers.single_mut() {
        n.width = Val::Percent(f.ers_pct.clamp(0.0, 100.0));
    }
}

/// A suspension link: from its pickup on the chassis (body space) to its joint on the upright (carrier space)
#[derive(Component)]
struct Link {
    wheel: usize,
    inner: Vec3,
    outer: Vec3,
}

/// An open-wheeler's wishbones, track rods and pushrods, drawn as rods that follow the wheels as they steer and move
#[allow(clippy::too_many_arguments)]
fn suspension_arms(
    mut commands: Commands,
    mut made: Local<bool>,
    settings: Res<Settings>,
    car: Res<CarState>,
    centres: Res<DrawnCentres>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut links: Query<(&Link, &mut Transform)>,
) {
    if !*made {
        *made = true;
        if settings.car != "lc26" {
            return;
        }
        let rod = meshes.add(Cylinder::new(1.0, 1.0));
        let carbon = materials.add(StandardMaterial { base_color: Color::srgb(0.04, 0.04, 0.045), perceptual_roughness: 0.35, metallic: 0.2, ..default() });
        for i in 0..4 {
            let c = centres.0[i];
            let side = c.x.signum();
            let front = i < 2;
            let inner_x = side * if front { 0.2 } else { 0.32 };
            let inward = -side * 0.13;
            let (lo, hi) = (c.y - 0.06, c.y + if front { 0.14 } else { 0.1 });
            // (inner in body space, outer on the upright, thickness)
            let mut parts = vec![
                (Vec3::new(inner_x, lo, c.z + 0.32), Vec3::new(inward, -0.13, 0.0), 0.017),
                (Vec3::new(inner_x, lo, c.z - 0.32), Vec3::new(inward, -0.13, 0.0), 0.017),
                (Vec3::new(inner_x, hi, c.z + 0.28), Vec3::new(inward, 0.15, 0.0), 0.015),
                (Vec3::new(inner_x, hi, c.z - 0.28), Vec3::new(inward, 0.15, 0.0), 0.015),
                // The pushrod, from low on the upright up to the rocker inside the body
                (Vec3::new(side * 0.24, c.y + 0.26, c.z), Vec3::new(inward * 0.8, -0.1, 0.0), 0.013),
            ];
            // Track rod (front) or toe link (rear)
            let tz = if front { 0.12 } else { -0.14 };
            parts.push((Vec3::new(inner_x, c.y + 0.02, c.z + tz), Vec3::new(inward, 0.0, tz), 0.012));
            for (inner, outer, r) in parts {
                commands.spawn((Link { wheel: i, inner, outer }, Mesh3d(rod.clone()), MeshMaterial3d(carbon.clone()), Transform::from_scale(Vec3::new(r, 1.0, r))));
            }
        }
        return;
    }
    for (l, mut t) in &mut links {
        let w = &car.wheels[l.wheel];
        let a = car.position + car.rotation * l.inner;
        let b = w.hub + w.carrier * l.outer;
        let d = b - a;
        let len = d.length().max(0.01);
        let r = t.scale.x;
        *t = Transform { translation: (a + b) * 0.5, rotation: Quat::from_rotation_arc(Vec3::Y, d / len), scale: Vec3::new(r, len, r) };
    }
}
