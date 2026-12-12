//! Monzaire: drive the LC26 around Monzaire Park.
//!
//! Keys: W/↑ throttle, S/↓ brake, A/D or ←/→ steer, E/Q gear up/down, T auto/manual gearbox, X straight mode (hold),
//! C camera, R back on track, P autopilot, Esc quit. A gamepad works too: left stick, triggers, bumpers.
//!
//! A car imported with `tools/import_car.mjs` (your own model and sound, kept in your user data folder) replaces the
//! built-in one: `MONZAIRE_CAR=<id>` picks it (default `lc26`), `MONZAIRE_CAR=none` keeps the built-in car.
//!
//! `MONZAIRE_WATER=<mm>` starts on a wet road. `MONZAIRE_SHOTS=<folder>` drives a lap on the autopilot, saves screenshots along it from every camera and quits:
//! a visual check without a driver.

mod car_model;
mod car_visual;
mod engine_audio;
mod scenery;
mod track;
mod tyre_visual;

use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::light::CascadeShadowConfigBuilder;
use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use bevy::render::view::screenshot::{save_to_disk, Screenshot};
use bevy::window::{PresentMode, WindowResolution};
use car_visual::{CarBody, CarWheel, Livery, WheelSpin};
use glam::DVec3;
use monzaire_physics::Compound;
use monzaire_physics::{Inputs, Lc26, Vehicle};
use track::{Track, WALL_OFFSET};

#[derive(Resource)]
struct Sim {
    car: Vehicle,
    track: Track,
    inputs: Inputs,
    steer: f64,
    lap_start: f64,
    last_lap: Option<f64>,
    best_lap: Option<f64>,
    last_s: f64,
    elapsed: f64,
    autopilot: bool,
    timing: bool,
}

/// The automatic screenshot run
#[derive(Resource)]
struct ShotRun {
    dir: std::path::PathBuf,
    next: f64,
    count: u32,
}

