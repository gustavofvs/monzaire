//! The engine's sound from an imported car's sound folder (LibreCorsa's manifest format: Ogg loops anchored at engine
//! RPMs, in "on" and "off" throttle layers, interior and exterior, plus turbo, transmission and skid loops and
//! one-shots). Each loop plays all the time; every frame the two loops either side of the engine's RPM are
//! crossfaded at equal power and pitched to it, the on/off layers follow the throttle through the manifest's curve,
//! and the interior set plays in the cockpit camera. Gear changes, the limiter and lift-off pops fire one-shots.

use bevy::audio::Volume;
use bevy::prelude::*;
use serde_json::Value;

/// A looping sample anchored at an RPM (engine) or a reference (turbo boost, drivetrain speed)
struct Loop {
    entity: Entity,
    anchor: f32,
    on: bool,
    interior: bool,
    /// Gain that brings the sample to a common loudness
    gain: f32,
}

#[derive(Resource)]
pub struct EngineSound {
    engine: Vec<Loop>,
    turbo: Vec<Loop>,
    trans: Vec<Loop>,
    skid: Vec<Loop>,
    oneshots: Vec<(String, Handle<AudioSource>)>,
    curve: [Vec<(f32, f32)>; 2],
    pop_min_rpm: f32,
    master: f32,
    last_gear: i32,
    limiter_wait: f32,
    last_throttle: f32,
    seed: u32,
    throttle_smooth: f32,
}

fn f(v: &Value) -> f32 {
    v.as_f64().unwrap_or(0.0) as f32
}

/// Load the manifest at `user://<car>/audio/manifest.json` (`dir` on disk) and start every loop silent
pub fn start(commands: &mut Commands, assets: &AssetServer, asset_dir: &str, disk_dir: &std::path::Path) -> Option<EngineSound> {
    let m: Value = serde_json::from_str(&std::fs::read_to_string(disk_dir.join("manifest.json")).ok()?).ok()?;
    let master = if std::env::var("MONZAIRE_SHOTS").is_ok() || std::env::var("MONZAIRE_MUTE").is_ok() { 0.0 } else { 0.9 };
    let mut spawn = |e: &Value, anchor: f32, interior: bool| -> Loop {
        let file = e["file"].as_str().unwrap_or_default();
        let rms = f(&e["rms"]).max(0.02);
        let entity = commands
            .spawn((AudioPlayer::new(assets.load(format!("{asset_dir}/{file}"))), PlaybackSettings::LOOP.with_volume(Volume::Linear(0.0))))
            .id();
        Loop { entity, anchor, on: e["layer"].as_str() != Some("off"), interior, gain: (0.16 / rms).min(3.0) }
    };
    let mut engine = Vec::new();
    for (key, interior) in [("ext", false), ("int", true)] {
        for e in m["engine"][key].as_array().into_iter().flatten() {
            engine.push(spawn(e, f(&e["rpm"]), interior));
        }
    }
    let turbo = m["turbo"].as_array().into_iter().flatten().map(|e| spawn(e, f(&e["boost"]), false)).collect();
    let trans = m["transmission"].as_array().into_iter().flatten().map(|e| spawn(e, f(&e["drivetrainSpeed"]), false)).collect();
    let mut skid = Vec::new();
    for (key, interior) in [("ext", false), ("int", true)] {
        if m["skid"][key].is_object() {
            skid.push(spawn(&m["skid"][key], 1.0, interior));
        }
    }
    let oneshots = m["oneshots"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|e| Some((e["role"].as_str()?.to_string(), assets.load(format!("{asset_dir}/{}", e["file"].as_str()?)))))
        .collect();
    let curve = |k: &str| -> Vec<(f32, f32)> { m["throttleCurve"][k].as_array().into_iter().flatten().map(|p| (f(&p[0]), f(&p[1]))).collect() };
    Some(EngineSound {
        engine,
        turbo,
        trans,
        skid,
        oneshots,
        curve: [curve("ext"), curve("int")],
        pop_min_rpm: f(&m["lift"]["popMinRpm"]).max(6000.0),
        master,
        last_gear: 0,
        limiter_wait: 0.0,
        last_throttle: 0.0,
        seed: 3,
        throttle_smooth: 0.0,
    })
}

fn lerp_curve(c: &[(f32, f32)], x: f32) -> f32 {
    if c.is_empty() {
        return x;
    }
    for w in c.windows(2) {
        if x <= w[1].0 {
            let t = ((x - w[0].0) / (w[1].0 - w[0].0).max(1e-6)).clamp(0.0, 1.0);
            return w[0].1 + t * (w[1].1 - w[0].1);
        }
    }
    c[c.len() - 1].1
}

impl EngineSound {
    fn play(&mut self, commands: &mut Commands, role: &str, volume: f32) {
        let pool: Vec<&Handle<AudioSource>> = self.oneshots.iter().filter(|(r, _)| r == role).map(|(_, h)| h).collect();
        if pool.is_empty() || self.master <= 0.0 {
            return;
        }
        self.seed = self.seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
        let h = pool[(self.seed >> 16) as usize % pool.len()].clone();
        commands.spawn((AudioPlayer::new(h), PlaybackSettings::DESPAWN.with_volume(Volume::Linear(volume * self.master))));
    }
}

