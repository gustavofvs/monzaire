//! The tyre: Pacejka-style pure-slip curve, load sensitivity and combined slip by the normalised slip vector.
//! Translated from LibreCorsa's `VehiclePhysics.ts` (MIT, commit 70b4bf7fb).

use crate::lut::Lut;
use std::f64::consts::PI;

/// Load (as a share of Fz0) below which the load laws are held, so they stay finite as a wheel unloads
const MIN_LOAD_RATIO: f64 = 0.05;

/// One axle's tyre, as its data states it
#[derive(Clone, Debug)]
pub struct TyreSpec {
    pub name: &'static str,
    /// Section width (m) and unloaded radius (m)
    pub width: f64,
    pub radius: f64,
    /// Reference load (N)
    pub fz0: f64,
    /// Peak μ at Fz0, lateral and longitudinal, and their load-sensitivity exponents
    pub dy_ref: f64,
    pub dx_ref: f64,
    pub ls_exp_y: f64,
    pub ls_exp_x: f64,
    /// Slip angle (deg) and slip ratio at the peak, at Fz0
    pub friction_limit_angle_deg: f64,
    pub peak_slip_ratio: f64,
    /// Share of the peak force left far past it, and how fast it falls there
    pub falloff_level: f64,
    pub falloff_slope: f64,
    /// Pacejka pKy2: the load at which the cornering stiffness saturates, in Fz0
    pub p_ky2: f64,
    /// Radial rate (N/m) and damping (N·s/m)
    pub vertical_rate: f64,
    pub vertical_damping: f64,
    /// Relaxation length (m)
    pub relaxation_length: f64,
    /// Wheel + tyre spin inertia (kg·m²)
    pub angular_inertia: f64,
    pub rolling_resistance: f64,
    /// Extra longitudinal grip while braking (share)
    pub brake_dx_mod: f64,
    /// Brush tyre: grip lost per m/s of sliding speed
    pub speed_sensitivity: f64,
    /// Camber thrust (slip-angle shift per rad of lean) and the camber grip curve (1 + d0·γ + d1·γ²)
    pub camber_gain: f64,
    pub dcamber0: f64,
    pub dcamber1: f64,
    /// Hot inflation pressure at which the tyre works best (psi)
    pub optimal_psi: f64,
}

/// Fit C so the curve sin(C·atan(B·s)), B = tan(π/2C), falls to `falloff` at s = 3
pub fn fit_magic_formula(falloff: f64) -> (f64, f64) {
    let at3 = |c: f64| (c * (3.0 * (PI / (2.0 * c)).tan()).atan()).sin();
    let (mut lo, mut hi) = (1.0001, 1.99);
    for _ in 0..60 {
        let mid = 0.5 * (lo + hi);
        if at3(mid) > falloff { lo = mid } else { hi = mid }
    }
    let c = 0.5 * (lo + hi);
    ((PI / (2.0 * c)).tan(), c)
}

/// LC26 load table: D_REF · (Fz / Fz0)^(lsExp − 1), with a little saturation at the highest loads (`lc26-data.ts`)
pub fn load_curve(d_ref: f64, fz0: f64, ls_exp: f64) -> Lut {
    const LOADS: [f64; 16] =
        [0.0, 500.0, 1000.0, 1500.0, 2000.0, 2500.0, 3000.0, 3500.0, 4000.0, 4500.0, 5000.0, 6000.0, 7000.0, 8000.0, 9000.0, 10500.0];
    let pts: Vec<(f64, f64)> = LOADS
        .iter()
        .map(|&fz| {
            let ratio = (fz / fz0).max(0.18);
            let base = d_ref * ratio.powf(ls_exp - 1.0);
            let sat = if fz > 6500.0 { 1.0 - 0.01 * ((fz - 6500.0) / 3500.0).powf(1.3) } else { 1.0 };
            (fz, (base * sat * 1e4).round() / 1e4)
        })
        .collect();
    Lut::new(&pts)
}

/// The runtime for one axle's tyre
#[derive(Clone, Debug)]
pub struct TyreRuntime {
    pub spec: TyreSpec,
    pub b: f64,
    pub c: f64,
    pub tan_peak_angle: f64,
    pub peak_force_y0: f64,
    pub dy_curve: Lut,
    pub dx_curve: Lut,
}

