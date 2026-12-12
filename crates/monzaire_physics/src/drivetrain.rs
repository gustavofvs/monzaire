//! The driveline as constraints between spinning bodies, solved by sequential impulses each sub-step: every wheel's
//! brake (a friction that can stop it but never turn it backwards), the clutch between the crank and the axle (a
//! friction of the clutch's capacity), and the limited-slip differential between the two driven wheels (a friction of
//! preload + ramp lock × the torque through it). Compliant halfshafts make the clutch and diff rows soft constraints
//! (Catto, "Soft Constraints", GDC 2011), so the shafts wind up and spring back like the real ones.
//! Translated from LibreCorsa `VehiclePhysics.ts` (`solveDrivetrain`, MIT, commit 70b4bf7fb).

const SOLVER_ITERATIONS: usize = 8;
/// The driven wheels (rear-wheel drive): left, right
pub const DRIVEN: (usize, usize) = (2, 3);

#[derive(Clone, Copy, Debug, Default)]
pub struct DrivelineState {
    pub engine_omega: f64,
    /// Mean twist of the two halfshafts, and half their difference (rad)
    pub shaft_twist_mean: f64,
    pub shaft_twist_half_diff: f64,
    /// Torque the differential could hold this step (N·m) and the torque the clutch passed (N·m, at the crank)
    pub lsd_lock_nm: f64,
    pub clutch_nm: f64,
}

pub struct DrivelineStep {
    pub h: f64,
    /// Crank to axle (gearbox × final drive; negative in reverse, 0 in neutral) and its efficiency
    pub ratio: f64,
    pub efficiency: f64,
    pub engine_inertia: f64,
    /// Crank torque from combustion and the MGU-K (+ drives, − brakes)
    pub crank_torque: f64,
    /// Clutch engagement 0…1 and its full capacity (N·m)
    pub engagement: f64,
    pub clutch_capacity: f64,
    pub wheel_inertia: [f64; 4],
    /// Torque of the road on each wheel (N·m, + spins it forward) and each brake's capacity (N·m)
    pub tyre_torque: [f64; 4],
    pub brake_torque: [f64; 4],
    pub diff_preload: f64,
    /// Lock per N·m of input torque on the power and on the overrun (ramp coefficient × friction faces × cot ramp)
    pub lock_power: f64,
    pub lock_coast: f64,
    pub shaft_stiffness: f64,
    pub shaft_damping: f64,
}

/// One sub-step of the driveline: the new wheel spins and the drive torque each driven wheel received
pub fn solve(st: &mut DrivelineState, s: &DrivelineStep, omega: &mut [f64; 4]) -> [f64; 4] {
    let h = s.h;
    let (dl, dr) = DRIVEN;
    let iw = s.wheel_inertia;
    let ie = s.engine_inertia;
    let mut w = [0.0; 4];
    for i in 0..4 {
        w[i] = omega[i] + s.tyre_torque[i] / iw[i] * h;
    }
    // The gearbox passes `efficiency` of the drive once the clutch carries it; the overrun passes 1:1
    let t = s.crank_torque;
    let t_line = if t > 0.0 { t * (1.0 - (1.0 - s.efficiency) * s.engagement) } else { t };
    let mut we = st.engine_omega + t_line / ie * h;

    let ratio = s.ratio;
    let half = 0.5 * ratio;
    let mut m_c = if ratio != 0.0 { 1.0 / (1.0 / ie + half * half / iw[dl] + half * half / iw[dr]) } else { 0.0 };
    let mut m_d = 1.0 / (1.0 / iw[dl] + 1.0 / iw[dr]);
    let (k, c) = (s.shaft_stiffness, s.shaft_damping);
    let (mut gamma_c, mut bias_c, mut gamma_d, mut bias_d) = (0.0, 0.0, 0.0, 0.0);
    if k > 0.0 {
        if ratio != 0.0 {
            let k_c = 2.0 * k / (ratio * ratio);
            let den = 2.0 * c / (ratio * ratio) + h * k_c;
            gamma_c = 1.0 / (h * den);
            bias_c = k_c * ratio * st.shaft_twist_mean / den;
            m_c = 1.0 / (1.0 / m_c + gamma_c);
        }
        let den = 0.5 * c + h * 0.5 * k;
        gamma_d = 1.0 / (h * den);
        bias_d = 0.5 * k * -2.0 * st.shaft_twist_half_diff / den;
        m_d = 1.0 / (1.0 / m_d + gamma_d);
    }

    let clutch_cap = s.clutch_capacity * s.engagement;
    let mut acc_b = [0.0f64; 4];
    let (mut acc_c, mut acc_d) = (0.0f64, 0.0f64);
    let mut lock = s.diff_preload;
    for _ in 0..SOLVER_ITERATIONS {
        for i in 0..4 {
            let max = s.brake_torque[i] * h;
            let prev = acc_b[i];
            acc_b[i] = (prev - w[i] * iw[i]).clamp(-max, max);
            w[i] += (acc_b[i] - prev) / iw[i];
        }
        if clutch_cap > 0.0 && ratio != 0.0 {
            let cv = we - half * (w[dl] + w[dr]);
            let max = clutch_cap * h;
            let prev = acc_c;
            acc_c = (prev - (cv + bias_c + gamma_c * prev) * m_c).clamp(-max, max);
            let d = acc_c - prev;
            we += d / ie;
            w[dl] -= half * d / iw[dl];
            w[dr] -= half * d / iw[dr];
        }
        let t_in = -acc_c / h * ratio;
        lock = s.diff_preload + t_in.abs() * if t_in >= 0.0 { s.lock_power } else { s.lock_coast };
        let cv = w[dl] - w[dr];
        let max = lock * h;
        let prev = acc_d;
        acc_d = (prev - (cv + bias_d + gamma_d * prev) * m_d).clamp(-max, max);
        let d = acc_d - prev;
        w[dl] += d / iw[dl];
        w[dr] -= d / iw[dr];
    }
    st.lsd_lock_nm = lock;
    st.clutch_nm = -acc_c / h;
    if k > 0.0 {
        // The twists follow the torque the rows delivered, so a slipping clutch or diff holds the shafts at what it passes
        let den = c + h * k;
        let t_mean = if clutch_cap > 0.0 && ratio != 0.0 { -(acc_c / h) * half } else { 0.0 };
        st.shaft_twist_mean += h * (t_mean - k * st.shaft_twist_mean) / den;
        st.shaft_twist_half_diff += h * (acc_d / h - k * st.shaft_twist_half_diff) / den;
    }
    st.engine_omega = we.max(0.0);
    let mut drive = [0.0; 4];
    drive[dl] = -(acc_c / h) * half;
    drive[dr] = drive[dl];
    *omega = w;
    drive
}

