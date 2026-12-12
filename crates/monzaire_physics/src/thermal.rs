//! Tyre and brake heat: a tyre is three bands (inner, middle, outer), each a tread-surface node over a carcass node;
//! its inflation gas follows the carcass (ideal gas); it wears by the energy its tread slides with and flat-spots where
//! it locks. A brake disc is a surface node over a core node, cooled by its duct and by radiation, its pad's friction a
//! function of the disc temperature. Translated from LibreCorsa `VehiclePhysics.ts` (`updateThermal`) and
//! `brake-physics.ts` (MIT, commit 70b4bf7fb).

use crate::config::Compound;
use crate::lut::Lut;
use crate::wet::{self, WetTraits};

const ROAD_CONDUCTANCE: f64 = 30.0;
const BAND_TREAD_CONDUCTANCE: f64 = 2.0;
const BAND_CARCASS_CONDUCTANCE: f64 = 10.0;
const ATMOSPHERIC_PSI: f64 = 14.6959;
const KELVIN: f64 = 273.15;
const STEFAN_BOLTZMANN: f64 = 5.670374419e-8;
pub const FLAT_SPOT_SECTORS: usize = 16;
const WEAR_GRIP_LINEAR: f64 = 0.06;
const WEAR_GRIP_KNEE: f64 = 0.5;
const WEAR_GRIP_QUAD: f64 = 0.5;
/// Share of the tread surface's temperature in the rubber the grip curve reads (the rest: the carcass)
pub const GRIP_TEMP_SURFACE_SHARE: f64 = 0.25;

/// A compound's heat data (the LC26 slick's)
#[derive(Clone, Debug)]
pub struct TyreThermalSpec {
    /// Grip against rubber temperature (°C → share)
    pub grip_curve: Lut,
    pub surface_heat_capacity: f64,
    pub core_heat_capacity: f64,
    pub slip_heat_share: f64,
    pub hysteresis: f64,
    pub surface_to_core: f64,
    pub surface_cooling: [f64; 2],
    pub core_cooling: [f64; 2],
    pub band_spread_camber: f64,
    pub band_spread_lateral: f64,
    pub optimal_psi: f64,
    pub cold_psi: f64,
    pub cold_ref_c: f64,
    pub pressure_grip_sensitivity: f64,
    /// Share of tread worn per joule of sliding energy
    pub wear_per_j: f64,
    /// Temperature window of the grip curve's peak, for graining and blistering
    pub peak_window_c: (f64, f64),
    /// How the compound behaves on water
    pub wet: WetTraits,
    /// Size against the front tyre (scales its road conductance)
    pub size: f64,
}

impl TyreThermalSpec {
    pub fn lc26(compound: Compound, optimal_psi: f64, size: f64) -> Self {
        let curve = compound.grip_curve();
        let peak = curve.iter().map(|p| p.1).fold(0.0, f64::max);
        let top: Vec<f64> = curve.iter().filter(|p| p.1 >= peak - 1e-6).map(|p| p.0).collect();
        Self {
            grip_curve: Lut::new(curve),
            surface_heat_capacity: 1500.0 * size,
            core_heat_capacity: 9500.0 * size,
            slip_heat_share: 0.35,
            hysteresis: 0.0107,
            surface_to_core: 40.0 * size,
            surface_cooling: [5.0 * size, 0.6 * size],
            core_cooling: [8.0 * size, 0.2 * size],
            band_spread_camber: 3.8,
            band_spread_lateral: 0.22,
            optimal_psi,
            // Set out of the blankets so the carcass brings it to its optimum at working temperature
            cold_psi: optimal_psi - 1.5,
            cold_ref_c: 80.0,
            pressure_grip_sensitivity: 1.0,
            wear_per_j: 4.1e-8 * 0.35 * compound.wear_share(),
            peak_window_c: (top[0], top[top.len() - 1]),
            wet: compound.wet_traits(),
            size,
        }
    }
}

