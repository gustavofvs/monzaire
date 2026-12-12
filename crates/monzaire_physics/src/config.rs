//! Car data. The LC26 is LibreCorsa's open-wheel prototype (MIT, `lc26-data.ts` / `Lc26Config.ts`, commit 70b4bf7fb);
//! its aero is the balanced package's lumped coefficients, evaluated from that code's `estimateAeroCoefficients`.

use crate::kinematics::{self, Hardpoints};
use crate::lut::Lut;
use crate::tyre::TyreSpec;
use crate::wet::{self, WetTraits};

/// Tyre compounds: three slicks and the two rain tyres
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Compound {
    Soft,
    Medium,
    Hard,
    Intermediate,
    Wet,
}

impl Compound {
    pub const ALL: [Compound; 5] = [Compound::Soft, Compound::Medium, Compound::Hard, Compound::Intermediate, Compound::Wet];

    pub fn letter(self) -> &'static str {
        match self {
            Compound::Soft => "S",
            Compound::Medium => "M",
            Compound::Hard => "H",
            Compound::Intermediate => "I",
            Compound::Wet => "W",
        }
    }

    pub fn wet_traits(self) -> WetTraits {
        match self {
            Compound::Intermediate => wet::INTERMEDIATE,
            Compound::Wet => wet::FULL_WET,
            _ => wet::SLICK,
        }
    }

    /// Grip against rubber temperature (°C → share), `lc26-data.ts` and the F1 rain pack
    pub fn grip_curve(self) -> &'static [(f64, f64)] {
        match self {
            Compound::Soft => &[(0.0, 0.75), (20.0, 0.8), (40.0, 0.85), (60.0, 0.9), (90.0, 0.995), (95.0, 1.0), (110.0, 1.0), (115.0, 0.995), (140.0, 0.96), (180.0, 0.94), (240.0, 0.88), (300.0, 0.6)],
            Compound::Medium => &[(0.0, 0.75), (20.0, 0.8), (40.0, 0.85), (60.0, 0.93), (95.0, 0.99), (100.0, 1.0), (125.0, 1.0), (140.0, 0.98), (180.0, 0.95), (240.0, 0.88), (300.0, 0.7)],
            Compound::Hard => &[(0.0, 0.75), (20.0, 0.8), (40.0, 0.85), (60.0, 0.95), (100.0, 0.99), (105.0, 1.0), (140.0, 1.0), (150.0, 0.99), (180.0, 0.97), (240.0, 0.9), (300.0, 0.75)],
            Compound::Intermediate => &[(0.0, 0.9423), (20.0, 0.9645), (40.0, 0.9854), (60.0, 0.9983), (70.0, 0.9996), (75.0, 1.0), (80.0, 0.9996), (90.0, 0.985), (100.0, 0.97), (110.0, 0.95), (120.0, 0.92)],
            Compound::Wet => &[(0.0, 0.9423), (20.0, 0.9645), (40.0, 0.9854), (50.0, 0.9932), (60.0, 0.9983), (65.0, 0.9996), (70.0, 1.0), (75.0, 0.9996), (80.0, 0.9983), (90.0, 0.9932), (100.0, 0.9854), (120.0, 0.9645)],
        }
    }

    /// Tread worn per joule of sliding, against the soft's
    pub fn wear_share(self) -> f64 {
        match self {
            Compound::Soft => 1.0,
            Compound::Hard => 0.45,
            _ => 0.65,
        }
    }

    /// The compound to fit on this much water (mm)
    pub fn recommended(water_mm: f64, dry: Compound) -> Compound {
        if water_mm > 1.1 {
            Compound::Wet
        } else if water_mm > 0.14 {
            Compound::Intermediate
        } else {
            dry
        }
    }
}

#[derive(Clone, Debug)]
pub struct Damper {
    pub bump_slow: f64,
    pub bump_fast: f64,
    pub rebound_slow: f64,
    pub rebound_fast: f64,
    /// Knee speeds (m/s) between the slow and fast rates
    pub bump_knee: f64,
    pub rebound_knee: f64,
}