/// Crossfade, pitch and fire the car's sounds from the physics
pub fn update(mut commands: Commands, time: Res<Time>, sound: Option<ResMut<EngineSound>>, sim: Res<crate::Sim>, cam: Res<crate::CameraMode>, mut sinks: Query<&mut AudioSink>) {
    let Some(mut s) = sound else { return };
    let car = &sim.car;
    let t = &car.telemetry;
    let rpm = t.rpm as f32;
    let dt = time.delta_secs();
    let inside = matches!(*cam, crate::CameraMode::Cockpit);
    s.throttle_smooth += (t.throttle as f32 - s.throttle_smooth) * (1.0 - (-dt * 20.0).exp());
    let on_w = lerp_curve(&s.curve[inside as usize], s.throttle_smooth);
    let master = s.master;

    // Engine: per layer, the two anchors either side of the RPM at equal power
    let set = |sink: &mut AudioSink, vol: f32, speed: f32| {
        sink.set_volume(Volume::Linear(vol.max(0.0)));
        sink.set_speed(speed.clamp(0.4, 2.5));
    };
    for interior in [false, true] {
        for on in [false, true] {
            let mut idx: Vec<usize> = (0..s.engine.len()).filter(|&k| s.engine[k].interior == interior && s.engine[k].on == on).collect();
            idx.sort_by(|&a, &b| s.engine[a].anchor.total_cmp(&s.engine[b].anchor));
            let layer = if on { on_w } else { 1.0 - on_w } * if interior == inside { 1.0 } else { 0.0 };
            for (n, &k) in idx.iter().enumerate() {
                let lo = s.engine[k].anchor;
                let below = n.checked_sub(1).map(|p| s.engine[idx[p]].anchor);
                let above = idx.get(n + 1).map(|&q| s.engine[q].anchor);
                // This loop's share: rising from the anchor below, falling to the anchor above
                let w = if rpm <= lo {
                    match below {
                        Some(b) => ((rpm - b) / (lo - b)).clamp(0.0, 1.0),
                        None => 1.0,
                    }
                } else {
                    match above {
                        Some(a) => (1.0 - (rpm - lo) / (a - lo)).clamp(0.0, 1.0),
                        None => 1.0,
                    }
                };
                let vol = master * s.engine[k].gain * layer * (w * std::f32::consts::FRAC_PI_2).sin() * 0.55;
                if let Ok(mut sink) = sinks.get_mut(s.engine[k].entity) {
                    set(&mut sink, vol, rpm / lo);
                }
            }
        }
    }
    // Turbo whistle with load and revs; transmission whine with road speed; tyre scrub with sliding
    let spool = (rpm / 11000.0).clamp(0.0, 1.2);
    for l in &s.turbo {
        let vol = master * l.gain * 0.25 * spool * if l.on { on_w } else { 1.0 - on_w };
        if let Ok(mut sink) = sinks.get_mut(l.entity) {
            set(&mut sink, vol, 0.6 + 0.6 * spool);
        }
    }
    let speed = t.speed_ms as f32;
    for l in &s.trans {
        let vol = master * l.gain * 0.2 * (speed / 60.0).min(1.0) * if l.on { on_w } else { 1.0 - on_w };
        if let Ok(mut sink) = sinks.get_mut(l.entity) {
            set(&mut sink, vol, 0.5 + speed / 70.0);
        }
    }
    let slide = car.wheels.iter().filter(|w| w.grounded).map(|w| w.combined_slip as f32).fold(0.0, f32::max);
    let scrub = ((slide - 0.85) * 2.5).clamp(0.0, 1.0) * (speed / 8.0).min(1.0);
    for l in &s.skid {
        let vol = master * l.gain * 0.5 * scrub * if l.interior == inside { 1.0 } else { 0.0 };
        if let Ok(mut sink) = sinks.get_mut(l.entity) {
            set(&mut sink, vol, 0.9 + 0.2 * scrub);
        }
    }

    // One-shots: gear changes, the limiter, pops on a lift at high revs
    let suffix = if inside { "_int" } else { "_ext" };
    if t.gear != s.last_gear {
        let up = t.gear > s.last_gear;
        s.play(&mut commands, if up { "gear_up" } else { "gear_down" }, 0.6);
        if up {
            s.play(&mut commands, "shift_cut", 0.5);
        } else if rpm > s.pop_min_rpm {
            s.play(&mut commands, &format!("backfire{suffix}"), 0.5);
        }
        s.last_gear = t.gear;
    }
    s.limiter_wait -= dt;
    if rpm > car.cfg.engine.limiter_rpm as f32 - 120.0 && s.throttle_smooth > 0.5 && s.limiter_wait <= 0.0 {
        s.play(&mut commands, "limiter", 0.5);
        s.limiter_wait = 0.85;
    }
    if s.last_throttle > 0.7 && (t.throttle as f32) < 0.1 && rpm > s.pop_min_rpm {
        s.play(&mut commands, &format!("backfire{suffix}"), 0.45);
    }
    s.last_throttle = t.throttle as f32;
}