#[derive(Resource, Default, PartialEq, Clone, Copy)]
enum CameraMode {
    #[default]
    Chase,
    Cockpit,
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

fn v3(d: DVec3) -> Vec3 {
    Vec3::new(d.x as f32, d.y as f32, d.z as f32)
}

fn q4(q: glam::DQuat) -> Quat {
    Quat::from_xyzw(q.x as f32, q.y as f32, q.z as f32, q.w as f32)
}

fn main() {
    let mut app = App::new();
    // `user://` reads the cars you imported; it has to exist before the asset plugin starts
    car_model::register_source(&mut app);
    if let Some(model) = car_model::find() {
        app.insert_resource(model);
    }
    app.insert_resource(Livery::navy_bull())
        .init_resource::<car_model::Rigged>()
        .insert_resource(ClearColor(Color::srgb(0.52, 0.7, 0.92)))
        .insert_resource(GlobalAmbientLight { color: Color::srgb(0.75, 0.82, 1.0), brightness: 900.0, ..default() })
        .init_resource::<CameraMode>()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Monzaire".into(),
                resolution: WindowResolution::new(1600, 900),
                present_mode: PresentMode::AutoVsync,
                ..default()
            }),
            ..default()
        }))
        .add_systems(Startup, setup)
        .add_systems(Update, (read_input, autopilot, step_physics, sync_car, follow_camera, update_hud, weather_look, shot_run).chain())
        .add_systems(Update, (car_model::rig, car_model::animate, update_tyres, tyre_visual::fly_marbles, engine_audio::update).chain().after(sync_car))
        .run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    assets: Res<AssetServer>,
    model: Option<Res<car_model::CarModel>>,
    livery: Res<Livery>,
) {
    let track = Track::monzaire_park();
    let mut car = Vehicle::new(Lc26::config());
    let (start, yaw) = track.pose_at(-12.0, 0.0);
    car.reset(start, yaw, 0.0, &track);
    scenery::spawn_world(&track, &mut commands, &mut meshes, &mut materials, &mut images);
    let fr = car.cfg.front_tyre.radius as f32;
    let rr = car.cfg.rear_tyre.radius as f32;
    let body = car_visual::spawn_car(&mut commands, &mut meshes, &mut materials, &livery, fr, rr, model.is_none());
    if let Some(model) = &model {
        // The physics' wheel centres in the body frame, at rest, to place the model on
        let inv = car.orientation.inverse();
        let centres = [0, 1, 2, 3].map(|i| v3(inv * (car.wheel_pose(i).0 - car.position)));
        car_model::spawn(&mut commands, &assets, model, body, centres);
        if model.sound.is_some() {
            let dir = car_model::cars_dir().join(&model.id).join("audio");
            if let Some(sound) = engine_audio::start(&mut commands, &assets, &format!("user://{}/audio", model.id), &dir) {
                commands.insert_resource(sound);
            }
        }
    }
    commands.insert_resource(tyre_visual::Marbles::new(&mut meshes, &mut materials));

    // Sun with three shadow cascades over the near 300 m: sharp at the car, cheap on a weak GPU
    commands.spawn((
        DirectionalLight { illuminance: 11_000.0, shadow_maps_enabled: true, color: Color::srgb(1.0, 0.96, 0.9), ..default() },
        Transform::from_rotation(Quat::from_euler(EulerRot::YXZ, 0.9, -0.85, 0.0)),
        CascadeShadowConfigBuilder { num_cascades: 3, first_cascade_far_bound: 18.0, maximum_distance: 300.0, ..default() }.build(),
    ));

    commands.spawn((
        Camera3d::default(),
        MainCamera,
        Projection::Perspective(PerspectiveProjection { fov: 62f32.to_radians(), far: 3000.0, ..default() }),
        Tonemapping::AgX,
        Bloom { intensity: 0.06, ..Bloom::NATURAL },
        DistanceFog {
            color: Color::srgba(0.62, 0.74, 0.9, 1.0),
            directional_light_color: Color::srgba(1.0, 0.92, 0.75, 0.5),
            directional_light_exponent: 24.0,
            falloff: FogFalloff::from_visibility_colors(1800.0, Color::srgb(0.4, 0.5, 0.65), Color::srgb(0.8, 0.85, 0.95)),
        },
        Transform::from_xyz(0.0, 3.0, -8.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    spawn_hud(&mut commands);
    // `MONZAIRE_WATER=<mm>` starts on a wet road, on the tyres for it
    let mut car = car;
    if let Some(w) = std::env::var("MONZAIRE_WATER").ok().and_then(|v| v.parse::<f64>().ok()) {
        car.water_mm = w.max(0.0);
        car.fit_tyres(Compound::recommended(car.water_mm, Compound::Soft));
    }
    commands.insert_resource(Sim {
        car,
        track,
        inputs: Inputs::default(),
        steer: 0.0,
        lap_start: 0.0,
        last_lap: None,
        best_lap: None,
        last_s: 0.0,
        elapsed: 0.0,
        autopilot: false,
        timing: false,
    });
    if let Ok(dir) = std::env::var("MONZAIRE_SHOTS") {
        let dir = std::path::PathBuf::from(dir);
        let _ = std::fs::create_dir_all(&dir);
        commands.insert_resource(ShotRun { dir, next: 3.0, count: 0 });
    }
}

/// Pure pursuit on the centreline, at the speed each corner's curvature allows
fn autopilot(mut sim: ResMut<Sim>, shots: Option<Res<ShotRun>>, time: Res<Time>, mut stuck: Local<f64>) {
    if !(sim.autopilot || shots.is_some()) {
        return;
    }
    // Stuck (stopped against a wall or spun off): back on the track
    *stuck = if sim.car.telemetry.speed_ms < 2.0 && sim.elapsed > 5.0 { *stuck + time.delta_secs_f64() } else { 0.0 };
    if *stuck > 2.5 {
        *stuck = 0.0;
        let p = sim.car.position;
        let at = sim.track.locate(p.x, p.z);
        let (pos, yaw) = sim.track.pose_at(at.s + 5.0, 0.0);
        let Sim { car, track, .. } = &mut *sim;
        car.reset(pos, yaw, 0.0, track);
    }
    let car = &sim.car;
    let speed = car.telemetry.speed_ms;
    let at = sim.track.locate(car.position.x, car.position.z);
    let look = 8.0 + speed * 0.45;
    let (target, _) = sim.track.pose_at(at.s + look, 0.0);
    let to = target - car.position;
    let fwd = car.forward();
    let left = car.orientation * DVec3::X;
    let alpha = to.dot(left).atan2(to.dot(fwd));
    let wheelbase = car.cfg.wheelbase;
    let steer_rad = (2.0 * wheelbase * alpha.sin() / look).atan();
    let steer = (-steer_rad / car.cfg.max_road_wheel_deg.to_radians()).clamp(-1.0, 1.0);
    // Slowest corner in the braking distance ahead
    // The tyres' grip now (temperature, wear) and on this water
    let water = monzaire_physics::wet::grip(&car.compound().wet_traits(), car.water_mm, car.telemetry.speed_ms.max(20.0), 0.0);
    let grip = 0.5 * (car.wheels[0].tyre.grip + car.wheels[1].tyre.grip) * water;
    let mut v_allow = f64::INFINITY;
    let sp = sim.track.spacing();
    let m = sim.track.points.len();
    let mut d = 0.0;
    while d < 250.0 {
        let i = ((at.s + d) / sp) as usize % m;
        // The corner's speed with downforce: v²·k = μ(g + c·v²), c = downforce per (m/s)² per kg
        let k = sim.track.curvature[i].abs();
        // The tyres' grip now (temperature, wear): a cold car corners slower
        let (mu, c) = (1.45 * grip, 2.7 / 808.0);
        let v_corner = if k > mu * c + 1e-4 { (mu * 9.81 / (k - mu * c)).sqrt() } else { 120.0 };
        // Braking from v to v_c over d, at a deceleration that grows with the downforce
        let a = (12.0 + 0.0028 * v_corner * v_corner) * grip.min(1.0);
        v_allow = v_allow.min((v_corner * v_corner + 2.0 * a * d).sqrt());
        d += sp;
    }
    let err = v_allow - speed;
    let (mut throttle, brake) = if err > 0.0 { ((err * 0.3).min(1.0), 0.0) } else { (0.0, (-err * 0.15).min(1.0)) };
    // Squeeze the throttle out of a corner, and lift while the rear slides
    throttle *= (1.0 - 1.6 * steer.abs()).clamp(0.35, 1.0);
    let rear_slide = car.wheels[2].tan_slip_angle.abs().max(car.wheels[3].tan_slip_angle.abs());
    if rear_slide > 0.1 {
        throttle *= (1.0 - (rear_slide - 0.1) * 8.0).max(0.0);
    }
    sim.inputs.steer = steer;
    sim.inputs.throttle = throttle;
    sim.inputs.brake = brake;
    sim.inputs.straight_mode = sim.track.curvature[at.index].abs() < 1.0 / 800.0 && throttle > 0.95;
}

fn shot_run(mut commands: Commands, sim: Res<Sim>, run: Option<ResMut<ShotRun>>, mut mode: ResMut<CameraMode>, mut exit: MessageWriter<AppExit>) {
    let Some(mut run) = run else { return };
    if sim.elapsed < run.next {
        return;
    }
    let t = &sim.car.telemetry;
    let at = sim.track.locate(sim.car.position.x, sim.car.position.z);
    println!(
        "shot {:02}: t {:5.1}s  s {:6.0} m  lat {:5.1} m  {:3.0} km/h  g{} {:5.0} rpm  {:4.1} g  tyres {:3.0}/{:3.0}/{:3.0}/{:3.0}C {:4.1}psi wear {:.3}  disc {:4.0}/{:4.0}C  best {}",
        run.count, sim.elapsed, at.s, at.lateral, t.speed_ms * 3.6, t.gear, t.rpm, t.lat_g,
        t.tyre_surface_c[0], t.tyre_surface_c[1], t.tyre_surface_c[2], t.tyre_surface_c[3], t.tyre_psi[2], t.tyre_wear[2],
        t.brake_c[0], t.brake_c[2], fmt_time(sim.best_lap)
    );
    let path = run.dir.join(format!("shot-{:02}.png", run.count));
    commands.spawn(Screenshot::primary_window()).observe(save_to_disk(path));
    run.count += 1;
    run.next += 5.0;
    *mode = match run.count % 4 {
        0 => CameraMode::Chase,
        1 => CameraMode::Cockpit,
        2 => CameraMode::Tyre,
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
        .insert(BackgroundColor(panel))
        .with_children(|p| {
            p.spawn((Text::new(""), TextFont { font_size: FontSize::Px(18.0), ..default() }, TextColor(Color::WHITE), Hud));
            // Rev bar
            p.spawn((Node { width: Val::Percent(100.0), height: Val::Px(8.0), ..default() }, BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.12))))
                .with_children(|b| {
                    b.spawn((Node { width: Val::Percent(0.0), height: Val::Percent(100.0), ..default() }, BackgroundColor(Color::srgb(1.0, 0.78, 0.0)), RpmBar));
                });
            // MGU-K store
            p.spawn((Node { width: Val::Percent(100.0), height: Val::Px(5.0), ..default() }, BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.12))))
                .with_children(|b| {
                    b.spawn((Node { width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() }, BackgroundColor(Color::srgb(0.2, 0.75, 1.0)), ErsBar));
                });
        });
    commands.spawn((
        Text::new("W/S acelerar/frear | A/D virar | E/Q marchas | T auto/manual | X modo reta | K chuva | Y pneus | C camera | R volta a pista | P piloto automatico"),
        TextFont { font_size: FontSize::Px(14.0), ..default() },
        TextColor(Color::srgba(1.0, 1.0, 1.0, 0.75)),
        Node { position_type: PositionType::Absolute, top: Val::Px(12.0), left: Val::Px(14.0), ..default() },
    ));
}

