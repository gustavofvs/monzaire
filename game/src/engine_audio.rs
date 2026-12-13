//! The car's own sound, played as LibreCorsa plays it: a port of its sound bank player (`Lc26SoundBank` in
//! LibreCorsa's `src/lib/sim/lc26-audio.ts`, AGPL-3.0, and the inputs `CarAudio.ts` gives it), on a mixer of its own.
//!
//! The bank is the folder LibreCorsa's converter writes (`scripts/audio/port_ac_bank.py`: an Assetto Corsa car's FMOD
//! `.bank` turned into loops and one-shots with a `manifest.json`), kept in the user data folder with the car. Its
//! loops all play at once; every frame each one gets its level and pitch from the physics:
//!  - engine loops in "on" and "off" layers, outside and inside (crossfaded with the camera). A bank ported from its
//!    FMOD events carries each loop's own gain over rpm, gain over throttle and playback rate over rpm, as the
//!    source's instruments have them; an older bank has anchors at RPMs crossfaded at equal power and pitched to them
//!  - the gearbox heard through the engine: the up-shift's ignition-cut dip with a quick fall of the revs, the
//!    down-shift's blip, the gear one-shots; the limiter's bounce; the lift-off pops and crackle (or the source's own
//!    backfire rule); the blow-off
//!  - transmission whine by road speed, turbo by boost, tyre skid by how far the tyres slide, the engine's low-pass
//!    and presence shelf by revs and load (none for a bank that has its source's own mix)
//!
//! The mixer (cpal, its own thread) glides each loop's level and pitch to the frame's targets as Web Audio's
//! `setTargetAtTime` does, so nothing steps at the frame rate. `MONZAIRE_AUDIO_REC=<file.wav>` also writes what it
//! plays to a WAV (at full level even when muted), to listen to a run afterwards.

use bevy::prelude::*;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use serde_json::Value;
use std::collections::HashMap;
use std::f32::consts::FRAC_PI_2;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

type Table = Vec<(f32, f32)>;

/// LibreCorsa's `lerpTable`: linear between points, held past the ends; an empty table is the identity
fn lerp_table(t: &[(f32, f32)], x: f32) -> f32 {
    let Some(&(x0, y0)) = t.first() else { return x };
    if x <= x0 {
        return y0;
    }
    for w in t.windows(2) {
        if x <= w[1].0 {
            let ((a, ya), (b, yb)) = (w[0], w[1]);
            return ya + (yb - ya) * (x - a) / (b - a).max(1e-6);
        }
    }
    t[t.len() - 1].1
}

fn table(v: &Value) -> Option<Table> {
    let t: Table = v.as_array()?.iter().filter_map(|p| Some((p.get(0)?.as_f64()? as f32, p.get(1)?.as_f64()? as f32))).collect();
    (!t.is_empty()).then_some(t)
}

fn num(v: &Value) -> Option<f32> {
    v.as_f64().map(|x| x as f32)
}

/// Where a voice is mixed: a view's engine bus (through the engine's filter and the camera crossfade) or the bank's bus
#[derive(Clone, Copy, PartialEq, Eq)]
enum Bus {
    Ext,
    Int,
    Main,
}

/// What the game asks of a loop this frame: its level and pitch, and how fast to glide to them
#[derive(Clone, Copy)]
struct Target {
    gain: f32,
    rate: f32,
    tau: f32,
    pitch_tau: f32,
    /// The pitch a voice waking from silence starts at
    wake_rate: f32,
}

impl Default for Target {
    fn default() -> Self {
        Self { gain: 0.0, rate: 1.0, tau: 0.03, pitch_tau: 0.02, wake_rate: 1.0 }
    }
}

struct ShotCmd {
    clip: usize,
    gain: f32,
    rate: f32,
    delay: f32,
}

/// The game's side of the mixer, handed over once a frame
#[derive(Default)]
struct Shared {
    targets: Vec<Target>,
    shots: Vec<ShotCmd>,
    /// The ext and int engine buses' levels
    view: [f32; 2],
    cutoff_hz: f32,
    shelf_db: f32,
    master: f32,
    /// Counts the frames the game has played: when it stops (pause, menu) the mixer fades out
    beat: u64,
}

// ---------------------------------------------------------------------------------------------------------------
// The mixer

/// A decoded recording, stereo interleaved
struct Clip {
    data: Vec<f32>,
    frames: usize,
    rate: f32,
}

impl Clip {
    fn at(&self, pos: f64) -> (f32, f32) {
        let i = pos as usize % self.frames;
        let j = (i + 1) % self.frames;
        let f = (pos - pos.floor()) as f32;
        let (a, b) = (&self.data[i * 2..i * 2 + 2], &self.data[j * 2..j * 2 + 2]);
        (a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f)
    }
}

fn decode(path: &Path) -> Option<Clip> {
    let ext = path.extension()?.to_str()?.to_ascii_lowercase();
    let (raw, channels, rate): (Vec<f32>, usize, f32) = if ext == "ogg" {
        let mut r = lewton::inside_ogg::OggStreamReader::new(std::io::BufReader::new(std::fs::File::open(path).ok()?)).ok()?;
        let (ch, rate) = (r.ident_hdr.audio_channels as usize, r.ident_hdr.audio_sample_rate as f32);
        let mut out = Vec::new();
        while let Some(p) = r.read_dec_packet_itl().ok()? {
            out.extend(p.iter().map(|&s| s as f32 / 32768.0));
        }
        (out, ch, rate)
    } else {
        let mut r = hound::WavReader::open(path).ok()?;
        let spec = r.spec();
        let out: Vec<f32> = match spec.sample_format {
            hound::SampleFormat::Float => r.samples::<f32>().filter_map(Result::ok).collect(),
            hound::SampleFormat::Int => {
                let full = (1i64 << (spec.bits_per_sample - 1)) as f32;
                r.samples::<i32>().filter_map(Result::ok).map(|s| s as f32 / full).collect()
            }
        };
        (out, spec.channels as usize, spec.sample_rate as f32)
    };
    if channels == 0 {
        return None;
    }
    let frames = raw.len() / channels;
    if frames < 2 {
        return None;
    }
    let mut data = Vec::with_capacity(frames * 2);
    for f in 0..frames {
        let l = raw[f * channels];
        let r = if channels > 1 { raw[f * channels + 1] } else { l };
        data.extend([l, r]);
    }
    Some(Clip { data, frames, rate })
}

struct Voice {
    clip: usize,
    bus: Bus,
    pos: f64,
    gain: f32,
    rate: f32,
    on: bool,
    was_active: bool,
    silent: f32,
}

struct Playing {
    clip: usize,
    pos: f64,
    gain: f32,
    rate: f32,
    wait: usize,
}

/// RBJ biquad on two channels
#[derive(Default, Clone, Copy)]
struct Biquad {
    b: [f32; 3],
    a: [f32; 2],
    z: [[f32; 2]; 2],
}

