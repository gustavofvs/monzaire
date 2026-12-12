//! 3D double-wishbone suspension with a tie rod: the two wishbones swing about their chassis hinge axes, the upright is
//! a rigid body between their ball joints, and its turn about the kingpin is whatever keeps the tie rod (from the
//! steering rack, or the fixed toe link at the rear) at its length. Camber, the road-wheel angle (Ackermann and bump
//! steer included), kingpin inclination, caster, scrub, trail and the contact patch's path per unit of travel (roll
//! centre, jacking, anti-dive and anti-squat) all come off the solved pose.
//! Translated from LibreCorsa `suspension-kinematics.ts` (MIT, commit 70b4bf7fb).
//!
//! Frame: per corner, from the static wheel centre, x inboard, y up, z forward (m).

use glam::DVec3;

#[derive(Clone, Debug)]
pub struct Hardpoints {
    pub car_top_front: DVec3,
    pub car_top_rear: DVec3,
    pub car_bottom_front: DVec3,
    pub car_bottom_rear: DVec3,
    pub tyre_top: DVec3,
    pub tyre_bottom: DVec3,
    /// Rack (front) or toe-link (rear) inner joint, and the upright's steering arm joint
    pub car_steer: DVec3,
    pub tyre_steer: DVec3,
    pub tie_rod_length: f64,
    /// Rack travel per radian of commanded road-wheel angle (m/rad), measured on the geometry
    pub rack_per_rad: f64,
    pub static_caster_trail: f64,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct CornerKinematics {
    /// Camber change of the solved upright (rad, negative = top inward)
    pub upright_camber_rad: f64,
    /// Road-wheel angle of the solved upright (rad, + = left): Ackermann and bump steer in it
    pub wheel_steer_rad: f64,
    pub kpi_rad: f64,
    pub caster_rad: f64,
    pub caster_trail_m: f64,
    /// Kingpin's ground point inboard of / ahead of the contact patch (m)
    pub kingpin_scrub_m: f64,
    pub kingpin_trail_m: f64,
    /// Contact patch and wheel centre motion per metre of wheel-centre bump, inboard and forward (m/m)
    pub contact_inboard_per_bump: f64,
    pub contact_forward_per_bump: f64,
    pub hub_inboard_per_bump: f64,
    pub hub_forward_per_bump: f64,
    /// Front-view instant centre (inboard, up) from the wheel centre (m)
    pub fvic: (f64, f64),
}

#[derive(Clone, Copy, Debug, Default)]
pub struct AxleKinematics {
    pub left: CornerKinematics,
    pub right: CornerKinematics,
    /// Roll centre above the ground (m) and its lateral offset from the centreline (m, + = left)
    pub roll_centre_height: f64,
    pub roll_centre_lateral: f64,
    pub anti_pitch: f64,
}

/// Rodrigues: v about unit axis k by angle a, and d/da of it
fn rotate(v: DVec3, k: DVec3, a: f64) -> (DVec3, DVec3) {
    let (s, c) = a.sin_cos();
    let dot = k.dot(v);
    let cr = k.cross(v);
    (v * c + cr * s + k * dot * (1.0 - c), -v * s + cr * c + k * dot * s)
}

fn rotate_cs(v: DVec3, k: DVec3, c: f64, s: f64) -> DVec3 {
    v * c + k.cross(v) * s + k * k.dot(v) * (1.0 - c)
}

fn wrap(a: f64) -> f64 {
    a.sin().atan2(a.cos())
}

fn ground_trail(bot_y: f64, bot_z: f64, ky: f64, kz: f64, cy: f64, cz: f64, radius: f64) -> f64 {
    let s = (cy - radius - bot_y) / ky.max(0.05);
    bot_z + s * kz - cz
}

impl Hardpoints {
    /// From the car data's 6 points (top front, top rear, bottom front, bottom rear, upright top, upright bottom) and
    /// the tie rod's two joints
    pub fn new(p: [[f64; 3]; 6], car_steer: [f64; 3], tyre_steer: [f64; 3], static_caster_trail: f64) -> Self {
        let v = |a: [f64; 3]| DVec3::from_array(a);
        let mut hp = Self {
            car_top_front: v(p[0]),
            car_top_rear: v(p[1]),
            car_bottom_front: v(p[2]),
            car_bottom_rear: v(p[3]),
            tyre_top: v(p[4]),
            tyre_bottom: v(p[5]),
            car_steer: v(car_steer),
            tyre_steer: v(tyre_steer),
            tie_rod_length: v(tyre_steer).distance(v(car_steer)),
            rack_per_rad: 1.0,
            static_caster_trail,
        };
        // Rack ratio: with 1 m per "radian", a 1 mm nudge reads straight off the left wheel's solved angle
        let nudged = hp.solve(0.0, 0.001, true, 0.33).wheel_steer_rad;
        hp.rack_per_rad = if nudged.abs() > 1e-6 { 0.001 / nudged } else { 0.0 };
        hp
    }

