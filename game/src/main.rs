#![recursion_limit = "256"]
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
mod graphics;
mod haptics;
mod hud;
mod chase_camera;
mod wheel_display;
mod race;
mod neon;
mod f1like;
mod webhud;
mod render_scale;
mod loading;
mod lc_sim;
mod lc_track;
mod menu;
mod modes;
mod scenery;
mod showroom;
#[allow(dead_code)]
mod track;
mod track_model;
mod toon;
mod tyre_visual;

use bevy::light::CascadeShadowConfigBuilder;
use bevy::prelude::*;
use bevy::render::view::screenshot::{save_to_disk, Screenshot};
use bevy::window::{PresentMode, WindowResolution};
use car_visual::{CarBody, CarWheel, Livery, WheelSpin};
use lc_sim::{Controls, Frame, LcProcess};
use lc_track::Circuit;
use menu::{AppState, Paused, Settings};

/// The physics process and the lap clock
#[derive(Resource)]
pub struct Drive {
    sim: LcProcess,
    controls: Controls,
    frame: Frame,
    lap_start: f64,
    last_lap: Option<f64>,
    best_lap: Option<f64>,
    last_progress: f32,
    pub elapsed: f64,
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
    /// Just ahead of the steering wheel, the dash in shot
    Dash,
    /// Over the driver's left shoulder
    Shoulder,
    /// High behind the car
    Helicopter,
}

impl CameraMode {
    /// The order the camera key goes through them (LibreCorsa's cycle first, then the extra views)
    pub const CYCLE: [CameraMode; 9] = [
        CameraMode::Cockpit,
        CameraMode::Dash,
        CameraMode::TCam,
        CameraMode::Chase,
        CameraMode::TV,
        CameraMode::Shoulder,
        CameraMode::Nose,
        CameraMode::Helicopter,
        CameraMode::Tyre,
    ];
    pub fn parse(s: &str) -> CameraMode {
        match s {
            "tcam" => CameraMode::TCam,
            "cockpit" => CameraMode::Cockpit,
            "nose" => CameraMode::Nose,
            "tv" => CameraMode::TV,
            "tyre" => CameraMode::Tyre,
            "dash" => CameraMode::Dash,
            "shoulder" => CameraMode::Shoulder,
            "helicopter" => CameraMode::Helicopter,
            _ => CameraMode::Chase,
        }
    }
    pub fn next(self) -> CameraMode {
        let i = Self::CYCLE.iter().position(|c| *c == self).unwrap_or(0);
        Self::CYCLE[(i + 1) % Self::CYCLE.len()]
    }
}

#[derive(Component)]
pub struct MainCamera;

#[derive(Component)]
struct HudPanel;

#[derive(Component)]
pub struct HelpText;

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
    // Paused, or still behind the loading screen: the physics waits
    let running = |p: Res<Paused>, l: Res<loading::Loading>| !p.0 && !l.on;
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
                // No waiting on the display: a frame that misses 16 ms is shown at 18 ms, not held to 33 ms (the stutter)
                present_mode: PresentMode::AutoNoVsync,
                ..default()
            }),
            ..default()
        }))
        // The screenshot run skips the menu
        .insert_state(if shots { AppState::Driving } else { AppState::Menu })
        .add_plugins((menu::plugin, showroom::plugin))
        .add_plugins(hud::HudPlugin)
        .add_plugins(wheel_display::WheelDisplayPlugin)
        .add_plugins(race::RacePlugin)
        .add_plugins((neon::NeonPlugin, f1like::F1LikePlugin, webhud::WebHudPlugin))
        .add_plugins(loading::LoadingPlugin)
        .add_plugins(toon::ToonPlugin)
        .add_systems(OnEnter(AppState::Driving), (menu::leave_menu, start_session, setup).chain())
        .add_systems(Update, (read_input, step_physics).chain().run_if(driving.clone()).run_if(running))
        .add_systems(Update, (sync_car, suspension_arms, follow_camera, modes::track_lap, modes::update_hud, modes::late_font, shot_run, bench, apply_settings, session_command).chain().after(step_physics).run_if(driving.clone()))
        .add_systems(Update, (graphics::speed_post, graphics::speed_streaks).after(follow_camera).run_if(in_state(AppState::Driving)))
        .add_systems(PostUpdate, graphics::cull_far_props.run_if(in_state(AppState::Driving)))
        .add_systems(Update, (render_scale::follow, track_model::prepare, track_model::budget, car_model::rig, car_model::animate, update_tyres, tyre_visual::fly_marbles, engine_audio::update).chain().after(sync_car).run_if(driving))
        .run();
}

