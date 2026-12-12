//! The chase camera, ported from LibreCorsa's `chase-camera.ts` (MIT, 70b4bf7fb).
//! It trails the car's velocity (so the car visibly yaws in frame through a corner) on a boom scaled by the wheelbase.
//! It surges back under acceleration and in under braking, sways to the outside of a corner, heaves over crests and
//! dips, rises on banking and tilts the horizon slightly with sustained lateral G. Every rate is per 1/60 s and
//! compounded for the frame time, so it frames the car alike at any frame rate.
//! Car axes: +X left, +Y up, +Z forward.
use bevy::prelude::*;

const BASE_DISTANCE_M: f32 = 3.0;
const BASE_HEIGHT_M: f32 = 1.24;
const PITCH_RAD: f32 = -4.0 * std::f32::consts::PI / 180.0;
const BASE_FOV_DEG: f32 = 60.0;
const SPEED_FOV_ADD_DEG: f32 = 8.0;
const BOOST_FOV_ADD_DEG: f32 = 3.5;
const BOOST_EXTRA_DIST_M: f32 = 0.24;
/// High-pass on the vertical G: steady downforce would otherwise sink the camera into the road at speed
const VERT_G_HPF_RC: f32 = 1.0 / (std::f32::consts::TAU * 1.2);
const VERT_FX_LIMIT_M: f32 = 0.18;
/// Most the boom may trail the car's nose: a spin swings the camera round instead of leaving it side-on
const MAX_LAG_RAD: f32 = 0.35;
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
            self.ready = true;
        }
        if h > 0.0 {
            let a_hp = VERT_G_HPF_RC / (VERT_G_HPF_RC + h);
            self.hpf_vert = a_hp * (self.hpf_vert + raw_vert - self.prev_vert);
            self.prev_vert = raw_vert;
            let g = Vec3::new(i.lat_g, self.hpf_vert, i.long_g);
            self.accel = self.accel.lerp(g, blend(2.0 / 60.0, h));
            self.accel_fast = self.accel_fast.lerp(g, blend(30.0 / 60.0, h));
            self.vel = self.vel.lerp(raw_vel, blend(8.0 / 60.0, h));
            self.speed_smooth += (raw_vel.length() - self.speed_smooth) * blend(32.0 / 60.0, h);
        }
        // Pitch with the car's climb or dive; at a crawl, follow the nose rather than the (noisy) velocity
        let gate = (self.speed_smooth - 1.0).clamp(0.0, 1.0);
        let car_pitch = car_fwd.y.clamp(-1.0, 1.0).asin();
        let vl = self.vel.length();
        let vel_y = if vl > 1e-5 { self.vel.y / vl } else { car_fwd.y };
        let pitch_target = car_pitch + (vel_y.clamp(-1.0, 1.0).asin() - car_pitch) * gate;
        self.pitch += (pitch_target - self.pitch) * blend(2.0 / 60.0, h);

        let raw_speed = raw_vel.length().max(1.0);
        let mut target = car_dir_flat * raw_speed;
        let mut vel_flat = self.vel.with_y(0.0);
        if vel_flat.length_squared() < 1e-6 {
            vel_flat = car_dir_flat * raw_speed;
        }
        target = target.lerp(vel_flat, gate);
        self.cam_dir_flat = self.cam_dir_flat.lerp(target, blend(1.0 / 60.0, h)).with_y(0.0).try_normalize().unwrap_or(car_dir_flat);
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

        let boost_target = if i.boost { BOOST_EXTRA_DIST_M } else { 0.0 };
        self.boost_dist += (boost_target - self.boost_dist) * blend(8.0 / 60.0, h);
        let boom = distance + ((1.5 * self.accel.z - 0.258).atan().sin() + 0.25) * 0.35 + self.boost_dist;
        let height = BASE_HEIGHT_M + boom * (-PITCH_RAD).tan();
        let heave = ((-self.accel.y).atan().sin() * 0.32 + (-self.accel_fast.y).atan().sin() * 0.08 * (self.speed_smooth / 30.0)).clamp(-VERT_FX_LIMIT_M, VERT_FX_LIMIT_M);

        let roll = -car_right.cross(car_right_flat).dot(car_fwd).atan2(car_right.dot(car_right_flat));
        let roll_smooth = smootherstep(roll.abs().clamp(0.0, ROLL_LIMIT_RAD) / ROLL_LIMIT_RAD);
        let roll_target = height * 0.65 * (roll_smooth * ROLL_LIMIT_RAD).tan();
        self.roll_add += (roll_target - self.roll_add) * blend(1.0 / 60.0, h);
        // To the outside of the corner
        let sway = -self.accel.x.atan().sin() * (i.wheelbase / 8.0);

        let position = i.car_pos - cam_dir * boom + cam_up * (height + i.cg_height) + car_up * (self.roll_add + heave) + car_right * sway;
        let heave_pitch = -(heave / (boom + half_wb).max(0.5)).atan();
        let look_dir = (Quat::from_axis_angle(cam_right, heave_pitch + PITCH_RAD) * cam_dir).normalize();
        let look_at = position + look_dir * 15.0;
        // Horizon tilt: about 1° under sustained lateral G, blended toward the car's up on heavy banking
        let mut up = Quat::from_axis_angle(car_dir_flat, -(1f32.to_radians()) * (2.0 * self.accel.x).atan().sin()) * Vec3::Y;
        if roll_smooth > 1e-4 {
            up = up.lerp(car_up, roll_smooth * 0.35);
        }
        let speed_norm = (self.speed_smooth * 3.6 / 350.0).clamp(0.0, 1.0);
        let fov_target = BASE_FOV_DEG + speed_norm * SPEED_FOV_ADD_DEG + if i.boost { BOOST_FOV_ADD_DEG } else { 0.0 };
        self.fov += (fov_target - self.fov) * blend(10.0 / 60.0, h);
        ChaseOutput { position, look_at, up: up.normalize(), fov_deg: self.fov }
    }
}
