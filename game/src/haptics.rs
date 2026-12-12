//! DualSense HD haptics over USB: the pad is also a 4-channel, 48 kHz sound card whose third and fourth channels drive
//! its left and right voice-coil actuators. This plays LibreCorsa's haptics synth (`dualsense-audio-haptics.ts`,
//! ported sample for sample) on them, from the levels LibreCorsa's DualSense feedback computes each frame: kerb
//! strikes, rough ground and bumps, lock-ups, wheelspin, scrub and slides, impacts and the engine, each on the side
//! it happens. Over Bluetooth the pad has no audio device and the rumble emulation stays.

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::{Arc, Mutex};

pub const KEYS: usize = 15;
const GAIN: usize = 0;
const KERB_L: usize = 1;
const KERB_R: usize = 2;
const KERB_HZ: usize = 3;
const ROUGH_L: usize = 4;
const ROUGH_R: usize = 5;
const LOCK_L: usize = 6;
const LOCK_R: usize = 7;
const SPIN_L: usize = 8;
const SPIN_R: usize = 9;
const SCRUB: usize = 10;
const SLIDE: usize = 11;
const IMPACT: usize = 12;
const ENGINE: usize = 13;
const ENGINE_HZ: usize = 14;

#[derive(Clone, Copy)]
struct Pulse {
    left: bool,
    right: bool,
    samples: i64,
    hz: f32,
    amp: f32,
    ph: f32,
}

#[derive(Default)]
struct Shared {
    target: [f32; KEYS],
    pulses: Vec<Pulse>,
}

struct Synth {
    cur: [f32; KEYS],
    ph_kerb_l: f32,
    ph_kerb_r: f32,
    ph_knock: f32,
    ph_lock: f32,
    ph_spin: f32,
    ph_thump: f32,
    ph_eng: f32,
    knock_l: f32,
    knock_r: f32,
    lp: [f32; 6],
    seed: u32,
    pulses: Vec<Pulse>,
}

impl Synth {
    fn new() -> Self {
        let mut cur = [0.0; KEYS];
        cur[KERB_HZ] = 10.0;
        cur[ENGINE_HZ] = 40.0;
        Self { cur, ph_kerb_l: 0.0, ph_kerb_r: 0.37, ph_knock: 0.0, ph_lock: 0.0, ph_spin: 0.0, ph_thump: 0.0, ph_eng: 0.0, knock_l: 0.0, knock_r: 0.0, lp: [0.0; 6], seed: 22222, pulses: Vec::new() }
    }

    fn noise(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        self.seed as f32 / 2_147_483_648.0 - 1.0
    }

    /// One sample pair (left, right) at `dt`
    fn sample(&mut self, t: &[f32; KEYS], dt: f32) -> (f32, f32) {
        use std::f32::consts::TAU;
        let glide = 1.0 - (-dt / 0.015).exp();
        for k in 0..KEYS {
            self.cur[k] += (t[k] - self.cur[k]) * glide;
        }
        let c = self.cur;
        // Kerb stripes: each wrap of the stripe phase starts a decaying knock on that side
        let kr = c[KERB_HZ].max(1.0) * dt;
        self.ph_kerb_l += kr;
        if self.ph_kerb_l >= 1.0 {
            self.ph_kerb_l -= 1.0;
            if c[KERB_L] > 0.01 {
                self.knock_l = 1.0;
            }
        }
        self.ph_kerb_r += kr;
        if self.ph_kerb_r >= 1.0 {
            self.ph_kerb_r -= 1.0;
            if c[KERB_R] > 0.01 {
                self.knock_r = 1.0;
            }
        }
        let decay = (-dt / 0.024).exp();
        self.knock_l *= decay;
        self.knock_r *= decay;
        self.ph_knock = (self.ph_knock + 95.0 * dt) % 1.0;
        let knock = (TAU * self.ph_knock).sin() * 2.2;
        // Noise bands: rough ground (~60 Hz), scrub / slide (~180 Hz), one pole pair per side
        let (wn1, wn2) = (self.noise(), self.noise());
        let a_low = 1.0 - (-TAU * 60.0 * dt).exp();
        let a_mid = 1.0 - (-TAU * 180.0 * dt).exp();
        let lp = &mut self.lp;
        lp[0] += (wn1 - lp[0]) * a_low;
        lp[1] += (lp[0] - lp[1]) * a_low;
        lp[2] += (wn2 - lp[2]) * a_low;
        lp[3] += (lp[2] - lp[3]) * a_low;
        lp[4] += (wn1 - lp[4]) * a_mid;
        lp[5] += (wn2 - lp[5]) * a_mid;
        let (rough_nl, rough_nr) = (lp[1] * 12.0, lp[3] * 12.0);
        let (band_l, band_r) = ((lp[4] - lp[1]) * 7.0, (lp[5] - lp[3]) * 7.0);
        self.ph_lock = (self.ph_lock + 55.0 * dt) % 1.0;
        let lock_w = if self.ph_lock < 0.5 { 0.5 } else { -0.5 };
        self.ph_spin = (self.ph_spin + 85.0 * dt) % 1.0;
        let spin_w = (2.0 * self.ph_spin - 1.0) * 0.8;
        self.ph_thump = (self.ph_thump + 40.0 * dt) % 1.0;
        let thump = (TAU * self.ph_thump).sin();
        self.ph_eng = (self.ph_eng + c[ENGINE_HZ].max(10.0) * dt) % 1.0;
        let eng = (TAU * self.ph_eng).sin() * 0.7 + (TAU * 2.0 * self.ph_eng).sin() * 0.3;
        let common = c[IMPACT] * thump + c[ENGINE] * eng;
        let g = c[GAIN];
        let slide = c[SCRUB] * 0.6 + c[SLIDE];
        let mut l = g * (common + c[KERB_L] * self.knock_l * knock + c[ROUGH_L] * rough_nl + c[LOCK_L] * lock_w + c[SPIN_L] * spin_w + slide * band_l);
        let mut r = g * (common + c[KERB_R] * self.knock_r * knock + c[ROUGH_R] * rough_nr + c[LOCK_R] * lock_w + c[SPIN_R] * spin_w + slide * band_r);
        // One-off pulses carry their own level
        self.pulses.retain_mut(|p| {
            p.ph = (p.ph + p.hz * dt) % 1.0;
            let v = (TAU * p.ph).sin() * p.amp;
            if p.left {
                l += v;
            }
            if p.right {
                r += v;
            }
            p.samples -= 1;
            p.samples > 0
        });
        // Soft clip: stacked cues stay inside the actuators' range without a hard edge
        ((l * 1.2).tanh() * 0.95, (r * 1.2).tanh() * 0.95)
    }
}