fn read_input(
    keys: Res<ButtonInput<KeyCode>>,
    pads: Query<&Gamepad>,
    time: Res<Time>,
    mut sim: ResMut<Sim>,
    mut cam: ResMut<CameraMode>,
    mut exit: MessageWriter<AppExit>,
) {
    let dt = time.delta_secs_f64();
    let down = |k: &[KeyCode]| k.iter().any(|k| keys.pressed(*k));
    let mut throttle: f64 = if down(&[KeyCode::KeyW, KeyCode::ArrowUp]) { 1.0 } else { 0.0 };
    let mut brake: f64 = if down(&[KeyCode::KeyS, KeyCode::ArrowDown]) { 1.0 } else { 0.0 };
    let key_steer = (if down(&[KeyCode::KeyD, KeyCode::ArrowRight]) { 1.0 } else { 0.0 }) - (if down(&[KeyCode::KeyA, KeyCode::ArrowLeft]) { 1.0 } else { 0.0 });
    let mut shift_up = keys.pressed(KeyCode::KeyE);
    let mut shift_down = keys.pressed(KeyCode::KeyQ);
    let mut pad_steer = None;
    for pad in &pads {
        let x = pad.left_stick().x as f64;
        if x.abs() > 0.08 {
            pad_steer = Some(x.signum() * ((x.abs() - 0.08) / 0.92).powf(1.4));
        }
        throttle = throttle.max(pad.get(GamepadButton::RightTrigger2).unwrap_or(0.0) as f64);
        brake = brake.max(pad.get(GamepadButton::LeftTrigger2).unwrap_or(0.0) as f64);
        shift_up |= pad.pressed(GamepadButton::RightTrigger);
        shift_down |= pad.pressed(GamepadButton::LeftTrigger);
    }
    // Weather: dry, damp, wet, standing water; and the tyres for it (fitted fresh, as at a pit stop)
    if keys.just_pressed(KeyCode::KeyK) {
        let levels = [0.0, 0.3, 1.0, 2.5];
        let i = levels.iter().position(|&w| (w - sim.car.water_mm).abs() < 1e-6).unwrap_or(0);
        sim.car.water_mm = levels[(i + 1) % levels.len()];
    }
    if keys.just_pressed(KeyCode::KeyY) {
        let all = Compound::ALL;
        let i = all.iter().position(|&c| c == sim.car.compound()).unwrap_or(0);
        sim.car.fit_tyres(all[(i + 1) % all.len()]);
    }
    let speed = sim.car.telemetry.speed_ms;
    let steer = if let Some(s) = pad_steer {
        s
    } else {
        // Keyboard: the wheel turns at a hand's speed and less far as the speed builds, and returns faster
        let limit = 1.0 / (1.0 + speed / 35.0);
        let target = key_steer * limit;
        let rate = if target.abs() < sim.steer.abs() || target * sim.steer < 0.0 { 5.0 } else { 2.6 };
        let d = target - sim.steer;
        sim.steer + d.clamp(-rate * dt, rate * dt)
    };
    sim.steer = steer;
    sim.inputs = Inputs { throttle, brake, steer, shift_up, shift_down, straight_mode: keys.pressed(KeyCode::KeyX) };
    if keys.just_pressed(KeyCode::KeyP) {
        sim.autopilot = !sim.autopilot;
    }
    if keys.just_pressed(KeyCode::KeyT) {
        sim.car.auto_shift = !sim.car.auto_shift;
    }
    if keys.just_pressed(KeyCode::KeyC) {
        *cam = match *cam {
            CameraMode::Chase => CameraMode::Cockpit,
            CameraMode::Cockpit => CameraMode::TV,
            CameraMode::TV => CameraMode::Tyre,
            CameraMode::Tyre => CameraMode::Chase,
        };
    }
    if keys.just_pressed(KeyCode::KeyR) {
        let p = sim.car.position;
        let at = sim.track.locate(p.x, p.z);
        let (pos, yaw) = sim.track.pose_at(at.s, 0.0);
        let Sim { car, track, .. } = &mut *sim;
        car.reset(pos, yaw, 0.0, track);
    }
    if keys.just_pressed(KeyCode::Escape) {
        exit.write(AppExit::Success);
    }
}