/// One tyre's heat, pressure and tread state
#[derive(Clone, Debug)]
pub struct TyreState {
    pub band_surface_c: [f64; 3],
    pub band_core_c: [f64; 3],
    /// Contact pressure share of each band (inner, middle, outer)
    pub band_load: [f64; 3],
    pub surface_c: f64,
    pub core_c: f64,
    pub pressure_psi: f64,
    /// 0 new → 1 worn out
    pub wear: f64,
    pub sector_wear: [f64; FLAT_SPOT_SECTORS],
    pub flat_spot: f64,
    pub grain: f64,
    pub blister: f64,
    /// Grip multiplier of temperature, pressure and tread, for the force model
    pub grip: f64,
}

impl TyreState {
    pub fn blanket(spec: &TyreThermalSpec) -> Self {
        let t = spec.cold_ref_c;
        let mut s = Self {
            band_surface_c: [t; 3],
            band_core_c: [t; 3],
            band_load: [1.0 / 3.0; 3],
            surface_c: t,
            core_c: t,
            pressure_psi: spec.cold_psi,
            wear: 0.0,
            sector_wear: [0.0; FLAT_SPOT_SECTORS],
            flat_spot: 0.0,
            grain: 0.0,
            blister: 0.0,
            grip: 1.0,
        };
        s.refresh_grip(spec);
        s
    }

    /// Grip of temperature (per band, by its load share), pressure, wear and tread condition
    pub fn refresh_grip(&mut self, spec: &TyreThermalSpec) {
        let k = GRIP_TEMP_SURFACE_SHARE;
        let mut thermal = 0.0;
        for b in 0..3 {
            let t = self.band_core_c[b] + k * (self.band_surface_c[b] - self.band_core_c[b]);
            thermal += self.band_load[b] * spec.grip_curve.evaluate(t);
        }
        let dp = (self.pressure_psi - spec.optimal_psi) / spec.optimal_psi;
        let pressure = (1.0 - spec.pressure_grip_sensitivity * dp * dp).max(0.5);
        let w = self.wear.clamp(0.0, 1.0);
        let wear = 1.0 - WEAR_GRIP_LINEAR * w - WEAR_GRIP_QUAD * (w - WEAR_GRIP_KNEE).max(0.0).powi(2);
        let tread = 1.0 / (1.0 + 0.2 * self.blister);
        self.grip = thermal * pressure * wear * tread * (1.0 - 0.05 * self.flat_spot);
    }
}

/// What one wheel did over the step, for its tyre's heat
pub struct TyreWork {
    /// Longitudinal force × slip speed, and lateral force × lateral speed (W)
    pub slip_power: f64,
    pub fz: f64,
    pub rolling_speed: f64,
    pub fy: f64,
    /// Camber toward the car (rad, + = top leaning in)
    pub camber_in: f64,
    pub is_left: bool,
    pub sliding_speed: f64,
    pub rotation: f64,
    pub rim_speed: f64,
    pub combined_slip: f64,
    /// How wet the road is (0…1)
    pub wetness: f64,
}