/// The synth playing on the pad; dropped, it stops
pub struct Haptics {
    shared: Arc<Mutex<Shared>>,
    _stream: cpal::Stream,
    rate: f32,
    dead: Arc<std::sync::atomic::AtomicBool>,
}

/// The synth, reopened when the pad's audio goes away (unplugged, replugged)
#[derive(Default)]
pub struct Pad {
    pub haptics: Option<Haptics>,
    pub retry_at: f64,
}

impl Pad {
    /// The running synth, opening it again every 2 s while the pad is on USB and it isn't
    pub fn get(&mut self, now: f64, usb: bool) -> Option<&Haptics> {
        if self.haptics.as_ref().is_some_and(|h| h.dead.load(std::sync::atomic::Ordering::Relaxed)) {
            self.haptics = None;
        }
        if self.haptics.is_none() && usb && now >= self.retry_at {
            self.retry_at = now + 2.0;
            self.haptics = Haptics::start();
        }
        self.haptics.as_ref()
    }
}

impl Haptics {
    /// Opens the DualSense's USB audio output (4 channels). None: no pad on USB
    pub fn start() -> Option<Self> {
        let host = cpal::default_host();
        let device = host.output_devices().ok()?.find(|d| {
            d.description().map(|n| {
                let n = n.name().to_lowercase();
                n.contains("dualsense") || n.contains("wireless controller")
            })
            .unwrap_or(false)
        })?;
        let supported = device.supported_output_configs().ok()?.find(|c| c.channels() >= 4 && c.sample_format() == cpal::SampleFormat::F32)?;
        let rate = if supported.min_sample_rate() <= 48_000 && supported.max_sample_rate() >= 48_000 { 48_000 } else { supported.max_sample_rate() };
        let config = supported.with_sample_rate(rate);
        let channels = config.channels() as usize;
        let shared = Arc::new(Mutex::new(Shared::default()));
        let s = shared.clone();
        let mut synth = Synth::new();
        let dt = 1.0 / rate as f32;
        let dead = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let dead_cb = dead.clone();
        let stream = device
            .build_output_stream(
                &config.config(),
                move |out: &mut [f32], _| {
                    let (target, new_pulses) = match s.lock() {
                        Ok(mut g) => (g.target, std::mem::take(&mut g.pulses)),
                        Err(_) => ([0.0; KEYS], Vec::new()),
                    };
                    synth.pulses.extend(new_pulses);
                    for frame in out.chunks_mut(channels) {
                        let (l, r) = synth.sample(&target, dt);
                        frame.fill(0.0);
                        frame[2] = l;
                        frame[3] = r;
                    }
                },
                move |e| {
                    eprintln!("Monzaire: DualSense haptics: {e}");
                    dead_cb.store(true, std::sync::atomic::Ordering::Relaxed);
                },
                None,
            )
            .ok()?;
        stream.play().ok()?;
        eprintln!("Monzaire: DualSense HD haptics on its USB audio ({channels} channels, {rate} Hz)");
        Some(Self { shared, _stream: stream, rate: rate as f32, dead })
    }

    pub fn set(&self, levels: &[f32; KEYS]) {
        if let Ok(mut g) = self.shared.lock() {
            g.target = *levels;
        }
    }

    /// A one-off tone (the gear-change knock)
    pub fn pulse(&self, seconds: f32, hz: f32, amp: f32) {
        if let Ok(mut g) = self.shared.lock() {
            g.pulses.push(Pulse { left: true, right: true, samples: (self.rate * seconds) as i64, hz, amp, ph: 0.0 });
        }
    }

    pub fn silence(&self) {
        self.set(&[0.0; KEYS]);
    }
}
