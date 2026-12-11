//! The LC26 against the performance envelope LibreCorsa validates it on (`LC26_AI_REFERENCE` in `lc26-data.ts`:
//! the mod's own AI calibration). The port is reduced, so the bounds are a band around those targets, not a match.

use monzaire_physics::{FlatGround, Inputs, Lc26, Vehicle, FIXED_DT};

fn run(v: &mut Vehicle, secs: f64, inp: Inputs) {
    let steps = (secs / FIXED_DT).round() as usize;
    for _ in 0..steps {
        v.step(FIXED_DT, inp, &FlatGround);
    }
}

#[test]
fn settles_at_rest_without_drifting() {
    let mut v = Vehicle::new(Lc26::config());
    let y0 = v.position.y;
    run(&mut v, 3.0, Inputs::default());
    assert!(v.velocity.length() < 0.01, "still moving: {:?}", v.velocity);
    assert!((v.position.y - y0).abs() < 0.01, "sank or rose: {} -> {}", y0, v.position.y);
    let fz: f64 = v.wheels.iter().map(|w| w.fz).sum();
    assert!((fz - 808.0 * 9.81).abs() < 50.0, "tyres carry {fz} N");
}

#[test]
fn accelerates_like_the_reference() {
    let mut v = Vehicle::new(Lc26::config());
    let full = Inputs { throttle: 1.0, ..Default::default() };
    // Reference: 24 m/s at 2.817 s, 54.75 at 5.496 s, 73.94 at 8.181 s
    let mut t = 0.0;
    let mut times = [f64::NAN; 3];
    let targets = [24.0, 54.75, 73.94];
    while t < 12.0 {
        run(&mut v, 0.01, full);
        t += 0.01;
        for (k, &tg) in targets.iter().enumerate() {
            if times[k].is_nan() && v.telemetry.speed_ms >= tg {
                times[k] = t;
            }
        }
    }
    println!("reached 24 / 54.75 / 73.94 m/s at {:.2} / {:.2} / {:.2} s (reference 2.82 / 5.50 / 8.18)", times[0], times[1], times[2]);
    let refs = [2.817, 5.496, 8.181];
    for k in 0..3 {
        assert!((times[k] - refs[k]).abs() < refs[k] * 0.3, "target {} m/s at {} s, reference {}", targets[k], times[k], refs[k]);
    }
}

#[test]
fn top_speed_near_the_reference() {
    // The fastest it gets while the MGU-K store lasts (a lap's braking refills it; this straight never brakes)
    let mut v = Vehicle::new(Lc26::config());
    let mut kmh: f64 = 0.0;
    for _ in 0..4000 {
        run(&mut v, 0.01, Inputs { throttle: 1.0, ..Default::default() });
        kmh = kmh.max(v.telemetry.speed_ms * 3.6);
    }
    println!("top speed {kmh:.0} km/h in gear {} at {:.0} rpm (reference 331)", v.gear, v.telemetry.rpm);
    assert!((kmh - 331.0).abs() < 40.0, "{kmh} km/h");
}

#[test]
fn corners_at_the_reference_lateral_grip() {
    // Reference lateral limit: 23.3 m/s² at 24 m/s, 28.6 at 50 m/s
    for &(speed, ref_acc) in &[(24.0, 23.3), (50.0, 28.6)] {
        let mut best: f64 = 0.0;
        for k in 1..=24 {
            let steer = k as f64 * 0.02;
            let mut v = Vehicle::new(Lc26::config());
            v.reset(glam::DVec3::ZERO, 0.0, speed, &FlatGround);
            let mut lat = 0.0;
            // Hold the speed with the throttle while the steer is held
            for _ in 0..400 {
                let thr = if v.telemetry.speed_ms < speed { 0.6 } else { 0.0 };
                run(&mut v, 0.005, Inputs { throttle: thr, steer, ..Default::default() });
                lat = v.telemetry.lat_g;
            }
            if v.angular_velocity.y.abs() < 3.0 {
                best = best.max(lat.abs() * 9.81);
            }
        }
        println!("{speed} m/s: lateral {best:.1} m/s² (reference {ref_acc})");
        assert!((best - ref_acc).abs() < ref_acc * 0.3, "{speed} m/s: {best} vs {ref_acc}");
    }
}