#[cfg(test)]
mod tests {
    use super::*;

    fn step(crank: f64, ratio: f64, tyre: [f64; 4], brake: [f64; 4]) -> DrivelineStep {
        DrivelineStep {
            h: 0.0005,
            ratio,
            efficiency: 0.95,
            engine_inertia: 0.06,
            crank_torque: crank,
            engagement: 1.0,
            clutch_capacity: 1600.0,
            wheel_inertia: [1.15, 1.15, 1.45, 1.45],
            tyre_torque: tyre,
            brake_torque: brake,
            diff_preload: 45.0,
            lock_power: 0.2,
            lock_coast: 0.1,
            shaft_stiffness: 13_000.0,
            shaft_damping: 33.0,
        }
    }

    #[test]
    fn a_closed_clutch_ties_the_engine_to_the_wheels() {
        let mut st = DrivelineState { engine_omega: 900.0, ..Default::default() };
        let ratio = 2.9688 * 4.75;
        let mut w = [100.0, 100.0, 60.0, 60.0];
        for _ in 0..4000 {
            solve(&mut st, &step(300.0, ratio, [0.0, 0.0, -1500.0, -1500.0], [0.0; 4]), &mut w);
        }
        let axle = 0.5 * (w[2] + w[3]) * ratio;
        assert!((st.engine_omega - axle).abs() / axle < 0.02, "engine {} axle {}", st.engine_omega, axle);
    }

    #[test]
    fn brakes_stop_a_wheel_without_reversing_it() {
        let mut st = DrivelineState::default();
        let mut w = [5.0, 5.0, 5.0, 5.0];
        for _ in 0..200 {
            solve(&mut st, &step(0.0, 0.0, [0.0; 4], [3000.0; 4]), &mut w);
        }
        assert!(w.iter().all(|x| x.abs() < 1e-9), "{w:?}");
    }

    #[test]
    fn the_lsd_holds_a_spinning_wheel_back() {
        let mut st = DrivelineState { engine_omega: 1000.0, ..Default::default() };
        let ratio = 2.9688 * 4.75;
        let mut w = [60.0, 60.0, 60.0, 60.0];
        // One rear wheel on ice: the open side would run away; the lock passes torque across
        for _ in 0..2000 {
            solve(&mut st, &step(400.0, ratio, [0.0, 0.0, 0.0, -2000.0], [0.0; 4]), &mut w);
        }
        assert!(st.lsd_lock_nm > 45.0, "{}", st.lsd_lock_nm);
    }
}
