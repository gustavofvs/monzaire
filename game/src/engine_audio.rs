//! The cars' own sound, played as LibreCorsa plays it: a port of its sound bank player (`Lc26SoundBank` in
//! LibreCorsa's `src/lib/sim/lc26-audio.ts`, its granular engine `granular-engine.ts`, the inputs `CarAudio.ts` gives
//! it, and the other cars' positional sound `opponent-audio.ts`; AGPL-3.0), on a mixer of its own.
//!
//! The bank is the folder LibreCorsa's converter writes (`scripts/audio/port_ac_bank.py`: an Assetto Corsa car's FMOD
//! `.bank` turned into loops and one-shots with a `manifest.json`), kept in the user data folder with the car. Every
//! frame each of its loops gets a level and a pitch from the physics:
//!  - the engine: "on" and "off" layers, outside and inside (crossfaded with the camera), each loop at its own gain
//!    over rpm and throttle and its own pitch where the bank carries its source's mix, else anchors crossfaded at
//!    equal power; or, for a bank of recorded rev sweeps, played cycle by cycle (the granular engine); rpm-band shots
//!  - the gearbox: the up-shift's cut and quick fall of the revs, the down-shift's blip, the gear one-shots; the
//!    limiter; lift-off pops and crackle or the source's own backfire; the blow-off on the turbo's real boost
//!  - transmission by road speed or the driveshafts (with its recordings' live EQ), gear whine and the straight-cut
//!    pairs' mesh, the electric machine, turbo, tyre skid from each wheel's slip and load, traction control's cut and
//!    its release, wind, tyres rolling and bodywork, the engine's low-pass and shelf and each view's tone
//!  - the rivals: the nearest eight, each its outside loops from its revs and pedal, from behind or ahead (the cone),
//!    placed around the camera (equal-power panning, inverse distance, air absorption, Doppler), its tyres and touches
//!
//! The mixer (cpal, its own thread) glides every level, pitch and filter to the frame's targets as Web Audio's
//! `setTargetAtTime` does, so nothing steps at the frame rate. `MONZAIRE_AUDIO_REC=<file.wav>` also writes what it
//! plays to a WAV (at full level even when muted) and the inputs beside it to `<file.wav>.csv`.

use bevy::prelude::*;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use serde_json::Value;
use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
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

fn arr(v: &Value) -> Vec<Value> {
    v.as_array().cloned().unwrap_or_default()
}

fn view_pair(v: &Value) -> Option<[f32; 2]> {
    v.is_object().then(|| [num(&v["ext"]).unwrap_or(0.0), num(&v["int"]).unwrap_or(0.0)])
}

fn clamp01(x: f32) -> f32 {
    if x.is_finite() { x.clamp(0.0, 1.0) } else { 0.0 }
}

struct Rng(u32);

impl Rng {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1u32 << 24) as f32
    }
    fn range(&mut self, r: [f32; 2]) -> f32 {
        r[0] + self.next() * (r[1] - r[0]).max(0.0)
    }
}

// =================================================================================================================
// The mixer: buses with filter chains, loops, one-shots and the granular engine, on the audio thread

/// Where a recording comes from: a file of the bank, or a sound the mixer makes (as LibreCorsa makes its noise)
#[derive(Clone, PartialEq)]
enum ClipSrc {
    File(PathBuf),
    /// Pink noise band-passed at 950 Hz (a rival's skid on a bank without a skid recording)
    SkidNoise,
    /// A contact scrape with its thud under it, at three lengths
    Scrape(u8),
}

/// A recording, stereo interleaved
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
    fn mono(&self) -> Vec<f32> {
        self.data.chunks(2).map(|c| c[0]).collect()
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
    stereo(&raw, channels, rate)
}

fn stereo(raw: &[f32], channels: usize, rate: f32) -> Option<Clip> {
    if channels == 0 || raw.len() / channels < 2 {
        return None;
    }
    let frames = raw.len() / channels;
    let mut data = Vec::with_capacity(frames * 2);
    for f in 0..frames {
        let l = raw[f * channels];
        data.extend([l, if channels > 1 { raw[f * channels + 1] } else { l }]);
    }
    Some(Clip { data, frames, rate })
}

/// LibreCorsa's `pinkNoise`
fn pink_noise(sr: f32, seconds: f32, rng: &mut Rng) -> Vec<f32> {
    let (mut b0, mut b1, mut b2) = (0.0f32, 0.0f32, 0.0f32);
    (0..(sr * seconds) as usize)
        .map(|_| {
            let w = rng.next() * 2.0 - 1.0;
            b0 = 0.99765 * b0 + w * 0.099046;
            b1 = 0.963 * b1 + w * 0.2965164;
            b2 = 0.57 * b2 + w * 1.0526913;
            (b0 + b1 + b2 + w * 0.1848) * 0.11
        })
        .collect()
}

fn make_clip(src: &ClipSrc, sr: f32, rng: &mut Rng) -> Option<Clip> {
    match src {
        ClipSrc::File(p) => decode(p),
        ClipSrc::SkidNoise => {
            let mut bp = Biquad::default();
            bp.bandpass(950.0, 2.2, sr);
            let x: Vec<f32> = pink_noise(sr, 3.0, rng).into_iter().map(|s| bp.run(0, s)).collect();
            stereo(&x, 1, sr)
        }
        ClipSrc::Scrape(k) => {
            // `OpponentVoice.scrape` at intensity 0.45 / 0.75 / 1 (the level is scaled to the touch when played): a
            // band-passed noise burst, 8 ms up then decaying, and a thud falling from 95 to 45 Hz
            let intensity = [0.45, 0.75, 1.0][*k as usize % 3];
            let len = 0.18 + 0.25 * intensity;
            let n = ((len + 0.3) * sr) as usize;
            let noise = pink_noise(sr, len + 0.3, rng);
            let mut bp = Biquad::default();
            bp.bandpass(1400.0 + rng.next() * 900.0, 1.3, sr);
            let rate = 0.8 + rng.next() * 0.5;
            let mut phase = 0.0f32;
            let x: Vec<f32> = (0..n)
                .map(|i| {
                    let t = i as f32 / sr;
                    let src = noise[((i as f32 * rate) as usize).min(noise.len() - 1)];
                    let env = if t < 0.008 { 1.6 * t / 0.008 } else if t < 0.03 { 1.6 } else { 1.6 * (-(t - 0.03) / (len / 3.0)).exp() };
                    let hz = if t < 0.12 { 95.0 * (45.0f32 / 95.0).powf(t / 0.12) } else { 45.0 };
                    phase += TAU * hz / sr;
                    let thud = if t < 0.01 { 0.9 } else { 0.9 * (-(t - 0.01) / 0.04).exp() };
                    (bp.run(0, src) * env + phase.sin() * thud) / intensity
                })
                .collect();
            stereo(&x, 1, sr)
        }
    }
}

