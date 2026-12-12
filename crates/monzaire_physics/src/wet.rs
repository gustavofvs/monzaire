//! The wet road: a water film costs every tyre grip by its compound's wet grip; past the depth its tread clears at its
//! speed it aquaplanes; deep water drags at the tyres; the rubber's viscoelastic grip follows its temperature and slip
//! speed (WLF shift); water cools the tread and the carcass and changes how fast it wears.
//! Translated from LibreCorsa `wet-tyres.ts` (MIT, commit 70b4bf7fb).

#[derive(Clone, Copy, Debug)]
pub struct WetTraits {
    /// Grip in the dry against the slick it derives from (already in its grip data)
    pub dry_grip: f64,
    /// Grip kept on a fully wet road (film, no standing water), against its own dry grip
    pub wet_grip: f64,
    /// Water depth the tread clears at 200 km/h (mm)
    pub clear_mm: f64,
    pub tread_depth_mm: f64,
    /// Working window against the slick (°C)
    pub temp_shift_c: f64,
    pub dry_wear_scale: f64,
    pub dry_heat_scale: f64,
    pub wet_wear_scale: f64,
}

pub const SLICK: WetTraits = WetTraits { dry_grip: 1.0, wet_grip: 0.54, clear_mm: 0.42, tread_depth_mm: 0.0, temp_shift_c: 0.0, dry_wear_scale: 1.0, dry_heat_scale: 1.0, wet_wear_scale: 0.5 };
/// The F1 rain pack's working windows: the intermediate peaks at 75 °C, the full wet at 70 °C (the medium slick: 102.5)
pub const INTERMEDIATE: WetTraits = WetTraits { dry_grip: 0.91, wet_grip: 0.89, clear_mm: 1.3, tread_depth_mm: 2.5, temp_shift_c: 75.0 - 102.5, dry_wear_scale: 3.0, dry_heat_scale: 1.35, wet_wear_scale: 1.0 };
pub const FULL_WET: WetTraits = WetTraits { dry_grip: 0.84, wet_grip: 0.93, clear_mm: 3.1, tread_depth_mm: 5.5, temp_shift_c: 70.0 - 102.5, dry_wear_scale: 4.0, dry_heat_scale: 1.5, wet_wear_scale: 0.7 };

pub const DAMP_MM: f64 = 0.08;
pub const WET_MM: f64 = 0.5;
const CLEAR_REF_MS: f64 = 55.6;

fn smoothstep(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How wet the road is, 0…1, from its water depth (mm)
pub fn wetness(water_mm: f64) -> f64 {
    if water_mm > 0.0 { 1.0 - (-water_mm / 0.4).exp() } else { 0.0 }
}

/// Grip left by aquaplaning: the water the tread cannot clear at this speed lifts the patch
pub fn aquaplane(t: &WetTraits, water_mm: f64, speed: f64, wear: f64) -> f64 {
    if water_mm <= 0.0 {
        return 1.0;
    }
    let w = wear.clamp(0.0, 1.0);
    let wear_clear = if t.tread_depth_mm > 0.0 { 1.0 - 0.55 * w } else { 1.0 - 0.2 * w };
    let capacity = (t.clear_mm * wear_clear).max(0.15) * (CLEAR_REF_MS / speed.abs().max(12.0)).powf(0.7);
    1.0 - 0.8 * smoothstep(0.7, 1.8, water_mm / capacity)
}

/// The compound's grip on this water at this speed, against its dry grip
pub fn grip(t: &WetTraits, water_mm: f64, speed: f64, wear: f64) -> f64 {
    if water_mm <= 0.0 {
        return 1.0;
    }
    let film = 1.0 - (1.0 - t.wet_grip) * wetness(water_mm);
    let slick_boundary = if t.tread_depth_mm == 0.0 { 1.0 - 0.14 * smoothstep(DAMP_MM, WET_MM, water_mm) } else { 1.0 };
    film * slick_boundary * aquaplane(t, water_mm, speed, wear)
}

/// A surface's grip in the wet: its wet friction blended in with the wetness (kerbs and grass go slicker than asphalt)
pub fn surface(wet_friction: f64, wetness: f64) -> f64 {
    1.0 + (wet_friction - 1.0) * wetness.clamp(0.0, 1.0)
}

/// Drag of standing water on a rolling tyre (N)
pub fn hydro_drag(water_mm: f64, speed: f64, width: f64, fz: f64) -> f64 {
    if water_mm <= 0.6 || speed <= 1.0 || fz <= 10.0 {
        return 0.0;
    }
    let h = ((water_mm - 0.6) * 0.001).min(0.0045);
    let v = speed.abs().min(95.0);
    (0.5 * 1000.0 * 0.16 * width.max(0.2) * h * v * v).min(0.14 * fz)
}

/// Viscoelastic grip of the rubber in the wet (WLF shift of its temperature against its window, at its slip speed)
pub fn viscoelastic(t: &WetTraits, surface_c: f64, slip_speed: f64, fz: f64, wetness: f64) -> f64 {
    let w = wetness.clamp(0.0, 1.0);
    let vs = slip_speed.max(0.0);
    let load = (fz / 3800.0).clamp(0.0, 2.2);
    let flash = (3.2 * load * vs.min(25.0).sqrt() * (1.0 - 0.62 * w)).min(24.0);
    let d_t = (surface_c + 0.35 * flash - (92.0 + t.temp_shift_c)).clamp(-75.0, 80.0);
    let log_at = -8.86 * d_t / (101.6 + d_t);
    let dev = log_at + vs.max(0.08).log10() + 0.35;
    let raw = (-0.028 * dev * dev).exp();
    (1.0 + (raw * (1.0 + 0.035 * flash / 12.0) - 1.0) * (w * 0.85).min(1.0)).clamp(0.84, 1.05)
}

pub fn wear_scale(t: &WetTraits, wetness: f64) -> f64 {
    let w = wetness.clamp(0.0, 1.0);
    t.dry_wear_scale + (t.wet_wear_scale - t.dry_wear_scale) * w
}

pub fn heat_scale(t: &WetTraits, wetness: f64) -> f64 {
    let w = wetness.clamp(0.0, 1.0);
    t.dry_heat_scale + (1.0 - t.dry_heat_scale) * w
}

/// Extra tread-to-road conductance of a wet road (W/K), and extra carcass cooling by spray (W/K)
pub fn road_cooling(wetness: f64, speed: f64) -> f64 {
    wetness.clamp(0.0, 1.0) * (20.0 + 1.6 * speed.abs())
}

pub fn spray_cooling(wetness: f64, speed: f64) -> f64 {
    smoothstep(0.05, 0.45, wetness.clamp(0.0, 1.0)) * (2.5 + 0.18 * speed.abs())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slicks_aquaplane_where_wets_still_grip() {
        let (water, v) = (2.0, 70.0);
        let slick = grip(&SLICK, water, v, 0.0);
        let wet = FULL_WET.dry_grip * grip(&FULL_WET, water, v, 0.0);
        assert!(slick < 0.25 && wet > 0.7, "slick {slick} wet {wet}");
        // On a damp road the slick still wins over the full wet
        assert!(grip(&SLICK, 0.05, 50.0, 0.0) > FULL_WET.dry_grip * grip(&FULL_WET, 0.05, 50.0, 0.0));
    }
}