impl Biquad {
    fn set(&mut self, b0: f32, b1: f32, b2: f32, a0: f32, a1: f32, a2: f32) {
        self.b = [b0 / a0, b1 / a0, b2 / a0];
        self.a = [a1 / a0, a2 / a0];
    }
    /// Web Audio's low-pass, its Q in dB
    fn lowpass(&mut self, hz: f32, q_db: f32, sr: f32) {
        let w = std::f32::consts::TAU * (hz / sr).min(0.49);
        let alpha = w.sin() / (2.0 * 10f32.powf(q_db / 20.0));
        let c = w.cos();
        self.set((1.0 - c) / 2.0, 1.0 - c, (1.0 - c) / 2.0, 1.0 + alpha, -2.0 * c, 1.0 - alpha);
    }
    /// Web Audio's high shelf (slope 1)
    fn highshelf(&mut self, hz: f32, db: f32, sr: f32) {
        let a = 10f32.powf(db / 40.0);
        let w = std::f32::consts::TAU * (hz / sr).min(0.49);
        let (c, alpha) = (w.cos(), w.sin() / 2.0 * 2f32.sqrt());
        let sa = 2.0 * a.sqrt() * alpha;
        self.set(
            a * ((a + 1.0) + (a - 1.0) * c + sa),
            -2.0 * a * ((a - 1.0) + (a + 1.0) * c),
            a * ((a + 1.0) + (a - 1.0) * c - sa),
            (a + 1.0) - (a - 1.0) * c + sa,
            2.0 * ((a - 1.0) - (a + 1.0) * c),
            (a + 1.0) - (a - 1.0) * c - sa,
        );
    }
    fn run(&mut self, ch: usize, x: f32) -> f32 {
        let z = &mut self.z[ch];
        let y = self.b[0] * x + z[0];
        z[0] = self.b[1] * x - self.a[0] * y + z[1];
        z[1] = self.b[2] * x - self.a[1] * y;
        y
    }
}

struct Mixer {
    sr: f32,
    clips: Vec<Option<Clip>>,
    voices: Vec<Voice>,
    playing: Vec<Playing>,
    shared: Arc<Mutex<Shared>>,
    targets: Vec<Target>,
    view_target: [f32; 2],
    view: [f32; 2],
    cutoff: f32,
    cutoff_target: f32,
    shelf: f32,
    shelf_target: f32,
    lp: Biquad,
    hs: Biquad,
    master: f32,
    master_target: f32,
    last_beat: u64,
    stale_s: f32,
    seed: u32,
    buses: [Vec<f32>; 3],
    rec: Option<std::sync::mpsc::Sender<Vec<f32>>>,
}

impl Mixer {
    fn rand(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed >> 8) as f32 / (1u32 << 24) as f32
    }

    fn render(&mut self, out: &mut [f32], channels: usize) {
        let n = out.len() / channels.max(1);
        let block_s = n as f32 / self.sr;
        let mut fresh = false;
        if let Ok(mut s) = self.shared.try_lock() {
            if s.targets.len() == self.targets.len() {
                self.targets.copy_from_slice(&s.targets);
            }
            for c in s.shots.drain(..) {
                let wait = (c.delay.max(0.0) * self.sr) as usize;
                self.playing.push(Playing { clip: c.clip, pos: 0.0, gain: c.gain, rate: c.rate, wait });
            }
            self.view_target = s.view;
            self.cutoff_target = s.cutoff_hz;
            self.shelf_target = s.shelf_db;
            self.master_target = s.master;
            fresh = s.beat != self.last_beat;
            self.last_beat = s.beat;
        }
        // The game stopped updating (paused, back in the menu): fade out
        self.stale_s = if fresh { 0.0 } else { self.stale_s + block_s };
        let master_goal = if self.stale_s > 0.25 { 0.0 } else { self.master_target };
        for b in &mut self.buses {
            b.clear();
            b.resize(n * 2, 0.0);
        }

        let sr = self.sr;
        for vi in 0..self.voices.len() {
            let t = self.targets[vi];
            let active = t.gain > 1e-4;
            let (clip_i, bus) = (self.voices[vi].clip, self.voices[vi].bus);
            let Some(frames) = self.clips[clip_i].as_ref().map(|c| c.frames) else { continue };
            if active {
                self.voices[vi].silent = 0.0;
                if !self.voices[vi].on {
                    // A random start decorrelates loops that wake together
                    let r = self.rand();
                    let v = &mut self.voices[vi];
                    v.on = true;
                    v.pos = r as f64 * frames as f64;
                    v.rate = t.wake_rate;
                    v.gain = 0.0;
                } else if !self.voices[vi].was_active {
                    self.voices[vi].rate = t.wake_rate;
                }
            } else if self.voices[vi].on {
                self.voices[vi].silent += block_s;
                if self.voices[vi].silent > 0.4 {
                    self.voices[vi].on = false;
                }
            }
            let v = &mut self.voices[vi];
            v.was_active = active;
            if !v.on {
                continue;
            }
            let clip = self.clips[clip_i].as_ref().unwrap();
            let kg = 1.0 - (-1.0 / (t.tau.max(1e-4) * sr)).exp();
            let kr = 1.0 - (-1.0 / (t.pitch_tau.max(1e-4) * sr)).exp();
            let step = clip.rate / sr;
            let buf = &mut self.buses[bus as usize];
            for i in 0..n {
                v.gain += (t.gain - v.gain) * kg;
                v.rate += (t.rate - v.rate) * kr;
                if v.gain > 1e-6 {
                    let (l, r) = clip.at(v.pos);
                    buf[i * 2] += l * v.gain;
                    buf[i * 2 + 1] += r * v.gain;
                }
                v.pos += (v.rate.max(0.0) * step) as f64;
                if v.pos >= frames as f64 {
                    v.pos %= frames as f64;
                }
            }
        }

        // One-shots on the bank's bus
        let buf = &mut self.buses[Bus::Main as usize];
        self.playing.retain_mut(|p| {
            let Some(clip) = self.clips[p.clip].as_ref() else { return false };
            let step = (clip.rate / sr * p.rate.max(0.01)) as f64;
            for i in 0..n {
                if p.wait > 0 {
                    p.wait -= 1;
                    continue;
                }
                if p.pos >= (clip.frames - 1) as f64 {
                    return false;
                }
                let (l, r) = clip.at(p.pos);
                buf[i * 2] += l * p.gain;
                buf[i * 2 + 1] += r * p.gain;
                p.pos += step;
            }
            true
        });

        // The engine: the views' buses crossfaded, through the low-pass and the presence shelf
        let k_block = |tau: f32| 1.0 - (-block_s / tau).exp();
        self.cutoff += (self.cutoff_target - self.cutoff) * k_block(0.018);
        self.shelf += (self.shelf_target - self.shelf) * k_block(0.018);
        let filtered = self.cutoff < 0.45 * sr || self.shelf.abs() > 0.01;
        if filtered {
            self.lp.lowpass(self.cutoff.max(20.0), 0.65, sr);
            self.hs.highshelf(1650.0, self.shelf, sr);
        }
        let kv = 1.0 - (-1.0 / (0.02 * sr)).exp();
        let km = 1.0 - (-1.0 / (0.03 * sr)).exp();
        let mut rec = self.rec.as_ref().map(|_| Vec::with_capacity(n * 2));
        for i in 0..n {
            self.view[0] += (self.view_target[0] - self.view[0]) * kv;
            self.view[1] += (self.view_target[1] - self.view[1]) * kv;
            self.master += (master_goal - self.master) * km;
            let mut lr = [0.0f32; 2];
            for (c, x) in lr.iter_mut().enumerate() {
                let mut e = self.buses[0][i * 2 + c] * self.view[0] + self.buses[1][i * 2 + c] * self.view[1];
                if filtered {
                    e = self.hs.run(c, self.lp.run(c, e));
                }
                *x = e + self.buses[2][i * 2 + c];
            }
            if let Some(r) = rec.as_mut() {
                let up = if self.stale_s > 0.25 { 0.0 } else { 0.9 };
                r.extend(lr.map(|x| soft_clip(x * up)));
            }
            let frame = &mut out[i * channels..(i + 1) * channels];
            for (c, o) in frame.iter_mut().enumerate() {
                *o = if c < 2 { soft_clip(lr[c] * self.master) } else { 0.0 };
            }
            if channels == 1 {
                frame[0] = soft_clip((lr[0] + lr[1]) * 0.5 * self.master);
            }
        }
        if let (Some(tx), Some(r)) = (&self.rec, rec) {
            let _ = tx.send(r);
        }
    }
}

