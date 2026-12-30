//! Dynamic elastic third-person chase camera with exhilarating speed feel.
//! Trails velocity with expressive yaw swing, surges back under throttle/boost, dives under braking,
//! banks gently into high-speed weaves, ramps FOV dramatically past 180 km/h and adds subtle speed rumble.
//! Car axes: +X left, +Y up, +Z forward.
use bevy::prelude::*;

const BASE_DISTANCE_M: f32 = 3.15;
const BASE_HEIGHT_M: f32 = 1.00;
const PITCH_RAD: f32 = -3.0 * std::f32::consts::PI / 180.0;
const BASE_FOV_DEG: f32 = 62.0;
const SPEED_FOV_ADD_DEG: f32 = 25.0;
const BOOST_FOV_ADD_DEG: f32 = 6.0;
const BOOST_EXTRA_DIST_M: f32 = 0.58;
/// High-pass on the vertical G: steady downforce would otherwise sink the camera into the road at speed
const VERT_G_HPF_RC: f32 = 1.0 / (std::f32::consts::TAU * 1.2);
const VERT_FX_LIMIT_M: f32 = 0.20;
/// Most the boom may trail the car's nose: lets the tail visibly step out during weaves and drifts
const MAX_LAG_RAD: f32 = 0.44;
const ROLL_LIMIT_RAD: f32 = 0.785;

/// Share of the way to a target one smoothing step covers: `per_frame` each 1/60 s, compounded over `h` seconds
fn blend(per_frame: f32, h: f32) -> f32 {
    1.0 - (1.0 - per_frame.min(1.0)).powf(h * 60.0)
}

fn smootherstep(x: f32) -> f32 {
    let r = x.clamp(0.0, 1.0);
    r * r * r * (r * (r * 6.0 - 15.0) + 10.0)
}

pub struct ChaseInput {
    pub car_pos: Vec3,
    pub car_rot: Quat,
    pub car_vel: Vec3,
    /// + = accelerating
    pub long_g: f32,
    /// + = turning right
    pub lat_g: f32,
    /// 1 at rest on flat ground
    pub vert_g: f32,
    pub wheelbase: f32,
    pub cg_height: f32,
    pub boost: bool,
}

pub struct ChaseOutput {
    pub position: Vec3,
    pub look_at: Vec3,
    pub up: Vec3,
    pub fov_deg: f32,
}

#[derive(Default)]
pub struct ChaseCamera {
    vel: Vec3,
    accel: Vec3,
    accel_fast: Vec3,
    cam_dir_flat: Vec3,
    pitch: f32,
    speed_smooth: f32,
    roll_add: f32,
    boost_dist: f32,
    fov: f32,
    prev_vert: f32,
    hpf_vert: f32,
    last_pos: Vec3,
    rumble_phase: f32,
    ready: bool,
}

/// Whether the car moved further than one frame allows since the camera last saw it (another view was on, a reset)
fn jumped(last: Vec3, pos: Vec3, vel: Vec3, dt: f32) -> bool {
    last.distance(pos) > (2.0 * vel.length() * dt).max(5.0)
}