fn step_physics(time: Res<Time>, mut sim: ResMut<Sim>) {
    let dt = time.delta_secs_f64();
    let Sim { car, track, inputs, .. } = &mut *sim;
    car.step(dt, *inputs, track);

    // Barriers: the car stops at them, keeping a little of its speed along the wall
    let p = car.position;
    let at = track.locate(p.x, p.z);
    let limit = WALL_OFFSET - 1.0;
    if at.lateral.abs() > limit {
        let l = track.left(at.index);
        let n = DVec3::new(l.x, 0.0, l.y) * at.lateral.signum();
        car.position -= n * (at.lateral.abs() - limit);
        let vn = car.velocity.dot(n);
        if vn > 0.0 {
            car.velocity -= n * vn * 1.3;
            car.velocity *= 0.7;
            car.angular_velocity *= 0.5;
        }
    }

    // Laps: crossing the line forwards
    sim.elapsed += dt;
    let s = at.s;
    let len = sim.track.length;
    if sim.last_s > len - 60.0 && s < 60.0 {
        // The first crossing starts the clock; a lap after that is timed
        if sim.timing {
            let lap = sim.elapsed - sim.lap_start;
            sim.last_lap = Some(lap);
            sim.best_lap = Some(sim.best_lap.map_or(lap, |b: f64| b.min(lap)));
        }
        sim.timing = true;
        sim.lap_start = sim.elapsed;
    }
    sim.last_s = s;
}

