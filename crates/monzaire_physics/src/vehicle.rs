//! The vehicle: a 6-DOF rigid body on four sprung corners with their own unsprung masses; brush tyres with
//! relaxation-length slip, camber thrust, and three-band tread and carcass temperatures, gas pressure, wear and flat
//! spots; carbon brake discs with their own temperature and pad friction; a turbo engine with an MGU-K; and a driveline
//! of brakes, clutch, compliant halfshafts and a limited-slip differential solved as constraints. Stepped at 500 Hz in
//! four 2 kHz sub-steps. Each corner hangs on a 3D double wishbone with a tie rod, solved every sub-step for its camber,
//! road-wheel angle (Ackermann, bump steer), roll centre and the jacking, anti-dive and anti-squat of its forces.
//! Translated from LibreCorsa's `VehiclePhysics.ts` (MIT, commit 70b4bf7fb); the wet road and force feedback are not
//! ported yet. The road can be wet: water costs grip by compound, aquaplanes slicks, drags, and cools the tyres.
//!
//! Axes: X left, Y up, Z forward (right-handed). Steering input: +1 = full right.

use crate::brush::BrushTyre;
use crate::config::{Axle, CarConfig, Compound};
use crate::wet;
use crate::drivetrain::{self, DrivelineState, DrivelineStep};
use crate::kinematics::AxleKinematics;
use crate::thermal::{self, BrakeDisc, TyreState, TyreThermalSpec, TyreWork};
use crate::tyre::TyreRuntime;
use glam::{DQuat, DVec3};

pub const FIXED_DT: f64 = 0.002;
pub const SUBSTEPS: usize = 4;
const G: f64 = 9.81;
const DROOP_STOP_RATE: f64 = 1_000_000.0;
const DROOP_STOP_DAMP: f64 = 3000.0;
/// Low-speed contact damping (keeps a parked car from ringing on the carcass spring)
const LOW_SPEED_DAMPING: f64 = 0.3;
const LOW_SPEED_FADE_MS: f64 = 4.0;
const RPM_PER_RADS: f64 = 30.0 / std::f64::consts::PI;
/// Camber thrust comes with rolling: full from this speed (m/s)
const CAMBER_THRUST_FULL_MS: f64 = 3.0;
/// Ambient air and track surface (°C)
const AMBIENT_C: f64 = 27.0;
const TRACK_C: f64 = 41.0;

/// What the road is under a point
#[derive(Clone, Copy, Debug)]
pub struct GroundHit {
    pub height: f64,
    pub normal: DVec3,
    /// Grip against the track's asphalt (1)
    pub grip: f64,
    /// Ploughing drag of loose ground (grass, gravel) as a share of the load
    pub drag: f64,
    /// The surface's grip in the wet against its dry grip (asphalt 1, kerbs and grass less)
    pub wet_friction: f64,
}

pub trait Ground {
    fn query(&self, x: f64, z: f64) -> GroundHit;
}

/// An endless flat asphalt plane at y = 0
pub struct FlatGround;