impl ChaseCamera {
    pub fn update(&mut self, dt: f32, i: &ChaseInput) -> ChaseOutput {
        let h = if dt > 0.0 && dt.is_finite() { dt.min(0.05) } else { 0.0 };
        if self.ready && jumped(self.last_pos, i.car_pos, i.car_vel, dt) {
            self.ready = false;
        }
        self.last_pos = i.car_pos;
        let car_right = i.car_rot * Vec3::NEG_X;
        let car_up = i.car_rot * Vec3::Y;
        let car_fwd = i.car_rot * Vec3::Z;
        let car_dir_flat = car_fwd.with_y(0.0).try_normalize().unwrap_or(Vec3::Z);
        let car_right_flat = car_right.with_y(0.0).try_normalize().unwrap_or(Vec3::new(-car_dir_flat.z, 0.0, car_dir_flat.x));
        let half_wb = i.wheelbase * 0.5;
        let distance = BASE_DISTANCE_M + half_wb;
        let raw_vert = i.vert_g - 1.0;
        let raw_vel = if i.car_vel.is_finite() { i.car_vel } else { Vec3::ZERO };
        if !self.ready {
            self.vel = raw_vel;
            self.speed_smooth = raw_vel.length();
            self.pitch = car_fwd.y.clamp(-1.0, 1.0).asin();
            self.cam_dir_flat = car_dir_flat;
            self.boost_dist = if i.boost { BOOST_EXTRA_DIST_M } else { 0.0 };
            self.fov = BASE_FOV_DEG;
            self.prev_vert = raw_vert;
            self.hpf_vert = 0.0;
            self.accel = Vec3::ZERO;
            self.accel_fast = Vec3::ZERO;
            self.roll_add = 0.0;
            self.rumble_phase = 0.0;
            self.ready = true;
        }
        if h > 0.0 {
            let a_hp = VERT_G_HPF_RC / (VERT_G_HPF_RC + h);
            self.hpf_vert = a_hp * (self.hpf_vert + raw_vert - self.prev_vert);
            self.prev_vert = raw_vert;
            let g = Vec3::new(i.lat_g, self.hpf_vert, i.long_g);
            self.accel = self.accel.lerp(g, blend(4.2 / 60.0, h));
            self.accel_fast = self.accel_fast.lerp(g, blend(26.0 / 60.0, h));
            self.vel = self.vel.lerp(raw_vel, blend(9.5 / 60.0, h));
            self.speed_smooth += (raw_vel.length() - self.speed_smooth) * blend(24.0 / 60.0, h);
            self.rumble_phase += h * (28.0 + self.speed_smooth * 0.48);
        }

        // Pitch follows road elevation smoothly
        let gate = (self.speed_smooth - 1.0).clamp(0.0, 1.0);
        let car_pitch = car_fwd.y.clamp(-1.0, 1.0).asin();
        let vl = self.vel.length();
        let vel_y = if vl > 1e-5 { self.vel.y / vl } else { car_fwd.y };
        let pitch_target = car_pitch + (vel_y.clamp(-1.0, 1.0).asin() - car_pitch) * gate;
        self.pitch += (pitch_target - self.pitch) * blend(3.5 / 60.0, h);

        // Elastic yaw follow: trails the car's heading/velocity smoothly so lane weaves look dynamic & fluid
        let raw_speed = raw_vel.length().max(1.0);
        let mut target = car_dir_flat * raw_speed;
        let mut vel_flat = self.vel.with_y(0.0);
        if vel_flat.length_squared() < 1e-6 {
            vel_flat = car_dir_flat * raw_speed;
        }
        target = target.lerp(vel_flat, gate * 0.72);
        let yaw_stiffness = (3.4 + (self.speed_smooth / 90.0).clamp(0.0, 2.2)) / 60.0;
        self.cam_dir_flat = self
            .cam_dir_flat
            .lerp(target, blend(yaw_stiffness, h))
            .with_y(0.0)
            .try_normalize()
            .unwrap_or(car_dir_flat);
        let lag = car_dir_flat.cross(self.cam_dir_flat).y.atan2(self.cam_dir_flat.dot(car_dir_flat));
        if !(lag.abs() <= MAX_LAG_RAD) {
            let a = if lag.is_finite() { lag.signum() * MAX_LAG_RAD } else { 0.0 };
            self.cam_dir_flat = (Quat::from_rotation_y(a) * car_dir_flat).normalize();
        }

        let mut cam_up = car_up - car_right_flat * car_up.dot(car_right_flat);
        if cam_up.length_squared() < 1e-8 {
            cam_up = Vec3::Y;
        }
        let mut cam_dir = self.cam_dir_flat;
        let mut cam_right = cam_dir.cross(cam_up).try_normalize().unwrap_or(car_right_flat);
        cam_dir = (Quat::from_axis_angle(cam_right, self.pitch) * cam_dir).normalize();
        cam_right = cam_dir.cross(cam_up).try_normalize().unwrap_or(car_right_flat);

        // Acceleration elastic pull-back + boost stretch + slight crouch at top speed for dramatic silhouette
        let kmh = self.speed_smooth * 3.6;
        let speed_norm = (kmh / 320.0).clamp(0.0, 1.15);
        let speed_curve = smootherstep((kmh - 60.0) / 260.0);
        let boost_target = if i.boost { BOOST_EXTRA_DIST_M } else { 0.0 };
        self.boost_dist += (boost_target - self.boost_dist) * blend(9.0 / 60.0, h);
        let surge = ((1.9 * self.accel.z - 0.18).atan().sin() + 0.18) * 0.62;
        let boom = (distance + surge + self.boost_dist + speed_curve * 0.42).clamp(2.9, 6.2);
        let height = (BASE_HEIGHT_M - speed_curve * 0.14) + boom * (-PITCH_RAD).tan();
        let heave = ((-self.accel.y).atan().sin() * 0.30 + (-self.accel_fast.y).atan().sin() * 0.09 * (self.speed_smooth / 28.0))
            .clamp(-VERT_FX_LIMIT_M, VERT_FX_LIMIT_M);

        let roll = -car_right.cross(car_right_flat).dot(car_fwd).atan2(car_right.dot(car_right_flat));
        let roll_smooth = smootherstep(roll.abs().clamp(0.0, ROLL_LIMIT_RAD) / ROLL_LIMIT_RAD);
        let roll_target = height * 0.60 * (roll_smooth * ROLL_LIMIT_RAD).tan();
        self.roll_add += (roll_target - self.roll_add) * blend(2.0 / 60.0, h);

        // Expressive lateral swing outside the corner + subtle look-ahead into the weave gap
        let sway = -self.accel.x.atan().sin() * (i.wheelbase * 0.24);
        let look_ahead_lat = self.accel.x.atan().sin() * (0.95 + speed_curve * 0.85);

        // Subtle high-speed chassis micro-rumble above 160 km/h (sells absurd speed!)
        let rumble_amp = ((kmh - 150.0) / 180.0).clamp(0.0, 1.0).powi(2) * 0.022;
        let rumble = cam_right * (self.rumble_phase * 1.13).sin() * rumble_amp
            + cam_up * (self.rumble_phase * 1.79).cos() * (rumble_amp * 0.75);

        let position = i.car_pos - cam_dir * boom
            + cam_up * (height + i.cg_height)
            + car_up * (self.roll_add + heave)
            + car_right * sway
            + rumble;
        let heave_pitch = -(heave / (boom + half_wb).max(0.5)).atan();
        let look_dir = (Quat::from_axis_angle(cam_right, heave_pitch + PITCH_RAD) * cam_dir).normalize();
        let look_at = position + look_dir * 18.0 + cam_right * look_ahead_lat;

        // Dynamic horizon banking (up to ~2.4 deg) during sharp lane weaves
        let bank_rad = -(2.4f32.to_radians()) * (1.8 * self.accel.x).atan().sin();
        let mut up = Quat::from_axis_angle(car_dir_flat, bank_rad) * Vec3::Y;
        if roll_smooth > 1e-4 {
            up = up.lerp(car_up, roll_smooth * 0.35);
        }

        // Dramatic FOV warp with speed and boost
        let fov_target = BASE_FOV_DEG
            + speed_curve * SPEED_FOV_ADD_DEG
            + (speed_norm - 0.85).max(0.0) * 14.0
            + if i.boost { BOOST_FOV_ADD_DEG } else { 0.0 };
        self.fov += (fov_target - self.fov) * blend(9.0 / 60.0, h);

        ChaseOutput { position, look_at, up: up.normalize(), fov_deg: self.fov.clamp(58.0, 96.0) }
    }
}