fn sync_car(
    sim: Res<Sim>,
    mut body: Query<&mut Transform, (With<CarBody>, Without<CarWheel>, Without<WheelSpin>)>,
    mut wheels: Query<(&CarWheel, &mut Transform), (Without<CarBody>, Without<WheelSpin>)>,
    mut spins: Query<(&WheelSpin, &mut Transform), (Without<CarBody>, Without<CarWheel>)>,
) {
    if let Ok(mut t) = body.single_mut() {
        t.translation = v3(sim.car.position);
        t.rotation = q4(sim.car.orientation);
    }
    // The carrier is steered and cambered; the rim spins under it, the tyre rolls in its own mesh
    for (w, mut t) in &mut wheels {
        let (c, r) = sim.car.wheel_pose(w.0);
        let spin = sim.car.wheels[w.0].rotation;
        t.translation = v3(c);
        t.rotation = q4(r * glam::DQuat::from_rotation_x(-spin));
    }
    for (w, mut t) in &mut spins {
        t.rotation = Quat::from_rotation_x(sim.car.wheels[w.0].rotation as f32);
    }
}

/// Deform each tyre from its load and paint its wear; shed rubber where it slides
fn update_tyres(
    mut commands: Commands,
    sim: Res<Sim>,
    mut tyres: Query<&mut tyre_visual::DeformableTyre>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut marbles: ResMut<tyre_visual::Marbles>,
) {
    let car = &sim.car;
    for mut tyre in &mut tyres {
        let i = tyre.index;
        let w = &car.wheels[i];
        let spec = if w.is_front { &car.cfg.front_tyre } else { &car.cfg.rear_tyre };
        let (_, r) = car.wheel_pose(i);
        let carrier = r * glam::DQuat::from_rotation_x(-w.rotation);
        let load = tyre_visual::TyreLoad {
            rotation: w.rotation as f32,
            deflection: if w.grounded { (spec.radius - w.loaded_radius).max(0.0) as f32 } else { 0.0 },
            road_normal: v3(carrier.inverse() * DVec3::Y),
            fy: if w.grounded { w.fy as f32 } else { 0.0 },
            fx: if w.grounded { w.fx as f32 } else { 0.0 },
            wear: w.tyre.wear as f32,
            sector_wear: w.tyre.sector_wear.map(|x| x as f32),
            grain: w.tyre.grain as f32,
            blister: w.tyre.blister as f32,
            compound: car.compound(),
        };
        tyre.update(&load, &mut meshes);
    }
    for (i, w) in car.wheels.iter().enumerate() {
        let spec = if w.is_front { &car.cfg.front_tyre } else { &car.cfg.rear_tyre };
        let (c, r) = car.wheel_pose(i);
        let patch = v3(c) - Vec3::Y * w.loaded_radius as f32;
        let across = v3(r * DVec3::X);
        if w.grounded {
            marbles.shed(&mut commands, i, w.tyre.wear as f32, patch, v3(car.velocity), 0.5 * spec.width as f32, across);
        } else {
            marbles.reset_wear(car.wheels.each_ref().map(|w| w.tyre.wear as f32));
        }
    }
}