impl Damper {
    /// Two-stage damper (v + = bump)
    pub fn force(&self, v: f64) -> f64 {
        if v >= 0.0 {
            self.bump_slow * v.min(self.bump_knee) + self.bump_fast * (v - self.bump_knee).max(0.0)
        } else {
            -(self.rebound_slow * (-v).min(self.rebound_knee) + self.rebound_fast * (-v - self.rebound_knee).max(0.0))
        }
    }
}

#[derive(Clone, Debug)]
pub struct Axle {
    /// Wheel rate (N/m) and its progression (N/m per m)
    pub spring_rate: f64,
    pub progressive_rate: f64,
    pub bump_stop_travel: f64,
    pub bump_stop_rate: f64,
    pub droop_travel: f64,
    pub damper: Damper,
    /// Heave packer: gap (m) and rate (N/m); heave damping (N·s/m)
    pub heave_packer_gap: f64,
    pub heave_packer_rate: f64,
    pub heave_damping: f64,
    pub arb_rate: f64,
    pub unsprung_mass: f64,
    pub static_camber_deg: f64,
    pub static_toe_deg: f64,
    pub track: f64,
    /// Double-wishbone and tie-rod geometry
    pub kinematics: Hardpoints,
    /// Height of the CG above the wheel centre (m; negative: below), AC's BASEY
    pub base_y: f64,
}

#[derive(Clone, Debug)]
pub struct Aero {
    /// Downforce per (m/s)² against the ride-height change from rest (m): N/(m/s)²
    pub downforce_vs_heave: Lut,
    /// Drag per (m/s)²
    pub drag_coef: f64,
    pub front_share: f64,
    /// The straight-line (low-drag) mode's downforce and drag, as shares of the cornering mode's
    pub straight_downforce_scale: f64,
    pub straight_drag_scale: f64,
    pub straight_front_share: f64,
    /// Height of the drag's line of action above the CG (m)
    pub drag_centre_y: f64,
}

#[derive(Clone, Debug)]
pub struct Engine {
    /// Naturally-aspirated torque (rpm → Nm), multiplied by (1 + boost)
    pub torque_curve: Lut,
    /// Turbo boost target (rpm → bar over ambient)
    pub boost_curve: Lut,
    pub turbo_spool_tau_s: f64,
    pub turbo_decay_tau_s: f64,
    /// Overrun torque (rpm → Nm, negative)
    pub coast_curve: Lut,
    pub inertia: f64,
    pub idle_rpm: f64,
    pub limiter_rpm: f64,
    pub limiter_cut_s: f64,
}

#[derive(Clone, Debug)]
pub struct Ers {
    /// MGU-K torque at the crank (rpm → Nm)
    pub kinetic_torque: Lut,
    pub max_power_w: f64,
    pub battery_j: f64,
    pub harvest_efficiency: f64,
    /// Full deploy up to this speed (km/h), none from `taper_to_kmh`
    pub taper_from_kmh: f64,
    pub taper_to_kmh: f64,
}

#[derive(Clone, Debug)]
pub struct Drivetrain {
    pub gear_ratios: Vec<f64>,
    pub reverse_ratio: f64,
    pub final_drive: f64,
    pub efficiency: f64,
    pub upshift_time_s: f64,
    pub downshift_time_s: f64,
    pub auto_upshift_rpm: f64,
    pub auto_downshift_rpm: f64,
    pub clutch_max_torque_nm: f64,
    /// Auto-clutch bite window (rpm): starts to carry torque, fully closed
    pub clutch_bite_rpm: f64,
    pub clutch_lock_rpm: f64,
    /// In first gear the pedal moves the bite window up to end here, so the engine launches where it has torque
    pub launch_rpm: f64,
    /// Share of the crank torque left while an up-shift's spark cut lasts
    pub shift_torque_fraction: f64,
    /// Compliant halfshafts: torsional stiffness (N·m/rad) and damping (N·m·s/rad)
    pub halfshaft_stiffness: f64,
    pub halfshaft_damping: f64,
    pub diff_preload_nm: f64,
    pub diff_power_lock: f64,
    pub diff_coast_lock: f64,
}

