//! The vehicle: a 6-DOF rigid body on four sprung corners with their own unsprung masses, Pacejka tyres with
//! relaxation-length slip, a turbo engine with an MGU-K, an auto-clutch, a limited-slip differential and lumped aero.
//! Stepped at 500 Hz in four 2 kHz sub-steps. Translated, and reduced, from LibreCorsa's `VehiclePhysics.ts`
//! (MIT, commit 70b4bf7fb): the suspension, tyre, combined-slip and integration formulas are theirs; the 3D wishbone
//! kinematics, tyre thermals, wear, wet and force feedback are not ported yet.
//!
//! Axes: X left, Y up, Z forward (right-handed). Steering input: +1 = full right.

use crate::config::{Axle, CarConfig};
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

/// What the road is under a point
#[derive(Clone, Copy, Debug)]
pub struct GroundHit {
    pub height: f64,
    pub normal: DVec3,
    /// Grip against the track's asphalt (1)
    pub grip: f64,
    /// Ploughing drag of loose ground (grass, gravel) as a share of the load
    pub drag: f64,
}

pub trait Ground {
    fn query(&self, x: f64, z: f64) -> GroundHit;
}

/// An endless flat asphalt plane at y = 0
pub struct FlatGround;

impl Ground for FlatGround {
    fn query(&self, _x: f64, _z: f64) -> GroundHit {
        GroundHit { height: 0.0, normal: DVec3::Y, grip: 1.0, drag: 0.0 }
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
}

pub struct Vehicle {
    pub cfg: CarConfig,
    tyres: [TyreRuntime; 2],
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
    engine_omega: f64,
    clutch_locked: bool,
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

fn axle_of(cfg: &CarConfig, front: bool) -> &Axle {
    if front { &cfg.front } else { &cfg.rear }
}

impl Vehicle {
    pub fn new(cfg: CarConfig) -> Self {
        let tyres = [TyreRuntime::new(cfg.front_tyre.clone()), TyreRuntime::new(cfg.rear_tyre.clone())];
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
                hardpoint_world: DVec3::ZERO,
                hardpoint_vel: DVec3::ZERO,
                ground: FlatGround.query(0.0, 0.0),
            }
        };
        let wheels = [wheel(true, true), wheel(true, false), wheel(false, true), wheel(false, false)];
        let max_steer_rad = cfg.max_road_wheel_deg.to_radians();
        let mut v = Self {
            ers_soc_j: cfg.ers.battery_j,
            cfg,
            tyres,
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
            engine_omega: 0.0,
            clutch_locked: false,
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
        self.engine_omega = self.cfg.engine.idle_rpm / RPM_PER_RADS;
        self.clutch_locked = false;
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

    pub fn rpm(&self) -> f64 {
        self.engine_omega * RPM_PER_RADS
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
        let rot = self.orientation * DQuat::from_rotation_y(w.steer_rad) * DQuat::from_rotation_x(w.rotation);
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
        if road > d.auto_upshift_rpm - 250.0 && (self.gear as usize) < d.gear_ratios.len() {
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
        t.rpm = self.engine_omega * RPM_PER_RADS;
        t.gear = self.gear;
        t.throttle = inp.throttle;
        t.brake = inp.brake;
        t.lat_g = acc.dot(left) / G;
        t.long_g = acc.dot(fwd) / G;
        t.ers_soc = self.ers_soc_j / self.cfg.ers.battery_j;
        t.ers_deploy_kw = self.ers_power_w / 1000.0;
        t.downforce_n = self.downforce;
        t.straight_mode = self.straight_mode;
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
            let a = if ai == 0 { self.cfg.front.clone() } else { self.cfg.rear.clone() };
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
            w.steer_rad = if is_front { road_steer } else { 0.0 } + toe;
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

            let (mut fx, mut fy) = (0.0, 0.0);
            if fz > 0.0 {
                let mu_y = tyre.peak_mu(fz, true) * g.grip;
                let brake_mod = if w.slip_ratio < 0.0 { 1.0 + spec.brake_dx_mod } else { 1.0 };
                let mu_x = tyre.peak_mu(fz, false) * brake_mod * g.grip;
                let tan_peak = tyre.peak_slip_tan(fz);
                let (cx, cy) = tyre.combined_slip_forces(w.slip_ratio / spec.peak_slip_ratio, w.tan_slip_angle / tan_peak);
                fx = mu_x * fz * cx;
                fy = -mu_y * fz * cy;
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
            }
            tyre_torque[i] = -fx * w.rolling_radius;
            w.fx = fx;
            w.fy = fy;

            // Rolling resistance and loose-ground drag act on the body, outside the tyre's friction circle
            let roll = (spec.rolling_resistance + g.drag) * fz;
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
            let link = w.suspension_force;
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

    /// Engine, auto-clutch, gearbox, limited-slip differential, brakes and the MGU-K, then every wheel's spin
    fn solve_drivetrain(&mut self, h: f64, inp: &Inputs, tyre_torque: &[f64; 4]) {
        let e = self.cfg.engine.clone();
        let d = self.cfg.drivetrain.clone();
        let ers = self.cfg.ers.clone();
        let ratio = self.total_ratio(self.gear);
        let shifting = self.shift_timer > 0.0;
        let rpm = self.engine_omega * RPM_PER_RADS;
        let speed_kmh = self.velocity.dot(self.forward()) * 3.6;

        // Turbo lag: spools toward the boost the pedal asks for, faster the higher the revs
        let target = e.boost_curve.evaluate(rpm) * inp.throttle;
        let tau = if target > self.boost { e.turbo_spool_tau_s * 10_000.0 / rpm.max(e.idle_rpm) } else { e.turbo_decay_tau_s };
        self.boost += (target - self.boost) * (h / tau).min(1.0);
        if rpm >= e.limiter_rpm {
            self.limiter_timer = e.limiter_cut_s;
        }
        let cut = shifting || self.limiter_timer > 0.0;
        // Traction control: trims the drive while a rear tyre slips past its peak
        let peak = self.tyres[1].spec.peak_slip_ratio;
        let slip = self.wheels[2].slip_ratio.max(self.wheels[3].slip_ratio);
        let tc_target = if self.traction_control { ((slip - 1.2 * peak) / (1.5 * peak)).clamp(0.0, 0.95) } else { 0.0 };
        self.tc_cut += (tc_target - self.tc_cut) * (h / if tc_target > self.tc_cut { 0.01 } else { 0.06 }).min(1.0);
        let drive = inp.throttle * (1.0 - self.tc_cut);
        let t_ice = if cut { 0.0 } else { e.torque_curve.evaluate(rpm) * (1.0 + self.boost) * drive };
        let t_coast = e.coast_curve.evaluate(rpm) * (1.0 - inp.throttle);

        // MGU-K deploy: up to its power on the pedal, tapered off at the top of the speed range, while the store lasts
        let mut t_k = 0.0;
        self.ers_power_w = 0.0;
        if !cut && self.gear > 0 && inp.throttle > 0.05 && self.ers_soc_j > 0.0 {
            let taper = ((ers.taper_to_kmh - speed_kmh) / (ers.taper_to_kmh - ers.taper_from_kmh)).clamp(0.0, 1.0);
            let p_max = ers.max_power_w * taper * drive;
            t_k = ers.kinetic_torque.evaluate(rpm).min(p_max / self.engine_omega.max(1.0));
            self.ers_power_w = t_k * self.engine_omega;
            self.ers_soc_j = (self.ers_soc_j - self.ers_power_w * h).max(0.0);
        }
        let t_engine = t_ice + t_k + t_coast;

        // Rear axle: the differential's mean speed, and the engine's at the clutch
        let (rl, rr) = (self.wheels[2].omega, self.wheels[3].omega);
        let omega_mean = 0.5 * (rl + rr);
        let idle = e.idle_rpm / RPM_PER_RADS;
        let mut t_in = 0.0;
        let mut i_extra = 0.0;
        if self.gear == 0 {
            self.clutch_locked = false;
            self.engine_omega += (t_engine - 0.02 * self.engine_omega) / e.inertia * h;
            self.engine_omega = self.engine_omega.clamp(idle, e.limiter_rpm / RPM_PER_RADS + 20.0);
        } else {
            let w_eq = omega_mean * ratio;
            let launch_target = idle + (d.launch_rpm / RPM_PER_RADS - idle) * inp.throttle;
            if self.clutch_locked {
                if w_eq < idle * 0.95 {
                    self.clutch_locked = false;
                }
            } else if w_eq >= idle {
                // The auto-clutch bites as soon as the wheels can hold the engine above its anti-stall speed
                self.clutch_locked = true;
            }
            if self.clutch_locked {
                let eff = if t_engine >= 0.0 { d.efficiency } else { 1.0 };
                t_in = t_engine * ratio * eff;
                i_extra = e.inertia * ratio * ratio;
            } else {
                // The auto-clutch slips, holding the engine at the launch revs and passing what it makes
                self.engine_omega += (launch_target - self.engine_omega) * (h / 0.08).min(1.0);
                let t_clutch = if inp.throttle > 0.02 { (t_ice + t_k).clamp(0.0, d.clutch_max_torque_nm) } else { 0.0 };
                t_in = t_clutch * ratio * d.efficiency;
            }
        }

        // MGU-K harvest under braking, on the rear axle
        let mut harvest_t = 0.0;
        if self.gear > 0 && inp.brake > 0.05 && self.ers_soc_j < ers.battery_j && omega_mean > 5.0 {
            let p = ers.max_power_w * inp.brake.min(1.0);
            harvest_t = p / omega_mean;
            self.ers_soc_j = (self.ers_soc_j + p * ers.harvest_efficiency * h).min(ers.battery_j);
        }

        // Limited-slip differential: open, plus a clutch-pack lock torque up to preload + lock × input torque
        let iw_r = self.tyres[1].spec.angular_inertia;
        let (tl, tr) = (tyre_torque[2], tyre_torque[3]);
        let mean_free = omega_mean + h * (0.5 * t_in + 0.5 * (tl + tr)) / (iw_r + 0.5 * i_extra);
        let delta_free = (rl - rr) + h * (tl - tr) / iw_r;
        let lock = if t_in >= 0.0 { d.diff_power_lock } else { d.diff_coast_lock };
        let cap = d.diff_preload_nm + lock * t_in.abs();
        let t_lock = (delta_free * iw_r / (2.0 * h)).clamp(-cap, cap);
        let delta_new = delta_free - 2.0 * h * t_lock / iw_r;
        self.wheels[2].omega = mean_free + 0.5 * delta_new;
        self.wheels[3].omega = mean_free - 0.5 * delta_new;

        // Fronts roll free
        let iw_f = self.tyres[0].spec.angular_inertia;
        for i in 0..2 {
            self.wheels[i].omega += h * tyre_torque[i] / iw_f;
        }

        // Brakes: torque that can stop the wheel but never turn it backwards
        let b = self.cfg.brakes.clone();
        for i in 0..4 {
            let front = i < 2;
            // ABS: releases a wheel whose slip passes the tyre's peak under braking
            let peak = self.tyres[if front { 0 } else { 1 }].spec.peak_slip_ratio;
            let lock = -self.wheels[i].slip_ratio;
            let target = if self.abs && inp.brake > 0.0 { ((lock - 1.3 * peak) / peak).clamp(0.0, 0.9) } else { 0.0 };
            self.abs_release[i] += (target - self.abs_release[i]) * (h / if target > self.abs_release[i] { 0.005 } else { 0.03 }).min(1.0);
            let mut tb = inp.brake * (1.0 - self.abs_release[i]) * b.max_torque_nm * if front { b.front_bias } else { 1.0 - b.front_bias };
            if !front {
                tb += 0.5 * harvest_t;
            }
            let iw = if front { iw_f } else { iw_r + 0.25 * i_extra };
            let dw = tb * h / iw;
            let w = &mut self.wheels[i].omega;
            *w = if w.abs() <= dw { 0.0 } else { *w - w.signum() * dw };
        }

        if self.gear != 0 && self.clutch_locked {
            let w = 0.5 * (self.wheels[2].omega + self.wheels[3].omega) * ratio;
            self.engine_omega = w.max(idle * 0.9);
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