fn follow_camera(time: Res<Time>, sim: Res<Sim>, mode: Res<CameraMode>, mut cam: Query<(&mut Transform, &mut Projection), With<MainCamera>>) {
    let Ok((mut t, mut proj)) = cam.single_mut() else { return };
    let car = &sim.car;
    let pos = v3(car.position);
    let rot = q4(car.orientation);
    let fwd = rot * Vec3::Z;
    let flat_fwd = Vec3::new(fwd.x, 0.0, fwd.z).normalize_or(Vec3::Z);
    let dt = time.delta_secs();
    let fov = match *mode {
        CameraMode::Chase => {
            let speed = car.telemetry.speed_ms as f32;
            let want = pos - flat_fwd * (6.2 + speed * 0.012) + Vec3::Y * 1.9;
            let k = 1.0 - (-dt * 9.0).exp();
            t.translation = t.translation.lerp(want, k);
            *t = t.looking_at(pos + flat_fwd * 2.5 + Vec3::Y * 0.6, Vec3::Y);
            62.0 + speed * 0.06
        }
        CameraMode::Cockpit => {
            // The driver's eyes, just above the halo's hoop
            let eye = pos + rot * Vec3::new(0.0, 0.7, 0.1);
            *t = Transform::from_translation(eye).looking_at(eye + fwd * 10.0 - rot * Vec3::Y * 0.9, rot * Vec3::Y);
            72.0
        }
        CameraMode::Tyre => {
            // Bolted to the car ahead of and outside the front-left wheel, at hub height
            let eye = pos + rot * Vec3::new(1.55, -0.05, 2.6);
            let target = pos + rot * Vec3::new(0.75, -0.2, 1.5);
            *t = Transform::from_translation(eye).looking_at(target, rot * Vec3::Y);
            50.0
        }
        CameraMode::TV => {
            // The nearest of the trackside cameras, every 250 m
            let at = sim.track.locate(car.position.x, car.position.z);
            let slot = ((at.s + 125.0) / 250.0).floor() * 250.0;
            let (p, _) = sim.track.pose_at(slot, -(WALL_OFFSET + 4.0));
            t.translation = v3(p) + Vec3::Y * 6.0;
            *t = t.looking_at(pos, Vec3::Y);
            let dist = t.translation.distance(pos);
            (2400.0 / dist.max(20.0)).clamp(10.0, 60.0)
        }
    };
    if let Projection::Perspective(p) = &mut *proj {
        p.fov = fov.to_radians();
    }
}