#[derive(Clone, Debug)]
pub struct Brakes {
    /// Torque per wheel at full pedal (Nm) before the bias; front wheels get `max_torque_nm · front_bias`
    pub max_torque_nm: f64,
    pub front_bias: f64,
    /// Brake-by-wire migration: the front share moves this far forward by full pedal
    pub migration: f64,
    /// Disc temperature out of the garage (°C) and the duct openings (1 = baseline)
    pub disc_start_c: f64,
    pub duct_front: f64,
    pub duct_rear: f64,
}

#[derive(Clone, Debug)]
pub struct CarConfig {
    pub name: &'static str,
    pub mass_kg: f64,
    pub fuel_kg: f64,
    pub wheelbase: f64,
    pub front_weight_fraction: f64,
    /// Equivalent uniform box W×H×L (m) for the principal moments of inertia
    pub inertia_box: [f64; 3],
    pub max_road_wheel_deg: f64,
    pub front: Axle,
    pub rear: Axle,
    pub compound: Compound,
    /// The car's tyres in each compound
    pub tyres_for: fn(Compound) -> TyrePair,
    pub front_tyre: TyreSpec,
    pub rear_tyre: TyreSpec,
    pub aero: Aero,
    pub engine: Engine,
    pub ers: Ers,
    pub drivetrain: Drivetrain,
    pub brakes: Brakes,
}

/// The LC26 prototype
pub struct Lc26;

pub struct TyrePair {
    pub front: TyreSpec,
    pub rear: TyreSpec,
}

impl Lc26 {
    /// The LC26's tyres in `c`: medium and hard from their data, the rain tyres from the medium (`deriveLc26RainTyre`)
    pub fn tyres(c: Compound) -> TyrePair {
        let soft = Self::soft();
        let slick = |t: &TyreSpec, dy: f64, dx: f64, falloff: f64, rate: f64, damp: f64| TyreSpec {
            dy_ref: dy,
            dx_ref: dx,
            falloff_level: falloff,
            vertical_rate: rate,
            vertical_damping: damp,
            camber_gain: t.camber_gain * dy / t.dy_ref,
            ..t.clone()
        };
        let medium = || TyrePair {
            front: slick(&soft.front, 1.8115, 1.91707, 0.8, 345507.0, 1421.76),
            rear: slick(&soft.rear, 1.88516, 1.99395, 0.8, 364491.0, 1499.88),
        };
        let rain = |t: &TyreSpec, wet: bool| {
            let k = if wet { wet::FULL_WET.dry_grip } else { wet::INTERMEDIATE.dry_grip };
            let soften = if wet { 1.12 } else { 1.06 };
            TyreSpec {
                name: if wet { "Full Wet (W)" } else { "Intermediate (I)" },
                dy_ref: t.dy_ref * k,
                dx_ref: t.dx_ref * k,
                friction_limit_angle_deg: t.friction_limit_angle_deg * soften,
                peak_slip_ratio: t.peak_slip_ratio * soften,
                relaxation_length: t.relaxation_length * if wet { 1.10 } else { 1.05 },
                falloff_level: (t.falloff_level + if wet { 0.06 } else { 0.04 }).min(0.92),
                ..t.clone()
            }
        };
        match c {
            Compound::Soft => soft,
            Compound::Medium => {
                let m = medium();
                TyrePair { front: TyreSpec { name: "Slick Medium (M)", ..m.front }, rear: TyreSpec { name: "Slick Medium (M)", ..m.rear } }
            }
            Compound::Hard => TyrePair {
                front: TyreSpec { name: "Slick Hard (H)", ..slick(&soft.front, 1.76732, 1.87087, 0.79, 345507.0, 1421.76) },
                rear: TyreSpec { name: "Slick Hard (H)", ..slick(&soft.rear, 1.83918, 1.9459, 0.79, 364491.0, 1499.88) },
            },
            Compound::Intermediate | Compound::Wet => {
                let m = medium();
                let w = c == Compound::Wet;
                TyrePair { front: rain(&m.front, w), rear: rain(&m.rear, w) }
            }
        }
    }