/// An RBJ biquad on two channels, its kinds as Web Audio's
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
    fn w(hz: f32, sr: f32) -> f32 {
        TAU * (hz / sr).clamp(1e-5, 0.49)
    }
    /// Low-pass, its Q in dB (as Web Audio reads a low-pass's)
    fn lowpass(&mut self, hz: f32, q_db: f32, sr: f32) {
        let w = Self::w(hz, sr);
        let (c, alpha) = (w.cos(), w.sin() / (2.0 * 10f32.powf(q_db / 20.0)));
        self.set((1.0 - c) / 2.0, 1.0 - c, (1.0 - c) / 2.0, 1.0 + alpha, -2.0 * c, 1.0 - alpha);
    }
    fn highpass(&mut self, hz: f32, q_db: f32, sr: f32) {
        let w = Self::w(hz, sr);
        let (c, alpha) = (w.cos(), w.sin() / (2.0 * 10f32.powf(q_db / 20.0)));
        self.set((1.0 + c) / 2.0, -(1.0 + c), (1.0 + c) / 2.0, 1.0 + alpha, -2.0 * c, 1.0 - alpha);
    }
    fn bandpass(&mut self, hz: f32, q: f32, sr: f32) {
        let w = Self::w(hz, sr);
        let (c, alpha) = (w.cos(), w.sin() / (2.0 * q.max(1e-4)));
        self.set(alpha, 0.0, -alpha, 1.0 + alpha, -2.0 * c, 1.0 - alpha);
    }
    fn peaking(&mut self, hz: f32, q: f32, db: f32, sr: f32) {
        let a = 10f32.powf(db / 40.0);
        let w = Self::w(hz, sr);
        let (c, alpha) = (w.cos(), w.sin() / (2.0 * q.max(1e-4)));
        self.set(1.0 + alpha * a, -2.0 * c, 1.0 - alpha * a, 1.0 + alpha / a, -2.0 * c, 1.0 - alpha / a);
    }
    /// High shelf, slope 1
    fn highshelf(&mut self, hz: f32, db: f32, sr: f32) {
        let a = 10f32.powf(db / 40.0);
        let w = Self::w(hz, sr);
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

/// One half of an FMOD crossover (Linkwitz-Riley), as LibreCorsa's `lrCrossover` builds it
#[derive(Clone)]
struct Lr {
    bq: Vec<Biquad>,
    invert: bool,
}

impl Lr {
    fn new(hz: f32, slope: u32, high: bool, sr: f32) -> Self {
        let qs: &[f32] = match slope {
            0 => &[0.5],
            1 => &[std::f32::consts::FRAC_1_SQRT_2, std::f32::consts::FRAC_1_SQRT_2],
            _ => &[0.5412, 1.3066, 0.5412, 1.3066],
        };
        let bq = qs
            .iter()
            .map(|&q| {
                let mut b = Biquad::default();
                if high { b.highpass(hz, 20.0 * q.log10(), sr) } else { b.lowpass(hz, 20.0 * q.log10(), sr) }
                b
            })
            .collect();
        Lr { bq, invert: high && slope == 0 }
    }
    fn run(&mut self, ch: usize, x: f32) -> f32 {
        let y = self.bq.iter_mut().fold(x, |v, b| b.run(ch, v));
        if self.invert { -y } else { y }
    }
}

/// An FMOD three-band EQ (`Eq3Stage`), as LibreCorsa's `connectEq3`
#[derive(Clone)]
struct Eq3Spec {
    db: [f32; 3],
    hz: [f32; 2],
    slope: u32,
}

struct Eq3 {
    lo: Lr,
    hi: Lr,
    lo_lp: Lr,
    lo_hp: Lr,
    hi_lp: Lr,
    hi_hp: Lr,
    g: [f32; 3],
}

impl Eq3 {
    fn new(s: &Eq3Spec, sr: f32) -> Self {
        let g = s.db.map(|db| if db <= -60.0 { 0.0 } else { 10f32.powf(db / 20.0) });
        Eq3 {
            lo: Lr::new(s.hz[0], s.slope, false, sr),
            hi: Lr::new(s.hz[0], s.slope, true, sr),
            lo_lp: Lr::new(s.hz[1], s.slope, false, sr),
            lo_hp: Lr::new(s.hz[1], s.slope, true, sr),
            hi_lp: Lr::new(s.hz[1], s.slope, false, sr),
            hi_hp: Lr::new(s.hz[1], s.slope, true, sr),
            g,
        }
    }
    fn run(&mut self, ch: usize, x: f32) -> f32 {
        let (l, h) = (self.lo.run(ch, x), self.hi.run(ch, x));
        (self.lo_lp.run(ch, l) + self.lo_hp.run(ch, l)) * self.g[0] + self.hi_lp.run(ch, h) * self.g[1] + self.hi_hp.run(ch, h) * self.g[2]
    }
}

/// A stage of a bus's chain, described on the game's side; a `dynamic` one reads its frequency (or gain) from the bus's
/// parameters every block
#[derive(Clone)]
enum StageDef {
    Lowpass { hz: f32, q_db: f32, dynamic: Option<usize> },
    HighShelf { hz: f32, db: f32, dynamic: Option<usize> },
    Peak { hz: f32, q: f32, db: f32 },
    Eq3(Eq3Spec),
    /// Web Audio's DynamicsCompressor: threshold (dB), knee (dB), ratio, attack and release (s)
    Compressor { threshold: f32, knee: f32, ratio: f32, attack: f32, release: f32 },
}

enum Stage {
    Bq { def: StageDef, bq: Biquad, on: bool },
    Eq3(Box<Eq3>),
    Comp { threshold: f32, knee: f32, ratio: f32, ka: f32, kr: f32, gain_db: f32 },
}

#[derive(Clone, Copy)]
struct BusParam {
    gain: f32,
    pan: [f32; 2],
    f: [f32; 2],
}

impl Default for BusParam {
    fn default() -> Self {
        Self { gain: 1.0, pan: [1.0, 1.0], f: [1e9, 0.0] }
    }
}

#[derive(Clone)]
struct BusDef {
    /// The bus it mixes into: always one made before it (0, the master, goes to the output)
    dest: usize,
    /// Folded to one channel first (a point source to be panned)
    mono: bool,
    /// How fast its gain and panning glide (s)
    tau: f32,
    chain: Vec<StageDef>,
    init: BusParam,
}

struct Bus {
    def: BusDef,
    stages: Vec<Stage>,
    buf: Vec<f32>,
    cur: BusParam,
    target: BusParam,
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
    /// Nonzero: the game follows it (its level and pitch every frame, stopped early)
    id: u32,
    clip: usize,
    bus: usize,
    gain: f32,
    rate: f32,
    delay: f32,
}

/// The granular engine's parameters: the revs and the four layer weights, and their glide times
#[derive(Clone, Copy, Default)]
struct GranParam {
    rpm: f32,
    w: [f32; 4],
    pitch_tau: f32,
    tau: f32,
}

/// The game's side of the mixer, handed over once a frame
#[derive(Default)]
struct Shared {
    targets: Vec<Target>,
    buses: Vec<BusParam>,
    shots: Vec<ShotCmd>,
    /// Followed shots' level and pitch this frame
    shot_set: Vec<(u32, f32, f32)>,
    shot_stop: Vec<u32>,
    gran: GranParam,
    master: f32,
    /// Counts the frames the game has played: when it stops (pause, menu) the mixer fades out
    beat: u64,
}

struct Voice {
    clip: usize,
    bus: usize,
    pos: f64,
    gain: f32,
    rate: f32,
    on: bool,
    was_active: bool,
    silent: f32,
}

struct Playing {
    id: u32,
    clip: usize,
    bus: usize,
    pos: f64,
    gain: f32,
    gain_to: f32,
    rate: f32,
    rate_to: f32,
    wait: usize,
    stopping: bool,
}

// ---- The granular engine (`granular-engine.ts`)

const COMPARE_POINTS: usize = 48;

struct SweepPlayer {
    pcm: Vec<f32>,
    g: Vec<f64>,
    n: usize,
    rs: Vec<f64>,
    order: Vec<usize>,
    sorted: Vec<f64>,
    trigger: f64,
    window: f64,
    seed: u32,
    a: isize,
    b: isize,
    phase: f64,
    rho: f64,
}

impl SweepPlayer {
    fn new(pcm: Vec<f32>, g: Vec<f64>, sr: f64, trigger: f64, window: f64, seed: u32) -> Self {
        let n = g.len().saturating_sub(1);
        // Each cycle's rpm from its length (two crank turns), its jitter taken out: a running median of 7, then a mean of 5
        let r: Vec<f64> = (0..n).map(|c| 120.0 * sr / (g[c + 1] - g[c]).max(1.0)).collect();
        let med: Vec<f64> = (0..n)
            .map(|c| {
                let mut w: Vec<f64> = r[c.saturating_sub(3)..=(c + 3).min(n - 1)].to_vec();
                w.sort_by(f64::total_cmp);
                w[w.len() >> 1]
            })
            .collect();
        let rs: Vec<f64> = (0..n)
            .map(|c| {
                let s = &med[c.saturating_sub(2)..=(c + 2).min(n - 1)];
                s.iter().sum::<f64>() / s.len() as f64
            })
            .collect();
        let mut order: Vec<usize> = (0..n).collect();
        order.sort_by(|&x, &y| rs[x].total_cmp(&rs[y]));
        let sorted = order.iter().map(|&c| rs[c]).collect();
        SweepPlayer { pcm, g, n, rs, order, sorted, trigger, window, seed: seed.max(1), a: -1, b: -1, phase: 0.0, rho: 0.0 }
    }
    fn rand(&mut self) -> f64 {
        let mut x = self.seed;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.seed = x;
        x as f64 / 4294967296.0
    }
    fn lower(&self, x: f64) -> usize {
        self.sorted.partition_point(|&v| v < x)
    }
    fn pick(&mut self, r: f64, not: isize) -> isize {
        let mut lo = self.lower(r * (1.0 - self.window));
        let mut hi = self.lower(r * (1.0 + self.window));
        if hi - lo < 4 {
            let at = self.lower(r) as isize;
            lo = (at - 3).min(self.n as isize - 6).max(0) as usize;
            hi = self.n.min(lo + 6);
        }
        let k = lo + (self.rand() * (hi - lo) as f64) as usize;
        let c = self.order[k.min(self.n - 1)] as isize;
        if c != not || hi - lo < 2 {
            return c;
        }
        self.order[if k + 1 < hi { k + 1 } else { lo }] as isize
    }
    /// Cycle c at phase 0..1, read with a Catmull-Rom cubic
    fn read(&self, c: isize, phase: f64) -> f32 {
        let c = c as usize;
        let last = self.pcm.len() - 1;
        let pos = self.g[c] + phase * (self.g[c + 1] - self.g[c]);
        let i = (pos.floor().max(0.0) as usize).min(last);
        let t = (pos - i as f64) as f32;
        let p = &self.pcm;
        let (y0, y1, y2, y3) = (p[i.saturating_sub(1)], p[i], p[(i + 1).min(last)], p[(i + 2).min(last)]);
        y1 + 0.5 * t * (y2 - y0 + t * (2.0 * y0 - 5.0 * y1 + 4.0 * y2 - y3 + t * (3.0 * (y1 - y2) + y3 - y0)))
    }
    fn alike(&self, c: isize, d: isize) -> f64 {
        let (mut ab, mut aa, mut bb) = (0.0f64, 0.0f64, 0.0f64);
        for k in 0..COMPARE_POINTS {
            let ph = (k as f64 + 0.5) / COMPARE_POINTS as f64;
            let (x, y) = (self.read(c, ph) as f64, self.read(d, ph) as f64);
            ab += x * y;
            aa += x * x;
            bb += y * y;
        }
        (ab / ((aa * bb).sqrt() + 1e-12)).clamp(0.0, 1.0)
    }
    fn next(&mut self, r: f64) {
        if self.b >= 0 {
            self.a = self.b;
            self.b = -1;
        }
        let nx = self.a + 1;
        if (nx as usize) < self.n && (self.rs[nx as usize] / r - 1.0).abs() <= self.trigger {
            self.a = nx;
            return;
        }
        let j = self.pick(r, nx);
        if (nx as usize) < self.n {
            self.a = nx;
        }
        if j != self.a {
            self.b = j;
            self.rho = self.alike(self.a, j);
        }
    }
    fn advance(&mut self, r: f64, sr: f64) {
        if self.a < 0 {
            self.a = self.pick(r, -1);
            self.phase = 0.0;
        }
        self.phase += r / (120.0 * sr);
        if self.phase >= 1.0 {
            self.phase -= 1.0;
            self.next(r);
        }
    }
    fn sample(&mut self, r: f64, sr: f64) -> f32 {
        if self.a < 0 {
            self.a = self.pick(r, -1);
            self.phase = 0.0;
        }
        let mut y = self.read(self.a, self.phase);
        if self.b >= 0 {
            let q = 0.5 * std::f64::consts::PI * self.phase;
            let (co, si) = (q.cos(), q.sin());
            y = ((y as f64 * co + self.read(self.b, self.phase) as f64 * si) / (1.0 + 2.0 * self.rho * si * co).sqrt()) as f32;
        }
        self.phase += r / (120.0 * sr);
        if self.phase >= 1.0 {
            self.phase -= 1.0;
            self.next(r);
        }
        y
    }
}

struct GranTrackDef {
    clip: usize,
    samples: f64,
    grains: Vec<f64>,
    on: bool,
    ext: f32,
    int: f32,
}

struct GranDef {
    tracks: Vec<GranTrackDef>,
    trigger: f64,
    window: f64,
    lockstep: bool,
}

struct GranTrack {
    player: SweepPlayer,
    on: bool,
    ext: f32,
    int: f32,
}

struct Granular {
    tracks: Vec<GranTrack>,
    lockstep: bool,
    rpm: f32,
    w: [f32; 4],
}

// ---- The mixer itself

const MASTER: usize = 0;
const ENGINE: usize = 1;
const VIEW_EXT: usize = 2;
const VIEW_INT: usize = 3;
const RIVALS: usize = 4;

struct Mixer {
    sr: f32,
    clips: Vec<Option<Clip>>,
    voices: Vec<Voice>,
    playing: Vec<Playing>,
    buses: Vec<Bus>,
    granular: Option<Granular>,
    gran: GranParam,
    shared: Arc<Mutex<Shared>>,
    targets: Vec<Target>,
    master: f32,
    master_target: f32,
    last_beat: u64,
    stale_s: f32,
    rng: Rng,
    rec: Option<std::sync::mpsc::Sender<Vec<f32>>>,
}

fn build_stages(chain: &[StageDef], sr: f32) -> Vec<Stage> {
    chain
        .iter()
        .map(|d| match d {
            StageDef::Eq3(s) => Stage::Eq3(Box::new(Eq3::new(s, sr))),
            StageDef::Compressor { threshold, knee, ratio, attack, release } => Stage::Comp {
                threshold: *threshold,
                knee: *knee,
                ratio: *ratio,
                ka: 1.0 - (-1.0 / (attack * sr)).exp(),
                kr: 1.0 - (-1.0 / (release * sr)).exp(),
                gain_db: 0.0,
            },
            d => {
                let mut bq = Biquad::default();
                match *d {
                    StageDef::Lowpass { hz, q_db, .. } => bq.lowpass(hz, q_db, sr),
                    StageDef::HighShelf { hz, db, .. } => bq.highshelf(hz, db, sr),
                    StageDef::Peak { hz, q, db } => bq.peaking(hz, q, db, sr),
                    _ => {}
                }
                Stage::Bq { def: d.clone(), bq, on: true }
            }
        })
        .collect()
}

impl Mixer {
    fn render(&mut self, out: &mut [f32], channels: usize) {
        let n = out.len() / channels.max(1);
        let sr = self.sr;
        let block_s = n as f32 / sr;
        let mut fresh = false;
        if let Ok(mut s) = self.shared.try_lock() {
            if s.targets.len() == self.targets.len() {
                self.targets.copy_from_slice(&s.targets);
            }
            for (b, p) in self.buses.iter_mut().zip(s.buses.iter()) {
                b.target = *p;
            }
            for c in s.shots.drain(..) {
                let wait = (c.delay.max(0.0) * sr) as usize;
                self.playing.push(Playing { id: c.id, clip: c.clip, bus: c.bus, pos: 0.0, gain: c.gain, gain_to: c.gain, rate: c.rate, rate_to: c.rate, wait, stopping: false });
            }
            for (id, g, r) in s.shot_set.drain(..) {
                for p in self.playing.iter_mut().filter(|p| p.id == id) {
                    p.gain_to = g;
                    p.rate_to = r;
                }
            }
            for id in s.shot_stop.drain(..) {
                for p in self.playing.iter_mut().filter(|p| p.id == id) {
                    p.stopping = true;
                }
            }
            self.gran = s.gran;
            self.master_target = s.master;
            fresh = s.beat != self.last_beat;
            self.last_beat = s.beat;
        }
        // The game stopped updating (paused, back in the menu): fade out
        self.stale_s = if fresh { 0.0 } else { self.stale_s + block_s };
        let master_goal = if self.stale_s > 0.25 { 0.0 } else { self.master_target };
        for b in &mut self.buses {
            b.buf.clear();
            b.buf.resize(n * 2, 0.0);
        }

        // Loops
        for vi in 0..self.voices.len() {
            let t = self.targets[vi];
            let active = t.gain > 1e-4;
            let clip_i = self.voices[vi].clip;
            let Some(frames) = self.clips[clip_i].as_ref().map(|c| c.frames) else { continue };
            if active {
                self.voices[vi].silent = 0.0;
                if !self.voices[vi].on {
                    // A random start decorrelates loops that wake together
                    let r = self.rng.next();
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
            let buf = &mut self.buses[v.bus].buf;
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

        // One-shots (a followed one glides to its level and pitch over 10 ms, a stopped one fades over 4 ms)
        let k10 = 1.0 - (-1.0 / (0.01 * sr)).exp();
        let k4 = 1.0 - (-1.0 / (0.004 * sr)).exp();
        let clips = &self.clips;
        let buses = &mut self.buses;
        self.playing.retain_mut(|p| {
            let Some(clip) = clips[p.clip].as_ref() else { return false };
            let buf = &mut buses[p.bus].buf;
            for i in 0..n {
                if p.wait > 0 {
                    p.wait -= 1;
                    continue;
                }
                if p.pos >= (clip.frames - 1) as f64 || (p.stopping && p.gain < 1e-4) {
                    return false;
                }
                if p.stopping {
                    p.gain -= p.gain * k4;
                } else if p.id != 0 {
                    p.gain += (p.gain_to - p.gain) * k10;
                    p.rate += (p.rate_to - p.rate) * k10;
                }
                let (l, r) = clip.at(p.pos);
                buf[i * 2] += l * p.gain;
                buf[i * 2 + 1] += r * p.gain;
                p.pos += (clip.rate / sr * p.rate.max(0.01)) as f64;
            }
            true
        });

        // The granular engine, into the views' buses
        if let Some(g) = self.granular.as_mut() {
            let gp = self.gran;
            let kp = 1.0 - (-1.0 / (gp.pitch_tau.max(1e-4) * sr)).exp();
            let kw = 1.0 - (-1.0 / (gp.tau.max(1e-4) * sr)).exp();
            let [ext, int] = buses.get_disjoint_mut([VIEW_EXT, VIEW_INT]).unwrap();
            for i in 0..n {
                g.rpm += (gp.rpm.clamp(100.0, 30000.0) - g.rpm) * kp;
                for k in 0..4 {
                    g.w[k] += (gp.w[k] - g.w[k]) * kw;
                }
                let r = g.rpm as f64;
                let (mut e, mut m) = (0.0f32, 0.0f32);
                for t in &mut g.tracks {
                    let (we, wi) = if t.on { (g.w[0], g.w[2]) } else { (g.w[1], g.w[3]) };
                    if we * t.ext < 1e-6 && wi * t.int < 1e-6 {
                        if g.lockstep {
                            t.player.advance(r, sr as f64);
                        }
                        continue;
                    }
                    let y = t.player.sample(r, sr as f64);
                    e += y * t.ext * we;
                    m += y * t.int * wi;
                }
                ext.buf[i * 2] += e;
                ext.buf[i * 2 + 1] += e;
                int.buf[i * 2] += m;
                int.buf[i * 2 + 1] += m;
            }
        }

        // The buses, the last made first, each into the one it feeds
        for bi in (1..self.buses.len()).rev() {
            let dest = self.buses[bi].def.dest;
            let (lo, hi) = self.buses.split_at_mut(bi);
            mix_bus(&mut hi[0], &mut lo[dest].buf, n, sr, block_s);
        }

        // The master: out, with the settings' volume
        let km = 1.0 - (-1.0 / (0.03 * sr)).exp();
        let mut rec = self.rec.as_ref().map(|_| Vec::with_capacity(n * 2));
        let up = if self.stale_s > 0.25 { 0.0 } else { 0.9 };
        let master = &self.buses[MASTER].buf;
        for i in 0..n {
            self.master += (master_goal - self.master) * km;
            let lr = [master[i * 2], master[i * 2 + 1]];
            if let Some(r) = rec.as_mut() {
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

/// One bus: its chain, gain and panning, added into `dest`
fn mix_bus(b: &mut Bus, dest: &mut [f32], n: usize, sr: f32, block_s: f32) {
    // Dynamic stages follow the bus's parameters (gliding over ~20 ms)
    let kf = 1.0 - (-block_s / 0.02).exp();
    for k in 0..2 {
        b.cur.f[k] += (b.target.f[k] - b.cur.f[k]) * kf;
    }
    let mut silent = true;
    for x in &b.buf {
        if x.abs() > 1e-7 {
            silent = false;
            break;
        }
    }
    for st in &mut b.stages {
        if let Stage::Bq { def, bq, on } = st {
            match *def {
                StageDef::Lowpass { q_db, dynamic: Some(i), .. } => {
                    let hz = b.cur.f[i];
                    *on = hz < 0.45 * sr;
                    if *on {
                        bq.lowpass(hz.max(20.0), q_db, sr);
                    }
                }
                StageDef::HighShelf { hz, dynamic: Some(i), .. } => {
                    let db = b.cur.f[i];
                    *on = db.abs() > 0.01;
                    if *on {
                        bq.highshelf(hz, db, sr);
                    }
                }
                _ => {}
            }
        }
    }
    let kg = 1.0 - (-1.0 / (b.def.tau.max(1e-4) * sr)).exp();
    if silent && b.def.chain.iter().all(|s| !matches!(s, StageDef::Compressor { .. })) {
        // Nothing in it: only the glides move on (the filters' tails are a few samples)
        let k = 1.0 - (1.0 - kg).powi(n as i32);
        b.cur.gain += (b.target.gain - b.cur.gain) * k;
        b.cur.pan[0] += (b.target.pan[0] - b.cur.pan[0]) * k;
        b.cur.pan[1] += (b.target.pan[1] - b.cur.pan[1]) * k;
        return;
    }
    for i in 0..n {
        b.cur.gain += (b.target.gain - b.cur.gain) * kg;
        b.cur.pan[0] += (b.target.pan[0] - b.cur.pan[0]) * kg;
        b.cur.pan[1] += (b.target.pan[1] - b.cur.pan[1]) * kg;
        let (mut l, mut r) = (b.buf[i * 2], b.buf[i * 2 + 1]);
        if b.def.mono {
            let m = 0.5 * (l + r);
            (l, r) = (m, m);
        }
        for st in &mut b.stages {
            match st {
                Stage::Bq { bq, on: true, .. } => {
                    l = bq.run(0, l);
                    r = bq.run(1, r);
                }
                Stage::Bq { .. } => {}
                Stage::Eq3(e) => {
                    l = e.run(0, l);
                    r = e.run(1, r);
                }
                Stage::Comp { threshold, knee, ratio, ka, kr, gain_db } => {
                    let x_db = 20.0 * (l.abs().max(r.abs()) + 1e-9).log10();
                    let over = x_db - *threshold;
                    let reduce = if over <= -*knee / 2.0 {
                        0.0
                    } else if over >= *knee / 2.0 {
                        over * (1.0 - 1.0 / *ratio)
                    } else {
                        (1.0 - 1.0 / *ratio) * (over + *knee / 2.0).powi(2) / (2.0 * *knee)
                    };
                    let want = -reduce;
                    *gain_db += (want - *gain_db) * if want < *gain_db { *ka } else { *kr };
                    let g = 10f32.powf(*gain_db / 20.0);
                    l *= g;
                    r *= g;
                }
            }
        }
        dest[i * 2] += l * b.cur.gain * b.cur.pan[0];
        dest[i * 2 + 1] += r * b.cur.gain * b.cur.pan[1];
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

struct MixerSetup {
    clips: Vec<ClipSrc>,
    voices: Vec<(usize, usize)>,
    buses: Vec<BusDef>,
    granular: Option<GranDef>,
}

fn run_mixer(shared: Arc<Mutex<Shared>>, setup: MixerSetup, stop: Arc<AtomicBool>) {
    let host = cpal::default_host();
    let Some(device) = host.default_output_device() else {
        warn!("engine sound: no audio output");
        return;
    };
    let Ok(supported) = device.default_output_config() else { return };
    let config = supported.config();
    let (sr, channels) = (config.sample_rate as f32, config.channels as usize);
    let mut rng = Rng(0x9E37_79B9);
    let clips: Vec<Option<Clip>> = setup
        .clips
        .iter()
        .map(|c| {
            let clip = make_clip(c, sr, &mut rng);
            if clip.is_none() {
                if let ClipSrc::File(p) = c {
                    warn!("engine sound: can't read {}", p.display());
                }
            }
            clip
        })
        .collect();
    // The granular engine: needs every sweep, else the loops play (as LibreCorsa falls back)
    let granular = setup.granular.and_then(|g| {
        let tracks: Option<Vec<GranTrack>> = g
            .tracks
            .iter()
            .enumerate()
            .map(|(i, t)| {
                let clip = clips[t.clip].as_ref()?;
                let scale = clip.frames as f64 / t.samples.max(1.0);
                let grains: Vec<f64> = t.grains.iter().map(|x| x * scale).collect();
                if grains.len() < 8 {
                    return None;
                }
                let seed = 0x9e37_79b9u32 ^ ((i as u32 + 1).wrapping_mul(2_654_435_761));
                Some(GranTrack { player: SweepPlayer::new(clip.mono(), grains, clip.rate as f64, g.trigger, g.window, seed), on: t.on, ext: t.ext, int: t.int })
            })
            .collect();
        tracks.map(|tracks| Granular { tracks, lockstep: g.lockstep, rpm: 6000.0, w: [0.0; 4] })
    });
    if granular.is_some() {
        shared.lock().map(|mut s| s.gran.rpm = 6000.0).ok();
    }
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
    let n_voices = setup.voices.len();
    let buses = setup
        .buses
        .into_iter()
        .map(|def| Bus { stages: build_stages(&def.chain, sr), buf: Vec::new(), cur: def.init, target: def.init, def })
        .collect();
    let mut mixer = Mixer {
        sr,
        clips,
        voices: setup.voices.into_iter().map(|(clip, bus)| Voice { clip, bus, pos: 0.0, gain: 0.0, rate: 1.0, on: false, was_active: false, silent: 0.0 }).collect(),
        playing: Vec::new(),
        buses,
        granular,
        gran: GranParam::default(),
        shared,
        targets: vec![Target::default(); n_voices],
        master: 0.0,
        master_target: 0.0,
        last_beat: 0,
        stale_s: 1.0,
        rng,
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

// =================================================================================================================
// The bank, as the game side builds it

/// What the game side builds before the mixer starts: its recordings, voices and buses
#[derive(Default)]
struct Builder {
    clips: Vec<ClipSrc>,
    voices: Vec<(usize, usize)>,
    buses: Vec<BusDef>,
}

impl Builder {
    fn clip(&mut self, src: ClipSrc) -> usize {
        self.clips.iter().position(|c| *c == src).unwrap_or_else(|| {
            self.clips.push(src);
            self.clips.len() - 1
        })
    }
    fn voice(&mut self, clip: usize, bus: usize) -> usize {
        self.voices.push((clip, bus));
        self.voices.len() - 1
    }
    fn bus(&mut self, def: BusDef) -> usize {
        self.buses.push(def);
        self.buses.len() - 1
    }
}

/// LibreCorsa's `LoopGrid`: loops along an axis (rpm, boost, road speed), crossfaded with their neighbours at equal
/// power, or, with a gain table per loop, all sounding at once at their own gains
#[derive(Default, Clone)]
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

/// A loop of a grid: its recording, its key on the axis, and its own tables
#[derive(Clone)]
struct LoopDef {
    clip: usize,
    key: f32,
    gain: Option<Table>,
    throttle: Option<Table>,
    rate: Option<Table>,
    rpm: Option<Table>,
    eq: Vec<Eq3Spec>,
}

impl Grid {
    /// Voices for `defs` on `bus` (a loop with a live EQ gets its own bus in front of it)
    fn new(b: &mut Builder, defs: &[LoopDef], bus: usize) -> Self {
        let mut e: Vec<(usize, &LoopDef)> = defs
            .iter()
            .map(|d| {
                let into = if d.eq.is_empty() {
                    bus
                } else {
                    b.bus(BusDef { dest: bus, mono: false, tau: 0.02, chain: d.eq.iter().cloned().map(StageDef::Eq3).collect(), init: BusParam::default() })
                };
                (b.voice(d.clip, into), d)
            })
            .collect();
        e.sort_by(|a, b| a.1.key.total_cmp(&b.1.key));
        let gains = (!e.is_empty() && e.iter().all(|x| x.1.gain.is_some())).then(|| e.iter().map(|x| x.1.gain.clone().unwrap()).collect());
        Grid {
            slots: e.iter().map(|x| x.0).collect(),
            keys: e.iter().map(|x| x.1.key).collect(),
            throttles: e.iter().map(|x| x.1.throttle.clone()).collect(),
            rates: e.iter().map(|x| x.1.rate.clone()).collect(),
            rpms: e.iter().map(|x| x.1.rpm.clone()).collect(),
            gains,
            glide_tau: 0.02,
            glide_t: -1.0,
            ..default()
        }
    }

    /// `LoopGrid.update`; `scale` multiplies every playback rate (a rival's Doppler shift)
    #[allow(clippy::too_many_arguments)]
    fn update(&mut self, tg: &mut [Target], x: f32, level: f32, pitched: bool, now: f32, tau: f32, pitch_tau: f32, scale: f32, throttle: Option<f32>, rpm: Option<f32>) {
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
            } * scale;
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

#[derive(Default, Clone)]
struct Shift {
    manual: bool,
    clutch_s: Option<f32>,
    cut_s: Option<f32>,
    throttle_cut: bool,
    /// level, rise, hold, end (s)
    blip: Option<[f32; 4]>,
}

/// LibreCorsa's `shiftBlipLevel`
fn shift_blip_level(blip: Option<[f32; 4]>, t: f32) -> f32 {
    let Some([level, rise, hold, end]) = blip else { return 0.0 };
    if t < 0.0 || t >= end {
        0.0
    } else if t < rise {
        level * t / rise.max(1e-6)
    } else if t < hold {
        level
    } else {
        level * (1.0 - (t - hold) / (end - hold).max(1e-6))
    }
}

#[derive(Clone)]
struct Backfire {
    trigger_gas: f32,
    max_gas: f32,
    min_rpm: f32,
    max_rpm: f32,
    throttle_gain: [Table; 2],
    chance: [f32; 2],
    jitter_st: [f32; 2],
}

/// An rpm-band shot (`RpmShotEntry`)
#[derive(Clone)]
struct RpmShot {
    clip: usize,
    seconds: f32,
    rpm: f32,
    range: (f32, Option<f32>),
    gain: Table,
    throttle: Table,
    delay: f32,
}

struct Ambient {
    slot: usize,
    bodywork: bool,
    gain: Option<Table>,
    rate: Option<Table>,
    view: Option<[f32; 2]>,
}

#[derive(Clone)]
struct Driveline {
    kmh_per_rad_s: f32,
    torque_ref: f32,
    coast_ref: Option<f32>,
    floor: f32,
    gain: [f32; 2],
}

/// LibreCorsa's `drivelineMix`: (axis km/h, on-load share, level)
fn driveline_mix(d: &Driveline, shaft: f32, torque: f32) -> (f32, f32, f32) {
    let torque = if torque.is_finite() { torque } else { 0.0 };
    let r = (if torque >= 0.0 { d.torque_ref } else { d.coast_ref.unwrap_or(d.torque_ref) }).max(1.0);
    (
        if shaft.is_finite() { shaft.abs() } else { 0.0 } * d.kmh_per_rad_s,
        clamp01(0.5 + torque / (0.2 * d.torque_ref.max(1.0))),
        d.floor + (1.0 - d.floor) * clamp01(torque.abs() / r).sqrt(),
    )
}

struct GearWhine {
    slot: usize,
    base_hz: f32,
    teeth: Vec<f32>,
    floor: f32,
    gain: [f32; 2],
}

struct MeshPair {
    drive: usize,
    coast: usize,
    shaft_hz: f32,
    ratio: Option<f32>,
}

struct GearMesh {
    pairs: Vec<MeshPair>,
    speed_level: Option<(f32, Option<f32>)>,
    floor: f32,
}

struct Mgu {
    slot: usize,
    base_rpm: f32,
    full_kw: f32,
    gain: [f32; 2],
}

struct Traction {
    slot: Option<usize>,
    views: Option<[usize; 2]>,
    gain: Option<[f32; 2]>,
    rate: [f32; 2],
    release: Option<Table>,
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
    tc_active: bool,
    bodywork: f32,
    stalled: bool,
    driveshaft: Option<(f32, f32)>,
    mgu_kw: f32,
    mgu_rpm: Option<f32>,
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

/// What the bank's manifest says, read once (the player and the rivals both play from it)
struct BankSpec {
    /// [view][on, off] engine loops
    engine: [[Vec<LoopDef>; 2]; 2],
    front: Option<[Vec<LoopDef>; 2]>,
    throttle_gain_front: Option<(Table, Table)>,
    cone: Option<(Table, Table, Option<Table>)>,
    throttle_curve: [Table; 2],
    throttle_gain: [Option<(Table, Table)>; 2],
    rpm_floor: Option<f32>,
    shift: Shift,
    backfire: Option<Backfire>,
    skid_ext: Option<usize>,
    oneshots: HashMap<String, Vec<Shot>>,
}

#[derive(Resource)]
pub struct EngineSound {
    shared: Arc<Mutex<Shared>>,
    _runner: Runner,
    /// The settings' volume (0 while paused or muted)
    pub master: f32,
    targets: Vec<Target>,
    buses: Vec<BusParam>,
    shots_out: Vec<ShotCmd>,
    shot_set: Vec<(u32, f32, f32)>,
    shot_stop: Vec<u32>,
    next_id: u32,
    gran: Option<GranParam>,
    spec: Arc<BankSpec>,

    engine: [[Grid; 2]; 2],
    turbo_on: Grid,
    turbo_off: Grid,
    turbo_gained: bool,
    trans_on: Grid,
    trans_off: Grid,
    trans_gained: bool,
    skid: [Option<(usize, Option<f32>, Option<f32>)>; 2],
    tc: Option<Traction>,
    wind: Option<Ambient>,
    rolling: Option<Ambient>,
    bodywork: Option<Ambient>,
    gear_whine: Option<GearWhine>,
    meshes: Vec<(GearMesh, [f32; 2])>,
    mgu: Option<Mgu>,
    driveline: Option<Driveline>,
    rpm_shots: [Vec<RpmShot>; 2],
    rng: Rng,
    last_shot: HashMap<String, usize>,

    flat: bool,
    load_filter: Option<(f32, f32, f32)>,
    rpm_range: [f32; 2],
    pop_min_rpm: f32,
    crackle_min_rpm: f32,
    downshift_pop_chance: f32,
    pop_gain: f32,
    crackle_gain: f32,
    downshift_pop_gain: f32,
    max_burst: u32,
    burst_gap: [f32; 2],
    crackle_rate: f32,
    lift_duration_s: f32,
    upshift_pop_gain: f32,
    upshift_pop_min_rpm: f32,
    upshift_pop_min_throttle: f32,
    pub exhaust_flash: f32,
    limiter_retrigger_s: f32,
    turbo_mix: Option<([f32; 2], f32, Option<f32>, Option<Table>)>,
    trans_mix: Option<(Table, [f32; 2], f32)>,

    now: f32,
    last_seen: f64,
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
    backfires_playing: Vec<(u32, f32, usize, f32)>,
    rpm_shot_prev: f32,
    rpm_shots_playing: Vec<(u32, usize, usize, f32)>,
    prev_turbo_boost: f32,
    tc_level: f32,
    tc_off_s: f32,
    bodywork_level: f32,

    rivals: Rivals,
    /// With `MONZAIRE_AUDIO_REC`: the inputs beside the recording (`<file>.csv`), to line the sound up with the physics
    log: Option<std::io::BufWriter<std::fs::File>>,
}

fn loop_defs(b: &mut Builder, dir: &Path, list: &[Value], layer: &str, axis: &str) -> Vec<LoopDef> {
    list.iter()
        .filter(|x| x["layer"].as_str().unwrap_or("on") == layer)
        .filter_map(|x| {
            let file = x["file"].as_str()?;
            let eq = arr(&x["eq"])
                .iter()
                .filter_map(|s| {
                    let db = arr(&s["db"]);
                    let hz = arr(&s["hz"]);
                    Some(Eq3Spec { db: [num(db.first()?)?, num(db.get(1)?)?, num(db.get(2)?)?], hz: [num(hz.first()?)?, num(hz.get(1)?)?], slope: s["slope"].as_u64().unwrap_or(0) as u32 })
                })
                .collect();
            Some(LoopDef { clip: b.clip(ClipSrc::File(dir.join(file))), key: num(&x[axis]).unwrap_or(1.0), gain: table(&x["gain"]), throttle: table(&x["throttle"]), rate: table(&x["rate"]), rpm: table(&x["rpm"]), eq })
        })
        .collect()
}

/// Read the bank's manifest in `disk_dir` and start the mixer on it (its recordings decoded on the mixer's thread)
pub fn start(_commands: &mut Commands, _assets: &AssetServer, _asset_dir: &str, disk_dir: &Path) -> Option<EngineSound> {
    let m: Value = serde_json::from_str(&std::fs::read_to_string(disk_dir.join("manifest.json")).ok()?).ok()?;
    if m["engine"]["ext"].as_array().is_none_or(|a| a.is_empty()) || m["engine"]["int"].as_array().is_none_or(|a| a.is_empty()) {
        return None;
    }
    let mut b = Builder::default();
    let dir = disk_dir;
    let file = |b: &mut Builder, f: &str| b.clip(ClipSrc::File(dir.join(f)));
    // The buses: the master, the engine's filter, the views (with their tone), the rivals' mix
    let tone = |k: &str| -> Vec<StageDef> {
        let t = &m["viewTone"][k];
        if !t.is_object() {
            return Vec::new();
        }
        vec![
            StageDef::Peak { hz: num(&t["peakHz"]).unwrap_or(1000.0), q: num(&t["peakQ"]).unwrap_or(1.0), db: num(&t["peakDb"]).unwrap_or(0.0) },
            StageDef::HighShelf { hz: num(&t["shelfHz"]).unwrap_or(4000.0), db: num(&t["shelfDb"]).unwrap_or(0.0), dynamic: None },
        ]
    };
    b.bus(BusDef { dest: usize::MAX, mono: false, tau: 0.02, chain: Vec::new(), init: BusParam::default() });
    b.bus(BusDef {
        dest: MASTER,
        mono: false,
        tau: 0.02,
        chain: vec![StageDef::Lowpass { hz: 9000.0, q_db: 0.65, dynamic: Some(0) }, StageDef::HighShelf { hz: 1650.0, db: 0.0, dynamic: Some(1) }],
        init: BusParam::default(),
    });
    b.bus(BusDef { dest: ENGINE, mono: false, tau: 0.02, chain: tone("ext"), init: BusParam::default() });
    b.bus(BusDef { dest: ENGINE, mono: false, tau: 0.02, chain: tone("int"), init: BusParam { gain: 0.0, ..default() } });
    b.bus(BusDef {
        dest: MASTER,
        mono: false,
        tau: 0.03,
        chain: vec![
            StageDef::Lowpass { hz: 18000.0, q_db: 0.6, dynamic: Some(0) },
            StageDef::Compressor { threshold: -10.0, knee: 10.0, ratio: 4.0, attack: 0.004, release: 0.15 },
        ],
        init: BusParam { gain: 0.85, f: [18000.0, 0.0], ..default() },
    });

    // The engine
    let mut engine_defs: [[Vec<LoopDef>; 2]; 2] = default();
    let mut rpms = Vec::new();
    for (vi, key) in [(0, "ext"), (1, "int")] {
        let list = arr(&m["engine"][key]);
        rpms.extend(list.iter().filter_map(|x| num(&x["rpm"])));
        engine_defs[vi] = [loop_defs(&mut b, dir, &list, "on", "rpm"), loop_defs(&mut b, dir, &list, "off", "rpm")];
    }
    let engine: [[Grid; 2]; 2] = [0, 1].map(|vi| {
        let bus = if vi == 0 { VIEW_EXT } else { VIEW_INT };
        [Grid::new(&mut b, &engine_defs[vi][0], bus), Grid::new(&mut b, &engine_defs[vi][1], bus)]
    });
    let turbo = arr(&m["turbo"]);
    let turbo_on_d = loop_defs(&mut b, dir, &turbo, "on", "boost");
    let turbo_on = Grid::new(&mut b, &turbo_on_d, MASTER);
    let turbo_off_d = loop_defs(&mut b, dir, &turbo, "off", "boost");
    let turbo_off = Grid::new(&mut b, &turbo_off_d, MASTER);
    let trans = arr(&m["transmission"]);
    let trans_on_d = loop_defs(&mut b, dir, &trans, "on", "drivetrainSpeed");
    let trans_on = Grid::new(&mut b, &trans_on_d, MASTER);
    let trans_off_d = loop_defs(&mut b, dir, &trans, "off", "drivetrainSpeed");
    let trans_off = Grid::new(&mut b, &trans_off_d, MASTER);
    let gained = |list: &[Value]| list.iter().any(|x| x["gain"].is_array());

    let mut skid = [None, None];
    for (vi, key, bus) in [(0, "ext", VIEW_EXT), (1, "int", VIEW_INT)] {
        if let Some(f) = m["skid"][key]["file"].as_str() {
            let c = file(&mut b, f);
            skid[vi] = Some((b.voice(c, bus), num(&m["skid"][key]["gain"]), num(&m["skid"][key]["rate"])));
        }
    }
    let tcm = &m["tractionControl"];
    let tc = tcm["file"].as_str().map(|f| {
        let views = match (tcm["views"]["ext"]["file"].as_str(), tcm["views"]["int"]["file"].as_str()) {
            (Some(e), Some(i)) => {
                let (ce, ci) = (file(&mut b, e), file(&mut b, i));
                Some([b.voice(ce, MASTER), b.voice(ci, MASTER)])
            }
            _ => None,
        };
        let slot = if views.is_none() {
            let c = file(&mut b, f);
            Some(b.voice(c, MASTER))
        } else {
            None
        };
        Traction { slot, views, gain: view_pair(&tcm["gain"]), rate: view_pair(&tcm["rate"]).map(|r| r.map(|x| if x == 0.0 { 1.0 } else { x })).unwrap_or([1.0, 1.0]), release: table(&tcm["release"]) }
    });
    let mut ambient = |v: &Value, bodywork: bool| -> Option<Ambient> {
        let f = v["file"].as_str()?;
        let c = file(&mut b, f);
        Some(Ambient { slot: b.voice(c, MASTER), bodywork, gain: table(&v["gain"]), rate: table(&v["rate"]), view: view_pair(&v["view"]) })
    };
    let wind = ambient(&m["wind"], false);
    let rolling = ambient(&m["tyreRolling"], false);
    let bodywork = ambient(&m["bodywork"], true);
    let pg = |v: &Value| view_pair(v).map(|p| [if v["ext"].is_number() { p[0] } else { 1.0 }, if v["int"].is_number() { p[1] } else { 1.0 }]).unwrap_or([1.0, 1.0]);
    let gw = &m["gearWhine"];
    let gear_whine = match (gw["file"].as_str(), num(&gw["baseHz"])) {
        (Some(f), Some(hz)) if hz > 0.0 && !arr(&gw["teeth"]).is_empty() => {
            let c = file(&mut b, f);
            Some(GearWhine { slot: b.voice(c, MASTER), base_hz: hz, teeth: arr(&gw["teeth"]).iter().filter_map(num).collect(), floor: num(&gw["floor"]).unwrap_or(0.2).clamp(0.0, 1.0), gain: pg(&gw["gain"]) })
        }
        _ => None,
    };
    // The straight-cut pairs, each set through its resonances and low-pass; a cockpit set makes the first outside only
    let mut meshes = Vec::new();
    let has_int = m["gearMeshInt"]["gears"].as_array().is_some_and(|g| !g.is_empty());
    for (key, int_set) in [("gearMesh", false), ("gearMeshInt", true)] {
        let s = &m[key];
        let gears = arr(&s["gears"]);
        if gears.is_empty() {
            continue;
        }
        let mut chain: Vec<StageDef> = arr(&s["resonances"]).iter().map(|r| StageDef::Peak { hz: num(&r["hz"]).unwrap_or(1000.0), q: num(&r["q"]).unwrap_or(1.0), db: num(&r["db"]).unwrap_or(0.0) }).collect();
        if let Some(hz) = num(&s["lowpassHz"]).filter(|h| *h > 0.0) {
            chain.push(StageDef::Lowpass { hz, q_db: -3.0103, dynamic: None });
        }
        let bus = b.bus(BusDef { dest: MASTER, mono: false, tau: 0.02, chain, init: BusParam::default() });
        let pairs = gears
            .iter()
            .filter_map(|g| {
                let (d, c) = (file(&mut b, g["drive"].as_str()?), file(&mut b, g["coast"].as_str()?));
                Some(MeshPair { drive: b.voice(d, bus), coast: b.voice(c, bus), shaft_hz: num(&g["shaftHz"]).unwrap_or(100.0), ratio: num(&g["ratio"]) })
            })
            .collect();
        let gain = pg(&s["gain"]);
        let view_gain = if int_set {
            [0.0, gain[1]]
        } else if has_int {
            [gain[0], 0.0]
        } else {
            gain
        };
        let sl = &s["speedLevel"];
        meshes.push((
            GearMesh { pairs, speed_level: num(&sl["dbPerDoubling"]).map(|d| (d, num(&sl["refHz"]))), floor: num(&s["floor"]).unwrap_or(0.2).clamp(0.0, 1.0) },
            view_gain,
        ));
    }
    let mg = &m["mgu"];
    let mgu = match (mg["file"].as_str(), num(&mg["baseRpm"]), num(&mg["fullKw"])) {
        (Some(f), Some(r), Some(kw)) if r > 0.0 && kw > 0.0 => {
            let c = file(&mut b, f);
            Some(Mgu { slot: b.voice(c, MASTER), base_rpm: r, full_kw: kw, gain: pg(&mg["gain"]) })
        }
        _ => None,
    };
    let dl = &m["driveline"];
    let driveline = num(&dl["kmhPerRadS"]).map(|k| Driveline {
        kmh_per_rad_s: k,
        torque_ref: num(&dl["torqueRefNm"]).unwrap_or(1000.0),
        coast_ref: num(&dl["coastTorqueRefNm"]),
        floor: num(&dl["floor"]).unwrap_or(0.15).clamp(0.0, 1.0),
        gain: pg(&dl["gain"]),
    });
    let rpm_shots = ["ext", "int"].map(|k| {
        arr(&m["rpmShots"][k])
            .iter()
            .filter_map(|e| {
                let r = arr(&e["range"]);
                Some(RpmShot {
                    clip: file(&mut b, e["file"].as_str()?),
                    seconds: num(&e["seconds"]).unwrap_or(1.0),
                    rpm: num(&e["rpm"]).unwrap_or(5000.0),
                    range: (num(r.first()?)?, r.get(1).and_then(num)),
                    gain: table(&e["gain"]).unwrap_or(vec![(0.0, 1.0)]),
                    throttle: table(&e["throttle"]).unwrap_or(vec![(0.0, 1.0)]),
                    delay: num(&e["delayS"]).unwrap_or(0.0),
                })
            })
            .collect()
    });
    let mut oneshots: HashMap<String, Vec<Shot>> = HashMap::new();
    for x in arr(&m["oneshots"]) {
        let (Some(role), Some(f)) = (x["role"].as_str(), x["file"].as_str()) else { continue };
        let shot = Shot { clip: file(&mut b, f), gain: num(&x["gain"]).unwrap_or(1.0), rate: num(&x["rate"]).unwrap_or(1.0) };
        oneshots.entry(role.to_string()).or_default().push(shot);
    }
    // The granular engine's sweeps
    let gm = &m["granular"];
    let granular = (!arr(&gm["tracks"]).is_empty()).then(|| GranDef {
        tracks: arr(&gm["tracks"])
            .iter()
            .filter_map(|t| {
                let source = t["source"].as_str().unwrap_or("");
                Some(GranTrackDef {
                    clip: file(&mut b, t["file"].as_str()?),
                    samples: t["samples"].as_f64().unwrap_or(1.0),
                    grains: arr(&t["grains"]).iter().filter_map(Value::as_f64).collect(),
                    on: t["layer"].as_str() != Some("off"),
                    ext: num(&gm["mix"]["ext"][source]).unwrap_or(0.0),
                    int: num(&gm["mix"]["int"][source]).unwrap_or(0.0),
                })
            })
            .collect(),
        trigger: gm["trigger"].as_f64().unwrap_or(0.03),
        window: gm["window"].as_f64().unwrap_or(0.012),
        lockstep: gm["lockstep"].as_bool() == Some(true),
    });

    let curve = |k: &str| table(&m["throttleCurve"][k]).unwrap_or_default();
    let tgain = |v: &Value| Some((table(&v["on"])?, table(&v["off"])?));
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
    let bf = &m["backfire"];
    let backfire = bf.is_object().then(|| Backfire {
        trigger_gas: num(&bf["triggerGas"]).unwrap_or(0.8),
        max_gas: num(&bf["maxGas"]).unwrap_or(0.1),
        min_rpm: num(&bf["minRpm"]).unwrap_or(0.0),
        max_rpm: num(&bf["maxRpm"]).unwrap_or(f32::MAX),
        throttle_gain: [table(&bf["throttleGain"]["ext"]).unwrap_or(vec![(0.0, 1.0)]), table(&bf["throttleGain"]["int"]).unwrap_or(vec![(0.0, 1.0)])],
        chance: [num(&bf["chance"]["ext"]).unwrap_or(1.0), num(&bf["chance"]["int"]).unwrap_or(1.0)],
        jitter_st: [num(&bf["pitchJitterSt"]["ext"]).unwrap_or(0.0), num(&bf["pitchJitterSt"]["int"]).unwrap_or(0.0)],
    });
    let cone = &m["cone"];
    let front_list = arr(&m["engineFront"]);
    let spec = BankSpec {
        front: (!front_list.is_empty()).then(|| [loop_defs(&mut b, dir, &front_list, "on", "rpm"), loop_defs(&mut b, dir, &front_list, "off", "rpm")]),
        throttle_gain_front: tgain(&m["throttleGainFront"]),
        cone: cone.is_object().then(|| (table(&cone["rear"]).unwrap_or(vec![(0.0, 1.0)]), table(&cone["front"]).unwrap_or(vec![(0.0, 0.0)]), table(&cone["lowpassHz"]))),
        engine: engine_defs,
        throttle_curve: [curve("ext"), curve("int")],
        throttle_gain: [tgain(&m["throttleGain"]["ext"]), tgain(&m["throttleGain"]["int"])],
        rpm_floor: num(&m["rpmFloor"]),
        shift: shift.clone(),
        backfire: backfire.clone(),
        skid_ext: m["skid"]["ext"]["file"].as_str().map(|f| file(&mut b, f)),
        oneshots: oneshots.clone(),
    };
    let rivals = Rivals::new(&mut b, &spec);

    let tm = &m["turboMix"];
    let turbo_mix = tm.is_object().then(|| (view_pair(&tm["view"]).unwrap_or([1.0, 1.0]), num(&tm["maxBoost"]).unwrap_or(2.0), num(&tm["bovBelow"]), table(&tm["bovThrottle"])));
    let xm = &m["transmissionMix"];
    let trans_mix = xm.is_object().then(|| (table(&xm["throttleGain"]).unwrap_or(vec![(0.0, 1.0)]), view_pair(&xm["view"]).unwrap_or([1.0, 1.0]), num(&xm["maxSpeed"]).unwrap_or(350.0)));
    let lf = &m["loadFilter"];

    let n = b.voices.len();
    let bus_init: Vec<BusParam> = b.buses.iter().map(|d| d.init).collect();
    let gran = granular.as_ref().map(|_| GranParam { rpm: 6000.0, ..default() });
    let shared = Arc::new(Mutex::new(Shared { targets: vec![Target::default(); n], buses: bus_init.clone(), ..default() }));
    let stop = Arc::new(AtomicBool::new(false));
    {
        let (shared, stop) = (shared.clone(), stop.clone());
        let setup = MixerSetup { clips: b.clips, voices: b.voices, buses: b.buses, granular };
        std::thread::Builder::new().name("engine-sound".into()).spawn(move || run_mixer(shared, setup, stop)).ok()?;
    }
    info!("engine sound: {} ({} loops{})", m["source"].as_str().unwrap_or("?"), n, if gran.is_some() { ", granular engine" } else { "" });
    Some(EngineSound {
        shared,
        _runner: Runner { stop },
        master: 0.9,
        targets: vec![Target::default(); n],
        buses: bus_init,
        shots_out: Vec::new(),
        shot_set: Vec::new(),
        shot_stop: Vec::new(),
        next_id: 1,
        gran,
        spec: Arc::new(spec),
        engine,
        turbo_gained: tm.is_object() && gained(&turbo),
        turbo_on,
        turbo_off,
        trans_gained: xm.is_object() && gained(&trans),
        trans_on,
        trans_off,
        skid,
        tc,
        wind,
        rolling,
        bodywork,
        gear_whine,
        meshes,
        mgu,
        driveline,
        rpm_shots,
        rng: Rng(0x2545_F491),
        last_shot: HashMap::new(),
        flat: m["flatEngine"].as_bool() == Some(true),
        load_filter: lf.is_object().then(|| (num(&lf["coastHz"]).unwrap_or(800.0), num(&lf["loadHz"]).unwrap_or(8000.0), num(&lf["tauS"]).unwrap_or(0.025))),
        rpm_range: [num(&m["rpmFloor"]).unwrap_or(lo * 0.75), hi * 1.35],
        pop_min_rpm: num(&m["lift"]["popMinRpm"]).unwrap_or(8500.0),
        crackle_min_rpm: num(&m["lift"]["crackleMinRpm"]).unwrap_or(9000.0),
        downshift_pop_chance: num(&m["lift"]["downshiftPopChance"]).unwrap_or(0.5),
        pop_gain: num(&m["lift"]["popGain"]).unwrap_or(POP_LIFT_GAIN),
        crackle_gain: num(&m["lift"]["crackleGain"]).unwrap_or(POP_CRACKLE_GAIN),
        downshift_pop_gain: num(&m["lift"]["downshiftGain"]).unwrap_or(POP_DOWNSHIFT_GAIN),
        max_burst: num(&m["lift"]["maxBurst"]).map(|v| v.round().max(1.0) as u32).unwrap_or(POP_MAX_BURST),
        burst_gap: m["lift"]["burstGap"]
            .as_array()
            .and_then(|a| Some([a.first()?.as_f64()? as f32, a.get(1)?.as_f64()? as f32]))
            .unwrap_or(POP_BURST_GAP),
        crackle_rate: num(&m["lift"]["crackleRate"]).unwrap_or(POP_CRACKLE_RATE),
        lift_duration_s: num(&m["lift"]["liftDurationS"]).unwrap_or(0.9),
        upshift_pop_gain: num(&m["shift"]["upshiftPopGain"]).unwrap_or(0.0),
        upshift_pop_min_rpm: num(&m["shift"]["upshiftPopMinRpm"]).unwrap_or(4500.0),
        upshift_pop_min_throttle: num(&m["shift"]["upshiftPopMinThrottle"]).unwrap_or(0.65),
        exhaust_flash: 0.0,
        limiter_retrigger_s: num(&m["limiterRetriggerS"]).unwrap_or(0.9),
        turbo_mix,
        trans_mix,
        now: 0.0,
        last_seen: -1.0,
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
        backfires_playing: Vec::new(),
        rpm_shot_prev: -1.0,
        rpm_shots_playing: Vec::new(),
        prev_turbo_boost: 0.0,
        tc_level: 0.0,
        tc_off_s: f32::INFINITY,
        bodywork_level: 0.0,
        rivals,
        log: std::env::var("MONZAIRE_AUDIO_REC").ok().and_then(|p| std::fs::File::create(format!("{p}.csv")).ok()).map(std::io::BufWriter::new),
    })
}

impl EngineSound {
    /// One of the role's recordings (not the last one played), at the level and pitch asked times its event's own
    fn play(&mut self, role: &str, gain: f32, when: f32, rate: f32) -> Option<u32> {
        let key = if !self.spec.oneshots.contains_key(role) && role == "pop_ext" { "backfire_ext" } else { role };
        let len = self.spec.oneshots.get(key).map(Vec::len).filter(|&l| l > 0)?;
        let mut idx = (self.rng.next() * len as f32) as usize % len;
        if len > 1 && self.last_shot.get(key) == Some(&idx) {
            idx = (idx + 1 + (self.rng.next() * (len - 1) as f32) as usize) % len;
        }
        self.last_shot.insert(key.to_string(), idx);
        let shot = self.spec.oneshots[key][idx];
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1).max(1);
        self.shots_out.push(ShotCmd { id, clip: shot.clip, bus: MASTER, gain: gain * shot.gain, rate: rate * shot.rate, delay: when });
        Some(id)
    }

    fn pop(&mut self, role: &str, base: f32, when: f32) {
        let gain = base * self.rng.range(POP_GAIN_JITTER);
        let rate = self.rng.range(POP_PITCH);
        if self.play(role, gain, when, rate).is_some() {
            self.exhaust_flash = 1.0;
        }
    }

    fn per_view(&self, levels: [f32; 2]) -> f32 {
        levels[0] * (self.view_mix * FRAC_PI_2).cos() + levels[1] * (self.view_mix * FRAC_PI_2).sin()
    }

    fn view_gain(&self, g: [f32; 2]) -> f32 {
        g[0] * (1.0 - self.view_mix) + g[1] * self.view_mix
    }

    /// `updateRpmShots`: a shot starts its delay after the revs enter its range from outside it, restarts if they
    /// enter again, and follows the revs and the throttle while it sounds; `rpm` < 0: the engine is off
    fn update_rpm_shots(&mut self, rpm: f32, throttle: f32) {
        let prev = self.rpm_shot_prev;
        self.rpm_shot_prev = rpm;
        let now = self.now;
        let level = |e: &RpmShot, rpm: f32| lerp_table(&e.gain, rpm) * lerp_table(&e.throttle, throttle);
        let rate = |e: &RpmShot, rpm: f32| (rpm / e.rpm).clamp(0.25, 4.0);
        if prev >= 0.0 && rpm >= 0.0 {
            for view in 0..2 {
                let share = if view == 1 { self.view_mix } else { 1.0 - self.view_mix };
                if share <= 0.002 {
                    continue;
                }
                for i in 0..self.rpm_shots[view].len() {
                    let e = self.rpm_shots[view][i].clone();
                    let inside = |x: f32| x >= e.range.0 && e.range.1.is_none_or(|h| x < h);
                    if inside(prev) || !inside(rpm) {
                        continue;
                    }
                    let mut k = 0;
                    while k < self.rpm_shots_playing.len() {
                        let p = self.rpm_shots_playing[k];
                        if p.1 == view && p.2 == i {
                            self.shot_stop.push(p.0);
                            self.rpm_shots_playing.remove(k);
                        } else {
                            k += 1;
                        }
                    }
                    let id = self.next_id;
                    self.next_id = self.next_id.wrapping_add(1).max(1);
                    let bus = if view == 1 { VIEW_INT } else { VIEW_EXT };
                    self.shots_out.push(ShotCmd { id, clip: e.clip, bus, gain: level(&e, rpm), rate: rate(&e, rpm), delay: e.delay.max(0.0) });
                    self.rpm_shots_playing.push((id, view, i, now + e.delay.max(0.0) + e.seconds / 0.25 + 0.05));
                }
            }
        }
        let mut k = 0;
        while k < self.rpm_shots_playing.len() {
            let (id, view, i, ends) = self.rpm_shots_playing[k];
            if now > ends {
                self.rpm_shots_playing.remove(k);
                continue;
            }
            if rpm >= 0.0 {
                let e = &self.rpm_shots[view][i];
                self.shot_set.push((id, level(e, rpm), rate(e, rpm)));
            }
            k += 1;
        }
    }

    /// `Lc26SoundBank.update`; returns the engine filter's cutoff (Hz) and shelf (dB)
    fn step(&mut self, inp: &Inputs, dt: f32) -> (f32, f32) {
        let now = self.now;
        let tau = 0.03;
        let view_name = if inp.inside { "int" } else { "ext" };
        self.view_mix += ((inp.inside as u8 as f32) - self.view_mix) * (dt / 0.12).min(1.0);

        // Pedal smoothing: fast attack, slower release; as it is for a bank that hears its source's throttle directly
        let thr = inp.throttle.clamp(0.0, 1.0);
        let shift = self.spec.shift.clone();
        let direct = shift.throttle_cut && !shift.manual;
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
            self.rpm_shot_prev = -1.0;
            for (id, ..) in std::mem::take(&mut self.rpm_shots_playing) {
                self.shot_stop.push(id);
            }
            self.upshift_timer = 0.0;
            self.downshift_timer = 0.0;
            self.lift_timer = 0.0;
        }

        // Gear change, between forward gears only
        let manual = shift.manual;
        if inp.gear != self.prev_gear {
            if self.prev_gear > 0 && inp.gear > 0 {
                let up = inp.gear > self.prev_gear;
                if direct {
                    self.play(&format!("gear_{}_{view_name}", if up { "up" } else { "down" }), 1.0, 0.0, 1.0);
                    if up {
                        self.upshift_len = shift.cut_s.unwrap_or(UPSHIFT_S);
                        self.upshift_timer = self.upshift_len;
                        self.cut_t = 0.0;
                        self.downshift_timer = 0.0;
                        self.blip_t = -1.0;
                    } else {
                        self.upshift_timer = 0.0;
                        self.cut_t = f32::INFINITY;
                        self.blip_t = 0.0;
                        self.downshift_timer = shift.blip.map(|b| b[3]).unwrap_or(0.0);
                    }
                } else if up {
                    self.upshift_len = if manual { shift.clutch_s.unwrap_or(0.25) } else { shift.cut_s.unwrap_or(UPSHIFT_S) };
                    self.upshift_timer = self.upshift_len;
                    self.downshift_timer = 0.0;
                    if !manual {
                        self.play("gear_up", 0.58, 0.0, 1.0);
                        self.play("shift_cut", if inp.inside { 0.42 } else { 0.28 }, 0.0, 1.0);
                        // High-load upshift ignition-cut crack (classic S58 / DCT bark)
                        if self.upshift_pop_gain > 0.0 && inp.rpm >= self.upshift_pop_min_rpm && inp.pedal >= self.upshift_pop_min_throttle {
                            let role = if inp.inside { "upshift_pop_int" } else { "upshift_pop_ext" };
                            let fallback = if inp.inside { "backfire_int" } else { "backfire_ext" };
                            let key = if self.spec.oneshots.contains_key(role) { role } else { fallback };
                            self.pop(key, self.upshift_pop_gain, 0.025);
                        }
                    }
                } else {
                    self.downshift_timer = 0.085;
                    self.upshift_timer = 0.0;
                    if !manual {
                        self.play("gear_down", 0.55, 0.0, 1.0);
                    }
                    // The blip on the overrun: unburnt fuel bangs in the exhaust and the crackle carries on
                    if self.downshift_pop_chance > 0.0 && inp.throttle < 0.25 && inp.rpm > self.pop_min_rpm {
                        self.lift_timer = self.lift_timer.max(self.lift_duration_s.max(POP_LIFT_ON_DOWNSHIFT_S));
                        if self.pop_cooldown == 0.0 && self.rng.next() < self.downshift_pop_chance {
                            let delay = self.rng.range(POP_DOWNSHIFT_DELAY);
                            self.pop(if inp.inside { "backfire_int" } else { "pop_ext" }, self.downshift_pop_gain, delay);
                            self.pop_cooldown = self.rng.range(POP_COOLDOWN);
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
            shift_blip_level(shift.blip, if self.blip_t < 0.0 { -1.0 } else { self.blip_t + dt / 2.0 })
        } else if self.downshift_timer > 0.0 {
            ((1.0 - self.downshift_timer / 0.085) * PI).sin() * 0.78
        } else {
            0.0
        };
        if self.blip_t >= 0.0 {
            self.blip_t = if self.blip_t + dt > shift.blip.map(|b| b[3]).unwrap_or(0.0) { -1.0 } else { self.blip_t + dt };
        }
        let cut_on = direct && self.cut_t < shift.cut_s.unwrap_or(UPSHIFT_S);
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

        // The engine's layers, per view, from its loops or its sweeps
        let alive = if inp.stalled { 0.0 } else { 1.0 };
        let engine_tau = if direct {
            0.006
        } else if shifting {
            0.012
        } else {
            tau
        };
        let mut weights = [0.0f32; 4];
        for view in 0..2 {
            let onness = lerp_table(&self.spec.throttle_curve[view], eff);
            let (w_on, w_off) = match &self.spec.throttle_gain[view] {
                Some((on, off)) => (lerp_table(on, eff), lerp_table(off, eff)),
                None => ((onness * FRAC_PI_2).sin(), (onness * FRAC_PI_2).cos()),
            };
            let (w_on, w_off) = (w_on * on_scale * alive, w_off * off_scale * alive);
            let view_level = if view == 1 { self.view_mix } else { 1.0 - self.view_mix };
            let active = view_level > 0.002 && alive > 0.0;
            if self.gran.is_some() {
                weights[view * 2] = if active { w_on } else { 0.0 };
                weights[view * 2 + 1] = if active { w_off } else { 0.0 };
                continue;
            }
            let [on, off] = &mut self.engine[view];
            on.update(&mut self.targets, rpm, if active { w_on } else { 0.0 }, true, now, engine_tau, pitch_tau, 1.0, Some(eff), None);
            off.update(&mut self.targets, rpm, if active { w_off } else { 0.0 }, true, now, engine_tau, pitch_tau, 1.0, Some(eff), None);
        }
        if let Some(g) = self.gran.as_mut() {
            *g = GranParam { rpm, w: [weights[0], weights[1], weights[2], weights[3]], pitch_tau, tau: engine_tau };
        }
        if self.rpm_shots.iter().any(|l| !l.is_empty()) {
            self.update_rpm_shots(if alive > 0.0 { rpm } else { -1.0 }, eff);
        }

        // Turbo
        let onness_ext = lerp_table(&self.spec.throttle_curve[0], eff);
        let boost = inp.boost.max(0.0);
        if let (true, Some((view, max_boost, bov_below, bov_throttle))) = (self.turbo_gained, self.turbo_mix.clone()) {
            let x = boost.min(max_boost);
            let level = alive * self.per_view(view);
            self.turbo_on.update(&mut self.targets, x, level, false, now, tau, 0.02, 1.0, Some(eff), None);
            if let Some(below) = bov_below {
                if self.prev_turbo_boost >= below && x < below && alive > 0.0 {
                    let g = bov_throttle.as_ref().map(|t| lerp_table(t, eff)).unwrap_or(1.0);
                    if g > 1e-3 {
                        self.play(&format!("blowoff_{view_name}"), g, 0.0, 1.0);
                    }
                }
            }
            self.prev_turbo_boost = x;
        } else {
            let fade = alive * (boost / 0.25).min(1.0) * (0.35 + 0.65 * (boost / 2.2).min(1.0));
            self.turbo_on.update(&mut self.targets, boost, fade * (onness_ext * FRAC_PI_2).sin(), false, now, tau, 0.02, 1.0, None, None);
            self.turbo_off.update(&mut self.targets, boost, fade * (onness_ext * FRAC_PI_2).cos(), false, now, tau, 0.02, 1.0, None, None);
        }

        // Transmission whine by road speed, or by the driveshafts where the bank and the physics have them
        let drive = match (&self.driveline, inp.driveshaft) {
            (Some(d), Some((w, t))) => Some(driveline_mix(d, w, t)),
            _ => None,
        };
        let ds = (if let Some(d) = drive { d.0 } else { inp.speed_kmh }).clamp(0.0, if drive.is_some() { 400.0 } else { 300.0 });
        let min_ds = self.trans_on.keys.first().copied().unwrap_or(20.0);
        let ds_fade = (ds / (min_ds * 0.45).max(20.0)).min(1.0);
        if let (true, Some((tg, view, max_speed))) = (self.trans_gained, self.trans_mix.clone()) {
            let speed = inp.speed_kmh.clamp(0.0, max_speed);
            let level = lerp_table(&tg, eff) * self.per_view(view);
            self.trans_on.update(&mut self.targets, speed, level, true, now, tau, 0.02, 1.0, Some(eff), Some(rpm));
        } else {
            let axis = ds.max(25.0);
            let onness = drive.map(|d| d.1).unwrap_or(onness_ext);
            let level = match (drive, &self.driveline) {
                (Some(d), Some(spec)) => ds_fade * d.2 * self.view_gain(spec.gain),
                _ => ds_fade,
            };
            self.trans_on.update(&mut self.targets, axis, level * (onness * FRAC_PI_2).sin(), true, now, tau, 0.02, 1.0, None, None);
            self.trans_off.update(&mut self.targets, axis, level * (onness * FRAC_PI_2).cos(), true, now, tau, 0.02, 1.0, None, None);
        }

        // Gear whine: the loaded pair at the engine's speed
        if let Some(w) = &self.gear_whine {
            let load = drive.map(|d| d.2).unwrap_or(w.floor + (1.0 - w.floor) * eff) * ds_fade;
            let teeth = (inp.gear >= 1).then(|| w.teeth.get(inp.gear as usize - 1).copied()).flatten();
            let t = match teeth {
                Some(teeth) if inp.rpm > 0.0 => {
                    let rate = ((inp.rpm / 60.0 * teeth) / w.base_hz.max(1.0)).clamp(0.25, 4.0);
                    Target { gain: self.view_gain(w.gain) * clamp01(load), rate, tau: 0.03, pitch_tau: 0.015, wake_rate: rate }
                }
                _ => Target { tau: 0.03, pitch_tau: 0.015, ..default() },
            };
            self.targets[w.slot] = t;
        }
        // The straight-cut pairs (`gearMeshMix`)
        for (mesh, gain) in &self.meshes {
            let load = drive.map(|d| d.2).unwrap_or(mesh.floor + (1.0 - mesh.floor) * eff) * ds_fade;
            let onness = drive.map(|d| d.1).unwrap_or(onness_ext);
            let pair = if inp.gear >= 1 && (inp.gear as usize) <= mesh.pairs.len() && inp.rpm > 0.0 { inp.gear as usize - 1 } else { usize::MAX };
            let mut mix = (1.0, 0.0, 0.0);
            if pair != usize::MAX {
                let p = &mesh.pairs[pair];
                let mut level = (gain[0] * (1.0 - self.view_mix) + gain[1] * self.view_mix) * clamp01(load);
                let rec_hz = p.shaft_hz.max(1.0);
                let mut shaft_hz = inp.rpm / 60.0;
                if let (Some(r), Some((w, _))) = (p.ratio, inp.driveshaft) {
                    if r > 0.0 {
                        shaft_hz = shaft_hz.min(w.abs() * r * 1.15 / TAU);
                    }
                }
                if let Some((db, refhz)) = mesh.speed_level {
                    let r = refhz.unwrap_or(rec_hz).max(1.0);
                    level *= (shaft_hz.max(1e-6) / r).powf(db / (20.0 * 2f32.log10())).min(1.0);
                }
                let on = clamp01(onness);
                mix = ((shaft_hz / rec_hz).clamp(0.25, 4.0), level * (on * FRAC_PI_2).sin(), level * (on * FRAC_PI_2).cos());
            }
            for (i, p) in mesh.pairs.iter().enumerate() {
                let (d, c) = if i == pair { (mix.1, mix.2) } else { (0.0, 0.0) };
                self.targets[p.drive] = Target { gain: d, rate: mix.0, tau: 0.03, pitch_tau: 0.015, wake_rate: mix.0 };
                self.targets[p.coast] = Target { gain: c, rate: mix.0, tau: 0.03, pitch_tau: 0.015, wake_rate: mix.0 };
            }
        }
        // The electric machine: silent with no power, whichever way it flows
        if let Some(g) = &self.mgu {
            let rate = (inp.mgu_rpm.unwrap_or(inp.rpm).max(0.0) / g.base_rpm.max(1.0)).clamp(0.25, 4.0);
            let gain = self.view_gain(g.gain) * clamp01(inp.mgu_kw.abs() / g.full_kw.max(1e-3)).powf(0.6);
            self.targets[g.slot] = Target { gain, rate, tau: 0.04, pitch_tau: 0.03, wake_rate: rate };
        }

        // The source's own backfire: one per lift from the pedal at its trigger down to its maximum, its event's
        // throttle curve on its level while it plays
        if let Some(bf) = self.spec.backfire.clone() {
            let v = inp.inside as usize;
            if foot >= bf.trigger_gas {
                self.backfire_armed = true;
            } else if self.backfire_armed && foot <= bf.max_gas {
                self.backfire_armed = false;
                if rpm >= bf.min_rpm && rpm <= bf.max_rpm && self.rng.next() < bf.chance[v] {
                    let jitter = bf.jitter_st[v];
                    let rate = if jitter > 0.0 { 2f32.powf((2.0 * self.rng.next() - 1.0) * jitter / 12.0) } else { 1.0 };
                    let level = lerp_table(&bf.throttle_gain[v], foot);
                    let role = format!("backfire_{view_name}");
                    let own = self.spec.oneshots.get(&role).and_then(|l| l.first()).map(|s| s.gain).unwrap_or(1.0);
                    if let Some(id) = self.play(&role, level, 0.0, rate) {
                        self.backfires_playing.push((id, own, v, now + 2.0));
                    }
                }
            }
            self.backfires_playing.retain(|p| now <= p.3);
            for &(id, own, v, _) in &self.backfires_playing {
                self.shot_set.push((id, own * lerp_table(&bf.throttle_gain[v], foot), f32::NAN));
            }
        }

        // Lift-off: the blow-off and the overrun's pops, then its crackle
        self.pop_cooldown = (self.pop_cooldown - dt).max(0.0);
        let lifted = self.prev_throttle > 0.55 && foot < 0.15;
        if lifted && boost > 0.8 {
            self.play("blowoff", 0.35 * (boost / 2.0).min(1.0), 0.0, 1.0);
        }
        if lifted && self.spec.backfire.is_none() {
            self.lift_timer = self.lift_duration_s;
            if rpm > self.pop_min_rpm && self.pop_cooldown == 0.0 {
                let role = if inp.inside {
                    "backfire_int"
                } else if self.rng.next() < 0.55 {
                    "backfire_ext"
                } else {
                    "pop_ext"
                };
                let count = 1 + (self.rng.next() * self.max_burst as f32) as u32;
                let mut delay = 0.0;
                for _ in 0..count.min(self.max_burst) {
                    self.pop(role, self.pop_gain, delay);
                    delay += self.rng.range(self.burst_gap);
                }
                self.pop_cooldown = POP_LIFT_COOLDOWN;
            }
        }
        self.lift_timer = (self.lift_timer - dt).max(0.0);
        if self.spec.backfire.is_none() && self.lift_timer > 0.0 && foot < 0.12 && rpm > self.crackle_min_rpm && self.pop_cooldown == 0.0 && self.rng.next() < dt * self.crackle_rate {
            self.pop(if inp.inside { "backfire_int" } else { "pop_ext" }, self.crackle_gain, 0.0);
            self.pop_cooldown = self.rng.range(POP_COOLDOWN);
        }
        self.prev_throttle = foot;

        // Tyre skid, per view
        for view in 0..2 {
            let Some((slot, gain, rate)) = self.skid[view] else { continue };
            let view_level = if view == 1 { self.view_mix } else { 1.0 - self.view_mix };
            let level = match gain {
                Some(g) => inp.skid_amount * g,
                None => inp.skid,
            };
            let r = inp.skid_rate * rate.unwrap_or(1.0);
            self.targets[slot] = Target { gain: if view_level > 0.002 { level } else { 0.0 }, rate: r, tau: 0.05, pitch_tau: 0.02, wake_rate: r };
        }
        // Traction control's cut: its events' level and pitch per view and their release after it, or a plain loop
        if let Some(tc) = &self.tc {
            if let (Some(gain), Some(release)) = (tc.gain, &tc.release) {
                self.tc_off_s = if inp.tc_active { 0.0 } else { self.tc_off_s + dt };
                self.tc_level = if inp.tc_active { self.tc_level + (1.0 - self.tc_level) * (dt / 0.03).min(1.0) } else { self.tc_level.min(lerp_table(release, self.tc_off_s)) };
                let vm = self.view_mix;
                let pv = |l: [f32; 2]| l[0] * (vm * FRAC_PI_2).cos() + l[1] * (vm * FRAC_PI_2).sin();
                if let Some(slots) = tc.views {
                    for v in 0..2 {
                        let mut only = [0.0; 2];
                        only[v] = gain[v];
                        self.targets[slots[v]] = Target { gain: self.tc_level * pv(only), rate: tc.rate[v], tau: 0.01, pitch_tau: 0.02, wake_rate: tc.rate[v] };
                    }
                } else if let Some(slot) = tc.slot {
                    let r = pv(tc.rate);
                    self.targets[slot] = Target { gain: self.tc_level * pv(gain), rate: r, tau: 0.01, pitch_tau: 0.02, wake_rate: r };
                }
            } else if let Some(slot) = tc.slot.or(tc.views.map(|v| v[0])) {
                let to = if inp.tc_active { 1.0 } else { 0.0 };
                self.tc_level += (to - self.tc_level) * (dt / if inp.tc_active { 0.03 } else { 0.12 }).min(1.0);
                self.targets[slot] = Target { gain: self.tc_level * 0.35, ..default() };
            }
        }

        // Ambient loops: by their own curves, or the wind by the square of the speed, the tyres rolling, the bodywork
        let speed_share = (inp.speed_kmh / 300.0).clamp(0.0, 1.0);
        let roll_share = (inp.speed_kmh / 200.0).clamp(0.0, 1.0);
        let vm = self.view_mix;
        let fallback = [
            (0.45 * speed_share * speed_share * (0.6 + 0.4 * vm), 0.8 + 0.35 * speed_share, 0.08),
            (0.3 * roll_share.powf(0.8) * (1.0 - 0.3 * vm), (0.55 + 0.75 * (inp.speed_kmh / 250.0)).clamp(0.5, 1.5), 0.08),
            (0.5 * clamp01(inp.bodywork) * vm, 1.0, 0.05),
        ];
        for (i, a) in [&self.wind, &self.rolling, &self.bodywork].into_iter().enumerate() {
            let Some(a) = a else { continue };
            let t = match &a.gain {
                Some(g) => {
                    let x = if a.bodywork { clamp01(inp.bodywork) } else { inp.speed_kmh.max(0.0) };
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
            if self.play(&format!("limiter_{view_name}"), 1.0, 0.0, 1.0).is_none() {
                self.play("limiter", if inp.inside { 0.3 } else { 0.18 }, 0.0, 1.0);
            }
            self.limiter_cooldown = self.limiter_retrigger_s;
        }
        (cutoff, shelf)
    }
}

// =================================================================================================================
// The rivals (`opponent-audio.ts`)

const RIVAL_VOICES: usize = 8;
/// LibreCorsa's nearest voices use HRTF and play both grids; here every voice pans at equal power, the nearest four
/// play both grids as there
const FULL_VOICES: usize = 4;
const CULL_DISTANCE_M: f32 = 450.0;
const REF_DISTANCE_M: f32 = 7.0;
const SPEED_OF_SOUND_MS: f32 = 343.0;
const CAMERA_CUT_SPEED_MS: f32 = 140.0;
const RPM_TO_RADS: f32 = TAU / 60.0;
const WHEEL_RADIUS_M: f32 = 0.34;

struct RivalVoice {
    bus: usize,
    on: Grid,
    off: Grid,
    front: Option<[Grid; 2]>,
    skid: usize,
    peer: Option<String>,
    rank: usize,
    throttle: f32,
    rpm: f32,
    est_gear: i32,
    prev_gear: i32,
    shift_timer: f32,
    cut_t: f32,
    blip_t: f32,
    backfire_armed: bool,
    doppler: f32,
    skid_level: f32,
    prev_contact: bool,
    scrape_cooldown: f32,
    placed: bool,
}

struct Rivals {
    voices: Vec<RivalVoice>,
    scrape: [usize; 3],
    bank_skid: bool,
    rpm_min: f32,
    rpm_max: f32,
    listener: Option<Vec3>,
    listener_vel: Vec3,
    interior: f32,
    rng: Rng,
}

/// LibreCorsa's `nominalGearRpm`: gear and revs from road speed through a nominal gearbox
fn nominal_gear_rpm(speed: f32, limiter: f32, gear: i32) -> (i32, f32) {
    let gt3 = limiter < 9500.0;
    let (gears, vmax, step) = if gt3 { (6, 78.0, 0.786) } else { (8, 95.0, 0.82) };
    let top = |g: i32| vmax * f32::powi(step, gears - g);
    let mut g = gear.clamp(1, gears);
    if g < gears && speed / top(g) > 0.96 {
        g += 1;
    } else if g > 1 && speed / top(g) < 0.62 {
        g -= 1;
    }
    (g, limiter * (speed / top(g)).clamp(0.32, 1.0))
}

/// Web Audio's equal-power panner on a mono source at `rel` (listener frame: −Z ahead, +X right)
fn equal_power_pan(rel: Vec3) -> [f32; 2] {
    let p = Vec3::new(rel.x, 0.0, rel.z);
    if p.length_squared() < 1e-9 {
        return [FRAC_PI_2.cos() * 0.0 + std::f32::consts::FRAC_1_SQRT_2, std::f32::consts::FRAC_1_SQRT_2];
    }
    let p = p.normalize();
    let mut az = p.x.clamp(-1.0, 1.0).acos().to_degrees();
    if p.z > 0.0 {
        az = 360.0 - az;
    }
    az = if (0.0..=270.0).contains(&az) { 90.0 - az } else { 450.0 - az };
    if az < -90.0 {
        az = -180.0 - az;
    } else if az > 90.0 {
        az = 180.0 - az;
    }
    let x = (az + 90.0) / 180.0;
    [(x * FRAC_PI_2).cos(), (x * FRAC_PI_2).sin()]
}

impl Rivals {
    fn new(b: &mut Builder, spec: &BankSpec) -> Self {
        let skid_clip = spec.skid_ext.unwrap_or_else(|| b.clip(ClipSrc::SkidNoise));
        let scrape = [0, 1, 2].map(|k| b.clip(ClipSrc::Scrape(k)));
        let voices = (0..RIVAL_VOICES)
            .map(|_| {
                let bus = b.bus(BusDef {
                    dest: RIVALS,
                    mono: true,
                    tau: 0.015,
                    chain: vec![StageDef::Lowpass { hz: 18000.0, q_db: 0.5, dynamic: Some(0) }],
                    init: BusParam { gain: 0.0, pan: [std::f32::consts::FRAC_1_SQRT_2; 2], f: [18000.0, 0.0] },
                });
                RivalVoice {
                    bus,
                    on: Grid::new(b, &spec.engine[0][0], bus),
                    off: Grid::new(b, &spec.engine[0][1], bus),
                    front: spec.front.as_ref().filter(|_| spec.cone.is_some() && spec.throttle_gain_front.is_some()).map(|f| [Grid::new(b, &f[0], bus), Grid::new(b, &f[1], bus)]),
                    skid: b.voice(skid_clip, bus),
                    peer: None,
                    rank: RIVAL_VOICES,
                    throttle: 0.0,
                    rpm: 0.0,
                    est_gear: 1,
                    prev_gear: 0,
                    shift_timer: 0.0,
                    cut_t: f32::INFINITY,
                    blip_t: -1.0,
                    backfire_armed: false,
                    doppler: 1.0,
                    skid_level: 0.0,
                    prev_contact: false,
                    scrape_cooldown: 0.0,
                    placed: false,
                }
            })
            .collect();
        let ext: Vec<f32> = spec.engine[0].iter().flatten().map(|d| d.key).collect();
        Rivals {
            voices,
            scrape,
            bank_skid: spec.skid_ext.is_some(),
            rpm_min: spec.rpm_floor.unwrap_or(ext.iter().copied().fold(f32::MAX, f32::min) * 0.75),
            rpm_max: ext.iter().copied().fold(0.0, f32::max) * 1.35,
            listener: None,
            listener_vel: Vec3::ZERO,
            interior: 0.0,
            rng: Rng(0x1234_5679),
        }
    }
}

impl RivalVoice {
    fn assign(&mut self, peer: Option<String>, rank: usize) {
        if peer.is_some() {
            self.rpm = 0.0;
        }
        self.rank = if peer.is_none() { RIVAL_VOICES } else { rank };
        self.peer = peer;
        self.throttle = 0.0;
        self.est_gear = 1;
        self.prev_gear = 0;
        self.shift_timer = 0.0;
        self.cut_t = f32::INFINITY;
        self.blip_t = -1.0;
        self.backfire_armed = false;
        self.doppler = 1.0;
        self.skid_level = 0.0;
        self.prev_contact = false;
        self.scrape_cooldown = 0.0;
        self.placed = false;
    }

    fn silence(&mut self, tg: &mut [Target], now: f32) {
        let r = if self.rpm > 0.0 { self.rpm } else { 1.0 };
        let d = self.doppler;
        self.on.update(tg, r, 0.0, true, now, 0.05, 0.02, d, None, None);
        self.off.update(tg, r, 0.0, true, now, 0.05, 0.02, d, None, None);
        if let Some([a, b]) = self.front.as_mut() {
            a.update(tg, r, 0.0, true, now, 0.05, 0.02, d, None, None);
            b.update(tg, r, 0.0, true, now, 0.05, 0.02, d, None, None);
        }
        tg[self.skid] = Target { tau: 0.05, ..default() };
    }
}

impl EngineSound {
    /// `OpponentAudio.update`: the nearest cars get the voices, each placed around the camera
    fn rivals(&mut self, cars: &[crate::race::RivalSound], codes: &[String], cam: &GlobalTransform, inside: bool, dt: f32) {
        let now = self.now;
        let spec = self.spec.clone();
        let r = &mut self.rivals;
        let pos = cam.translation();
        let inv = cam.rotation().inverse();
        let mut cut = false;
        match r.listener {
            None => {
                r.listener_vel = Vec3::ZERO;
                cut = true;
            }
            Some(last) => {
                let v = (pos - last) / dt.max(1e-4);
                if v.length() > CAMERA_CUT_SPEED_MS {
                    cut = true;
                    r.listener_vel = Vec3::ZERO;
                } else {
                    r.listener_vel = r.listener_vel.lerp(v, (dt / 0.12).min(1.0));
                }
            }
        }
        r.listener = Some(pos);
        // The cockpit hears the field through the helmet and the bodywork
        r.interior += ((inside as u8 as f32) - r.interior) * (dt / 0.12).min(1.0);
        self.buses[RIVALS].f[0] = 18000.0 - r.interior * 15000.0;
        self.buses[RIVALS].gain = 0.85 - r.interior * 0.35;

        // The nearest cars, nearest first
        let mut cand: Vec<(usize, f32)> = cars.iter().enumerate().map(|(i, c)| (i, c.position.distance(pos))).filter(|c| c.1 < CULL_DISTANCE_M).collect();
        cand.sort_by(|a, b| a.1.total_cmp(&b.1));
        cand.truncate(RIVAL_VOICES);
        let id = |i: usize| codes.get(i).cloned().unwrap_or_else(|| i.to_string());
        let mut taken = vec![false; cand.len()];
        for v in &mut r.voices {
            let found = v.peer.as_ref().and_then(|p| (0..cand.len()).find(|&k| !taken[k] && id(cand[k].0) == *p));
            match found {
                Some(k) => {
                    taken[k] = true;
                    v.rank = k;
                }
                None if v.peer.is_some() => v.assign(None, RIVAL_VOICES),
                None => {}
            }
        }
        for k in 0..cand.len() {
            if taken[k] {
                continue;
            }
            let Some(free) = r.voices.iter_mut().find(|v| v.peer.is_none()) else { break };
            free.assign(Some(id(cand[k].0)), k);
            taken[k] = true;
        }

        let tg = &mut self.targets;
        let buses = &mut self.buses;
        let limiter = 12000.0;
        for v in &mut r.voices {
            let Some((ci, dist)) = (v.peer.is_some() && v.rank < cand.len()).then(|| cand[v.rank]) else {
                v.silence(tg, now);
                buses[v.bus].gain = 0.0;
                continue;
            };
            let p = &cars[ci];
            let rel_world = p.position - pos;
            let mut doppler = 1.0;
            if dist > 0.5 {
                let u = rel_world / dist;
                let v_src = -p.velocity.dot(u);
                let v_lis = r.listener_vel.dot(u);
                doppler = ((SPEED_OF_SOUND_MS + v_lis) / (SPEED_OF_SOUND_MS - v_src.min(SPEED_OF_SOUND_MS * 0.8))).clamp(0.6, 1.7);
            }
            // The cone: 0 with the listener straight behind the car, 180 ahead (+Z is its forward)
            let fwd = p.rotation * Vec3::Z;
            let cone_deg = if dist > 0.01 { (fwd.dot(rel_world) / dist).clamp(-1.0, 1.0).acos().to_degrees() } else { 0.0 };
            let rel = inv * rel_world;
            // Placed: panning and inverse distance on its bus, air absorption (and the cone's low-pass) as its filter
            let bus = &mut buses[v.bus];
            bus.pan = equal_power_pan(rel);
            bus.gain = REF_DISTANCE_M / (REF_DISTANCE_M + (dist.max(REF_DISTANCE_M) - REF_DISTANCE_M));
            let cone_hz = spec.cone.as_ref().and_then(|c| c.2.as_ref()).map(|t| lerp_table(t, cone_deg)).unwrap_or(f32::INFINITY);
            bus.f[0] = cone_hz.min((18000.0 / (1.0 + dist / 70.0)).max(1400.0));

            v.doppler = if cut || !v.placed { doppler } else { v.doppler + (doppler - v.doppler) * (dt / 0.06).min(1.0) };
            v.placed = true;
            let thr = clamp01(p.throttle);
            v.throttle += (thr - v.throttle) * (dt * if thr > v.throttle { 18.0 } else { 10.0 }).min(1.0);
            let speed = Vec2::new(p.velocity.x, p.velocity.z).length();
            let rear = 0.5 * (p.wheel_rpm[2].abs() + p.wheel_rpm[3].abs()) * RPM_TO_RADS * WHEEL_RADIUS_M;
            let (mut target_rpm, gear) = if p.rpm > 0.0 {
                (p.rpm, p.gear)
            } else {
                let (g, rpm) = nominal_gear_rpm(speed.max(rear), limiter, v.est_gear);
                v.est_gear = g;
                (rpm, g)
            };
            let direct = spec.shift.throttle_cut;
            let gear_shots = |role: &str| spec.oneshots.get(role).cloned().unwrap_or_default();
            let shot = |list: &[Shot], gain: f32, rate: f32, rng: &mut Rng, out: &mut Vec<ShotCmd>| {
                if list.is_empty() {
                    return;
                }
                let s = list[(rng.next() * list.len() as f32) as usize % list.len()];
                out.push(ShotCmd { id: 0, clip: s.clip, bus: v.bus, gain: s.gain * gain, rate: s.rate * rate * v.doppler, delay: 0.0 });
            };
            if gear != v.prev_gear && direct {
                if v.prev_gear > 0 && gear > 0 {
                    let up = gear > v.prev_gear;
                    shot(&gear_shots(if up { "gear_up_ext" } else { "gear_down_ext" }), 1.0, 1.0, &mut r.rng, &mut self.shots_out);
                    if up {
                        v.cut_t = 0.0;
                    } else {
                        v.blip_t = 0.0;
                    }
                }
                v.prev_gear = gear;
            } else if gear != v.prev_gear {
                if v.prev_gear > 0 && gear > v.prev_gear {
                    v.shift_timer = 0.06;
                }
                v.prev_gear = gear;
            }
            v.shift_timer = (v.shift_timer - dt).max(0.0);
            target_rpm = target_rpm.clamp(r.rpm_min, r.rpm_max);
            v.rpm = if v.rpm == 0.0 { target_rpm } else { v.rpm + (target_rpm - v.rpm) * (dt / 0.03).min(1.0) };

            let mut heard = v.throttle;
            if direct {
                let blip = shift_blip_level(spec.shift.blip, if v.blip_t < 0.0 { -1.0 } else { v.blip_t + dt / 2.0 });
                heard = if v.cut_t < spec.shift.cut_s.unwrap_or(0.0) { 0.0 } else { thr.max(blip) };
                v.cut_t += dt;
                if v.blip_t >= 0.0 {
                    v.blip_t = if v.blip_t + dt > spec.shift.blip.map(|b| b[3]).unwrap_or(0.0) { -1.0 } else { v.blip_t + dt };
                }
            }
            let onness = if spec.throttle_curve[0].is_empty() { heard } else { lerp_table(&spec.throttle_curve[0], heard) };
            let cut01 = if !direct && v.shift_timer > 0.0 { 0.55 } else { 1.0 };
            let full = v.rank < FULL_VOICES;
            let (g_on, g_off) = match &spec.throttle_gain[0] {
                Some((on, off)) => (lerp_table(on, heard), lerp_table(off, heard)),
                None => ((onness * FRAC_PI_2).sin(), (onness * FRAC_PI_2).cos()),
            };
            let w_on = (if full { g_on } else { g_on.max(0.6) }) * cut01;
            let w_off = if full { g_off * if !direct && v.shift_timer > 0.0 { 0.75 } else { 1.0 } } else { 0.0 };
            let etau = if direct { 0.006 } else { 0.03 };
            let rear_gain = spec.cone.as_ref().map(|c| lerp_table(&c.0, cone_deg)).unwrap_or(1.0);
            v.on.update(tg, v.rpm, w_on * rear_gain, true, now, etau, 0.02, v.doppler, Some(heard), None);
            v.off.update(tg, v.rpm, w_off * rear_gain, true, now, etau, 0.02, v.doppler, Some(heard), None);
            if let (Some([fon, foff]), Some(cone), Some((tgo, tgf))) = (v.front.as_mut(), spec.cone.as_ref(), spec.throttle_gain_front.as_ref()) {
                let ahead = lerp_table(&cone.1, cone_deg);
                let (f_on, f_off) = (lerp_table(tgo, heard), lerp_table(tgf, heard));
                fon.update(tg, v.rpm, (if full { f_on } else { f_on.max(0.6) }) * ahead, true, now, etau, 0.02, v.doppler, None, None);
                foff.update(tg, v.rpm, if full { f_off * ahead } else { 0.0 }, true, now, etau, 0.02, v.doppler, None, None);
            }
            // Its backfire on a lift, as the bank's (a `throttleCut` bank), near voices only
            if let (Some(bf), true, true) = (&spec.backfire, direct, full) {
                if thr >= bf.trigger_gas {
                    v.backfire_armed = true;
                } else if v.backfire_armed && thr <= bf.max_gas {
                    v.backfire_armed = false;
                    if v.rpm >= bf.min_rpm && v.rpm <= bf.max_rpm && r.rng.next() < bf.chance[0] {
                        let j = bf.jitter_st[0];
                        let rate = if j > 0.0 { 2f32.powf((2.0 * r.rng.next() - 1.0) * j / 12.0) } else { 1.0 };
                        shot(&gear_shots("backfire_ext"), lerp_table(&bf.throttle_gain[0], thr), rate, &mut r.rng, &mut self.shots_out);
                    }
                }
            }
            // Tyres: slip angle between heading and travel, and the wheels against the road
            let mut skid_target = 0.0;
            if speed > 6.0 {
                let f2 = Vec2::new(fwd.x, fwd.z);
                let fl = f2.length().max(1e-6);
                let cos_a = (f2.x * p.velocity.x + f2.y * p.velocity.z) / (fl * speed);
                let slip_angle = cos_a.abs().clamp(-1.0, 1.0).acos();
                let long = (0..4).map(|i| (p.wheel_rpm[i].abs() * RPM_TO_RADS * WHEEL_RADIUS_M - speed).abs() / speed.max(8.0)).fold(0.0, f32::max);
                skid_target = clamp01((slip_angle - 0.07) / 0.18).max(clamp01((long - 0.12) / 0.3)) * (speed / 15.0).min(1.0);
            }
            v.skid_level += (skid_target - v.skid_level) * (dt / if skid_target > v.skid_level { 0.04 } else { 0.12 }).min(1.0);
            let level = (if r.bank_skid { 0.5 } else { 0.9 }) * v.skid_level.sqrt();
            let rate = (0.9 + 0.2 * v.skid_level) * v.doppler;
            tg[v.skid] = Target { gain: if full { level } else { 0.0 }, rate, tau: 0.05, pitch_tau: 0.02, wake_rate: rate };
            // A touch: a short scrape
            v.scrape_cooldown = (v.scrape_cooldown - dt).max(0.0);
            if p.contact && !v.prev_contact && v.scrape_cooldown == 0.0 && dist < 120.0 {
                let intensity = (0.35 + speed / 70.0).min(1.0);
                let k = if intensity < 0.6 { 0 } else if intensity < 0.88 { 1 } else { 2 };
                self.shots_out.push(ShotCmd { id: 0, clip: r.scrape[k], bus: v.bus, gain: intensity, rate: 1.0, delay: 0.0 });
                v.scrape_cooldown = 0.35;
            }
            v.prev_contact = p.contact;
        }
    }
}

// =================================================================================================================
// The systems

/// The car's and the rivals' sound from the physics, every frame of driving
/// Pulses 0..1 when an exhaust pop/backfire/upshift-crack fires, driving exhaust flames on procedural cars.
#[derive(Resource, Default)]
pub struct ExhaustFlash(pub f32);

pub fn update(
    time: Res<Time>,
    sound: Option<ResMut<EngineSound>>,
    flash: Option<ResMut<ExhaustFlash>>,
    car: Res<crate::CarState>,
    cam_mode: Res<crate::CameraMode>,
    race: Option<Res<crate::race::Race>>,
    cams: Query<&GlobalTransform, With<crate::MainCamera>>,
) {
    let Some(mut s) = sound else { return };
    let dt = time.delta_secs().clamp(1e-4, 0.1);
    // Back after a gap (pause, menu): the gear and pedal as they are now, no shift or lift heard from before it
    let t = time.elapsed_secs_f64();
    if s.last_seen < 0.0 || t - s.last_seen > 0.3 {
        s.primed = false;
        s.rivals.listener = None;
        for v in &mut s.rivals.voices {
            v.assign(None, RIVAL_VOICES);
        }
    }
    s.last_seen = t;
    s.now += dt;
    let inside = matches!(*cam_mode, crate::CameraMode::Cockpit | crate::CameraMode::TCam | crate::CameraMode::Nose | crate::CameraMode::Dash | crate::CameraMode::Shoulder);
    if !(car.rpm.is_finite() && car.throttle.is_finite() && car.speed_ms.is_finite()) {
        return;
    }
    let a = car.audio;
    let speed_kmh = car.speed_ms.abs() * 3.6;
    let pedal = car.throttle.clamp(0.0, 1.0);
    // The tyres' squeal (`CarAudio.tyreSqueal`, after AC's CarSoundData): the loudest wheel from its slip and load
    let speed = car.speed_ms.abs();
    let have_slip = a.slip_ratio.iter().chain(a.slip_angle_deg.iter()).any(|x| *x != 0.0);
    let (mut amp, mut pitch) = (0.0f32, 0.85f32);
    for i in 0..4 {
        let s_norm = if have_slip { a.slip_ratio[i].hypot(a.slip_angle_deg[i].to_radians()) } else { car.wheels[i].combined_slip * 0.1 };
        let fz = if a.load_n[i] > 0.0 { a.load_n[i] } else { [3200.0, 3200.0, 3800.0, 3800.0][i] };
        let raw = (0.4 * (s_norm * 4.5) * fz * 0.0002 - 0.12).clamp(0.0, 1.0) * (speed * 0.08).min(1.0);
        if raw > amp {
            amp = raw;
            pitch = (1.2 - 0.3 * s_norm - fz * 0.00002).clamp(0.55, 1.15);
        }
    }
    // The bodywork's rattle from the suspension's travel speed
    let target = (a.suspension_ms / 0.35).clamp(0.0, 1.0);
    s.bodywork_level += (target - s.bodywork_level) * (dt / 0.08).min(1.0);
    let inp = Inputs {
        rpm: car.rpm,
        // The load the engine delivers: the pedal less traction control's cut, so the cut is heard
        throttle: pedal * (1.0 - a.tc_cut),
        pedal,
        gear: car.gear,
        speed_kmh,
        boost: (a.boost_bar - 1.0).max(0.0),
        inside,
        limiter_rpm: if car.limiter_rpm > 1000.0 { car.limiter_rpm } else { 12000.0 },
        skid: 0.55 * amp.sqrt(),
        skid_amount: amp.sqrt(),
        skid_rate: 0.85 + 0.25 * pitch,
        tc_active: a.tc_active,
        bodywork: s.bodywork_level,
        stalled: a.stalled,
        driveshaft: a.driveshaft,
        mgu_kw: a.mguk_kw,
        mgu_rpm: a.mgu_rpm,
    };
    let (cutoff, shelf) = s.step(&inp, dt);
    s.exhaust_flash = (s.exhaust_flash - dt * 11.0).max(0.0);
    if let Some(mut flash) = flash {
        flash.0 = s.exhaust_flash;
    }
    let view = [(s.view_mix * FRAC_PI_2).cos(), (s.view_mix * FRAC_PI_2).sin()];
    s.buses[ENGINE].f = [cutoff, shelf];
    s.buses[VIEW_EXT].gain = view[0];
    s.buses[VIEW_INT].gain = view[1];
    if let (Some(race), Ok(cam)) = (race.as_ref(), cams.single()) {
        let codes: Vec<String> = race.cars.iter().map(|c| c.0.clone()).collect();
        let cars = race.sounds.clone();
        s.rivals(&cars, &codes, cam, inside, dt);
    }
    let (now, audio_rpm, boost) = (s.now, s.audio_rpm, inp.boost);
    if let Some(log) = s.log.as_mut() {
        use std::io::Write;
        let _ = writeln!(log, "{now:.3},{:.0},{audio_rpm:.0},{},{pedal:.2},{speed_kmh:.1},{},{boost:.2},{},{:.2}", car.rpm, car.gear, inside as u8, a.tc_active as u8, amp);
    }
    let master = s.master;
    let s = &mut *s;
    if let Ok(mut sh) = s.shared.lock() {
        sh.targets.copy_from_slice(&s.targets);
        sh.buses.copy_from_slice(&s.buses);
        sh.shots.append(&mut s.shots_out);
        for (id, g, r) in s.shot_set.drain(..) {
            // (A NaN pitch leaves the shot's own)
            let rate = if r.is_nan() { 1.0 } else { r };
            sh.shot_set.push((id, g, rate));
        }
        sh.shot_stop.append(&mut s.shot_stop);
        if let Some(g) = s.gran {
            sh.gran = g;
        }
        sh.master = master;
        sh.beat = sh.beat.wrapping_add(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn m3_g80_sound_bank_decodes_and_pops_on_lift() {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../data/cars/m3-g80/audio");
        let manifest_text = std::fs::read_to_string(dir.join("manifest.json")).expect("m3-g80 manifest exists");
        let m: Value = serde_json::from_str(&manifest_text).expect("valid manifest json");

        // Every referenced audio file must exist and decode cleanly
        for view in ["ext", "int"] {
            for e in arr(&m["engine"][view]) {
                let f = e["file"].as_str().expect("file field");
                assert!(decode(&dir.join(f)).is_some(), "failed to decode {f}");
            }
        }
        for e in arr(&m["oneshots"]) {
            let f = e["file"].as_str().expect("file field");
            assert!(decode(&dir.join(f)).is_some(), "failed to decode oneshot {f}");
        }
        assert!(m["lift"]["popMinRpm"].as_f64().unwrap_or(9999.0) <= 3000.0);
        assert!(m["shift"]["upshiftPopGain"].as_f64().unwrap_or(0.0) > 0.3);

        // Verify pop trigger logic in a lightweight BankSpec simulation
        let mut s = EngineSound {
            shared: Arc::new(Mutex::new(Shared::default())),
            _runner: Runner { stop: Arc::new(AtomicBool::new(true)) },
            master: 1.0,
            targets: Vec::new(),
            buses: vec![BusParam::default(); 5],
            shots_out: Vec::new(),
            shot_set: Vec::new(),
            shot_stop: Vec::new(),
            next_id: 1,
            gran: None,
            spec: Arc::new(BankSpec {
                engine: Default::default(),
                front: None,
                throttle_curve: Default::default(),
                throttle_gain: Default::default(),
                throttle_gain_front: None,
                cone: None,
                rpm_floor: None,
                shift: Shift { manual: false, clutch_s: None, cut_s: None, throttle_cut: false, blip: None },
                backfire: None,
                skid_ext: None,
                oneshots: HashMap::from([
                    ("backfire_ext".into(), vec![Shot { clip: 0, gain: 1.0, rate: 1.0 }]),
                    ("pop_ext".into(), vec![Shot { clip: 0, gain: 1.0, rate: 1.0 }]),
                    ("upshift_pop_ext".into(), vec![Shot { clip: 0, gain: 1.0, rate: 1.0 }]),
                    ("gear_up".into(), vec![Shot { clip: 0, gain: 1.0, rate: 1.0 }]),
                    ("gear_down".into(), vec![Shot { clip: 0, gain: 1.0, rate: 1.0 }]),
                    ("shift_cut".into(), vec![Shot { clip: 0, gain: 1.0, rate: 1.0 }]),
                ]),
            }),
            engine: [[Grid::default(), Grid::default()], [Grid::default(), Grid::default()]],
            turbo_gained: false,
            turbo_on: Grid::default(),
            turbo_off: Grid::default(),
            trans_gained: false,
            trans_on: Grid::default(),
            trans_off: Grid::default(),
            skid: [None, None],
            tc: None,
            wind: None,
            rolling: None,
            bodywork: None,
            gear_whine: None,
            meshes: Vec::new(),
            mgu: None,
            driveline: None,
            rpm_shots: [Vec::new(), Vec::new()],
            rng: Rng(0x58_6080),
            last_shot: HashMap::new(),
            flat: false,
            load_filter: None,
            rpm_range: [900.0, 7500.0],
            pop_min_rpm: 2600.0,
            crackle_min_rpm: 2400.0,
            downshift_pop_chance: 1.0,
            pop_gain: 0.88,
            crackle_gain: 0.62,
            downshift_pop_gain: 0.90,
            max_burst: 5,
            burst_gap: [0.045, 0.11],
            crackle_rate: 7.5,
            lift_duration_s: 1.75,
            upshift_pop_gain: 0.74,
            upshift_pop_min_rpm: 4200.0,
            upshift_pop_min_throttle: 0.6,
            exhaust_flash: 0.0,
            limiter_retrigger_s: 0.9,
            turbo_mix: None,
            trans_mix: None,
            now: 0.0,
            last_seen: -1.0,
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
            backfires_playing: Vec::new(),
            rpm_shot_prev: -1.0,
            rpm_shots_playing: Vec::new(),
            prev_turbo_boost: 0.0,
            tc_level: 0.0,
            tc_off_s: f32::INFINITY,
            bodywork_level: 0.0,
            rivals: Rivals {
                voices: Vec::new(),
                scrape: [0; 3],
                bank_skid: false,
                rpm_min: 1000.0,
                rpm_max: 7500.0,
                listener: None,
                listener_vel: Vec3::ZERO,
                interior: 0.0,
                rng: Rng(1),
            },
            log: None,
        };

        let base = Inputs {
            rpm: 6500.0,
            throttle: 1.0,
            pedal: 1.0,
            gear: 3,
            speed_kmh: 140.0,
            boost: 1.2,
            inside: false,
            limiter_rpm: 7200.0,
            skid: 0.0,
            skid_amount: 0.0,
            skid_rate: 1.0,
            tc_active: false,
            bodywork: 0.0,
            stalled: false,
            driveshaft: None,
            mgu_kw: 0.0,
            mgu_rpm: None,
        };
        s.step(&base, 0.016);
        s.shots_out.clear();
        // Lift off throttle hard at high RPM -> must trigger pops & exhaust flash
        let lift = Inputs { throttle: 0.0, pedal: 0.0, ..base };
        s.step(&lift, 0.016);
        assert!(!s.shots_out.is_empty(), "expected lift-off exhaust pop shots");
        assert!(s.exhaust_flash > 0.9, "expected exhaust flash pulse on pop");
    }
}