    /// One corner at wheel-centre bump `z` (m, + = compression) and commanded road-wheel angle `steer` (rad, + = left)
    pub fn solve(&self, z: f64, steer: f64, is_left: bool, loaded_radius: f64) -> CornerKinematics {
        let z = if z.is_finite() { z.clamp(-0.08, 0.08) } else { 0.0 };
        let radius = loaded_radius.max(0.2);

        // 1. Lower wishbone about its hinge axis: Newton puts the ball joint's rise on z
        let kl = (self.car_bottom_rear - self.car_bottom_front).normalize_or(DVec3::Z);
        let rl0 = self.tyre_bottom - self.car_bottom_front;
        let lift_l = kl.z * rl0.x - kl.x * rl0.z;
        let arm_l = lift_l.abs().max(0.2);
        let mut th_l = lift_l.signum() * (z / arm_l).clamp(-0.45, 0.45).asin();
        for _ in 0..3 {
            let (r, d) = rotate(rl0, kl, th_l);
            if d.y.abs() < 1e-4 {
                break;
            }
            th_l = (th_l - (r.y - rl0.y - z) / d.y).clamp(-0.5, 0.5);
        }
        let (rl, drl) = rotate(rl0, kl, th_l);
        let bot = self.car_bottom_front + rl;

        // 2. Upper wishbone: Newton keeps the upright's length
        let ku_raw = self.car_top_rear - self.car_top_front;
        let ku = ku_raw.normalize_or(DVec3::Z);
        let ru0 = self.tyre_top - self.car_top_front;
        let lift_u = ku.z * ru0.x - ku.x * ru0.z;
        let arm_u = lift_u.abs().max(0.18);
        let up0 = self.tyre_top - self.tyre_bottom;
        let len_sq = up0.length_squared();
        let mut th_u = lift_u.signum() * (z / arm_u).clamp(-0.45, 0.45).asin();
        for _ in 0..4 {
            let (r, d) = rotate(ru0, ku, th_u);
            let t = self.car_top_front + r - bot;
            let deriv = 2.0 * t.dot(d);
            if deriv.abs() < 1e-6 {
                break;
            }
            th_u = (th_u - (t.length_squared() - len_sq) / deriv).clamp(-0.5, 0.5);
        }
        let (ru, dru) = rotate(ru0, ku, th_u);
        let top = self.car_top_front + ru;

        // 3. Kingpin
        let k = top - bot;
        let kpi = k.x.atan2(k.y.max(0.05));
        let caster = (-k.z).atan2(k.y.max(0.05));
        let wc_y = bot.y - self.tyre_bottom.y;
        let wc_z = bot.z - self.tyre_bottom.z;
        let trail = ground_trail(bot.y, bot.z, k.y, k.z, wc_y, wc_z, radius);
        let trail0 = ground_trail(self.tyre_bottom.y, self.tyre_bottom.z, up0.y, up0.z, 0.0, 0.0, radius);
        let caster_trail = (self.static_caster_trail + (trail - trail0).clamp(-0.015, 0.015)).max(0.002);

        // 4. Front-view instant centre from the live wishbone inclinations
        let u_car = 0.5 * (self.car_top_front + self.car_top_rear);
        let l_car = 0.5 * (self.car_bottom_front + self.car_bottom_rear);
        let slope_u = (u_car.y - top.y) / (u_car.x - top.x).max(0.1);
        let slope_l = (l_car.y - bot.y) / (l_car.x - bot.x).max(0.1);
        let mut fvic = (1.6, 0.05);
        if (slope_u - slope_l).abs() > 1e-4 {
            let u = (bot.y - slope_l * bot.x - top.y + slope_u * top.x) / (slope_u - slope_l);
            fvic = (u, top.y + slope_u * (u - top.x));
        }

        // 5. The upright as a rigid body: turn the static kingpin onto the solved one, then about itself until the
        // tie rod is back at its length (closed form, the branch nearest straight ahead)
        let k0 = up0 / len_sq.sqrt();
        let k1 = k.normalize();
        let mut al = k0.cross(k1);
        let al_sin = al.length();
        let al_cos = k0.dot(k1);
        al = if al_sin > 1e-12 { al / al_sin } else { DVec3::X };
        let arm = rotate_cs(self.tyre_steer - self.tyre_bottom, al, al_cos, al_sin);
        let rack = steer * self.rack_per_rad;
        let cs = self.car_steer + DVec3::new(if is_left { -rack } else { rack }, 0.0, 0.0);
        let bc = bot - cs;
        let k_arm = k1.dot(arm);
        let k_bc = k1.dot(bc);
        let p = bc.dot(arm) - k_bc * k_arm;
        let q = bc.dot(k1.cross(arm));
        let rhs = 0.5 * (self.tie_rod_length * self.tie_rod_length - bc.length_squared() - arm.length_squared()) - k_bc * k_arm;
        let pq = p.hypot(q);
        let mut psi = 0.0;
        if pq > 1e-9 {
            let phase = q.atan2(p);
            let spread = (rhs / pq).clamp(-1.0, 1.0).acos();
            let (a, b) = (wrap(phase + spread), wrap(phase - spread));
            psi = if a.abs() < b.abs() { a } else { b };
        }
        let (ps, pc) = psi.sin_cos();
        let arm_s = rotate_cs(arm, k1, pc, ps);
        let s_pt = bot + arm_s;
        let spin = rotate_cs(rotate_cs(DVec3::X, al, al_cos, al_sin), k1, pc, ps);
        let hub = rotate_cs(rotate_cs(-self.tyre_bottom, al, al_cos, al_sin), k1, pc, ps);
        let wpt = bot + hub;
        let upright_camber = spin.y.clamp(-1.0, 1.0).asin();
        let toe_in = (-spin.z).atan2(spin.x);
        let wheel_steer = if is_left { -toe_in } else { toe_in };
        // Contact patch: the lowest point of the wheel disc
        let g = DVec3::new(spin.y * spin.x, spin.y * spin.y - 1.0, spin.y * spin.z);
        let g_len = (1.0 - spin.y * spin.y).max(1e-9).sqrt();
        let cp = wpt + g * (radius / g_len);
        let s_kp = (cp.y - bot.y) / k.y.max(0.05);
        let kingpin_scrub = bot.x + s_kp * k.x - cp.x;
        let kingpin_trail = bot.z + s_kp * k.z - cp.z;

        // 6. Paths per unit of travel: lower joint on its arc, upper keeping the upright's length, the upright's spin
        // from those and the tie rod (rack held) keeping its length
        let dby = if drl.y.abs() > 1e-6 { drl.y } else { 1e-6 };
        let vb = drl / dby;
        let due = k.dot(dru);
        let th_u_rate = if due.abs() > 1e-9 { k.dot(vb) / due } else { 0.0 };
        let dv = dru * th_u_rate - vb;
        let mut om = k.cross(dv) / k.length_squared();
        let rs = s_pt - bot;
        let tc = s_pt - cs;
        let vs = vb + om.cross(rs);
        let turn_den = tc.dot(k1.cross(rs));
        let turn = if turn_den.abs() > 1e-9 { -tc.dot(vs) / turn_den } else { 0.0 };
        om += k1 * turn;
        let vw = vb + om.cross(hub);
        let vc = vw + om.cross(cp - wpt);
        let per_hub = 1.0 / if vw.y.abs() > 0.2 { vw.y } else { 1.0 };

        CornerKinematics {
            upright_camber_rad: upright_camber,
            wheel_steer_rad: wheel_steer,
            kpi_rad: kpi,
            caster_rad: caster,
            caster_trail_m: caster_trail,
            kingpin_scrub_m: kingpin_scrub,
            kingpin_trail_m: kingpin_trail,
            contact_inboard_per_bump: vc.x * per_hub,
            contact_forward_per_bump: vc.z * per_hub,
            hub_inboard_per_bump: vw.x * per_hub,
            hub_forward_per_bump: vw.z * per_hub,
            fvic,
        }
    }