    pub fn soft() -> TyrePair {
        TyrePair {
            front: TyreSpec {
                name: "Slick Soft (S)",
                width: 0.305,
                radius: 0.35975,
                fz0: 3930.0,
                dy_ref: 1.85569,
                dx_ref: 1.96326,
                ls_exp_y: 0.894284,
                ls_exp_x: 0.929284,
                friction_limit_angle_deg: 6.71311,
                peak_slip_ratio: 0.10051,
                falloff_level: 0.81,
                falloff_slope: 2.0,
                p_ky2: 4.2,
                vertical_rate: 332218.0,
                vertical_damping: 1367.08,
                relaxation_length: 0.12,
                angular_inertia: 1.15,
                rolling_resistance: 0.011,
                brake_dx_mod: 0.05,
                speed_sensitivity: 0.002,
                camber_gain: 0.136,
                dcamber0: 1.2,
                dcamber1: -11.0,
                optimal_psi: 23.5,
            },
            rear: TyreSpec {
                name: "Slick Soft (S)",
                width: 0.405,
                radius: 0.3582,
                fz0: 4080.0,
                dy_ref: 1.93114,
                dx_ref: 2.04199,
                ls_exp_y: 0.9125,
                ls_exp_x: 0.9445,
                friction_limit_angle_deg: 6.53704,
                peak_slip_ratio: 0.10051,
                falloff_level: 0.81,
                falloff_slope: 2.0,
                p_ky2: 4.2,
                vertical_rate: 364491.0,
                vertical_damping: 1499.88,
                relaxation_length: 0.14,
                angular_inertia: 1.45,
                rolling_resistance: 0.011,
                brake_dx_mod: 0.05,
                speed_sensitivity: 0.002,
                camber_gain: 0.159,
                dcamber0: 1.32,
                dcamber1: -11.0,
                optimal_psi: 21.5,
            },
        }
    }