/// Start the physics process with the chosen car and circuit
pub fn start_session(mut commands: Commands, settings: Res<Settings>, menu: Res<menu::Menu>, records: Res<modes::Records>, pad: NonSend<haptics::Pad>, mut mode: ResMut<CameraMode>) {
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
    *mode = CameraMode::parse(&settings.camera);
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
    mut sun: Query<(Entity, &mut DirectionalLight), With<Sun>>,
    sky: Option<Res<graphics::SkyMap>>,
    mut window: Query<&mut Window, With<bevy::window::PrimaryWindow>>,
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
    // The window always draws at the screen's own scale; the 3D view's resolution is `render_scale`'s
    if let Ok(mut w) = window.single_mut() {
        if w.resolution.scale_factor_override().is_some() {
            w.resolution.set_scale_factor_override(None);
        }
    }
    let sun_e = sun.iter().next().map(|(e, _)| e);
    if let Ok(e) = cam.single() {
        graphics::apply(&mut commands, e, sun_e, &settings, sky.as_deref());
    }
    for (_, mut l) in &mut sun {
        l.shadow_maps_enabled = settings.shadow_q > 0;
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
fn session_command(mut cmd: ResMut<SessionCommand>, mut drive: ResMut<Drive>, race: Option<Res<race::Race>>, mut exit: MessageWriter<AppExit>) {
    match std::mem::take(&mut *cmd) {
        SessionCommand::None => {}
        SessionCommand::Restart => {
            drive.sim.reset();
            // A race starts again from the lights
            if let Some(r) = &race {
                drive.sim.start_race(&r.json);
                if drive.autopilot {
                    drive.sim.set_autopilot(true);
                }
            }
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
pub fn setup(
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
        DirectionalLight { illuminance: 14_000.0, shadow_maps_enabled: true, color: Color::srgb(1.0, 0.94, 0.84), ..default() },
        Transform::from_rotation(graphics::sun_rotation()),
        CascadeShadowConfigBuilder { num_cascades: 3, first_cascade_far_bound: 18.0, maximum_distance: 300.0, ..default() }.build(),
    ));
    commands.insert_resource(graphics::SkyMap(graphics::sky(&mut images)));

    let start = Vec3::from(rest.position);
    commands.spawn((
        Camera3d::default(),
        MainCamera,
        Projection::Perspective(PerspectiveProjection { fov: 62f32.to_radians(), far: 4000.0, ..default() }),
        Transform::from_translation(start + Vec3::new(0.0, 3.0, -8.0)).looking_at(start, Vec3::Y),
    ));

    spawn_hud(&mut commands);
    modes::spawn_hud(&mut commands);
    if let Ok(dir) = std::env::var("MONZAIRE_SHOTS") {
        let dir = std::path::PathBuf::from(dir);
        let _ = std::fs::create_dir_all(&dir);
        commands.insert_resource(ShotRun { dir, next: std::env::var("MONZAIRE_SHOTS_AT").ok().and_then(|v| v.parse().ok()).unwrap_or(3.0), count: 0 });
        drive.sim.set_autopilot(true);
        drive.autopilot = true;
    }
}

/// `MONZAIRE_BENCH=1` with the screenshot run: the chase camera only, no pictures but one at the end, and the frame
/// times from 8 s to 38 s of driving summed up in one line (`BENCH ...`), then quit
fn bench(time: Res<Time>, drive: Res<Drive>, mut mode: ResMut<CameraMode>, mut frames: Local<Vec<f32>>, mut exit: MessageWriter<AppExit>, mut done: Local<bool>, mut tail: Local<u32>, mut commands: Commands, run: Option<Res<ShotRun>>, windows: Query<&Window>) {
    if std::env::var("MONZAIRE_BENCH").is_err() {
        return;
    }
    if *done {
        // A few frames for the last picture to reach the disk
        *tail += 1;
        if *tail > 30 {
            exit.write(AppExit::Success);
        }
        return;
    }
    // `MONZAIRE_BENCH_CAM`: which camera to measure
    if let Ok(c) = std::env::var("MONZAIRE_BENCH_CAM") {
        let want = match c.as_str() {
            "cockpit" => CameraMode::Cockpit,
            "dash" => CameraMode::Dash,
            "tcam" => CameraMode::TCam,
            "tv" => CameraMode::TV,
            "heli" => CameraMode::Helicopter,
            "shoulder" => CameraMode::Shoulder,
            _ => CameraMode::Chase,
        };
        if *mode != want {
            *mode = want;
        }
    }
    if drive.elapsed > 8.0 && drive.elapsed <= 38.0 {
        frames.push(time.delta_secs() * 1000.0);
    } else if drive.elapsed > 38.0 {
        *done = true;
        let mut v = frames.clone();
        v.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let n = v.len().max(1);
        let avg = v.iter().sum::<f32>() / n as f32;
        let p99 = v[(n * 99 / 100).min(n - 1)];
        let px = windows.iter().next().map(|w| (w.physical_width(), w.physical_height())).unwrap_or_default();
        println!("BENCH fps {:.1}  frame {:.1} ms  1% low {:.1} fps  worst {:.1} ms  frames {}  {}x{} px", 1000.0 / avg, avg, 1000.0 / p99, v.last().copied().unwrap_or(0.0), n, px.0, px.1);
        if let Some(run) = run {
            commands.spawn(Screenshot::primary_window()).observe(save_to_disk(run.dir.join("bench.png")));
        }
    }
}

fn shot_run(mut commands: Commands, drive: Res<Drive>, circuit: Res<Circuit>, run: Option<ResMut<ShotRun>>, mut mode: ResMut<CameraMode>, mut exit: MessageWriter<AppExit>) {
    let Some(mut run) = run else { return };
    if std::env::var("MONZAIRE_BENCH").is_ok() {
        return;
    }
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
    *mode = [CameraMode::Chase, CameraMode::Cockpit, CameraMode::Dash, CameraMode::Shoulder, CameraMode::Helicopter, CameraMode::TCam][run.count as usize % 6];
    if run.count >= 24 {
        exit.write(AppExit::Success);
    }
}

fn spawn_hud(commands: &mut Commands) {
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
        *cam = cam.next();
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

/// `MONZAIRE_FPS=1`: every two seconds, the frame time (mean and worst) and how much of it the physics took
#[derive(Default)]
struct FrameStats {
    t: f32,
    n: u32,
    worst: f32,
    sim: f32,
    sim_worst: f32,
}

pub fn step_physics(time: Res<Time>, mut drive: ResMut<Drive>, mut pad: NonSendMut<haptics::Pad>, mut stats: Local<FrameStats>, race: Option<Res<race::Race>>) {
    let dt = time.delta_secs();
    let c = drive.controls;
    let t0 = std::time::Instant::now();
    // Pipelined: the physics works out the next step while this frame draws (one frame behind the pad)
    drive.frame = drive.sim.step_ahead(dt, &c, race.is_some());
    if std::env::var("MONZAIRE_FPS").is_ok() {
        let sim = t0.elapsed().as_secs_f32() * 1000.0;
        stats.t += dt;
        stats.n += 1;
        stats.worst = stats.worst.max(dt * 1000.0);
        stats.sim += sim;
        stats.sim_worst = stats.sim_worst.max(sim);
        if stats.t > 2.0 {
            println!("fps {:.0}  quadro {:.1} ms (pior {:.1})  fisica {:.1} ms (pior {:.1})", stats.n as f32 / stats.t, stats.t * 1000.0 / stats.n as f32, stats.worst, stats.sim / stats.n as f32, stats.sim_worst);
            *stats = FrameStats::default();
        }
    }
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

/// The driver's head: where it is pushed by the forces, where it looks
#[derive(Default)]
struct Head {
    last_pos: Option<Vec3>,
    last_fwd: Vec3,
    vel: Vec3,
    accel: Vec3,
    offset: Vec3,
    offset_vel: Vec3,
    look: f32,
}

/// A cheap smooth noise: a few sines at odd rates
fn wobble(t: f32, seed: f32) -> f32 {
    (t * 31.0 + seed).sin() * 0.5 + (t * 53.7 + seed * 2.3).sin() * 0.3 + (t * 89.1 + seed * 4.1).sin() * 0.2
}

#[allow(clippy::too_many_arguments)]
fn follow_camera(
    time: Res<Time>,
    car: Res<CarState>,
    drive: Res<Drive>,
    circuit: Res<Circuit>,
    mode: Res<CameraMode>,
    settings: Res<Settings>,
    model: Option<Res<car_model::CarModel>>,
    mut cam: Query<(&mut Transform, &mut Projection), With<MainCamera>>,
    mut head: Local<Head>,
    mut chase: Local<chase_camera::ChaseCamera>,
    mut heli: Local<Option<(Vec3, Vec3, Vec3)>>,
) {
    let model = model.as_deref();
    let Ok((mut t, mut proj)) = cam.single_mut() else { return };
    let pos = car.position;
    let rot = car.rotation;
    let fwd = rot * Vec3::Z;
    let flat_fwd = Vec3::new(fwd.x, 0.0, fwd.z).normalize_or(Vec3::Z);
    let dt = time.delta_secs().max(1e-4);
    // The car's acceleration (from its path) and how fast it turns: what the driver's body feels
    if let Some(last) = head.last_pos {
        let v = (pos - last) / dt;
        if (v - head.vel).length() < 80.0 {
            let a = (v - head.vel) / dt;
            let k = 1.0 - (-dt * 6.0).exp();
            head.accel = head.accel.lerp(a.clamp_length_max(60.0), k);
        }
        head.vel = v;
    }
    head.last_pos = Some(pos);
    if !(head.vel.is_finite() && head.accel.is_finite() && head.offset.is_finite() && head.offset_vel.is_finite() && head.look.is_finite()) {
        *head = Head { last_pos: Some(pos), ..default() };
    }
    let yaw_rate = if head.last_fwd.length_squared() > 0.5 { head.last_fwd.cross(flat_fwd).y.clamp(-1.0, 1.0).asin() / dt } else { 0.0 };
    head.last_fwd = flat_fwd;
    // The head on its neck: a spring, pushed against the acceleration (back under power, forward on the brakes,
    // out of the corner), in the car's frame
    let felt = rot.inverse() * head.accel;
    let push = Vec3::new(-felt.x * 0.0035, -felt.y * 0.0015, -felt.z * 0.0045).clamp_length_max(0.09);
    let (stiff, damp) = (90.0, 13.0);
    let force = (push - head.offset) * stiff - head.offset_vel * damp;
    head.offset_vel += force * dt;
    let step = head.offset_vel * dt;
    head.offset += step;
    // Eyes into the corner, ahead of the car's own turning
    let want_look = (yaw_rate * 0.32).clamp(-0.22, 0.22);
    head.look += (want_look - head.look) * (1.0 - (-dt * 5.0).exp());
    let rush = ((car.speed_ms - 15.0) / 70.0).clamp(0.0, 1.0);
    let tm = time.elapsed_secs();
    let shake = |amp: f32| Vec3::new(wobble(tm, 1.0), wobble(tm, 7.0), wobble(tm * 0.7, 3.0)) * amp * rush * rush;
    let fov = match *mode {
        CameraMode::Chase => {
            // LibreCorsa's dynamic chase camera
            let wheelbase = model.map(|m| (m.wheel_centres[0].z - m.wheel_centres[2].z).abs()).filter(|w| *w > 1.5).unwrap_or(3.0);
            // Anything not a number in (the physics' first frames, a teleport) would stick in the camera's smoothing
            // for good: the view went flat fog
            let fin = |x: f32| if x.is_finite() { x } else { 0.0 };
            let input = chase_camera::ChaseInput {
                car_pos: pos,
                car_rot: rot,
                car_vel: if head.vel.is_finite() { head.vel } else { Vec3::ZERO },
                long_g: fin(drive.frame.long_g),
                lat_g: fin(drive.frame.lat_g),
                vert_g: 1.0 + fin(head.accel.y) / 9.81,
                wheelbase,
                cg_height: 0.3,
                boost: drive.frame.boost,
            };
            let mut o = chase.update(dt, &input);
            if !(o.position.is_finite() && o.look_at.is_finite() && o.up.is_finite() && o.fov_deg.is_finite()) {
                *chase = default();
                o = chase.update(dt, &input);
            }
            *t = Transform::from_translation(o.position).looking_at(o.look_at, o.up);
            o.fov_deg
        }
        CameraMode::Dash => {
            // Just ahead of the wheel, from the driver's eye (LibreCorsa's fallback over-wheel view)
            let (tr, _) = onboard(&car, model, "cockpit", (Vec3::new(0.0, 0.74, 0.0), 0.0, 55.0));
            let eye = model.and_then(|m| m.cameras.get("cockpit").map(|c| c.0)).unwrap_or(Vec3::new(0.0, 0.74, 0.0));
            let at = car.position + rot * (eye + Vec3::new(0.0, -0.05, 0.25));
            let _ = tr;
            *t = Transform::from_translation(at + rot * shake(0.003)).with_rotation(rot * Quat::from_rotation_y(std::f32::consts::PI) * Quat::from_rotation_x((-8f32).to_radians()));
            58.0 + rush * 4.0
        }
        CameraMode::Shoulder => {
            // Over the driver's left shoulder: the helmet on the right, the wheel and the halo in shot
            let eye = model.and_then(|m| m.cameras.get("cockpit").map(|c| c.0)).unwrap_or(Vec3::new(0.0, 0.74, 0.0));
            let base = model.and_then(|m| m.cameras.get("shoulder").map(|c| c.0)).unwrap_or(eye + Vec3::new(0.24, 0.04, -0.15));
            let at = car.position + rot * (base + head.offset * 0.7 + shake(0.003));
            let target = car.position + rot * (base + Vec3::new(-0.13, -0.1, 5.5));
            *t = Transform::from_translation(at).looking_at(target, rot * Vec3::Y);
            58.0 + rush * 5.0
        }
        CameraMode::Helicopter => {
            // High behind the car, flying after it
            let want = pos - flat_fwd * 28.0 + Vec3::new(14.0, 24.0, 14.0);
            let look_want = pos + flat_fwd * 14.0;
            let (hp, hl, last) = heli.get_or_insert((want, look_want, pos));
            if last.distance(pos) > (2.0 * head.vel.length() * dt).max(5.0) {
                *hp = want;
                *hl = look_want;
            } else {
                *hp = hp.lerp(want, (dt * 6.0).min(1.0));
                *hl = hl.lerp(look_want, (dt * 12.0).min(1.0));
            }
            *last = pos;
            *t = Transform::from_translation(*hp).looking_at(*hl, Vec3::Y);
            52.0
        }
        CameraMode::Cockpit => {
            // The helmet camera: the driver's eyes, carried by the head. It sways with the forces, turns into the
            // corner before the car does, keeps the horizon steadier than the chassis (a neck does that), and
            // buzzes at speed. The view widens as the speed climbs and narrows a touch under braking
            let (tr, fov) = onboard(&car, model, "cockpit", (Vec3::new(0.0, 0.74, 0.0), -5.9f32.to_radians(), 55.0));
            let eye = tr.translation + rot * (Vec3::new(0.0, 0.07, 0.04) + head.offset + shake(0.0035));
            let chassis = tr.rotation;
            let (yaw, _, _) = chassis.to_euler(EulerRot::YXZ);
            let (_, pitch0, _) = chassis.to_euler(EulerRot::YXZ);
            let level = Quat::from_euler(EulerRot::YXZ, yaw, pitch0, 0.0);
            let steady = chassis.slerp(level, 0.55);
            let sway = Quat::from_rotation_z(-head.offset.x * 1.4) * Quat::from_rotation_x(head.offset.z * 0.8);
            let buzz = Quat::from_euler(EulerRot::YXZ, wobble(tm, 11.0) * 0.0025 * rush, wobble(tm, 5.0) * 0.003 * rush, 0.0);
            *t = Transform::from_translation(eye).with_rotation(Quat::from_rotation_y(head.look) * steady * sway * buzz);
            let braking = (felt.z.min(0.0) / -30.0).clamp(0.0, 1.0);
            fov + 4.0 + rush.powf(1.4) * 16.0 - braking * 3.0
        }
        CameraMode::TCam => {
            let (tr, fov) = onboard(&car, model, "tcam", (Vec3::new(0.09, 1.06, -0.36), -12.3f32.to_radians(), 55.0));
            *t = tr;
            t.translation += rot * shake(0.006);
            fov + rush.powf(1.4) * 12.0
        }
        CameraMode::Nose => {
            let (tr, fov) = onboard(&car, model, "bumper", (Vec3::new(0.0, 0.71, 2.38), 0.0, 55.0));
            *t = tr;
            t.translation += rot * shake(0.008);
            fov + 10.0 + rush.powf(1.4) * 12.0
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

pub fn fmt_time(t: Option<f64>) -> String {
    match t {
        Some(t) => format!("{}:{:06.3}", (t / 60.0) as u32, t % 60.0),
        None => "-:--.---".into(),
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