    /// Both corners of an axle, and its live roll centre
    pub fn solve_axle(&self, z_left: f64, z_right: f64, steer: f64, track: f64, r_left: f64, r_right: f64) -> AxleKinematics {
        let left = self.solve(z_left, steer, true, r_left);
        let right = self.solve(z_right, steer, false, r_right);
        let half = 0.5 * track;
        let sl = (left.fvic.1 + r_left) / left.fvic.0.max(0.25);
        let sr = (right.fvic.1 + r_right) / right.fvic.0.max(0.25);
        let den = (sl + sr).max(0.1);
        AxleKinematics {
            left,
            right,
            roll_centre_lateral: (half * (sr - sl) / den).clamp(-0.18, 0.18),
            roll_centre_height: (2.0 * half * sl * sr / den).clamp(-0.02, 0.65 * 0.5 * (r_left + r_right)),
            anti_pitch: 0.5 * (left.contact_forward_per_bump + right.contact_forward_per_bump),
        }
    }
}

/// The LC26's hardpoints (`lc26-data.ts`), with LibreCorsa's default tie-rod joints
pub fn lc26_front() -> Hardpoints {
    Hardpoints::new(
        [
            [0.68522, 0.223332, -0.0138],
            [0.64544, 0.157367, -0.3252],
            [0.6874, 0.021199, 0.0715],
            [0.64544, -0.017681, -0.3252],
            [0.12506, 0.17361, -0.0138],
            [0.0725, -0.025136, 0.0185],
        ],
        [0.666, 0.014, -0.082],
        [0.096, -0.009, -0.074],
        0.012,
    )
}

pub fn lc26_rear() -> Hardpoints {
    Hardpoints::new(
        [
            [0.66332, 0.103062, 0.342009],
            [0.738479, 0.182562, 0.079167],
            [0.69821, 0.025027, 0.052143],
            [0.74228, -0.01693, -0.212241],
            [0.119245, 0.196534, 0.06647],
            [0.09259, 0.0129, 0.052143],
        ],
        [0.718, 0.008, -0.075],
        [0.104, 0.014, -0.072],
        0.012,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn static_pose_is_straight_and_upright() {
        for hp in [lc26_front(), lc26_rear()] {
            let k = hp.solve(0.0, 0.0, true, 0.35);
            assert!(k.upright_camber_rad.abs() < 1e-6 && k.wheel_steer_rad.abs() < 1e-6, "{k:?}");
        }
    }

    #[test]
    fn matches_the_reference_solver() {
        let f = lc26_front();
        let bump = f.solve(0.03, 0.0, true, 0.35);
        let droop = f.solve(-0.03, 0.0, true, 0.35);
        println!("front camber at +30 mm {:.3}°, -30 mm {:.3}°; toe {:.4}°", bump.upright_camber_rad.to_degrees(), droop.upright_camber_rad.to_degrees(), bump.wheel_steer_rad.to_degrees());
        // Reference: LibreCorsa's TypeScript solver on the same hardpoints (the LC26 front gains camber in bump, +4.6°/m)
        assert!((bump.upright_camber_rad.to_degrees() - 0.250435).abs() < 1e-4);
        assert!((droop.upright_camber_rad.to_degrees() + 0.284371).abs() < 1e-4);
        assert!((bump.wheel_steer_rad.to_degrees() - 0.538436).abs() < 1e-4);
        let s = 10f64.to_radians();
        let ax = f.solve_axle(0.0, 0.0, s, 1.55, 0.35, 0.35);
        let (l, r) = (ax.left.wheel_steer_rad, ax.right.wheel_steer_rad);
        println!("10° left: inner {:.2}°, outer {:.2}°; roll centre {:.3} m; KPI {:.1}° caster {:.1}°", l.to_degrees(), r.to_degrees(), ax.roll_centre_height, ax.left.kpi_rad.to_degrees(), ax.left.caster_rad.to_degrees());
        assert!((l.to_degrees() - 10.218574).abs() < 1e-3 && (r.to_degrees() - 9.929750).abs() < 1e-3, "{l} {r}");
        assert!((ax.roll_centre_height - 0.053081).abs() < 1e-5);
        assert!(l > 0.0 && r > 0.0);
    }
}