pub fn step_tyre(s: &mut TyreState, spec: &TyreThermalSpec, work: &TyreWork, ambient_c: f64, track_c: f64, dt: f64) {
    let v = work.rolling_speed.abs();
    // A rain tyre on a dry road squirms and runs hot; water on the road cools every tread
    let heat_scale = wet::heat_scale(&spec.wet, work.wetness);
    let slip_power = work.slip_power * heat_scale;
    let hyst = spec.hysteresis * work.fz * v * heat_scale;
    let road_g = (ROAD_CONDUCTANCE + wet::road_cooling(work.wetness, v)) * spec.size;
    let spray = wet::spray_cooling(work.wetness, v) * spec.size;
    let inward = if work.is_left { -1.0 } else { 1.0 };
    let fy_in = inward * work.fy / work.fz.max(500.0);
    let bias = (-work.camber_in * spec.band_spread_camber + fy_in * spec.band_spread_lateral).clamp(-0.75, 0.75);
    let si = ((1.0 - bias) * 0.33).max(0.08);
    let so = ((1.0 + bias) * 0.33).max(0.08);
    let sum = si + 0.34 + so;
    s.band_load = [si / sum, 0.34 / sum, so / sum];

    // Pressure in the heat: under-inflated works the rubber harder, over-inflated runs on its crown
    for b in 0..3 {
        let share = s.band_load[b] * 3.0;
        let to_core = spec.surface_to_core * (s.band_surface_c[b] - s.band_core_c[b]);
        let surf_cool = (spec.surface_cooling[0] + spec.surface_cooling[1] * v) * (s.band_surface_c[b] - ambient_c);
        let road = if work.fz > 0.0 { road_g * share * (s.band_surface_c[b] - track_c) } else { 0.0 };
        let core_cool = (spec.core_cooling[0] + spec.core_cooling[1] * v + spray) * (s.band_core_c[b] - ambient_c);
        s.band_surface_c[b] += (spec.slip_heat_share * slip_power * share - to_core - surf_cool - road) / spec.surface_heat_capacity * dt;
        s.band_core_c[b] += (hyst * share + to_core - core_cool) / spec.core_heat_capacity * dt;
    }
    let ks = 3.0 * BAND_TREAD_CONDUCTANCE / spec.surface_heat_capacity * dt;
    let kc = 3.0 * BAND_CARCASS_CONDUCTANCE / spec.core_heat_capacity * dt;
    conduct(&mut s.band_surface_c, ks);
    conduct(&mut s.band_core_c, kc);
    s.surface_c = (0..3).map(|b| s.band_load[b] * s.band_surface_c[b]).sum();
    s.core_c = s.band_core_c.iter().sum::<f64>() / 3.0;

    // Wear by the sliding energy, and flat spots where a locked wheel's patch slides on one sector
    let wear = (slip_power * spec.wear_per_j + work.fz * v * 2.5e-10) * dt * wet::wear_scale(&spec.wet, work.wetness);
    s.wear = (s.wear + wear).min(1.0);
    let n = FLAT_SPOT_SECTORS;
    let sec = (((work.rotation / std::f64::consts::TAU) * n as f64).floor() as i64).rem_euclid(n as i64) as usize;
    if v > 4.0 && work.rim_speed.abs() < 0.35 * v {
        let lock = (0.35 * v - work.rim_speed.abs()) / (0.35 * v);
        let local = wear * (1.0 + 11.0 * lock);
        s.sector_wear[sec] = (s.sector_wear[sec] + 0.6 * local).min(1.0);
        s.sector_wear[(sec + n - 1) % n] = (s.sector_wear[(sec + n - 1) % n] + 0.2 * local).min(1.0);
        s.sector_wear[(sec + 1) % n] = (s.sector_wear[(sec + 1) % n] + 0.2 * local).min(1.0);
    } else {
        for x in s.sector_wear.iter_mut() {
            *x = (*x + wear).min(1.0);
        }
    }
    let (lo, hi) = s.sector_wear.iter().fold((1.0f64, 0.0f64), |(a, b), &x| (a.min(x), b.max(x)));
    s.flat_spot = ((hi - lo) * 18.0).clamp(0.0, 1.0);

    // Graining worked below the window, blistering far above it (slow, the brush tyre's rates)
    if v > 2.0 && work.fz > 0.0 {
        let work_rate = v * dt * 1e-3;
        let slip = work.combined_slip.min(2.0).sqrt();
        let (from, to) = spec.peak_window_c;
        if s.core_c < from {
            s.grain += slip * work_rate * 0.125 * (from - s.core_c) * 0.05;
        }
        s.grain = (s.grain - work_rate * 0.125 * 0.02).clamp(0.0, 1.0);
        if s.core_c > to {
            s.blister = (s.blister + slip * work_rate * 0.125 * (s.core_c - to) * 0.002).min(1.0);
        }
    }

    // Gas pressure follows the carcass (ideal gas, from the cold set pressure at its reference temperature)
    let gas = s.core_c.max(ambient_c - 5.0);
    s.pressure_psi = (spec.cold_psi + ATMOSPHERIC_PSI) * (gas + KELVIN) / (spec.cold_ref_c + KELVIN) - ATMOSPHERIC_PSI;
    s.refresh_grip(spec);
}

fn conduct(t: &mut [f64; 3], k: f64) {
    let d01 = k * (t[0] - t[1]);
    let d12 = k * (t[1] - t[2]);
    t[0] -= d01;
    t[1] += d01 - d12;
    t[2] += d12;
}