/// The sky, sun, ambient and haze follow the water on the road: overcast and grey in the rain
fn weather_look(sim: Res<Sim>, mut clear: ResMut<ClearColor>, mut ambient: ResMut<GlobalAmbientLight>, mut sun: Query<&mut DirectionalLight>, mut fog: Query<&mut DistanceFog>) {
    let w = monzaire_physics::wet::wetness(sim.car.water_mm) as f32;
    let mix = |a: [f32; 3], b: [f32; 3]| Color::srgb(a[0] + (b[0] - a[0]) * w, a[1] + (b[1] - a[1]) * w, a[2] + (b[2] - a[2]) * w);
    clear.0 = mix([0.52, 0.7, 0.92], [0.42, 0.45, 0.5]);
    ambient.brightness = 900.0 - 250.0 * w;
    for mut l in &mut sun {
        l.illuminance = 11_000.0 * (1.0 - 0.75 * w);
    }
    for mut f in &mut fog {
        f.color = mix([0.62, 0.74, 0.9], [0.5, 0.53, 0.57]);
        f.falloff = FogFalloff::from_visibility_colors(1800.0 - 1350.0 * w, mix([0.4, 0.5, 0.65], [0.38, 0.4, 0.43]), mix([0.8, 0.85, 0.95], [0.6, 0.62, 0.65]));
    }
}

fn fmt_time(t: Option<f64>) -> String {
    match t {
        Some(t) => format!("{}:{:06.3}", (t / 60.0) as u32, t % 60.0),
        None => "-:--.---".into(),
    }
}

fn update_hud(sim: Res<Sim>, mut text: Query<&mut Text, With<Hud>>, mut rpm: Query<&mut Node, (With<RpmBar>, Without<ErsBar>)>, mut ers: Query<&mut Node, (With<ErsBar>, Without<RpmBar>)>) {
    let t = &sim.car.telemetry;
    let gear = match t.gear {
        -1 => "R".to_string(),
        0 => "N".to_string(),
        g => g.to_string(),
    };
    if let Ok(mut txt) = text.single_mut() {
        txt.0 = format!(
            "{gear}  {:>3} km/h  {:>5.0} rpm  {}{}   Pneu {}  {}\nVolta {}  Melhor {}  Ultima {}\nPneus C  {:>3.0} {:>3.0} / {:>3.0} {:>3.0}   psi {:>4.1} {:>4.1} / {:>4.1} {:>4.1}\nFreios C {:>4.0} {:>4.0} / {:>4.0} {:>4.0}   Balanco {:>2.0}%  Embr {:>3.0}%",
            (t.speed_ms * 3.6).round(),
            t.rpm,
            if sim.car.auto_shift { "AUTO" } else { "MANUAL" },
            if t.straight_mode { "  RETA" } else { "" },
            sim.car.compound().letter(),
            match sim.car.water_mm { w if w <= 0.0 => "Seco".to_string(), w if w < 0.5 => format!("Umido {w:.1}mm"), w if w < 1.5 => format!("Molhado {w:.1}mm"), w => format!("Agua {w:.1}mm") },
            fmt_time(Some(sim.elapsed - sim.lap_start)),
            fmt_time(sim.best_lap),
            fmt_time(sim.last_lap),
            t.tyre_surface_c[0], t.tyre_surface_c[1], t.tyre_surface_c[2], t.tyre_surface_c[3],
            t.tyre_psi[0], t.tyre_psi[1], t.tyre_psi[2], t.tyre_psi[3],
            t.brake_c[0], t.brake_c[1], t.brake_c[2], t.brake_c[3],
            t.brake_bias * 100.0,
            t.clutch * 100.0,
        );
    }
    if let Ok(mut n) = rpm.single_mut() {
        n.width = Val::Percent(((t.rpm - 4000.0) / (12_500.0 - 4000.0) * 100.0).clamp(0.0, 100.0) as f32);
    }
    if let Ok(mut n) = ers.single_mut() {
        n.width = Val::Percent((t.ers_soc * 100.0) as f32);
    }
}
