//! The brush tyre (Fiala; Pacejka ch. 3), the LC26's tyre: F(s) = 1 − (1 − s)³ up to the peak slip, then decaying to its
//! sliding level. Theoretical slips σx = κ/(1+κ), σy = tan α/(1+κ), combined as (|σx|^p + |σy|^p)^(1/p).
//! Translated from LibreCorsa `brush-tyre.ts` (MIT, commit 70b4bf7fb).

/// Share of a grip change that the peak slip follows: a tyre with less grip also peaks earlier
const PEAK_SLIP_GRIP_SHARE: f64 = 0.75;
const MIN_PEAK_SLIP_SHARE: f64 = 0.25;
const RELAXATION_SMALL_SLIP_FACTOR: f64 = 2.0;
const RELAXATION_LOAD_GAIN: f64 = 0.3;
const RELAXATION_LOAD_REF_N: f64 = 2000.0;
const MIN_ROLLING_SHARE: f64 = 1e-3;

#[derive(Clone, Debug)]
pub struct BrushTyre {
    pub tan_peak0: f64,
    pub tan_peak_per_ref_load: f64,
    pub peak_load_ref_n: f64,
    pub peak_pressure_gain: f64,
    /// Lateral over longitudinal peak slip
    pub long_stiffness_mult: f64,
    pub exponent: f64,
    pub fullness: f64,
    pub falloff_level: f64,
    pub falloff_speed: f64,
    pub speed_sensitivity: f64,
    pub relaxation_length: f64,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct BrushForces {
    pub fx: f64,
    pub fy: f64,
    /// Combined slip over the lateral peak slip
    pub slip_norm: f64,
}

impl BrushTyre {
    pub fn new(tan_peak_angle: f64, fz0: f64, peak_slip_ratio: f64, falloff_level: f64, falloff_speed: f64, speed_sensitivity: f64, relaxation_length: f64) -> Self {
        Self {
            tan_peak0: tan_peak_angle,
            tan_peak_per_ref_load: 0.0,
            peak_load_ref_n: fz0,
            peak_pressure_gain: 0.0,
            long_stiffness_mult: tan_peak_angle / peak_slip_ratio.max(1e-3),
            exponent: 2.0,
            fullness: 0.0,
            falloff_level,
            falloff_speed: falloff_speed.max(0.0),
            speed_sensitivity,
            relaxation_length,
        }
    }

    /// tan(peak slip angle) at load `fz`, grip state `grip` (1 = full) and pressure over the optimum
    pub fn peak_slip_tan(&self, fz: f64, grip: f64, pressure_ratio: f64) -> f64 {
        let loaded = self.tan_peak0 + ((fz - self.peak_load_ref_n) / self.peak_load_ref_n) * self.tan_peak_per_ref_load;
        let peak = loaded * (1.0 + PEAK_SLIP_GRIP_SHARE * (grip - 1.0)) / (1.0 + self.peak_pressure_gain * (pressure_ratio - 1.0));
        peak.max(MIN_PEAK_SLIP_SHARE * self.tan_peak0)
    }

    /// Force share (1 at the peak) at `slip` for a peak slip `peak`
    pub fn curve(&self, slip: f64, peak: f64) -> f64 {
        if slip <= peak {
            let s = slip / peak;
            let free = 1.0 - s;
            return 1.0 - free * free * free + self.fullness * 3.0 * s * free * free;
        }
        if self.falloff_speed <= 0.0 {
            return 1.0;
        }
        self.falloff_level + (1.0 - self.falloff_level) / (1.0 + self.falloff_speed * (slip - peak))
    }

    /// Slip stiffness at the origin, force share per unit of slip
    pub fn slip_stiffness(&self, peak: f64) -> f64 {
        3.0 * (1.0 + self.fullness) / peak
    }

    /// Combined-slip forces from slip ratio `kappa` and tan(slip angle) `tan_alpha`, at lateral peak slip `peak`
    pub fn forces(&self, kappa: f64, tan_alpha: f64, peak: f64) -> BrushForces {
        let rolling = (1.0 + kappa).max(MIN_ROLLING_SHARE);
        let sx = kappa / rolling;
        let sy = tan_alpha / rolling;
        let slip = if self.exponent == 2.0 {
            sx.hypot(sy)
        } else {
            (sx.abs().powf(self.exponent) + sy.abs().powf(self.exponent)).powf(1.0 / self.exponent)
        };
        if slip < 1e-9 {
            return BrushForces { fx: 0.0, fy: 0.0, slip_norm: 0.0 };
        }
        BrushForces {
            fx: self.curve(slip, peak / self.long_stiffness_mult) * sx / slip,
            fy: self.curve(slip, peak) * sy / slip,
            slip_norm: slip / peak,
        }
    }

    /// The tyre's lag (m): twice the relaxation length at small slip, longer under load, down to it as the patch slides
    pub fn relaxation_length(&self, fz: f64, slip_norm: f64) -> f64 {
        let small = RELAXATION_SMALL_SLIP_FACTOR * self.relaxation_length * (1.0 + RELAXATION_LOAD_GAIN * (fz / RELAXATION_LOAD_REF_N - 1.0));
        let k = slip_norm.clamp(0.0, 1.0);
        (small + (self.relaxation_length - small) * k).max(0.25 * self.relaxation_length)
    }

    /// Grip multiplier for a sliding speed (m/s)
    pub fn speed_grip(&self, slide_ms: f64) -> f64 {
        1.0 / (1.0 + self.speed_sensitivity * slide_ms)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t() -> BrushTyre {
        BrushTyre::new(6.71311f64.to_radians().tan(), 3930.0, 0.10051, 0.81, 2.0, 0.002, 0.12)
    }

    #[test]
    fn peaks_at_one_and_falls_to_the_sliding_level() {
        let b = t();
        assert!((b.curve(0.1, 0.1) - 1.0).abs() < 1e-12);
        assert!(b.curve(0.05, 0.1) < 1.0);
        assert!((b.curve(1e6, 0.1) - 0.81).abs() < 1e-3);
    }

    #[test]
    fn combined_forces_stay_within_the_circle() {
        let b = t();
        let peak = b.tan_peak0;
        for &(k, a) in &[(0.05, 0.05), (0.3, 0.1), (-0.5, 0.3), (0.0, 0.5)] {
            let f = b.forces(k, a, peak);
            assert!(f.fx.hypot(f.fy) <= 1.0 + 1e-9, "{k} {a}: {f:?}");
        }
    }
}
