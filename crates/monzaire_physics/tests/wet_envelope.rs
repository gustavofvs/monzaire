//! The LC26 on a wet road: each compound's cornering grip on each water depth. Slicks win in the dry, rain tyres win
//! in the wet, and a slick aquaplanes on standing water.

use monzaire_physics::{Compound, FlatGround, Inputs, Lc26, Vehicle, FIXED_DT};

/// Best steady lateral acceleration (m/s²) at `speed` on `water` mm with `compound`
fn lateral_grip(compound: Compound, water: f64, speed: f64) -> f64 {
    let mut best: f64 = 0.0;
    for k in 1..=24 {
        let steer = k as f64 * 0.02;
        let mut v = Vehicle::new(Lc26::config());
        v.fit_tyres(compound);
        v.water_mm = water;
        v.reset(glam::DVec3::ZERO, 0.0, speed, &FlatGround);
        let mut lat = 0.0;
        for _ in 0..(2.0 / FIXED_DT) as usize {
            let thr = if v.telemetry.speed_ms < speed { 0.6 } else { 0.0 };
            v.step(FIXED_DT, Inputs { throttle: thr, steer, ..Default::default() }, &FlatGround);
            lat = v.telemetry.lat_g;
        }
        if v.angular_velocity.y.abs() < 3.0 {
            best = best.max(lat.abs() * 9.81);
        }
    }
    best
}

#[test]
fn each_compound_has_its_conditions() {
    let speed = 40.0;
    let mut table = Vec::new();
    for water in [0.0, 0.3, 1.0, 2.5] {
        let row: Vec<f64> = [Compound::Soft, Compound::Intermediate, Compound::Wet].iter().map(|&c| lateral_grip(c, water, speed)).collect();
        println!("{water:.1} mm: slick {:.1}  inter {:.1}  wet {:.1} m/s²", row[0], row[1], row[2]);
        table.push(row);
    }
    // Dry: the slick; damp/wet: the intermediate beats the slick; standing water: the full wet beats both
    assert!(table[0][0] > table[0][1] && table[0][1] > table[0][2]);
    assert!(table[2][1] > table[2][0]);
    assert!(table[3][2] > table[3][1] && table[3][2] > table[3][0]);
    // The slick on standing water keeps a fraction of its dry grip
    assert!(table[3][0] < 0.5 * table[0][0]);
}