impl Ground for FlatGround {
    fn query(&self, _x: f64, _z: f64) -> GroundHit {
        GroundHit { height: 0.0, normal: DVec3::Y, grip: 1.0, drag: 0.0, wet_friction: 1.0 }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Inputs {
    pub throttle: f64,
    pub brake: f64,
    /// −1 full left … +1 full right
    pub steer: f64,
    pub shift_up: bool,
    pub shift_down: bool,
    /// The low-drag straight-line aero mode
    pub straight_mode: bool,
}

#[derive(Clone, Debug)]
pub struct Wheel {
    pub is_front: bool,
    pub is_left: bool,
    /// Hub's rest position in the body frame (m)
    pub hardpoint: DVec3,
    pub hub_y: f64,
    pub hub_vy: f64,
    pub compression: f64,
    pub compression_vel: f64,
    pub spring_preload: f64,
    pub suspension_force: f64,
    /// Spin (rad/s) and the angle it has turned (rad)
    pub omega: f64,
    pub rotation: f64,
    pub slip_ratio: f64,
    pub tan_slip_angle: f64,
    pub fz: f64,
    pub fx: f64,
    pub fy: f64,
    /// Road-wheel angle, + = left (rad)
    pub steer_rad: f64,
    pub grounded: bool,
    pub loaded_radius: f64,
    pub rolling_radius: f64,
    /// Camber against the road, leaning toward +left (rad)
    pub camber_rad: f64,
    /// The same against the body (for drawing the wheel)
    pub camber_body_rad: f64,
    /// Combined slip over the peak slip (1 = at the peak)
    pub combined_slip: f64,
    /// Brake capacity and drive torque on the wheel this step (N·m)
    pub brake_torque_nm: f64,
    pub drive_torque_nm: f64,
    pub tyre: TyreState,
    pub disc: BrakeDisc,
    hardpoint_world: DVec3,
    hardpoint_vel: DVec3,
    ground: GroundHit,
}

#[derive(Clone, Debug, Default)]
pub struct Telemetry {
    pub speed_ms: f64,
    pub rpm: f64,
    pub gear: i32,
    pub throttle: f64,
    pub brake: f64,
    /// Lateral (+ left) and longitudinal (+ accelerating) acceleration (g)
    pub lat_g: f64,
    pub long_g: f64,
    pub ers_soc: f64,
    pub ers_deploy_kw: f64,
    pub downforce_n: f64,
    pub straight_mode: bool,
    /// Per wheel (FL, FR, RL, RR): tread surface and carcass (°C), hot pressure (psi), wear (0…1), disc (°C)
    pub tyre_surface_c: [f64; 4],
    pub tyre_core_c: [f64; 4],
    pub tyre_psi: [f64; 4],
    pub tyre_wear: [f64; 4],
    pub brake_c: [f64; 4],
    pub clutch: f64,
    pub diff_lock_nm: f64,
    pub brake_bias: f64,
}

pub struct Vehicle {
    pub cfg: CarConfig,
    tyres: [TyreRuntime; 2],
    brush: [BrushTyre; 2],
    heat: [TyreThermalSpec; 2],
    line: DrivelineState,
    /// Standing water on the road (mm)
    pub water_mm: f64,
    /// Solved suspension geometry of each axle (front, rear)
    pub kinematics: [AxleKinematics; 2],
    clutch_engagement: f64,
    brake_bias_now: f64,
    pub position: DVec3,
    pub velocity: DVec3,
    pub orientation: DQuat,
    /// World axes (rad/s)
    pub angular_velocity: DVec3,
    inertia_body: DVec3,
    total_mass: f64,
    sprung_mass: f64,
    /// FL, FR, RL, RR
    pub wheels: [Wheel; 4],
    /// −1 reverse, 0 neutral, 1… forward
    pub gear: i32,
    pub auto_shift: bool,
    /// Driver aids: traction control and anti-lock brakes
    pub traction_control: bool,
    pub abs: bool,
    tc_cut: f64,
    abs_release: [f64; 4],
    shift_timer: f64,
    limiter_timer: f64,
    boost: f64,
    pub ers_soc_j: f64,
    accumulator: f64,
    max_steer_rad: f64,
    front_z: f64,
    rear_z: f64,
    prev_up: bool,
    prev_down: bool,
    prev_velocity: DVec3,
    ers_power_w: f64,
    downforce: f64,
    straight_mode: bool,
    pub telemetry: Telemetry,
    force: DVec3,
    torque: DVec3,
}

/// The force, brush and heat models of the car's fitted tyres (front, rear)
fn build_tyres(cfg: &CarConfig) -> ([TyreRuntime; 2], [BrushTyre; 2], [TyreThermalSpec; 2]) {
    let tyres = [TyreRuntime::new(cfg.front_tyre.clone()), TyreRuntime::new(cfg.rear_tyre.clone())];
    let brush = [&cfg.front_tyre, &cfg.rear_tyre].map(|t| {
        BrushTyre::new(t.friction_limit_angle_deg.to_radians().tan(), t.fz0, t.peak_slip_ratio, t.falloff_level, t.falloff_slope, t.speed_sensitivity, t.relaxation_length)
    });
    // The rear's heat capacities and conductances scale with its size against the front's
    let rear_size = cfg.rear_tyre.width / cfg.front_tyre.width;
    let heat = [TyreThermalSpec::lc26(cfg.compound, cfg.front_tyre.optimal_psi, 1.0), TyreThermalSpec::lc26(cfg.compound, cfg.rear_tyre.optimal_psi, rear_size)];
    (tyres, brush, heat)
}

fn axle_of(cfg: &CarConfig, front: bool) -> &Axle {
    if front { &cfg.front } else { &cfg.rear }
}

impl Vehicle {
    pub fn new(cfg: CarConfig) -> Self {
        let (tyres, brush, heat) = build_tyres(&cfg);
        let disc0 = BrakeDisc::at(cfg.brakes.disc_start_c);
        let total_mass = cfg.mass_kg + cfg.fuel_kg;
        let sprung_mass = total_mass - 2.0 * (cfg.front.unsprung_mass + cfg.rear.unsprung_mass);
        let [bw, bh, bl] = cfg.inertia_box;
        let k = total_mass / 12.0;
        let inertia_body = DVec3::new(k * (bh * bh + bl * bl), k * (bw * bw + bl * bl), k * (bw * bw + bh * bh));
        let front_z = cfg.wheelbase * (1.0 - cfg.front_weight_fraction);
        let rear_z = -cfg.wheelbase * cfg.front_weight_fraction;
        let wheel = |is_front: bool, is_left: bool| {
            let a = axle_of(&cfg, is_front);
            Wheel {
                is_front,
                is_left,
                hardpoint: DVec3::new(if is_left { 0.5 } else { -0.5 } * a.track, -a.base_y, if is_front { front_z } else { rear_z }),
                hub_y: 0.0,
                hub_vy: 0.0,
                compression: 0.0,
                compression_vel: 0.0,
                spring_preload: 0.0,
                suspension_force: 0.0,
                omega: 0.0,
                rotation: 0.0,
                slip_ratio: 0.0,
                tan_slip_angle: 0.0,
                fz: 0.0,
                fx: 0.0,
                fy: 0.0,
                steer_rad: 0.0,
                grounded: false,
                loaded_radius: 0.0,
                rolling_radius: 0.0,
                camber_rad: 0.0,
                camber_body_rad: 0.0,
                combined_slip: 0.0,
                brake_torque_nm: 0.0,
                drive_torque_nm: 0.0,
                tyre: TyreState::blanket(&heat[if is_front { 0 } else { 1 }]),
                disc: disc0,
                hardpoint_world: DVec3::ZERO,
                hardpoint_vel: DVec3::ZERO,
                ground: FlatGround.query(0.0, 0.0),
            }
        };
        let wheels = [wheel(true, true), wheel(true, false), wheel(false, true), wheel(false, false)];
        let max_steer_rad = cfg.max_road_wheel_deg.to_radians();
        let mut v = Self {
            ers_soc_j: cfg.ers.battery_j,
            brake_bias_now: cfg.brakes.front_bias,
            cfg,
            tyres,
            brush,
            heat,
            line: DrivelineState::default(),
            water_mm: 0.0,
            kinematics: [AxleKinematics::default(); 2],
            clutch_engagement: 0.0,
            position: DVec3::ZERO,
            velocity: DVec3::ZERO,
            orientation: DQuat::IDENTITY,
            angular_velocity: DVec3::ZERO,
            inertia_body,
            total_mass,
            sprung_mass,
            wheels,
            gear: 1,
            auto_shift: true,
            traction_control: true,
            abs: true,
            tc_cut: 0.0,
            abs_release: [0.0; 4],
            shift_timer: 0.0,
            limiter_timer: 0.0,
            boost: 0.0,
            accumulator: 0.0,
            max_steer_rad,
            front_z,
            rear_z,
            prev_up: false,
            prev_down: false,
            prev_velocity: DVec3::ZERO,
            ers_power_w: 0.0,
            downforce: 0.0,
            straight_mode: false,
            telemetry: Telemetry::default(),
            force: DVec3::ZERO,
            torque: DVec3::ZERO,
        };
        v.reset(DVec3::ZERO, 0.0, 0.0, &FlatGround);
        v
    }

    /// Put the car at rest (or rolling at `speed_ms`) on the ground at `at` (x, z), facing `yaw` (rad, 0 = +Z)
    pub fn reset(&mut self, at: DVec3, yaw: f64, speed_ms: f64, ground: &dyn Ground) {
        self.orientation = DQuat::from_rotation_y(yaw);
        let fwd = self.orientation * DVec3::Z;
        self.angular_velocity = DVec3::ZERO;
        let hit = ground.query(at.x, at.z);
        let mut hub_heights = [0.0; 4];
        let mut pos_y = 0.0;
        for (i, w) in self.wheels.iter_mut().enumerate() {
            let a = axle_of(&self.cfg, w.is_front);
            let tyre = &self.tyres[if w.is_front { 0 } else { 1 }].spec;
            let axle_share = if w.is_front { self.cfg.front_weight_fraction } else { 1.0 - self.cfg.front_weight_fraction };
            let sprung_corner = 0.5 * self.total_mass * axle_share - a.unsprung_mass;
            let tyre_defl = (sprung_corner + a.unsprung_mass) * G / tyre.vertical_rate;
            hub_heights[i] = hit.height + tyre.radius - tyre_defl;
            w.spring_preload = sprung_corner * G / a.spring_rate;
            pos_y += 0.25 * (hub_heights[i] + a.base_y);
        }
        self.position = DVec3::new(at.x, pos_y, at.z);
        for (i, w) in self.wheels.iter_mut().enumerate() {
            // The rest hardpoint: where the hub sits with the car at rest
            w.hardpoint.y = hub_heights[i] - pos_y;
            w.hub_y = hub_heights[i];
            w.hub_vy = 0.0;
            w.compression = 0.0;
            w.compression_vel = 0.0;
            w.slip_ratio = 0.0;
            w.tan_slip_angle = 0.0;
            let r = self.tyres[if w.is_front { 0 } else { 1 }].spec.radius;
            w.omega = speed_ms / r;
            w.rolling_radius = r;
            w.loaded_radius = r;
        }
        self.velocity = fwd * speed_ms;
        self.prev_velocity = self.velocity;
        self.gear = if speed_ms > 1.0 { self.gear_for_speed(speed_ms) } else { 1 };
        self.line = DrivelineState { engine_omega: self.cfg.engine.idle_rpm / RPM_PER_RADS, ..Default::default() };
        if speed_ms > 1.0 {
            self.line.engine_omega = (speed_ms / self.tyres[1].spec.radius * self.total_ratio(self.gear)).max(self.line.engine_omega);
        }
        for w in self.wheels.iter_mut() {
            w.tyre = TyreState::blanket(&self.heat[if w.is_front { 0 } else { 1 }]);
            w.disc = BrakeDisc::at(self.cfg.brakes.disc_start_c);
        }
        self.shift_timer = 0.0;
        self.boost = 0.0;
        self.accumulator = 0.0;
    }

    fn total_ratio(&self, gear: i32) -> f64 {
        let d = &self.cfg.drivetrain;
        match gear {
            g if g > 0 => d.gear_ratios[(g - 1) as usize] * d.final_drive,
            g if g < 0 => d.reverse_ratio * d.final_drive,
            _ => 0.0,
        }
    }

    fn gear_for_speed(&self, speed: f64) -> i32 {
        let r = self.tyres[1].spec.radius;
        for g in 1..=self.cfg.drivetrain.gear_ratios.len() as i32 {
            if speed / r * self.total_ratio(g) * RPM_PER_RADS < self.cfg.drivetrain.auto_upshift_rpm - 1500.0 {
                return g;
            }
        }
        self.cfg.drivetrain.gear_ratios.len() as i32
    }

    /// Engine speed the car's road speed turns it at in `gear` (rpm): a spinning or locked tyre does not move it
    fn road_rpm(&self, gear: i32) -> f64 {
        let speed = self.velocity.dot(self.forward()).max(0.0);
        let r = 0.5 * (self.wheels[2].rolling_radius + self.wheels[3].rolling_radius);
        speed / r.max(0.2) * self.total_ratio(gear) * RPM_PER_RADS
    }

    /// Fit a new set of `compound` tyres, fresh and out of their blankets (a pit stop)
    pub fn fit_tyres(&mut self, compound: Compound) {
        let pair = (self.cfg.tyres_for)(compound);
        self.cfg.compound = compound;
        self.cfg.front_tyre = pair.front;
        self.cfg.rear_tyre = pair.rear;
        (self.tyres, self.brush, self.heat) = build_tyres(&self.cfg);
        for w in self.wheels.iter_mut() {
            w.tyre = TyreState::blanket(&self.heat[if w.is_front { 0 } else { 1 }]);
        }
    }

    pub fn compound(&self) -> Compound {
        self.cfg.compound
    }

    pub fn rpm(&self) -> f64 {
        self.line.engine_omega * RPM_PER_RADS
    }

    pub fn forward(&self) -> DVec3 {
        self.orientation * DVec3::Z
    }

    /// World centre of a wheel and its rotation (body orientation, then steer about Y, then spin about X)
    pub fn wheel_pose(&self, i: usize) -> (DVec3, DQuat) {
        let w = &self.wheels[i];
        let hp = self.position + self.orientation * w.hardpoint;
        let ey = self.orientation * DVec3::Y;
        let centre = hp + ey * (w.compression * ey.y.max(0.3));
        // Camber leans the wheel toward +left about its heading (−Z rotation tips +Y toward +X)
        let rot = self.orientation * DQuat::from_rotation_y(w.steer_rad) * DQuat::from_rotation_z(-w.camber_body_rad) * DQuat::from_rotation_x(w.rotation);
        (centre, rot)
    }

    pub fn step(&mut self, dt: f64, inputs: Inputs, ground: &dyn Ground) {
        let inp = Inputs {
            throttle: inputs.throttle.clamp(0.0, 1.0),
            brake: inputs.brake.clamp(0.0, 1.0),
            steer: inputs.steer.clamp(-1.0, 1.0),
            ..inputs
        };
        // Paddles act on the press, not while held
        if inp.shift_up && !self.prev_up {
            self.request_shift(self.gear + 1);
        }
        if inp.shift_down && !self.prev_down {
            self.request_shift(self.gear - 1);
        }
        self.prev_up = inp.shift_up;
        self.prev_down = inp.shift_down;
        self.straight_mode = inp.straight_mode;
        self.accumulator = (self.accumulator + dt).min(0.1);
        while self.accumulator >= FIXED_DT {
            self.accumulator -= FIXED_DT;
            self.outer_step(&inp, ground);
        }
    }

    fn request_shift(&mut self, target: i32) {
        let top = self.cfg.drivetrain.gear_ratios.len() as i32;
        if target > top || target < -1 || self.shift_timer > 0.0 {
            return;
        }
        let speed = self.velocity.dot(self.forward());
        // Down into neutral or reverse only near a stop
        if target <= 0 && target < self.gear && speed.abs() > 2.0 {
            return;
        }
        // Never a down-shift past the limiter
        if target > 0 && target < self.gear {
            let r = self.tyres[1].spec.radius;
            let rpm_after = speed.abs() / r * self.total_ratio(target) * RPM_PER_RADS;
            if rpm_after > self.cfg.engine.limiter_rpm - 300.0 {
                return;
            }
        }
        let d = &self.cfg.drivetrain;
        self.shift_timer = if target > self.gear { d.upshift_time_s } else { d.downshift_time_s };
        self.gear = target;
    }

    fn auto_shift_for(&mut self) {
        if !self.auto_shift || self.shift_timer > 0.0 || self.gear <= 0 {
            return;
        }
        // From the road speed, not the engine's or a wheel's: a slipping clutch or a spinning tyre does not change gear
        let road = self.road_rpm(self.gear);
        let d = &self.cfg.drivetrain;
        // Also up near the limiter when the wheels spin (a wet road): if the next gear still turns the engine above
        // the down-shift point at the road's speed
        let top = (self.gear as usize) >= d.gear_ratios.len();
        let next_road = if top { 0.0 } else { self.road_rpm(self.gear + 1) };
        let spinning_up = self.rpm() > self.cfg.engine.limiter_rpm - 300.0 && next_road > d.auto_downshift_rpm + 500.0;
        if (road > d.auto_upshift_rpm - 250.0 || spinning_up) && !top {
            self.request_shift(self.gear + 1);
        } else if self.gear > 1 && road < d.auto_downshift_rpm {
            self.request_shift(self.gear - 1);
        }
    }

    fn outer_step(&mut self, inp: &Inputs, ground: &dyn Ground) {
        self.auto_shift_for();
        self.prev_velocity = self.velocity;
        let h = FIXED_DT / SUBSTEPS as f64;
        for _ in 0..SUBSTEPS {
            self.substep(h, inp, ground);
        }
        self.shift_timer = (self.shift_timer - FIXED_DT).max(0.0);
        self.limiter_timer = (self.limiter_timer - FIXED_DT).max(0.0);
        let fwd = self.forward();
        let left = self.orientation * DVec3::X;
        let acc = (self.velocity - self.prev_velocity) / FIXED_DT;
        let t = &mut self.telemetry;
        t.speed_ms = self.velocity.length();
        t.rpm = self.line.engine_omega * RPM_PER_RADS;
        t.gear = self.gear;
        t.throttle = inp.throttle;
        t.brake = inp.brake;
        t.lat_g = acc.dot(left) / G;
        t.long_g = acc.dot(fwd) / G;
        t.ers_soc = self.ers_soc_j / self.cfg.ers.battery_j;
        t.ers_deploy_kw = self.ers_power_w / 1000.0;
        t.downforce_n = self.downforce;
        t.straight_mode = self.straight_mode;
        for (i, w) in self.wheels.iter().enumerate() {
            t.tyre_surface_c[i] = w.tyre.surface_c;
            t.tyre_core_c[i] = w.tyre.core_c;
            t.tyre_psi[i] = w.tyre.pressure_psi;
            t.tyre_wear[i] = w.tyre.wear;
            t.brake_c[i] = w.disc.surface_c;
        }
        t.clutch = self.clutch_engagement;
        t.diff_lock_nm = self.line.lsd_lock_nm;
        t.brake_bias = self.brake_bias_now;
    }

    fn add_force_at(&mut self, f: DVec3, point: DVec3) {
        self.force += f;
        self.torque += (point - self.position).cross(f);
    }

    fn substep(&mut self, h: f64, inp: &Inputs, ground: &dyn Ground) {
        let q = self.orientation;
        let (ex, ey, ez) = (q * DVec3::X, q * DVec3::Y, q * DVec3::Z);
        self.force = DVec3::ZERO;
        self.torque = DVec3::ZERO;
        let up_y = ey.y.max(0.3);

        // ---- corner kinematics & ground
        for w in self.wheels.iter_mut() {
            w.hardpoint_world = self.position + q * w.hardpoint;
            let r = w.hardpoint_world - self.position;
            w.hardpoint_vel = self.velocity + self.angular_velocity.cross(r);
            w.ground = ground.query(w.hardpoint_world.x, w.hardpoint_world.z);
            w.compression = (w.hub_y - w.hardpoint_world.y) / up_y;
            w.compression_vel = (w.hub_vy - w.hardpoint_vel.y) / up_y;
        }

        // ---- suspension forces (+ = pushes the body up and the hub down)
        for ai in 0..2 {
            let a = if ai == 0 { &self.cfg.front } else { &self.cfg.rear };
            for side in 0..2 {
                let w = &mut self.wheels[ai * 2 + side];
                let defl = w.spring_preload + w.compression;
                let mut f = if defl > 0.0 { a.spring_rate * defl + 0.5 * a.progressive_rate * defl * defl } else { 0.0 };
                let into_rubber = w.compression - a.bump_stop_travel;
                if into_rubber > 0.0 {
                    f += a.bump_stop_rate * into_rubber;
                }
                let past_droop = -a.droop_travel.max(w.spring_preload + 0.01) - w.compression;
                if past_droop > 0.0 {
                    f -= DROOP_STOP_RATE * past_droop + DROOP_STOP_DAMP * (-w.compression_vel).max(0.0);
                }
                f += a.damper.force(w.compression_vel);
                w.suspension_force = f;
            }
            let (l, r) = (ai * 2, ai * 2 + 1);
            let arb = a.arb_rate * (self.wheels[l].compression - self.wheels[r].compression);
            self.wheels[l].suspension_force += arb;
            self.wheels[r].suspension_force -= arb;
            let heave = 0.5 * (self.wheels[l].compression + self.wheels[r].compression);
            let hv = 0.5 * (self.wheels[l].compression_vel + self.wheels[r].compression_vel);
            let fh = a.heave_packer_rate * (heave - a.heave_packer_gap).max(0.0) + a.heave_damping * hv;
            self.wheels[l].suspension_force += 0.5 * fh;
            self.wheels[r].suspension_force += 0.5 * fh;
        }

        // ---- tyres
        let mut tyre_torque = [0.0f64; 4];
        let road_steer = -inp.steer * self.max_steer_rad;
        let wetness = wet::wetness(self.water_mm);
        // 3D double-wishbone and tie-rod geometry of both axles at their travel and the rack's position
        let ws = &self.wheels;
        self.kinematics = [
            self.cfg.front.kinematics.solve_axle(ws[0].compression, ws[1].compression, road_steer, self.cfg.front.track, ws[0].loaded_radius.max(0.2), ws[1].loaded_radius.max(0.2)),
            self.cfg.rear.kinematics.solve_axle(ws[2].compression, ws[3].compression, 0.0, self.cfg.rear.track, ws[2].loaded_radius.max(0.2), ws[3].loaded_radius.max(0.2)),
        ];
        for i in 0..4 {
            let (is_front, is_left) = (self.wheels[i].is_front, self.wheels[i].is_left);
            let tyre = &self.tyres[if is_front { 0 } else { 1 }];
            let spec = &tyre.spec;
            let a = axle_of(&self.cfg, is_front);
            let w = &mut self.wheels[i];
            let g = w.ground;
            let n = g.normal;
            let r0 = spec.radius;

            let delta = r0 - (w.hub_y - g.height) * n.y;
            let v_rel_n = w.hardpoint_vel.x * n.x + w.hub_vy * n.y + w.hardpoint_vel.z * n.z;
            let fz = if delta > 0.0 { (spec.vertical_rate * delta - spec.vertical_damping * v_rel_n).max(0.0) } else { 0.0 };
            w.fz = fz;
            w.grounded = delta > 0.0;
            w.loaded_radius = r0 - delta.max(0.0);
            w.rolling_radius = (r0 - delta.max(0.0) / 3.0).max(0.2);

            // Wheel frame on the contact plane: the rack's angle (front) and the static toe
            let toe = (if is_left { -1.0 } else { 1.0 }) * a.static_toe_deg.to_radians();
            let axk = &self.kinematics[if is_front { 0 } else { 1 }];
            let kin = if is_left { axk.left } else { axk.right };
            w.steer_rad = kin.wheel_steer_rad + toe;
            let mut fw = ez * w.steer_rad.cos() + ex * w.steer_rad.sin();
            fw = (fw - n * fw.dot(n)).normalize();
            let lw = n.cross(fw);
            let p = DVec3::new(w.hardpoint_world.x, if w.grounded { g.height } else { w.hub_y - r0 }, w.hardpoint_world.z);
            let vp = self.velocity + self.angular_velocity.cross(p - self.position);
            let vx = vp.dot(fw);
            let vy = vp.dot(lw);
            let abs_vx = vx.abs();

            // Relaxation-length carcass: slip ratio and tan(slip angle), implicit in |vx|
            let vsx = w.omega * w.rolling_radius - vx;
            if fz > 0.0 {
                let rx = spec.relaxation_length;
                let ry = spec.relaxation_length * tyre.cornering_stiffness_load_factor(fz);
                w.slip_ratio = ((w.slip_ratio + h * vsx / rx) / (1.0 + h * abs_vx / rx)).clamp(-5.0, 5.0);
                w.tan_slip_angle = ((w.tan_slip_angle + h * vy / ry) / (1.0 + h * abs_vx / ry)).clamp(-5.0, 5.0);
            } else {
                w.slip_ratio *= 0.9;
                w.tan_slip_angle *= 0.9;
            }

            // Camber against the road: the setup's static camber, plus the body's lean
            let lean = ey.dot(lw).clamp(-1.0, 1.0).asin();
            w.camber_rad = (if is_left { 1.0 } else { -1.0 }) * (a.static_camber_deg.to_radians() + kin.upright_camber_rad) + lean;
            w.camber_body_rad = w.camber_rad - lean;

            let (mut fx, mut fy) = (0.0, 0.0);
            let slide = vsx.hypot(vy);
            if fz > 0.0 {
                let bt = &self.brush[if is_front { 0 } else { 1 }];
                // Grip: the tyre's state (temperature per band, pressure, wear, tread) and the road's
                let traits = &self.heat[if is_front { 0 } else { 1 }].wet;
                let wet_grip = if self.water_mm > 0.0 {
                    wet::grip(traits, self.water_mm, abs_vx, w.tyre.wear)
                        * wet::surface(g.wet_friction, wetness)
                        * wet::viscoelastic(traits, w.tyre.surface_c, slide, fz, wetness)
                } else {
                    1.0
                };
                let base = w.tyre.grip * g.grip * wet_grip;
                let force_sign = if w.tan_slip_angle > 0.0 { -1.0 } else { 1.0 };
                let g_into = w.camber_rad * force_sign;
                let camber_grip = (1.0 + spec.dcamber0 * g_into + spec.dcamber1 * g_into * g_into).clamp(0.7, 1.1);
                let g_abs = w.camber_rad.abs();
                let camber_grip_x = (1.0 - 6.0 * g_abs * g_abs).clamp(0.7, 1.1);
                let speed_grip = bt.speed_grip(slide);
                let brake_mod = if w.slip_ratio < 0.0 { 1.0 + spec.brake_dx_mod } else { 1.0 };
                let mu_y = tyre.peak_mu(fz, true) * base * camber_grip * speed_grip;
                let mu_x = tyre.peak_mu(fz, false) * brake_mod * base * camber_grip_x * speed_grip;
                // Peak slip from the load, grip and pressure; a grained tread is softer and peaks later
                let tan_peak = bt.peak_slip_tan(fz, base, w.tyre.pressure_psi / spec.optimal_psi) * (1.0 + w.tyre.grain);
                // Camber thrust (toward the lean) as a shift of the slip angle, fading in with rolling
                let shift = w.camber_rad.sin() * spec.camber_gain * (abs_vx / CAMBER_THRUST_FULL_MS).min(1.0);
                let tan_eff = (w.tan_slip_angle.atan() - shift).tan();
                let bf = bt.forces(w.slip_ratio, tan_eff, tan_peak);
                fx = mu_x * fz * bf.fx;
                fy = -mu_y * fz * bf.fy;
                w.combined_slip = bf.slip_norm;
                let slip_use = (fx / (mu_x * fz)).hypot(fy / (mu_y * fz));
                let fade = (1.0 - abs_vx / LOW_SPEED_FADE_MS).max(0.0);
                if fade > 0.0 {
                    fx += fade * LOW_SPEED_DAMPING * mu_x * fz * vsx;
                    fy -= fade * LOW_SPEED_DAMPING * mu_y * fz * vy;
                }
                let limit = slip_use.max(1.0);
                let used = (fx / (mu_x * fz)).hypot(fy / (mu_y * fz));
                if used > limit {
                    fx *= limit / used;
                    fy *= limit / used;
                }
            } else {
                w.combined_slip = 0.0;
            }
            // The tread's heat, pressure and wear from the work it did
            let inward = if is_left { -1.0 } else { 1.0 };
            let work = TyreWork {
                slip_power: (fx * vsx).abs() + (fy * vy).abs(),
                fz,
                rolling_speed: vx,
                fy,
                camber_in: inward * w.camber_rad,
                is_left,
                sliding_speed: slide,
                rotation: w.rotation,
                rim_speed: w.omega * w.rolling_radius,
                combined_slip: w.combined_slip,
                wetness,
            };
            thermal::step_tyre(&mut w.tyre, &self.heat[if is_front { 0 } else { 1 }], &work, AMBIENT_C, TRACK_C, h);
            tyre_torque[i] = -fx * w.rolling_radius;
            w.fx = fx;
            w.fy = fy;

            // Rolling resistance and loose-ground drag act on the body, outside the tyre's friction circle
            let roll = (spec.rolling_resistance + g.drag) * fz + wet::hydro_drag(self.water_mm, abs_vx, spec.width, fz);
            let patch_speed = vx.hypot(vy);
            let (dx, dy) = if patch_speed > 1e-3 {
                let k = roll * (patch_speed / 0.5).min(1.0) / patch_speed;
                (-k * vx, -k * vy)
            } else {
                (0.0, 0.0)
            };
            let mut f = fw * (fx + dx) + lw * (fy + dy);
            f.x += fz * n.x;
            f.z += fz * n.z;

            // Hub: tyre normal force up; spring, damper and link forces down, and up on the body at the hardpoint
            // Jacking: the contact force along the patch's path loads the travel (roll centre, anti-dive); a drive force
            // through the halfshaft acts at the hub instead (anti-squat)
            let in_x = if is_left { -1.0 } else { 1.0 };
            let f_in = in_x * (f.dot(ex) + fz * n.y * ex.y);
            let f_fwd = f.dot(ez) + fz * n.y * ez.y;
            let t_drive = w.drive_torque_nm.abs();
            let f_drive = if t_drive > 0.0 { t_drive / (t_drive + w.brake_torque_nm) * fx * fw.dot(ez) } else { 0.0 };
            let jack = f_in * kin.contact_inboard_per_bump + (f_fwd - f_drive) * kin.contact_forward_per_bump + f_drive * kin.hub_forward_per_bump;
            let link = w.suspension_force - jack;
            let hub_acc = (fz * n.y - link * ey.y) / a.unsprung_mass - G;
            w.hub_vy += hub_acc * h;
            w.hub_y += w.hub_vy * h;
            let hpw = w.hardpoint_world;
            self.add_force_at(f, p);
            self.add_force_at(DVec3::new(0.0, link * ey.y, 0.0), hpw);
        }

        self.solve_drivetrain(h, inp, &tyre_torque);
        self.apply_aero(ey, ez);

        // ---- gravity and integration
        self.force.y -= self.sprung_mass * G;
        self.velocity.x += self.force.x / self.total_mass * h;
        self.velocity.z += self.force.z / self.total_mass * h;
        self.velocity.y += self.force.y / self.sprung_mass * h;
        self.position += self.velocity * h;

        // ω̇ = I⁻¹(τ − ω × Iω), in body axes
        let qi = q.inverse();
        let wb = qi * self.angular_velocity;
        let tb = qi * self.torque;
        let i = self.inertia_body;
        let l = wb * i;
        let gyro = wb.cross(l);
        let wb = wb + (tb - gyro) / i * h;
        self.angular_velocity = q * wb;
        let o = self.angular_velocity * (0.5 * h);
        let dq = DQuat::from_xyzw(o.x, o.y, o.z, 0.0) * q;
        self.orientation = DQuat::from_xyzw(q.x + dq.x, q.y + dq.y, q.z + dq.z, q.w + dq.w).normalize();

        for w in self.wheels.iter_mut() {
            w.rotation = (w.rotation + w.omega * h) % std::f64::consts::TAU;
        }
    }

    /// Engine, auto-clutch, gearbox, brake-by-wire, MGU-K, then the driveline's constraints and every wheel's spin
    fn solve_drivetrain(&mut self, h: f64, inp: &Inputs, tyre_torque: &[f64; 4]) {
        let e = &self.cfg.engine;
        let d = &self.cfg.drivetrain;
        let ers = &self.cfg.ers;
        let b = &self.cfg.brakes;
        let ratio = self.total_ratio(self.gear);
        let shifting = self.shift_timer > 0.0;
        let rpm = self.line.engine_omega * RPM_PER_RADS;
        let omega_e = self.line.engine_omega.max(50.0);
        let speed_kmh = self.velocity.dot(self.forward()) * 3.6;

        // ---- engine: turbo lag, limiter, traction control, the up-shift's spark cut
        let target = e.boost_curve.evaluate(rpm) * inp.throttle;
        let tau = if target > self.boost { e.turbo_spool_tau_s * 10_000.0 / rpm.max(e.idle_rpm) } else { e.turbo_decay_tau_s };
        self.boost += (target - self.boost) * (h / tau).min(1.0);
        if rpm >= e.limiter_rpm {
            self.limiter_timer = e.limiter_cut_s;
        }
        let peak = self.tyres[1].spec.peak_slip_ratio;
        let slip = self.wheels[2].slip_ratio.max(self.wheels[3].slip_ratio);
        let tc_target = if self.traction_control { ((slip - 1.2 * peak) / (1.5 * peak)).clamp(0.0, 0.95) } else { 0.0 };
        self.tc_cut += (tc_target - self.tc_cut) * (h / if tc_target > self.tc_cut { 0.01 } else { 0.06 }).min(1.0);
        // The idle controller keeps a free engine off the floor
        let idle_plate = ((e.idle_rpm + 200.0 - rpm) / 800.0).clamp(0.0, 0.15);
        let plate = if self.limiter_timer > 0.0 { 0.0 } else { (inp.throttle * (1.0 - self.tc_cut)).max(idle_plate) };
        let mut t_ice = e.torque_curve.evaluate(rpm) * (1.0 + self.boost) * plate + e.coast_curve.evaluate(rpm) * (1.0 - plate);
        if shifting && t_ice > 0.0 {
            t_ice *= d.shift_torque_fraction;
        }

        // ---- auto-clutch: a bite window over the engine's speed; in first gear the pedal lifts it to the launch revs
        let axle_omega = 0.5 * (self.wheels[2].omega + self.wheels[3].omega);
        let wheel_side_rpm = (axle_omega * ratio).abs() * RPM_PER_RADS;
        let mut engage = 0.0;
        if self.gear != 0 {
            let mut bite = d.clutch_bite_rpm;
            if self.gear.abs() == 1 {
                let launch = ((inp.throttle - 0.2) / 0.6).clamp(0.0, 1.0);
                bite += launch * (d.launch_rpm - d.clutch_lock_rpm).max(0.0);
            }
            let lock = bite + (d.clutch_lock_rpm - d.clutch_bite_rpm);
            let t = ((rpm - bite) / (lock - bite)).clamp(0.0, 1.0);
            engage = if wheel_side_rpm >= lock { 1.0 } else { t * t * (3.0 - 2.0 * t) };
            // Anti-stall: off the pedal, with the wheels slower than idle, the clutch lets go
            let forward_rpm = axle_omega * ratio * RPM_PER_RADS;
            if forward_rpm < e.idle_rpm {
                let pedal = (inp.throttle / 0.05).clamp(0.0, 1.0);
                let x = ((forward_rpm - 0.7 * e.idle_rpm) / (0.3 * e.idle_rpm)).clamp(0.0, 1.0);
                engage *= pedal.max(x * x * (3.0 - 2.0 * x));
            }
        }
        self.clutch_engagement = engage;

        // ---- brake-by-wire: the bias migrates forward with the pedal
        let bias = (b.front_bias + b.migration * inp.brake).clamp(0.35, 0.75);
        self.brake_bias_now = bias;

        // ---- MGU-K: deploy on the pedal while the store lasts, harvest on the brakes
        let mut t_k = 0.0;
        let soc_room = ers.battery_j - self.ers_soc_j;
        if engage > 0.9 && self.gear > 0 && !shifting && self.limiter_timer <= 0.0 {
            if inp.brake > 0.05 && soc_room > 0.0 {
                let p = ers.max_power_w * (inp.brake * 3.0).min(1.0);
                let mut cap = ers.kinetic_torque.evaluate(rpm);
                // Harvest never brakes the rear axle past its share of the pedal's demand
                let rear_demand = 2.0 * inp.brake * b.max_torque_nm * (1.0 - bias);
                cap = cap.min((rear_demand / (ratio.abs() * d.efficiency) - (-t_ice).max(0.0)).max(0.0));
                t_k = -(p / omega_e).min(cap);
            } else if inp.throttle > 0.05 && self.ers_soc_j > 0.0 {
                let taper = ((ers.taper_to_kmh - speed_kmh) / (ers.taper_to_kmh - ers.taper_from_kmh)).clamp(0.0, 1.0);
                let p_max = ers.max_power_w * taper * inp.throttle * (1.0 - self.tc_cut);
                t_k = ers.kinetic_torque.evaluate(rpm).min(p_max / omega_e);
            }
        }

        // ---- brakes: the pedal's demand by the bias, less what the drivetrain's overrun already brakes on the rear,
        // times each pad's friction at its disc's temperature; ABS releases a wheel past its tyre's peak
        let crank_brake = (-t_k).max(0.0) + (-t_ice).max(0.0);
        let drive_brake = if inp.brake > 0.05 { crank_brake * engage * ratio.abs() * d.efficiency / 2.0 } else { 0.0 };
        let mut brake = [0.0; 4];
        for i in 0..4 {
            let front = i < 2;
            let peak = self.tyres[if front { 0 } else { 1 }].spec.peak_slip_ratio;
            let lock = -self.wheels[i].slip_ratio;
            let target = if self.abs && inp.brake > 0.0 { ((lock - 1.3 * peak) / peak).clamp(0.0, 0.9) } else { 0.0 };
            self.abs_release[i] += (target - self.abs_release[i]) * (h / if target > self.abs_release[i] { 0.005 } else { 0.03 }).min(1.0);
            let demand = inp.brake * (1.0 - self.abs_release[i]) * b.max_torque_nm * if front { bias } else { 1.0 - bias };
            let friction = if front { demand } else { (demand - drive_brake).max(0.0) };
            brake[i] = friction * self.wheels[i].disc.mu;
            self.wheels[i].brake_torque_nm = brake[i];
        }

        // ---- the driveline's constraints
        let iw = [
            self.tyres[0].spec.angular_inertia,
            self.tyres[0].spec.angular_inertia,
            self.tyres[1].spec.angular_inertia,
            self.tyres[1].spec.angular_inertia,
        ];
        let cot45 = 1.0;
        let step = DrivelineStep {
            h,
            ratio,
            efficiency: d.efficiency,
            engine_inertia: e.inertia,
            crank_torque: t_ice + t_k,
            engagement: engage,
            clutch_capacity: d.clutch_max_torque_nm,
            wheel_inertia: iw,
            tyre_torque: *tyre_torque,
            brake_torque: brake,
            diff_preload: d.diff_preload_nm,
            lock_power: d.diff_power_lock * cot45,
            lock_coast: d.diff_coast_lock * cot45,
            shaft_stiffness: d.halfshaft_stiffness,
            shaft_damping: d.halfshaft_damping,
        };
        let mut omega = [self.wheels[0].omega, self.wheels[1].omega, self.wheels[2].omega, self.wheels[3].omega];
        let drive = drivetrain::solve(&mut self.line, &step, &mut omega);
        // A free engine never falls below a stall, nor runs past its limiter
        self.line.engine_omega = self.line.engine_omega.clamp(0.6 * e.idle_rpm / RPM_PER_RADS, (e.limiter_rpm + 300.0) / RPM_PER_RADS);
        for i in 0..4 {
            self.wheels[i].omega = omega[i];
            self.wheels[i].drive_torque_nm = drive[i];
        }

        // ---- energy store
        let p_mech = t_k * self.line.engine_omega;
        self.ers_power_w = p_mech;
        if p_mech > 0.0 {
            self.ers_soc_j = (self.ers_soc_j - p_mech / 0.95 * h).max(0.0);
        } else {
            self.ers_soc_j = (self.ers_soc_j - p_mech * ers.harvest_efficiency * h).min(ers.battery_j);
        }

        // ---- brake discs: heat from the friction they made
        let car_speed = self.velocity.length();
        for i in 0..4 {
            let duct = if i < 2 { b.duct_front } else { b.duct_rear };
            let w = &mut self.wheels[i];
            let used = if inp.brake > 0.01 { w.brake_torque_nm } else { 0.0 };
            w.disc.step(used, w.omega, car_speed, AMBIENT_C, duct, h);
        }
    }

    fn apply_aero(&mut self, ey: DVec3, ez: DVec3) {
        let a = self.cfg.aero.clone();
        let v_fwd = self.velocity.dot(ez).max(0.0);
        let heave = -0.25 * self.wheels.iter().map(|w| w.compression).sum::<f64>();
        let (down_scale, drag_scale, share) = if self.straight_mode {
            (a.straight_downforce_scale, a.straight_drag_scale, a.straight_front_share)
        } else {
            (1.0, 1.0, a.front_share)
        };
        let down = a.downforce_vs_heave.evaluate(heave) * down_scale * v_fwd * v_fwd;
        self.downforce = down;
        let q = self.orientation;
        let front_p = self.position + q * DVec3::new(0.0, 0.0, self.front_z);
        let rear_p = self.position + q * DVec3::new(0.0, 0.0, self.rear_z);
        self.add_force_at(-ey * (down * share), front_p);
        self.add_force_at(-ey * (down * (1.0 - share)), rear_p);
        let v = self.velocity;
        let drag = -v * (v.length() * a.drag_coef * drag_scale);
        let drag_p = self.position + q * DVec3::new(0.0, a.drag_centre_y, 0.0);
        self.add_force_at(drag, drag_p);
    }
}