impl TyreRuntime {
    pub fn new(spec: TyreSpec) -> Self {
        let (b, c) = fit_magic_formula(spec.falloff_level);
        let dy_curve = load_curve(spec.dy_ref, spec.fz0, spec.ls_exp_y);
        let dx_curve = load_curve(spec.dx_ref, spec.fz0, spec.ls_exp_x);
        let peak_force_y0 = dy_curve.evaluate(spec.fz0) * spec.fz0;
        Self { tan_peak_angle: spec.friction_limit_angle_deg.to_radians().tan(), b, c, peak_force_y0, dy_curve, dx_curve, spec }
    }

    /// Peak friction coefficient at vertical load `fz`, lateral (`y = true`) or longitudinal
    pub fn peak_mu(&self, fz: f64, lateral: bool) -> f64 {
        if lateral { self.dy_curve.evaluate(fz) } else { self.dx_curve.evaluate(fz) }
    }

    /// Cornering stiffness at load `fz` over the one at Fz0 (Pacejka MF: x·(pKy2² + 1) / (pKy2² + x²))
    pub fn cornering_stiffness_load_factor(&self, fz: f64) -> f64 {
        let x = (fz / self.spec.fz0).max(MIN_LOAD_RATIO);
        let p2 = self.spec.p_ky2 * self.spec.p_ky2;
        (x * (p2 + 1.0)) / (p2 + x * x)
    }

    /// tan(peak slip angle) at load `fz`
    pub fn peak_slip_tan(&self, fz: f64) -> f64 {
        let fzl = fz.max(MIN_LOAD_RATIO * self.spec.fz0);
        (self.tan_peak_angle * self.peak_mu(fzl, true) * fzl) / (self.peak_force_y0 * self.cornering_stiffness_load_factor(fzl))
    }

    /// Pure-slip force shape at normalised slip s ≥ 0 (1 at the peak, s = 1)
    pub fn slip_curve(&self, s: f64) -> f64 {
        if s > 1.0 {
            let d = s - 1.0;
            return self.spec.falloff_level + (1.0 - self.spec.falloff_level) * (-self.spec.falloff_slope * d * d).exp();
        }
        (self.c * (self.b * s).atan()).sin()
    }

    fn slip_curve_over_s(&self, s: f64) -> f64 {
        if s > 1e-6 { self.slip_curve(s) / s } else { self.b * self.c }
    }

    /// Combined slip: normalised slips (sx, sy) → force fractions (fx, fy) of μ·Fz along the slip direction, so
    /// fx² + fy² = F(s)² ≤ 1 (the friction ellipse)
    pub fn combined_slip_forces(&self, sx: f64, sy: f64) -> (f64, f64) {
        let f_over_s = self.slip_curve_over_s(sx.hypot(sy));
        (sx * f_over_s, sy * f_over_s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Lc26;

    #[test]
    fn magic_formula_peaks_at_one_and_falls_to_falloff() {
        let (b, c) = fit_magic_formula(0.81);
        let f = |s: f64| (c * (b * s).atan()).sin();
        assert!((f(1.0) - 1.0).abs() < 1e-9, "peak at s = 1");
        assert!((f(3.0) - 0.81).abs() < 1e-6);
    }

    #[test]
    fn combined_slip_stays_on_the_friction_ellipse() {
        let t = TyreRuntime::new(Lc26::soft().front);
        for &(sx, sy) in &[(0.3, 0.2), (1.0, 1.0), (3.0, -0.5), (-2.0, 2.0)] {
            let (fx, fy) = t.combined_slip_forces(sx, sy);
            assert!(fx.hypot(fy) <= 1.0 + 1e-9);
        }
    }

    #[test]
    fn peak_slip_angle_matches_the_data_at_fz0() {
        let t = TyreRuntime::new(Lc26::soft().front);
        let deg = t.peak_slip_tan(t.spec.fz0).atan().to_degrees();
        assert!((deg - t.spec.friction_limit_angle_deg).abs() < 1e-6, "{deg}");
    }
}