/// A carbon brake disc: friction-face and core temperatures, pad glazing, and the pad's friction now
#[derive(Clone, Copy, Debug)]
pub struct BrakeDisc {
    pub surface_c: f64,
    pub core_c: f64,
    pub glazing: f64,
    pub mu: f64,
}

fn sigmoid(x: f64) -> f64 {
    if x >= 12.0 {
        1.0
    } else if x <= -12.0 {
        0.0
    } else {
        1.0 / (1.0 + (-x).exp())
    }
}

/// Carbon pad friction against disc temperature: a mild cold-bite loss, fade above ~1000 °C, glazing
pub fn carbon_pad_mu(t: f64, glazing: f64) -> f64 {
    let cold = 0.78 + 0.22 * sigmoid((t - 90.0) / 22.0);
    let hot = 1.0 - 0.40 * sigmoid((t - 1030.0) / 42.0);
    ((cold * hot * 1.004).min(1.0) * (1.0 - 0.15 * glazing.clamp(0.0, 1.0))).max(0.55)
}

impl BrakeDisc {
    pub fn at(t: f64) -> Self {
        Self { surface_c: t, core_c: t, glazing: 0.0, mu: carbon_pad_mu(t, 0.0) }
    }

    /// One step: friction heat in (62 % to the face), duct convection, radiation, face-core conduction
    pub fn step(&mut self, friction_torque: f64, wheel_omega: f64, car_speed: f64, ambient_c: f64, duct: f64, dt: f64) {
        let (c_surf, c_core, g) = (1150.0, 1450.0, 160.0);
        let power = friction_torque.max(0.0) * wheel_omega.abs();
        let v = car_speed.abs();
        let h_surf = (6.0 + 0.55 * v) * duct;
        let h_core = (8.0 + 0.7 * v) * duct;
        let ts = (self.surface_c + KELVIN).max(250.0);
        let ta = (ambient_c + KELVIN).max(250.0);
        let rad = 0.88 * STEFAN_BOLTZMANN * 0.135 * (ts.powi(4) - ta.powi(4));
        let cond = g * (self.surface_c - self.core_c);
        let d_surf = (0.62 * power - cond - h_surf * (self.surface_c - ambient_c) - rad) / c_surf * dt;
        let d_core = (0.38 * power + cond - h_core * (self.core_c - ambient_c)) / c_core * dt;
        self.surface_c = (self.surface_c + d_surf).clamp(ambient_c, 1280.0);
        self.core_c = (self.core_c + d_core).clamp(ambient_c, 1280.0);
        if self.surface_c > 980.0 && power > 15_000.0 {
            self.glazing = (self.glazing + (self.surface_c - 980.0) / 200.0 * 0.025 * dt).min(1.0);
        }
        self.mu = carbon_pad_mu(self.surface_c, self.glazing);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hard_stop_heats_the_disc_and_a_straight_cools_it() {
        let mut d = BrakeDisc::at(380.0);
        // 3 s at 2000 N·m on a wheel spinning 200 rad/s
        for _ in 0..1500 {
            d.step(2000.0, 200.0, 60.0, 27.0, 1.0, 0.002);
        }
        assert!(d.surface_c > 700.0, "{d:?}");
        let hot = d.surface_c;
        for _ in 0..5000 {
            d.step(0.0, 250.0, 80.0, 27.0, 1.0, 0.002);
        }
        assert!(d.surface_c < hot - 200.0, "{d:?}");
    }

    #[test]
    fn sliding_heats_the_tread_and_raises_the_pressure() {
        let spec = TyreThermalSpec::lc26(Compound::Soft, 23.5, 1.0);
        let mut s = TyreState::blanket(&spec);
        let p0 = s.pressure_psi;
        let w = TyreWork { slip_power: 40_000.0, fz: 5000.0, rolling_speed: 50.0, fy: 8000.0, camber_in: 0.045, is_left: true, sliding_speed: 3.0, rotation: 0.0, rim_speed: 50.0, combined_slip: 0.8, wetness: 0.0 };
        for _ in 0..10_000 {
            step_tyre(&mut s, &spec, &w, 27.0, 41.0, 0.002);
        }
        assert!(s.surface_c > 95.0 && s.pressure_psi > p0, "{s:?}");
        assert!(s.wear > 0.0 && s.wear < 0.05, "{}", s.wear);
    }
}