    pub fn config() -> CarConfig {
        let tyres = Self::soft();
        CarConfig {
            name: "LC26",
            mass_kg: 768.0,
            fuel_kg: 40.0,
            wheelbase: 3.4,
            front_weight_fraction: 0.454,
            inertia_box: [0.9, 0.62, 3.6],
            max_road_wheel_deg: 270.0 / 14.0,
            front: Axle {
                spring_rate: 200000.0,
                progressive_rate: 25000.0,
                bump_stop_travel: 0.03831,
                bump_stop_rate: 250000.0,
                droop_travel: 0.01031,
                damper: Damper { bump_slow: 1100.0, bump_fast: 1460.0, rebound_slow: 3500.0, rebound_fast: 3850.0, bump_knee: 0.05, rebound_knee: 0.12 },
                heave_packer_gap: 0.035,
                heave_packer_rate: 600000.0,
                heave_damping: 7000.0,
                arb_rate: 64000.0,
                unsprung_mass: 13.0,
                static_camber_deg: -2.6,
                static_toe_deg: 0.1,
                kinematics: kinematics::lc26_front(),
                track: 1.55,
                base_y: -0.072,
            },
            rear: Axle {
                spring_rate: 185000.0,
                progressive_rate: 20000.0,
                bump_stop_travel: 0.0466301,
                bump_stop_rate: 250000.0,
                droop_travel: 0.02063,
                damper: Damper { bump_slow: 1460.0, bump_fast: 2060.0, rebound_slow: 4990.0, rebound_fast: 5560.0, bump_knee: 0.05, rebound_knee: 0.12 },
                heave_packer_gap: 0.016,
                heave_packer_rate: 600000.0,
                heave_damping: 8000.0,
                arb_rate: 20000.0,
                unsprung_mass: 15.0,
                static_camber_deg: -1.0,
                static_toe_deg: 0.2,
                kinematics: kinematics::lc26_rear(),
                track: 1.476,
                base_y: -0.074,
            },
            compound: Compound::Soft,
            tyres_for: Lc26::tyres,
            front_tyre: tyres.front,
            rear_tyre: tyres.rear,
            aero: Aero {
                // Balanced package at ρ = 1.2, over flat ground (LibreCorsa estimateAeroCoefficients)
                downforce_vs_heave: Lut::new(&[(-0.02, 3.188), (-0.01, 3.129), (0.0, 2.695), (0.01, 2.576), (0.02, 2.466)]),
                drag_coef: 0.998,
                front_share: 0.473,
                straight_downforce_scale: 2.297 / 2.695,
                straight_drag_scale: 0.682 / 0.998,
                straight_front_share: 0.489,
                drag_centre_y: 0.12,
            },
            engine: Engine {
                torque_curve: Lut::new(&[
                    (0.0, 105.6), (2000.0, 105.6), (2743.31, 107.36), (3250.74, 109.12), (3742.32, 110.88), (4107.04, 110.88),
                    (4500.0, 115.28), (4884.04, 120.56), (5296.33, 128.48), (5740.34, 129.36), (6358.77, 129.36), (6961.35, 132.0),
                    (7452.92, 133.76), (8023.79, 134.64), (8499.5, 137.28), (9165.51, 139.04), (11528.2, 140.8), (11972.2, 139.92),
                    (12500.0, 140.8), (13082.3, 136.4), (13558.0, 140.8), (14033.7, 127.6), (14500.0, 123.2), (15000.0, 105.6),
                    (15500.0, 52.8), (16000.0, 0.0),
                ]),
                boost_curve: Lut::new(&[
                    (0.0, 0.0), (4000.0, 0.0), (4500.0, 0.9), (5500.0, 1.6), (6000.0, 1.8), (7000.0, 2.2), (10500.0, 2.2),
                    (12000.0, 2.0), (13000.0, 1.5), (17000.0, 1.0),
                ]),
                turbo_spool_tau_s: 0.32,
                turbo_decay_tau_s: 0.18,
                coast_curve: Lut::new(&[(0.0, 0.0), (3000.0, -0.539419), (15000.0, -30.0)]),
                inertia: 0.05 + 0.01,
                idle_rpm: 4000.0,
                limiter_rpm: 12500.0,
                limiter_cut_s: 0.02,
            },
            ers: Ers {
                kinetic_torque: Lut::new(&[
                    (500.0, 654.0), (6000.0, 654.0), (6500.0, 610.0), (7000.0, 543.0), (7500.0, 547.0), (8000.0, 494.0),
                    (8500.0, 445.0), (9000.0, 448.0), (9500.0, 433.0), (10000.0, 390.0), (10500.0, 385.0), (11000.0, 370.0),
                    (11500.0, 363.0), (12000.0, 360.0), (12500.0, 358.0), (13000.0, 348.0), (13500.0, 322.0), (14000.0, 300.0),
                    (14500.0, 285.0), (15000.0, 272.0), (15500.0, 241.0), (16000.0, 0.0),
                ]),
                max_power_w: 350_000.0,
                battery_j: 4_000_000.0,
                harvest_efficiency: 0.9,
                taper_from_kmh: 290.0,
                taper_to_kmh: 355.0,
            },
            drivetrain: Drivetrain {
                gear_ratios: vec![2.9688, 2.3978, 2.0334, 1.7155, 1.48, 1.28, 1.1111, 0.9667],
                reverse_ratio: -4.5,
                final_drive: 4.75,
                efficiency: 0.95,
                upshift_time_s: 0.015,
                downshift_time_s: 0.02,
                auto_upshift_rpm: 12200.0,
                auto_downshift_rpm: 8000.0,
                clutch_max_torque_nm: 1600.0,
                clutch_bite_rpm: 4000.0,
                clutch_lock_rpm: 5500.0,
                launch_rpm: 7000.0,
                shift_torque_fraction: 0.85,
                halfshaft_stiffness: 13_000.0,
                halfshaft_damping: 33.0,
                diff_preload_nm: 45.0,
                diff_power_lock: 0.2,
                diff_coast_lock: 0.1,
            },
            brakes: Brakes { max_torque_nm: 6500.0, front_bias: 0.56, migration: 0.06, disc_start_c: 380.0, duct_front: 1.0, duct_rear: 0.8 },
        }
    }
}