/// Untouched below 0.8, rounded off above it
fn soft_clip(x: f32) -> f32 {
    let a = x.abs();
    if a < 0.8 { x } else { x.signum() * (0.8 + 0.2 * ((a - 0.8) / 0.2).tanh()) }
}

/// Stops the mixer's thread when the sound goes away
struct Runner {
    stop: Arc<AtomicBool>,
}

impl Drop for Runner {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

fn run_mixer(shared: Arc<Mutex<Shared>>, paths: Vec<PathBuf>, voices: Vec<(usize, Bus)>, stop: Arc<AtomicBool>) {
    let clips: Vec<Option<Clip>> = paths
        .iter()
        .map(|p| {
            let c = decode(p);
            if c.is_none() {
                warn!("engine sound: can't read {}", p.display());
            }
            c
        })
        .collect();
    let host = cpal::default_host();
    let Some(device) = host.default_output_device() else {
        warn!("engine sound: no audio output");
        return;
    };
    let Ok(supported) = device.default_output_config() else { return };
    let config = supported.config();
    let (sr, channels) = (config.sample_rate as f32, config.channels as usize);
    let rec = std::env::var("MONZAIRE_AUDIO_REC").ok().and_then(|path| {
        let spec = hound::WavSpec { channels: 2, sample_rate: sr as u32, bits_per_sample: 32, sample_format: hound::SampleFormat::Float };
        let mut w = hound::WavWriter::create(&path, spec).ok()?;
        let (tx, rx) = std::sync::mpsc::channel::<Vec<f32>>();
        std::thread::spawn(move || {
            let mut since = 0usize;
            while let Ok(chunk) = rx.recv() {
                for s in &chunk {
                    let _ = w.write_sample(*s);
                }
                since += chunk.len();
                // The header kept up to date: the file is whole however the game quits
                if since > sr as usize * 2 {
                    since = 0;
                    let _ = w.flush();
                }
            }
            let _ = w.finalize();
        });
        info!("engine sound: recording to {path}");
        Some(tx)
    });
    let n_voices = voices.len();
    let mut mixer = Mixer {
        sr,
        clips,
        voices: voices.into_iter().map(|(clip, bus)| Voice { clip, bus, pos: 0.0, gain: 0.0, rate: 1.0, on: false, was_active: false, silent: 0.0 }).collect(),
        playing: Vec::new(),
        shared,
        targets: vec![Target::default(); n_voices],
        view_target: [1.0, 0.0],
        view: [1.0, 0.0],
        cutoff: sr,
        cutoff_target: sr,
        shelf: 0.0,
        shelf_target: 0.0,
        lp: Biquad::default(),
        hs: Biquad::default(),
        master: 0.0,
        master_target: 0.0,
        last_beat: 0,
        stale_s: 1.0,
        seed: 0x9E37_79B9,
        buses: [Vec::new(), Vec::new(), Vec::new()],
        rec,
    };
    let stream = device.build_output_stream(&config, move |out: &mut [f32], _| mixer.render(out, channels), |e| warn!("engine sound: {e}"), None);
    let Ok(stream) = stream else {
        warn!("engine sound: can't open the output");
        return;
    };
    let _ = stream.play();
    while !stop.load(Ordering::Relaxed) {
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The bank: what LibreCorsa's `Lc26SoundBank.update` decides each frame

/// LibreCorsa's `LoopGrid`: loops along an axis (rpm, boost, road speed), crossfaded with their neighbours at equal
/// power, or, with a gain table per loop, all sounding at once at their own gains
#[derive(Default)]
struct Grid {
    slots: Vec<usize>,
    keys: Vec<f32>,
    gains: Option<Vec<Table>>,
    throttles: Vec<Option<Table>>,
    rates: Vec<Option<Table>>,
    rpms: Vec<Option<Table>>,
    glide_x: f32,
    glide_target: f32,
    glide_tau: f32,
    glide_t: f32,
}

struct GridEntry {
    slot: usize,
    key: f32,
    gain: Option<Table>,
    throttle: Option<Table>,
    rate: Option<Table>,
    rpm: Option<Table>,
}

impl Grid {
    fn new(mut e: Vec<GridEntry>) -> Self {
        e.sort_by(|a, b| a.key.total_cmp(&b.key));
        let gains = (!e.is_empty() && e.iter().all(|x| x.gain.is_some())).then(|| e.iter().map(|x| x.gain.clone().unwrap()).collect());
        Grid {
            slots: e.iter().map(|x| x.slot).collect(),
            keys: e.iter().map(|x| x.key).collect(),
            throttles: e.iter().map(|x| x.throttle.clone()).collect(),
            rates: e.iter().map(|x| x.rate.clone()).collect(),
            rpms: e.iter().map(|x| x.rpm.clone()).collect(),
            gains,
            glide_tau: 0.02,
            glide_t: -1.0,
            ..default()
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn update(&mut self, tg: &mut [Target], x: f32, level: f32, pitched: bool, now: f32, tau: f32, pitch_tau: f32, throttle: Option<f32>, rpm: Option<f32>) {
        let n = self.keys.len();
        if n == 0 {
            return;
        }
        let silent = level <= 1e-4;
        self.glide_x = if self.glide_t < 0.0 || silent {
            x
        } else {
            self.glide_target + (self.glide_x - self.glide_target) * (-(now - self.glide_t).max(0.0) / self.glide_tau).exp()
        };
        self.glide_t = if silent { -1.0 } else { now };
        self.glide_target = x;
        self.glide_tau = pitch_tau;
        let mut i = 0;
        while i + 2 < n && x >= self.keys[i + 1] {
            i += 1;
        }
        let (lo, hi) = (i, (i + 1).min(n - 1));
        let raw_f = if hi == lo { 0.0 } else { ((x - self.keys[lo]) / (self.keys[hi] - self.keys[lo])).clamp(0.0, 1.0) };
        // A grid of a few wide anchors holds each alone only near it and blends over the middle 80 % of an interval
        let f = if pitched && n > 1 && n <= 6 { ((raw_f - 0.1) / 0.8).clamp(0.0, 1.0) } else { raw_f };
        for vi in 0..n {
            let mut w = match &self.gains {
                Some(g) => lerp_table(&g[vi], x),
                None if vi == lo => (f * FRAC_PI_2).cos(),
                None if vi == hi => (f * FRAC_PI_2).sin(),
                None => 0.0,
            };
            if self.gains.is_some() {
                if let (Some(t), Some(th)) = (&self.throttles[vi], throttle) {
                    w *= lerp_table(t, th);
                }
                if let (Some(t), Some(r)) = (&self.rpms[vi], rpm) {
                    w *= lerp_table(t, r);
                }
            }
            let rate_at = |x: f32| match &self.rates[vi] {
                Some(rt) => lerp_table(rt, x),
                None if pitched => (x / self.keys[vi]).clamp(0.25, 4.0),
                None => 1.0,
            };
            tg[self.slots[vi]] = Target { gain: w * level, rate: rate_at(x), tau, pitch_tau, wake_rate: rate_at(self.glide_x) };
        }
    }
}

/// A one-shot: its recording, and the level and pitch its event plays it at
#[derive(Clone, Copy)]
struct Shot {
    clip: usize,
    gain: f32,
    rate: f32,
}

#[derive(Default)]
struct Shift {
    manual: bool,
    clutch_s: Option<f32>,
    cut_s: Option<f32>,
    throttle_cut: bool,
    /// level, rise, hold, end (s)
    blip: Option<[f32; 4]>,
}

struct Backfire {
    trigger_gas: f32,
    max_gas: f32,
    min_rpm: f32,
    max_rpm: f32,
    throttle_gain: [Table; 2],
    chance: [f32; 2],
    jitter_st: [f32; 2],
}

struct Ambient {
    slot: usize,
    bodywork: bool,
    gain: Option<Table>,
    rate: Option<Table>,
    view: Option<[f32; 2]>,
}

/// One frame of the car, as `CarAudio` hands it to the bank
struct Inputs {
    rpm: f32,
    throttle: f32,
    pedal: f32,
    gear: i32,
    speed_kmh: f32,
    boost: f32,
    inside: bool,
    limiter_rpm: f32,
    skid: f32,
    skid_amount: f32,
    skid_rate: f32,
}

const UPSHIFT_S: f32 = 0.06;

// LibreCorsa's default exhaust pop tuning (`DEFAULT_POP_TUNING`)
const POP_DOWNSHIFT_GAIN: f32 = 0.42;
const POP_LIFT_GAIN: f32 = 0.4;
const POP_CRACKLE_GAIN: f32 = 0.28;
const POP_GAIN_JITTER: [f32; 2] = [0.88, 1.08];
const POP_PITCH: [f32; 2] = [0.95, 1.05];
const POP_DOWNSHIFT_DELAY: [f32; 2] = [0.04, 0.08];
const POP_COOLDOWN: [f32; 2] = [0.12, 0.18];
const POP_LIFT_COOLDOWN: f32 = 0.25;
const POP_MAX_BURST: u32 = 3;
const POP_BURST_GAP: [f32; 2] = [0.06, 0.15];
const POP_CRACKLE_RATE: f32 = 3.5;
const POP_LIFT_ON_DOWNSHIFT_S: f32 = 0.65;

#[derive(Resource)]
pub struct EngineSound {
    shared: Arc<Mutex<Shared>>,
    _runner: Runner,
    /// The settings' volume (0 while paused or muted)
    pub master: f32,
    targets: Vec<Target>,
    shots_out: Vec<ShotCmd>,
    /// [view][on, off], view 0 outside, 1 inside
    engine: [[Grid; 2]; 2],
    turbo_on: Grid,
    turbo_off: Grid,
    turbo_gained: bool,
    trans_on: Grid,
    trans_off: Grid,
    trans_gained: bool,
    skid: [Option<(usize, Option<f32>, Option<f32>)>; 2],
    tc: Option<usize>,
    wind: Option<Ambient>,
    rolling: Option<Ambient>,
    bodywork: Option<Ambient>,
    oneshots: HashMap<String, Vec<Shot>>,
    last_shot: HashMap<String, usize>,

    throttle_curve: [Table; 2],
    throttle_gain: [Option<(Table, Table)>; 2],
    flat: bool,
    load_filter: Option<(f32, f32, f32)>,
    rpm_range: [f32; 2],
    pop_min_rpm: f32,
    crackle_min_rpm: f32,
    downshift_pop_chance: f32,
    limiter_retrigger_s: f32,
    shift: Shift,
    backfire: Option<Backfire>,
    turbo_mix: Option<([f32; 2], f32, Option<f32>, Option<Table>)>,
    trans_mix: Option<(Table, [f32; 2], f32)>,

    now: f32,
    last_seen: f64,
    seed: u32,
    view_mix: f32,
    smooth_throttle: f32,
    primed: bool,
    prev_gear: i32,
    prev_throttle: f32,
    audio_rpm: f32,
    upshift_timer: f32,
    upshift_len: f32,
    downshift_timer: f32,
    cut_t: f32,
    blip_t: f32,
    lift_timer: f32,
    pop_cooldown: f32,
    limiter_cooldown: f32,
    backfire_armed: bool,
    prev_turbo_boost: f32,
    tc_level: f32,
    boost: f32,
    /// With `MONZAIRE_AUDIO_REC`: the inputs beside the recording (`<file>.csv`), to line the sound up with the physics
    log: Option<std::io::BufWriter<std::fs::File>>,
}

/// Read the bank's manifest in `disk_dir` and start the mixer on its loops (decoded on the mixer's thread)
pub fn start(_commands: &mut Commands, _assets: &AssetServer, _asset_dir: &str, disk_dir: &Path) -> Option<EngineSound> {
    let m: Value = serde_json::from_str(&std::fs::read_to_string(disk_dir.join("manifest.json")).ok()?).ok()?;
    if m["engine"]["ext"].as_array().is_none_or(|a| a.is_empty()) || m["engine"]["int"].as_array().is_none_or(|a| a.is_empty()) {
        return None;
    }
    let mut paths: Vec<PathBuf> = Vec::new();
    let mut clip_of = |file: &str| -> usize {
        let p = disk_dir.join(file);
        paths.iter().position(|q| *q == p).unwrap_or_else(|| {
            paths.push(p);
            paths.len() - 1
        })
    };
    let mut voices: Vec<(usize, Bus)> = Vec::new();
    let mut voice = |clip: usize, bus: Bus| -> usize {
        voices.push((clip, bus));
        voices.len() - 1
    };
    let arr = |v: &Value| v.as_array().cloned().unwrap_or_default();
    let view_pair = |v: &Value| -> Option<[f32; 2]> { v.is_object().then(|| [num(&v["ext"]).unwrap_or(0.0), num(&v["int"]).unwrap_or(0.0)]) };

    let mut engine: [[Grid; 2]; 2] = default();
    let mut rpms = Vec::new();
    for (vi, key, bus) in [(0, "ext", Bus::Ext), (1, "int", Bus::Int)] {
        for (li, layer) in [(0, "on"), (1, "off")] {
            let mut e = Vec::new();
            for x in arr(&m["engine"][key]).iter().filter(|x| x["layer"].as_str().unwrap_or("on") == layer) {
                let Some(file) = x["file"].as_str() else { continue };
                let rpm = num(&x["rpm"]).unwrap_or(5000.0);
                rpms.push(rpm);
                let slot = voice(clip_of(file), bus);
                e.push(GridEntry { slot, key: rpm, gain: table(&x["gain"]), throttle: table(&x["throttle"]), rate: table(&x["rate"]), rpm: None });
            }
            engine[vi][li] = Grid::new(e);
        }
    }
    let mut loops = |list: &Value, layer: &str, axis: &str| -> Grid {
        let mut e = Vec::new();
        for x in arr(list).iter().filter(|x| x["layer"].as_str().unwrap_or("on") == layer) {
            let Some(file) = x["file"].as_str() else { continue };
            let slot = voice(clip_of(file), Bus::Main);
            e.push(GridEntry { slot, key: num(&x[axis]).unwrap_or(1.0), gain: table(&x["gain"]), throttle: table(&x["throttle"]), rate: table(&x["rate"]), rpm: table(&x["rpm"]) });
        }
        Grid::new(e)
    };
    let turbo_on = loops(&m["turbo"], "on", "boost");
    let turbo_off = loops(&m["turbo"], "off", "boost");
    let trans_on = loops(&m["transmission"], "on", "drivetrainSpeed");
    let trans_off = loops(&m["transmission"], "off", "drivetrainSpeed");
    let gained = |list: &Value| arr(list).iter().any(|x| x["gain"].is_array());
    let mut skid = [None, None];
    for (vi, key, bus) in [(0, "ext", Bus::Ext), (1, "int", Bus::Int)] {
        if let Some(file) = m["skid"][key]["file"].as_str() {
            skid[vi] = Some((voice(clip_of(file), bus), num(&m["skid"][key]["gain"]), num(&m["skid"][key]["rate"])));
        }
    }
    let tc = m["tractionControl"]["file"].as_str().map(|f| voice(clip_of(f), Bus::Main));
    let mut ambient = |v: &Value, bodywork: bool| -> Option<Ambient> {
        let file = v["file"].as_str()?;
        Some(Ambient { slot: voice(clip_of(file), Bus::Main), bodywork, gain: table(&v["gain"]), rate: table(&v["rate"]), view: view_pair(&v["view"]) })
    };
    let wind = ambient(&m["wind"], false);
    let rolling = ambient(&m["tyreRolling"], false);
    let bodywork = ambient(&m["bodywork"], true);
    let mut oneshots: HashMap<String, Vec<Shot>> = HashMap::new();
    for x in arr(&m["oneshots"]) {
        let (Some(role), Some(file)) = (x["role"].as_str(), x["file"].as_str()) else { continue };
        let shot = Shot { clip: clip_of(file), gain: num(&x["gain"]).unwrap_or(1.0), rate: num(&x["rate"]).unwrap_or(1.0) };
        oneshots.entry(role.to_string()).or_default().push(shot);
    }

    let curve = |k: &str| table(&m["throttleCurve"][k]).unwrap_or_default();
    let tgain = |k: &str| Some((table(&m["throttleGain"][k]["on"])?, table(&m["throttleGain"][k]["off"])?));
    let lo = rpms.iter().copied().fold(f32::MAX, f32::min);
    let hi = rpms.iter().copied().fold(0.0, f32::max);
    let s = &m["shift"];
    let shift = Shift {
        manual: s["style"].as_str() == Some("manual"),
        clutch_s: num(&s["clutchS"]),
        cut_s: num(&s["cutS"]),
        throttle_cut: s["throttleCut"].as_bool() == Some(true),
        blip: s["blip"].is_object().then(|| ["level", "riseS", "holdS", "endS"].map(|k| num(&s["blip"][k]).unwrap_or(0.0))),
    };
    let b = &m["backfire"];
    let backfire = b.is_object().then(|| Backfire {
        trigger_gas: num(&b["triggerGas"]).unwrap_or(0.8),
        max_gas: num(&b["maxGas"]).unwrap_or(0.1),
        min_rpm: num(&b["minRpm"]).unwrap_or(0.0),
        max_rpm: num(&b["maxRpm"]).unwrap_or(f32::MAX),
        throttle_gain: [table(&b["throttleGain"]["ext"]).unwrap_or(vec![(0.0, 1.0)]), table(&b["throttleGain"]["int"]).unwrap_or(vec![(0.0, 1.0)])],
        chance: [num(&b["chance"]["ext"]).unwrap_or(1.0), num(&b["chance"]["int"]).unwrap_or(1.0)],
        jitter_st: [num(&b["pitchJitterSt"]["ext"]).unwrap_or(0.0), num(&b["pitchJitterSt"]["int"]).unwrap_or(0.0)],
    });
    let tm = &m["turboMix"];
    let turbo_mix = tm.is_object().then(|| (view_pair(&tm["view"]).unwrap_or([1.0, 1.0]), num(&tm["maxBoost"]).unwrap_or(2.0), num(&tm["bovBelow"]), table(&tm["bovThrottle"])));
    let xm = &m["transmissionMix"];
    let trans_mix = xm.is_object().then(|| (table(&xm["throttleGain"]).unwrap_or(vec![(0.0, 1.0)]), view_pair(&xm["view"]).unwrap_or([1.0, 1.0]), num(&xm["maxSpeed"]).unwrap_or(350.0)));
    let lf = &m["loadFilter"];

    let shared = Arc::new(Mutex::new(Shared { targets: vec![Target::default(); voices.len()], view: [1.0, 0.0], cutoff_hz: 1e9, master: 0.0, ..default() }));
    let stop = Arc::new(AtomicBool::new(false));
    let n = voices.len();
    {
        let (shared, stop) = (shared.clone(), stop.clone());
        std::thread::Builder::new().name("engine-sound".into()).spawn(move || run_mixer(shared, paths, voices, stop)).ok()?;
    }
    info!("engine sound: {} ({} loops)", m["source"].as_str().unwrap_or("?"), n);
    Some(EngineSound {
        shared,
        _runner: Runner { stop },
        master: 0.9,
        targets: vec![Target::default(); n],
        shots_out: Vec::new(),
        engine,
        turbo_gained: tm.is_object() && gained(&m["turbo"]),
        turbo_on,
        turbo_off,
        trans_gained: xm.is_object() && gained(&m["transmission"]),
        trans_on,
        trans_off,
        skid,
        tc,
        wind,
        rolling,
        bodywork,
        oneshots,
        last_shot: HashMap::new(),
        throttle_curve: [curve("ext"), curve("int")],
        throttle_gain: [tgain("ext"), tgain("int")],
        flat: m["flatEngine"].as_bool() == Some(true),
        load_filter: lf.is_object().then(|| (num(&lf["coastHz"]).unwrap_or(800.0), num(&lf["loadHz"]).unwrap_or(8000.0), num(&lf["tauS"]).unwrap_or(0.025))),
        rpm_range: [num(&m["rpmFloor"]).unwrap_or(lo * 0.75), hi * 1.35],
        pop_min_rpm: num(&m["lift"]["popMinRpm"]).unwrap_or(8500.0),
        crackle_min_rpm: num(&m["lift"]["crackleMinRpm"]).unwrap_or(9000.0),
        downshift_pop_chance: num(&m["lift"]["downshiftPopChance"]).unwrap_or(0.5),
        limiter_retrigger_s: num(&m["limiterRetriggerS"]).unwrap_or(0.9),
        shift,
        backfire,
        turbo_mix,
        trans_mix,
        now: 0.0,
        last_seen: -1.0,
        seed: 0x2545_F491,
        view_mix: 0.0,
        smooth_throttle: 0.0,
        primed: false,
        prev_gear: 0,
        prev_throttle: 0.0,
        audio_rpm: 0.0,
        upshift_timer: 0.0,
        upshift_len: UPSHIFT_S,
        downshift_timer: 0.0,
        cut_t: f32::INFINITY,
        blip_t: -1.0,
        lift_timer: 0.0,
        pop_cooldown: 0.0,
        limiter_cooldown: 0.0,
        backfire_armed: false,
        prev_turbo_boost: 0.0,
        tc_level: 0.0,
        boost: 0.0,
        log: std::env::var("MONZAIRE_AUDIO_REC").ok().and_then(|p| std::fs::File::create(format!("{p}.csv")).ok()).map(std::io::BufWriter::new),
    })
}

impl EngineSound {
    fn rand(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed >> 8) as f32 / (1u32 << 24) as f32
    }

    fn range(&mut self, r: [f32; 2]) -> f32 {
        r[0] + self.rand() * (r[1] - r[0]).max(0.0)
    }

    /// One of the role's recordings (not the last one played), at the level and pitch asked times its event's own
    fn play(&mut self, role: &str, gain: f32, when: f32, rate: f32) -> bool {
        let key = if !self.oneshots.contains_key(role) && role == "pop_ext" { "backfire_ext" } else { role };
        let Some(len) = self.oneshots.get(key).map(Vec::len).filter(|&l| l > 0) else { return false };
        let mut idx = (self.rand() * len as f32) as usize % len;
        if len > 1 && self.last_shot.get(key) == Some(&idx) {
            idx = (idx + 1 + (self.rand() * (len - 1) as f32) as usize) % len;
        }
        self.last_shot.insert(key.to_string(), idx);
        let shot = self.oneshots[key][idx];
        self.shots_out.push(ShotCmd { clip: shot.clip, gain: gain * shot.gain, rate: rate * shot.rate, delay: when });
        true
    }

    fn pop(&mut self, role: &str, base: f32, when: f32) {
        let gain = base * self.range(POP_GAIN_JITTER);
        let rate = self.range(POP_PITCH);
        self.play(role, gain, when, rate);
    }

    fn per_view(&self, levels: [f32; 2]) -> f32 {
        levels[0] * (self.view_mix * FRAC_PI_2).cos() + levels[1] * (self.view_mix * FRAC_PI_2).sin()
    }

    /// `Lc26SoundBank.update`; returns the engine filter's cutoff (Hz) and shelf (dB)
    fn step(&mut self, inp: &Inputs, dt: f32) -> (f32, f32) {
        let now = self.now;
        let tau = 0.03;
        let view_name = if inp.inside { "int" } else { "ext" };
        self.view_mix += ((inp.inside as u8 as f32) - self.view_mix) * (dt / 0.12).min(1.0);

        // Pedal smoothing: fast attack, slower release; as it is for a bank that hears its source's throttle directly
        let thr = inp.throttle.clamp(0.0, 1.0);
        let direct = self.shift.throttle_cut && !self.shift.manual;
        let k = match self.load_filter {
            Some((_, _, t)) => 1.0 / t.max(0.005),
            None if thr > self.smooth_throttle => 18.0,
            None => 10.0,
        };
        if direct {
            self.smooth_throttle = thr;
        } else {
            self.smooth_throttle += (thr - self.smooth_throttle) * (dt * k).min(1.0);
        }
        let foot = inp.pedal.clamp(0.0, 1.0);
        if !self.primed {
            self.primed = true;
            self.prev_gear = inp.gear;
            self.prev_throttle = foot;
        }

        // Gear change, between forward gears only
        let manual = self.shift.manual;
        if inp.gear != self.prev_gear {
            if self.prev_gear > 0 && inp.gear > 0 {
                let up = inp.gear > self.prev_gear;
                if direct {
                    self.play(&format!("gear_{}_{view_name}", if up { "up" } else { "down" }), 1.0, 0.0, 1.0);
                    if up {
                        self.upshift_len = self.shift.cut_s.unwrap_or(UPSHIFT_S);
                        self.upshift_timer = self.upshift_len;
                        self.cut_t = 0.0;
                        self.downshift_timer = 0.0;
                        self.blip_t = -1.0;
                    } else {
                        self.upshift_timer = 0.0;
                        self.cut_t = f32::INFINITY;
                        self.blip_t = 0.0;
                        self.downshift_timer = self.shift.blip.map(|b| b[3]).unwrap_or(0.0);
                    }
                } else if up {
                    self.upshift_len = if manual { self.shift.clutch_s.unwrap_or(0.25) } else { self.shift.cut_s.unwrap_or(UPSHIFT_S) };
                    self.upshift_timer = self.upshift_len;
                    self.downshift_timer = 0.0;
                    if !manual {
                        self.play("gear_up", 0.58, 0.0, 1.0);
                        self.play("shift_cut", if inp.inside { 0.42 } else { 0.28 }, 0.0, 1.0);
                    }
                } else {
                    self.downshift_timer = 0.085;
                    self.upshift_timer = 0.0;
                    if !manual {
                        self.play("gear_down", 0.55, 0.0, 1.0);
                    }
                    // The blip on the overrun: unburnt fuel bangs in the exhaust and the crackle carries on
                    if self.downshift_pop_chance > 0.0 && inp.throttle < 0.2 && inp.rpm > self.pop_min_rpm {
                        self.lift_timer = self.lift_timer.max(POP_LIFT_ON_DOWNSHIFT_S);
                        if self.pop_cooldown == 0.0 && self.rand() < self.downshift_pop_chance {
                            let delay = self.range(POP_DOWNSHIFT_DELAY);
                            self.pop(if inp.inside { "backfire_int" } else { "pop_ext" }, POP_DOWNSHIFT_GAIN, delay);
                            self.pop_cooldown = self.range(POP_COOLDOWN);
                        }
                    }
                }
            }
            self.prev_gear = inp.gear;
        }
        self.upshift_timer = (self.upshift_timer - dt).max(0.0);
        self.downshift_timer = (self.downshift_timer - dt).max(0.0);

        // The revs heard: a fast slew through a shift, ~25 ms smoothing elsewhere
        let rpm_top = self.rpm_range[1].max(inp.limiter_rpm * 1.05);
        let target_rpm = inp.rpm.max(self.rpm_range[0]).min(rpm_top);
        let shifting = self.upshift_timer > 0.0 || self.downshift_timer > 0.0;
        if self.audio_rpm == 0.0 || direct {
            self.audio_rpm = target_rpm;
        } else if shifting && !manual {
            let max_slew = (rpm_top - self.rpm_range[0]).max(4000.0) * 12.0 * dt;
            let diff = target_rpm - self.audio_rpm;
            self.audio_rpm += diff.signum() * diff.abs().min(max_slew);
        } else {
            self.audio_rpm += (target_rpm - self.audio_rpm) * (dt / 0.025).min(1.0);
        }
        let rpm = self.audio_rpm;
        let pitch_tau = if shifting || direct { 0.006 } else { 0.02 };

        // The up-shift's cut and the down-shift's blip
        let (mut on_scale, mut off_scale, mut clutch_load) = (1.0f32, 1.0f32, 1.0f32);
        if direct {
        } else if self.upshift_timer > 0.0 && manual {
            let p = 1.0 - self.upshift_timer / self.upshift_len;
            clutch_load = if p < 0.65 { 0.0 } else { (p - 0.65) / 0.35 };
        } else if self.upshift_timer > 0.0 {
            let p = 1.0 - self.upshift_timer / self.upshift_len;
            if p < 0.4 {
                (on_scale, off_scale) = (0.55, 0.75);
            } else {
                let reg = (p - 0.4) / 0.6;
                on_scale = 0.55 + 0.5 * (reg * FRAC_PI_2).sin();
                off_scale = 0.75 + 0.25 * reg;
            }
        }
        let blip_throttle = if direct {
            match self.shift.blip {
                Some([level, rise, hold, end]) if self.blip_t >= 0.0 => {
                    let t = self.blip_t + dt / 2.0;
                    if t >= end {
                        0.0
                    } else if t < rise {
                        level * t / rise.max(1e-6)
                    } else if t < hold {
                        level
                    } else {
                        level * (1.0 - (t - hold) / (end - hold).max(1e-6))
                    }
                }
                _ => 0.0,
            }
        } else if self.downshift_timer > 0.0 {
            ((1.0 - self.downshift_timer / 0.085) * std::f32::consts::PI).sin() * 0.78
        } else {
            0.0
        };
        if self.blip_t >= 0.0 {
            self.blip_t = if self.blip_t + dt > self.shift.blip.map(|b| b[3]).unwrap_or(0.0) { -1.0 } else { self.blip_t + dt };
        }
        let cut_on = direct && self.cut_t < self.shift.cut_s.unwrap_or(UPSHIFT_S);
        if direct {
            self.cut_t += dt;
        }
        let eff = if cut_on { 0.0 } else { self.smooth_throttle.max(blip_throttle) * clutch_load };

        // The exhaust's low-pass opens with the revs and the load (none for a bank with its source's own mix)
        let rpm_norm = ((rpm - self.rpm_range[0]) / (rpm_top - self.rpm_range[0]).max(1000.0)).clamp(0.0, 1.0);
        let cutoff = if self.flat {
            1e9
        } else if let Some((coast, load, _)) = self.load_filter {
            coast * (load / coast).powf(eff.clamp(0.0, 1.0))
        } else {
            3200.0 + rpm_norm * 6800.0 + eff * 3800.0
        };
        let shelf = if self.flat { 0.0 } else { -1.5 + rpm_norm * 5.0 * (0.4 + 0.6 * eff) };

        // The engine's layers, per view
        let engine_tau = if direct {
            0.006
        } else if shifting {
            0.012
        } else {
            tau
        };
        for view in 0..2 {
            let onness = lerp_table(&self.throttle_curve[view], eff);
            let (w_on, w_off) = match &self.throttle_gain[view] {
                Some((on, off)) => (lerp_table(on, eff), lerp_table(off, eff)),
                None => ((onness * FRAC_PI_2).sin(), (onness * FRAC_PI_2).cos()),
            };
            let view_level = if view == 1 { self.view_mix } else { 1.0 - self.view_mix };
            let active = view_level > 0.002;
            let [on, off] = &mut self.engine[view];
            on.update(&mut self.targets, rpm, if active { w_on * on_scale } else { 0.0 }, true, now, engine_tau, pitch_tau, Some(eff), None);
            off.update(&mut self.targets, rpm, if active { w_off * off_scale } else { 0.0 }, true, now, engine_tau, pitch_tau, Some(eff), None);
        }

        // Turbo
        let onness_ext = lerp_table(&self.throttle_curve[0], eff);
        let boost = inp.boost.max(0.0);
        if let (true, Some((view, max_boost, bov_below, bov_throttle))) = (self.turbo_gained, self.turbo_mix.clone()) {
            let x = boost.min(max_boost);
            let level = self.per_view(view);
            self.turbo_on.update(&mut self.targets, x, level, false, now, tau, 0.02, Some(eff), None);
            if let Some(below) = bov_below {
                if self.prev_turbo_boost >= below && x < below {
                    let g = bov_throttle.as_ref().map(|t| lerp_table(t, eff)).unwrap_or(1.0);
                    if g > 1e-3 {
                        self.play(&format!("blowoff_{view_name}"), g, 0.0, 1.0);
                    }
                }
            }
            self.prev_turbo_boost = x;
        } else {
            let fade = (boost / 0.25).min(1.0) * (0.35 + 0.65 * (boost / 2.2).min(1.0));
            self.turbo_on.update(&mut self.targets, boost, fade * (onness_ext * FRAC_PI_2).sin(), false, now, tau, 0.02, None, None);
            self.turbo_off.update(&mut self.targets, boost, fade * (onness_ext * FRAC_PI_2).cos(), false, now, tau, 0.02, None, None);
        }

        // Transmission whine by road speed
        if let (true, Some((tg, view, max_speed))) = (self.trans_gained, self.trans_mix.clone()) {
            let speed = inp.speed_kmh.clamp(0.0, max_speed);
            let level = lerp_table(&tg, eff) * self.per_view(view);
            self.trans_on.update(&mut self.targets, speed, level, true, now, tau, 0.02, Some(eff), Some(rpm));
        } else {
            let ds = inp.speed_kmh.clamp(0.0, 300.0);
            let min_ds = self.trans_on.keys.first().copied().unwrap_or(20.0);
            let fade = (ds / (min_ds * 0.45).max(20.0)).min(1.0);
            let axis = ds.max(25.0);
            self.trans_on.update(&mut self.targets, axis, fade * (onness_ext * FRAC_PI_2).sin(), true, now, tau, 0.02, None, None);
            self.trans_off.update(&mut self.targets, axis, fade * (onness_ext * FRAC_PI_2).cos(), true, now, tau, 0.02, None, None);
        }

        // The source's own backfire: one per lift from the pedal at its trigger down to its maximum
        if let Some(bf) = &self.backfire {
            let v = inp.inside as usize;
            let (trigger, max_gas, min_rpm, max_rpm, chance, jitter) = (bf.trigger_gas, bf.max_gas, bf.min_rpm, bf.max_rpm, bf.chance[v], bf.jitter_st[v]);
            let level = lerp_table(&bf.throttle_gain[v], foot);
            if foot >= trigger {
                self.backfire_armed = true;
            } else if self.backfire_armed && foot <= max_gas {
                self.backfire_armed = false;
                if rpm >= min_rpm && rpm <= max_rpm && self.rand() < chance {
                    let rate = if jitter > 0.0 { 2f32.powf((2.0 * self.rand() - 1.0) * jitter / 12.0) } else { 1.0 };
                    self.play(&format!("backfire_{view_name}"), level, 0.0, rate);
                }
            }
        }

        // Lift-off: the blow-off and the overrun's pops, then its crackle
        self.pop_cooldown = (self.pop_cooldown - dt).max(0.0);
        let lifted = self.prev_throttle > 0.55 && foot < 0.15;
        if lifted && boost > 0.8 {
            self.play("blowoff", 0.35 * (boost / 2.0).min(1.0), 0.0, 1.0);
        }
        if lifted && self.backfire.is_none() {
            self.lift_timer = 0.9;
            if rpm > self.pop_min_rpm && self.pop_cooldown == 0.0 {
                let role = if inp.inside {
                    "backfire_int"
                } else if self.rand() < 0.5 {
                    "backfire_ext"
                } else {
                    "pop_ext"
                };
                let count = 1 + (self.rand() * POP_MAX_BURST as f32) as u32;
                let mut delay = 0.0;
                for _ in 0..count.min(POP_MAX_BURST) {
                    self.pop(role, POP_LIFT_GAIN, delay);
                    delay += self.range(POP_BURST_GAP);
                }
                self.pop_cooldown = POP_LIFT_COOLDOWN;
            }
        }
        self.lift_timer = (self.lift_timer - dt).max(0.0);
        if self.backfire.is_none() && self.lift_timer > 0.0 && foot < 0.1 && rpm > self.crackle_min_rpm && self.pop_cooldown == 0.0 && self.rand() < dt * POP_CRACKLE_RATE {
            self.pop(if inp.inside { "backfire_int" } else { "pop_ext" }, POP_CRACKLE_GAIN, 0.0);
            self.pop_cooldown = self.range(POP_COOLDOWN);
        }
        self.prev_throttle = foot;

        // Tyre skid, per view, and the traction control's cut (the physics doesn't report it: silent)
        for view in 0..2 {
            let Some((slot, gain, rate)) = self.skid[view] else { continue };
            let view_level = if view == 1 { self.view_mix } else { 1.0 - self.view_mix };
            let level = match gain {
                Some(g) => inp.skid_amount * g,
                None => inp.skid,
            };
            self.targets[slot] = Target { gain: if view_level > 0.002 { level } else { 0.0 }, rate: inp.skid_rate * rate.unwrap_or(1.0), tau: 0.05, pitch_tau: 0.02, wake_rate: inp.skid_rate };
        }
        self.tc_level -= self.tc_level * (dt / 0.12).min(1.0);
        if let Some(slot) = self.tc {
            self.targets[slot] = Target { gain: self.tc_level * 0.35, ..default() };
        }

        // Ambient loops: by their own curves, or the wind by the square of the speed, the tyres rolling, the bodywork
        let speed_share = (inp.speed_kmh / 300.0).clamp(0.0, 1.0);
        let roll_share = (inp.speed_kmh / 200.0).clamp(0.0, 1.0);
        let vm = self.view_mix;
        let fallback = [
            (0.45 * speed_share * speed_share * (0.6 + 0.4 * vm), 0.8 + 0.35 * speed_share, 0.08),
            (0.3 * roll_share.powf(0.8) * (1.0 - 0.3 * vm), (0.55 + 0.75 * (inp.speed_kmh / 250.0)).clamp(0.5, 1.5), 0.08),
            (0.0, 1.0, 0.05),
        ];
        for (i, a) in [&self.wind, &self.rolling, &self.bodywork].into_iter().enumerate() {
            let Some(a) = a else { continue };
            let t = match &a.gain {
                Some(g) => {
                    let x = if a.bodywork { 0.0 } else { inp.speed_kmh.max(0.0) };
                    let view = a.view.map(|v| v[0] * (vm * FRAC_PI_2).cos() + v[1] * (vm * FRAC_PI_2).sin()).unwrap_or(1.0);
                    let rate = a.rate.as_ref().map(|r| lerp_table(r, x)).unwrap_or(1.0);
                    Target { gain: lerp_table(g, x) * view, rate, tau: fallback[i].2, pitch_tau: 0.02, wake_rate: rate }
                }
                None => Target { gain: fallback[i].0, rate: fallback[i].1, tau: fallback[i].2, pitch_tau: 0.02, wake_rate: fallback[i].1 },
            };
            self.targets[a.slot] = t;
        }

        // The limiter's bounce, retriggered while held on it
        self.limiter_cooldown = (self.limiter_cooldown - dt).max(0.0);
        if rpm >= inp.limiter_rpm - 60.0 && thr > 0.9 && self.limiter_cooldown == 0.0 {
            if !self.play(&format!("limiter_{view_name}"), 1.0, 0.0, 1.0) {
                self.play("limiter", if inp.inside { 0.3 } else { 0.18 }, 0.0, 1.0);
            }
            self.limiter_cooldown = self.limiter_retrigger_s;
        }
        (cutoff, shelf)
    }
}

/// The car's sound from the physics, every frame of driving
pub fn update(time: Res<Time>, sound: Option<ResMut<EngineSound>>, car: Res<crate::CarState>, cam: Res<crate::CameraMode>) {
    let Some(mut s) = sound else { return };
    let dt = time.delta_secs().clamp(0.0, 0.1);
    // Back after a gap (pause, menu): the gear and pedal as they are now, no shift or lift heard from before it
    let t = time.elapsed_secs_f64();
    if s.last_seen < 0.0 || t - s.last_seen > 0.3 {
        s.primed = false;
    }
    s.last_seen = t;
    s.now += dt;
    let inside = matches!(*cam, crate::CameraMode::Cockpit | crate::CameraMode::TCam | crate::CameraMode::Nose);
    if !(car.rpm.is_finite() && car.throttle.is_finite() && car.speed_ms.is_finite()) {
        return;
    }
    let speed_kmh = car.speed_ms.abs() * 3.6;
    let thr = car.throttle.clamp(0.0, 1.0);
    // Turbo boost (bar over the atmosphere), which the physics doesn't report: spooling with load and revs
    let spool = 1.6 * thr * ((car.rpm - 2500.0) / 3000.0).clamp(0.0, 1.0);
    let k = if spool > s.boost { dt / 0.35 } else { dt / 0.12 };
    s.boost += (spool - s.boost) * k.min(1.0);
    // The tyres' squeal: the most sliding wheel on the ground, past the grip's peak, coming in early (the recordings
    // are a full skid), as `CarAudio.tyreSqueal` hands it to the bank
    let slide = car.wheels.iter().filter(|w| w.grounded).map(|w| w.combined_slip).fold(0.0, f32::max);
    let amp = ((slide - 0.85) * 1.6).clamp(0.0, 1.0) * (car.speed_ms.abs() * 0.08).min(1.0);
    let inp = Inputs {
        rpm: car.rpm,
        throttle: thr,
        pedal: thr,
        gear: car.gear,
        speed_kmh,
        boost: s.boost,
        inside,
        limiter_rpm: if car.limiter_rpm > 1000.0 { car.limiter_rpm } else { 12000.0 },
        skid: 0.55 * amp.sqrt(),
        skid_amount: amp.sqrt(),
        skid_rate: 0.85 + 0.25 * (1.12 - 0.3 * (slide - 1.0).max(0.0)).clamp(0.55, 1.15),
    };
    let (cutoff, shelf) = s.step(&inp, dt);
    let (now, audio_rpm) = (s.now, s.audio_rpm);
    if let Some(log) = s.log.as_mut() {
        use std::io::Write;
        let _ = writeln!(log, "{now:.3},{:.0},{audio_rpm:.0},{},{thr:.2},{speed_kmh:.1},{}", car.rpm, car.gear, inside as u8);
    }
    let view = [(s.view_mix * FRAC_PI_2).cos(), (s.view_mix * FRAC_PI_2).sin()];
    let master = s.master;
    let shots = std::mem::take(&mut s.shots_out);
    if let Ok(mut sh) = s.shared.lock() {
        sh.targets.copy_from_slice(&s.targets);
        sh.shots.extend(shots);
        sh.view = view;
        sh.cutoff_hz = cutoff;
        sh.shelf_db = shelf;
        sh.master = master;
        sh.beat = sh.beat.wrapping_add(1);
    }
}
