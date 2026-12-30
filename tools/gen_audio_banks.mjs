#!/usr/bin/env node
// Generates redistributable, deterministic procedural engine sound banks for Monzaire's built-in cars:
//   node tools/gen_audio_banks.mjs
//
// Outputs under data/cars/<id>/audio/:
//   - m3-g80: BMW S58 3.0L twin-turbo inline-six with realistic Sport+ overrun pops/bangs, burbles & ZF8 upshift crack
//   - lc26:   1.6L V6 turbo-hybrid F1 (up to 15,000 rpm) + MGU-K whine + turbo whistle
//   - lmh-499: 2.9L V6 twin-turbo Le Mans Hypercar + hybrid whine + punchy shifts
//   - sr3-xxr: 1.5L naturally aspirated inline-four (up to 10,500 rpm) + straight-cut whine
//
// Uses 16-bit PCM WAV (zero external encoder needed; decoded natively by game/src/engine_audio.rs via hound).
// Loops are phase-locked over an exact integer number of engine cycles so they wrap seamlessly with zero click.

import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const LOOP_SR = 36000;
const SHOT_SR = 44100;

function makeRng(seed) {
  let s = seed >>> 0;
  return () => {
    s ^= s << 13;
    s ^= s >>> 17;
    s ^= s << 5;
    return ((s >>> 0) / 0x100000000);
  };
}

function writeWav(filePath, samples, sampleRate, channels = 1) {
  const numFrames = Math.floor(samples.length / channels);
  const bytesPerSample = 2;
  const dataSize = numFrames * channels * bytesPerSample;
  const buf = Buffer.alloc(44 + dataSize);
  buf.write('RIFF', 0);
  buf.writeUInt32LE(36 + dataSize, 4);
  buf.write('WAVE', 8);
  buf.write('fmt ', 12);
  buf.writeUInt32LE(16, 16);
  buf.writeUInt16LE(1, 20); // PCM
  buf.writeUInt16LE(channels, 22);
  buf.writeUInt32LE(sampleRate, 24);
  buf.writeUInt32LE(sampleRate * channels * bytesPerSample, 28);
  buf.writeUInt16LE(channels * bytesPerSample, 32);
  buf.writeUInt16LE(16, 34);
  buf.write('data', 36);
  buf.writeUInt32LE(dataSize, 40);
  for (let i = 0; i < numFrames * channels; i++) {
    const v = Math.max(-1, Math.min(1, samples[i]));
    buf.writeInt16LE(Math.round(v * 32767), 44 + i * 2);
  }
  fs.mkdirSync(path.dirname(filePath), { recursive: true });
  fs.writeFileSync(filePath, buf);
}

function tanhDrive(x, drive) {
  return Math.tanh(x * drive) / Math.tanh(drive);
}

function makeBiquadLP(fc, sr) {
  const a = 1 - Math.exp((-2 * Math.PI * fc) / sr);
  let y = 0;
  return (x) => {
    y += a * (x - y);
    return y;
  };
}

function makeBiquadBP(fc, q, sr) {
  const w0 = (2 * Math.PI * Math.min(fc, sr * 0.45)) / sr;
  const alpha = Math.sin(w0) / (2 * q);
  const cosw = Math.cos(w0);
  const b0 = alpha, b1 = 0, b2 = -alpha;
  const a0 = 1 + alpha, a1 = -2 * cosw, a2 = 1 - alpha;
  let x1 = 0, x2 = 0, y1 = 0, y2 = 0;
  return (x) => {
    const y = (b0 * x + b1 * x1 + b2 * x2 - a1 * y1 - a2 * y2) / a0;
    x2 = x1; x1 = x; y2 = y1; y1 = y;
    return y;
  };
}

function normalize(samples, targetRms) {
  let sum = 0;
  let peak = 0;
  for (let i = 0; i < samples.length; i++) {
    const v = samples[i];
    sum += v * v;
    const av = Math.abs(v);
    if (av > peak) peak = av;
  }
  const rms = Math.sqrt(sum / Math.max(1, samples.length));
  const scale = rms > 1e-6 ? Math.min(targetRms / rms, 0.94 / Math.max(1e-6, peak)) : 1;
  for (let i = 0; i < samples.length; i++) samples[i] *= scale;
  return samples;
}

/** Synthesize a rich, visceral, organic phase-locked combustion engine loop with cylinder firing impulses,
 *  sub-bass exhaust manifold resonance, header reflections, metallic rasp and organic micro-jitter. */
function synthEngineLoop(cfg) {
  const { rpm, on, inside, targetSeconds, sr, orders, bodyFreqs, drive, rasp, rng, bankSkew } = cfg;
  const fCycle = rpm / 120;
  const cycles = Math.max(10, Math.round(fCycle * targetSeconds));
  const N = Math.round((cycles / fCycle) * sr);
  const out = new Float32Array(N);

  // Per-cylinder acoustic filters: deep exhaust chest boom + snarling mid-growl + metallic bite
  const noiseLP = makeBiquadLP(inside ? 1350 : 4200, sr);
  const subLP = makeBiquadLP(145, sr);
  const midGrowl = makeBiquadBP(260 + (rpm / 1000) * 38, 1.35, sr);
  const raspBP = makeBiquadBP(1180 + (rpm / 1000) * 140, 1.9, sr);
  const resFilters = bodyFreqs.map(([f, q, g]) => ({ bp: makeBiquadBP(f, q, sr), g }));

  const phases = orders.map(() => rng() * Math.PI * 2);
  // Pre-compute gentle per-cylinder energy variation (real engines never fire identically!)
  const cylCount = Math.max(2, cfg.cylinders);
  const cylVar = Array.from({ length: cylCount }, () => 0.86 + rng() * 0.28);
  const fireCount = Math.round(cylCount * 0.5 * cycles);
  const rpmNorm = Math.min(1, rpm / 9000);

  // Exhaust collector waveguide delay (adds realistic throaty tailpipe resonance!)
  const pipeDelay = Math.max(6, Math.min(Math.floor(sr * 0.0052), Math.floor(N / 16)));
  const pipeBuf = new Float32Array(pipeDelay);
  let pIdx = 0;

  // Low-frequency organic combustion flutter
  const flutterCycles = Math.max(2, Math.round(cycles * 0.25));

  for (let i = 0; i < N; i++) {
    const t = i / N;
    const cycleAngle = t * cycles * Math.PI * 2;
    const flutter = 1.0 + 0.065 * Math.sin(t * flutterCycles * Math.PI * 2 + 0.7);

    // 1. Harmonic order stack with warm saw/asymmetric overtone richness
    let harm = 0;
    for (let k = 0; k < orders.length; k++) {
      const [ord, amp, offAmp] = orders[k];
      const w = (on ? amp : offAmp) * flutter;
      const mult = Math.round(ord * 2);
      const a = cycleAngle * (mult / 2) + phases[k];
      // Asymmetric combustion waveform (sharper positive pressure front than negative rarefaction)
      const base = Math.sin(a);
      const asym = 0.28 * Math.sin(a * 2 + 0.35) + 0.12 * Math.sin(a * 3 + 0.18);
      harm += w * (base + (on ? asym : asym * 0.45) + (bankSkew ? bankSkew * Math.sin(a * 2 + 0.55) : 0));
    }

    // 2. Discrete cylinder combustion impulse train (gives real punchy "braaap" / bark instead of smooth organ!)
    const fireFloat = t * fireCount;
    const fireIdx = Math.floor(fireFloat) % cylCount;
    const firePos = fireFloat - Math.floor(fireFloat);
    const cv = cylVar[fireIdx];
    const sharpAttack = Math.min(1, firePos / 0.055);
    const decay = Math.exp(-firePos * (on ? 4.4 : 5.8));
    const thump = sharpAttack * decay * cv;
    const combustionWave = thump * (Math.sin(firePos * Math.PI * 2.5) * 0.75 + 0.55);

    // 3. Exhaust airflow roar & metallic valve/header rasp
    const white = rng() * 2 - 1;
    const grit = noiseLP(white) * (on ? rasp * 1.45 : rasp * 0.65) * (0.45 + 1.15 * thump);
    const raw = harm * (0.62 + (on ? 0.68 : 0.32) * thump) + combustionWave * (on ? 0.72 : 0.28) + grit;

    // 4. Exhaust collector feedback echo + warm asymmetric tube saturation
    const delayed = pipeBuf[pIdx];
    const fed = raw + delayed * (on ? 0.24 : 0.14);
    const driven = tanhDrive(fed + (on ? 0.08 * fed * fed : 0), on ? drive * 1.25 : drive * 0.78);
    pipeBuf[pIdx] = driven * 0.85;
    pIdx = (pIdx + 1) % pipeDelay;

    // 5. Sub-bass chest punch + mid-range snarl + exhaust body formants + high-RPM metallic rasp
    let body = driven * 0.54 + subLP(driven) * (on ? 0.78 : 0.45) + midGrowl(driven) * (on ? 0.56 : 0.30);
    body += raspBP(driven) * (on ? (0.28 + 0.42 * rpmNorm) : 0.12);
    for (const rf of resFilters) body += rf.bp(driven) * rf.g;
    out[i] = inside ? body * 0.86 : body;
  }

  // Cabin warmth or crisp open-air tailpipe EQ (two-pass wrap-safe)
  if (inside) {
    const fc = (cfg.intCutoff ?? 1850) * 1.22;
    const lp1 = makeBiquadLP(fc, sr);
    const lp2 = makeBiquadLP(fc * 1.35, sr);
    for (let i = 0; i < N; i++) lp1(out[i]);
    for (let i = 0; i < N; i++) out[i] = lp2(lp1(out[i]));
  } else {
    const lp = makeBiquadLP(cfg.extCutoff ?? 7800, sr);
    for (let i = 0; i < N; i++) lp(out[i]);
    for (let i = 0; i < N; i++) out[i] = lp(out[i]);
  }

  // Seamless 10 ms wrap blend
  const fade = Math.min(Math.floor(sr * 0.010), Math.floor(N / 8));
  for (let i = 0; i < fade; i++) {
    const w = i / fade;
    const a = out[i];
    const b = out[N - fade + i];
    out[i] = b * (1 - w) + a * w;
  }

  return normalize(out, on ? (inside ? 0.24 : 0.30) : (inside ? 0.16 : 0.21));
}

/** Synthesize a realistic exhaust pop/bang/crackle ("estralo") with fast shock front, pipe boom & metallic tail. */
function synthPop({ sr, rng, heavy, inside, double = false }) {
  const dur = heavy ? 0.26 + rng() * 0.12 : 0.14 + rng() * 0.09;
  const N = Math.floor(dur * sr);
  const out = new Float32Array(N);
  const bursts = double ? [[0, 1.0], [0.055 + rng() * 0.03, 0.72]] : [[0, 1.0]];

  const pipe1 = makeBiquadBP(heavy ? 115 + rng() * 35 : 175 + rng() * 55, 2.2, sr);
  const pipe2 = makeBiquadBP(heavy ? 290 + rng() * 70 : 420 + rng() * 90, 2.6, sr);
  const crack = makeBiquadBP(heavy ? 1650 + rng() * 700 : 2400 + rng() * 900, 1.4, sr);
  const sizzle = makeBiquadBP(heavy ? 3600 + rng() * 900 : 4200 + rng() * 900, 1.2, sr);
  const cab = makeBiquadLP(inside ? 1850 : 7200, sr);

  for (const [offsetS, amp] of bursts) {
    const start = Math.floor(offsetS * sr);
    let pitch = heavy ? 130 + rng() * 40 : 210 + rng() * 60;
    let ph = 0;
    for (let i = start; i < N; i++) {
      const t = (i - start) / sr;
      if (t > 0.22) break;
      const white = rng() * 2 - 1;
      // Fast shock impulse (the "PA!" snap)
      const atk = Math.min(1, t / 0.0007);
      const shock = atk * Math.exp(-t / (heavy ? 0.0085 : 0.0045)) * (white * 0.85 + 0.55);
      // Resonant exhaust tube boom with slight downward pitch drop
      pitch *= Math.exp(-1 / (sr * 0.045));
      ph += (2 * Math.PI * pitch) / sr;
      const boom = atk * Math.exp(-t / (heavy ? 0.042 : 0.022)) * Math.sin(ph);
      // Barking mid/high crackle tail + short street reflection
      const tail = Math.exp(-t / (heavy ? 0.055 : 0.032)) * (crack(white) * 1.15 + sizzle(white) * 0.55);
      const raw = shock * 1.35 + boom * (heavy ? 1.15 : 0.65) + pipe1(white) * atk * Math.exp(-t / 0.048) * 1.4 + pipe2(white) * atk * Math.exp(-t / 0.035) * 0.9 + tail;
      out[i] += amp * tanhDrive(raw, heavy ? 2.6 : 2.1);
    }
  }

  // Short tarmac echo for exterior bangs
  if (!inside) {
    const delay1 = Math.floor(sr * (0.038 + rng() * 0.015));
    const delay2 = Math.floor(sr * (0.088 + rng() * 0.025));
    for (let i = N - 1; i >= 0; i--) {
      if (i >= delay1) out[i] += out[i - delay1] * 0.24;
      if (i >= delay2) out[i] += out[i - delay2] * 0.11;
    }
  }

  for (let i = 0; i < N; i++) out[i] = cab(out[i]);
  return normalize(out, heavy ? 0.34 : 0.27);
}

/** Synthesize turbo spool whistle loop. */
function synthTurboLoop(sr, baseHz, rng) {
  const N = Math.floor(sr * 1.2);
  const out = new Float32Array(N);
  const bp = makeBiquadBP(baseHz * 1.15, 2.5, sr);
  const cycles = Math.round(baseHz * 1.2);
  for (let i = 0; i < N; i++) {
    const t = i / N;
    const tone = Math.sin(t * cycles * Math.PI * 2) * 0.45 + Math.sin(t * cycles * 2 * Math.PI * 2) * 0.14;
    const hiss = bp(rng() * 2 - 1) * 0.8;
    out[i] = tone + hiss;
  }
  return normalize(out, 0.12);
}

/** Synthesize twin-turbo blow-off / flutter ("tsu-tsu-tsu") on lift-off. */
function synthBlowoff(sr, rng) {
  const N = Math.floor(sr * 0.48);
  const out = new Float32Array(N);
  const bp = makeBiquadBP(3200, 1.8, sr);
  const bp2 = makeBiquadBP(1850, 2.8, sr);
  for (let i = 0; i < N; i++) {
    const t = i / sr;
    const env = Math.min(1, t / 0.012) * Math.exp(-t / 0.13);
    const flutter = 0.65 + 0.35 * Math.cos(2 * Math.PI * 16.5 * t);
    const w = rng() * 2 - 1;
    out[i] = (bp(w) * 1.1 + bp2(w) * 0.6) * env * flutter;
  }
  return normalize(out, 0.18);
}

/** Synthesize tyre skid, wind, rolling noise and gear-change shots. */
function synthSkid(sr, rng, inside) {
  const N = Math.floor(sr * 1.4);
  const out = new Float32Array(N);
  const bp1 = makeBiquadBP(inside ? 780 : 1080, 4.5, sr);
  const bp2 = makeBiquadBP(inside ? 1480 : 1960, 6.0, sr);
  for (let i = 0; i < N; i++) {
    const t = i / N;
    const mod = 0.82 + 0.18 * Math.sin(t * Math.PI * 2 * 14);
    const w = rng() * 2 - 1;
    out[i] = (bp1(w) * 1.0 + bp2(w) * 0.45) * mod;
  }
  return normalize(out, inside ? 0.11 : 0.15);
}

function synthWind(sr, rng) {
  const N = Math.floor(sr * 1.8);
  const out = new Float32Array(N);
  const lp = makeBiquadLP(420, sr);
  const bp = makeBiquadBP(780, 0.9, sr);
  for (let i = 0; i < N; i++) {
    const w = rng() * 2 - 1;
    out[i] = lp(w) * 1.2 + bp(w) * 0.3;
  }
  return normalize(out, 0.12);
}

function synthRolling(sr, rng) {
  const N = Math.floor(sr * 1.5);
  const out = new Float32Array(N);
  const lp = makeBiquadLP(180, sr);
  for (let i = 0; i < N; i++) out[i] = lp(rng() * 2 - 1);
  return normalize(out, 0.11);
}

function synthShiftShot(sr, rng, up) {
  const N = Math.floor(sr * (up ? 0.14 : 0.18));
  const out = new Float32Array(N);
  const bp = makeBiquadBP(up ? 190 : 280, 1.8, sr);
  for (let i = 0; i < N; i++) {
    const t = i / sr;
    const env = Math.min(1, t / 0.003) * Math.exp(-t / (up ? 0.032 : 0.045));
    const thump = Math.sin(2 * Math.PI * (up ? 75 : 95) * t) * Math.exp(-t / 0.025);
    out[i] = thump * 0.8 + bp(rng() * 2 - 1) * env * 1.1;
  }
  return normalize(out, 0.22);
}

function synthLimiter(sr, rng) {
  const N = Math.floor(sr * 0.12);
  const out = new Float32Array(N);
  const bp = makeBiquadBP(620, 2.2, sr);
  for (let i = 0; i < N; i++) {
    const t = i / sr;
    const gate = ((t * 28) % 1) < 0.55 ? 1 : 0.08;
    out[i] = (Math.sin(2 * Math.PI * 220 * t) * 0.5 + bp(rng() * 2 - 1)) * gate * Math.exp(-t / 0.09);
  }
  return normalize(out, 0.18);
}

function synthWhine(sr, baseHz, rng) {
  const N = Math.floor(sr * 1.0);
  const out = new Float32Array(N);
  const cycles = Math.round(baseHz);
  for (let i = 0; i < N; i++) {
    const t = i / N;
    out[i] = Math.sin(t * cycles * Math.PI * 2) * 0.55 + Math.sin(t * cycles * 2 * Math.PI * 2) * 0.22 + (rng() * 2 - 1) * 0.04;
  }
  return normalize(out, 0.09);
}

function buildCarBank(car) {
  const dir = path.join(ROOT, 'data/cars', car.id, 'audio');
  fs.rmSync(dir, { recursive: true, force: true });
  fs.mkdirSync(dir, { recursive: true });
  const rng = makeRng(car.seed);

  const engine = { ext: [], int: [] };
  for (const inside of [false, true]) {
    const view = inside ? 'int' : 'ext';
    for (const on of [true, false]) {
      const layer = on ? 'on' : 'off';
      for (const rpm of car.rpms) {
        const file = `engine_${view}_${layer}_${rpm}.wav`;
        const pcm = synthEngineLoop({
          rpm,
          on,
          inside,
          targetSeconds: rpm < 1500 ? 1.1 : 0.9,
          sr: LOOP_SR,
          cylinders: car.cylinders,
          orders: car.orders,
          bodyFreqs: car.bodyFreqs,
          drive: car.drive,
          rasp: car.rasp,
          bankSkew: car.bankSkew ?? 0,
          intCutoff: car.intCutoff,
          extCutoff: car.extCutoff,
          rng,
        });
        writeWav(path.join(dir, file), pcm, LOOP_SR, 1);
        engine[view].push({ file, layer, rpm, channels: 1, rms: on ? (inside ? 0.17 : 0.21) : (inside ? 0.12 : 0.15) });
      }
    }
  }

  // Skid, wind, rolling
  writeWav(path.join(dir, 'skid_ext.wav'), synthSkid(LOOP_SR, rng, false), LOOP_SR, 1);
  writeWav(path.join(dir, 'skid_int.wav'), synthSkid(LOOP_SR, rng, true), LOOP_SR, 1);
  writeWav(path.join(dir, 'wind.wav'), synthWind(LOOP_SR, rng), LOOP_SR, 1);
  writeWav(path.join(dir, 'rolling.wav'), synthRolling(LOOP_SR, rng), LOOP_SR, 1);

  const oneshots = [];
  // Gear shifts & limiter
  writeWav(path.join(dir, 'shift_up.wav'), synthShiftShot(SHOT_SR, rng, true), SHOT_SR, 1);
  writeWav(path.join(dir, 'shift_down.wav'), synthShiftShot(SHOT_SR, rng, false), SHOT_SR, 1);
  writeWav(path.join(dir, 'limiter.wav'), synthLimiter(SHOT_SR, rng), SHOT_SR, 1);
  oneshots.push({ role: 'gear_up', file: 'shift_up.wav', gain: 0.72, rate: 1.0 });
  oneshots.push({ role: 'gear_down', file: 'shift_down.wav', gain: 0.65, rate: 1.0 });
  oneshots.push({ role: 'limiter', file: 'limiter.wav', gain: 0.55, rate: 1.0 });

  // Turbo & blow-off
  const turbo = [];
  if (car.turbo) {
    writeWav(path.join(dir, 'turbo_on.wav'), synthTurboLoop(LOOP_SR, car.turboHz ?? 1850, rng), LOOP_SR, 1);
    writeWav(path.join(dir, 'turbo_off.wav'), synthTurboLoop(LOOP_SR, (car.turboHz ?? 1850) * 0.85, rng), LOOP_SR, 1);
    writeWav(path.join(dir, 'blowoff.wav'), synthBlowoff(SHOT_SR, rng), SHOT_SR, 1);
    turbo.push({ file: 'turbo_on.wav', layer: 'on', boost: 1.0, channels: 1, rms: 0.12 });
    turbo.push({ file: 'turbo_off.wav', layer: 'off', boost: 0.4, channels: 1, rms: 0.08 });
    oneshots.push({ role: 'blowoff', file: 'blowoff.wav', gain: 0.9, rate: 1.0 });
  }

  // Pops, bangs, crackles & upshift crack
  for (let i = 1; i <= car.popCount; i++) {
    const bfExt = `backfire_ext_${i}.wav`;
    const bfInt = `backfire_int_${i}.wav`;
    const popExt = `pop_ext_${i}.wav`;
    writeWav(path.join(dir, bfExt), synthPop({ sr: SHOT_SR, rng, heavy: true, inside: false, double: i % 2 === 0 }), SHOT_SR, 1);
    writeWav(path.join(dir, bfInt), synthPop({ sr: SHOT_SR, rng, heavy: true, inside: true, double: i % 3 === 0 }), SHOT_SR, 1);
    writeWav(path.join(dir, popExt), synthPop({ sr: SHOT_SR, rng, heavy: false, inside: false, double: false }), SHOT_SR, 1);
    oneshots.push({ role: 'backfire_ext', file: bfExt, gain: car.popRoleGain ?? 1.0, rate: 1.0 });
    oneshots.push({ role: 'backfire_int', file: bfInt, gain: (car.popRoleGain ?? 1.0) * 0.72, rate: 1.0 });
    oneshots.push({ role: 'pop_ext', file: popExt, gain: (car.popRoleGain ?? 1.0) * 0.92, rate: 1.0 });
  }

  if (car.upshiftPop) {
    for (let i = 1; i <= 2; i++) {
      const ue = `upshift_pop_ext_${i}.wav`;
      const ui = `upshift_pop_int_${i}.wav`;
      writeWav(path.join(dir, ue), synthPop({ sr: SHOT_SR, rng, heavy: true, inside: false, double: false }), SHOT_SR, 1);
      writeWav(path.join(dir, ui), synthPop({ sr: SHOT_SR, rng, heavy: true, inside: true, double: false }), SHOT_SR, 1);
      oneshots.push({ role: 'upshift_pop_ext', file: ue, gain: 1.0, rate: 1.0 });
      oneshots.push({ role: 'upshift_pop_int', file: ui, gain: 0.78, rate: 1.0 });
    }
  }

  const manifest = {
    source: car.source,
    sampleRate: LOOP_SR,
    loopSeconds: 0.9,
    engine,
    turbo,
    skid: {
      ext: { file: 'skid_ext.wav', gain: 0.8, rate: 1.0 },
      int: { file: 'skid_int.wav', gain: 0.45, rate: 0.95 },
    },
    wind: {
      file: 'wind.wav',
      gain: [[0, 0], [80, 0.05], [200, 0.2], [330, 0.38]],
      rate: [[0, 0.7], [300, 1.4]],
      view: { ext: 0.65, int: 0.35 },
    },
    tyreRolling: {
      file: 'rolling.wav',
      gain: [[0, 0], [40, 0.08], [220, 0.24]],
      rate: [[0, 0.75], [300, 1.5]],
      view: { ext: 0.4, int: 0.6 },
    },
    oneshots,
    lift: car.lift,
    shift: car.shift ?? {},
  };

  if (car.mgu) {
    writeWav(path.join(dir, 'mgu.wav'), synthWhine(LOOP_SR, 920, rng), LOOP_SR, 1);
    manifest.mgu = { file: 'mgu.wav', baseRpm: 11000, fullKw: 350, gain: { ext: 0.32, int: 0.42 } };
  }

  fs.writeFileSync(path.join(dir, 'manifest.json'), JSON.stringify(manifest, null, 2));
  const files = fs.readdirSync(dir);
  const bytes = files.reduce((acc, f) => acc + fs.statSync(path.join(dir, f)).size, 0);
  console.log(`${car.id}: ${files.length} files, ${(bytes / 1024 / 1024).toFixed(2)} MB -> ${dir}`);
}

const CARS = [
  {
    id: 'm3-g80',
    source: 'Monzaire procedural S58 3.0L twin-turbo inline-6 (Sport+ exhaust)',
    seed: 0x58_6080,
    cylinders: 6,
    rpms: [900, 1800, 3000, 4500, 6000, 7200],
    // Strong 3rd order I6 fundamental + metallic 6th/9th/12th + subtle 1.5/4.5 growl
    orders: [
      [1.5, 0.22, 0.28],
      [3.0, 1.00, 0.85],
      [4.5, 0.28, 0.32],
      [6.0, 0.72, 0.48],
      [9.0, 0.46, 0.24],
      [12.0, 0.26, 0.12],
      [15.0, 0.12, 0.05],
    ],
    // Quad-pipe S58 exhaust resonances: low chest thump + signature metallic bark
    bodyFreqs: [[118, 2.2, 0.55], [255, 2.8, 0.42], [540, 3.0, 0.35], [1350, 2.6, 0.32]],
    drive: 2.35,
    rasp: 0.44,
    bankSkew: 0.16,
    intCutoff: 1750,
    extCutoff: 6200,
    turbo: true,
    turboHz: 1950,
    popCount: 4,
    popRoleGain: 1.15,
    upshiftPop: true,
    lift: {
      popMinRpm: 2600,
      crackleMinRpm: 2400,
      downshiftPopChance: 0.92,
      popGain: 0.88,
      crackleGain: 0.62,
      downshiftGain: 0.90,
      maxBurst: 5,
      burstGap: [0.045, 0.11],
      crackleRate: 7.5,
      liftDurationS: 1.75,
    },
    shift: {
      upshiftPopGain: 0.74,
      upshiftPopMinRpm: 4200,
      upshiftPopMinThrottle: 0.6,
    },
  },
  {
    id: 'lc26',
    source: 'Monzaire procedural 1.6L V6 turbo-hybrid F1',
    seed: 0x26_2026,
    cylinders: 6,
    rpms: [4200, 6200, 8200, 10500, 13000],
    orders: [
      [1.5, 0.16, 0.18],
      [3.0, 1.00, 0.80],
      [6.0, 0.65, 0.42],
      [9.0, 0.45, 0.25],
      [12.0, 0.32, 0.16],
      [15.0, 0.18, 0.08],
    ],
    bodyFreqs: [[180, 2.0, 0.35], [460, 2.5, 0.40], [1150, 2.8, 0.42]],
    drive: 2.0,
    rasp: 0.32,
    intCutoff: 2400,
    extCutoff: 7400,
    turbo: true,
    turboHz: 2400,
    mgu: true,
    popCount: 3,
    popRoleGain: 0.85,
    upshiftPop: true,
    lift: {
      popMinRpm: 6500,
      crackleMinRpm: 7200,
      downshiftPopChance: 0.65,
      popGain: 0.55,
      crackleGain: 0.35,
      downshiftGain: 0.58,
      maxBurst: 3,
      crackleRate: 4.0,
      liftDurationS: 0.9,
    },
    shift: {
      upshiftPopGain: 0.48,
      upshiftPopMinRpm: 9500,
      upshiftPopMinThrottle: 0.75,
    },
  },
  {
    id: 'lmh-499',
    source: 'Monzaire procedural 2.9L V6 twin-turbo hypercar',
    seed: 0x499_120,
    cylinders: 6,
    rpms: [2000, 3500, 5000, 6800, 8200],
    orders: [
      [1.5, 0.25, 0.30],
      [3.0, 1.00, 0.88],
      [4.5, 0.32, 0.28],
      [6.0, 0.60, 0.40],
      [9.0, 0.35, 0.20],
      [12.0, 0.18, 0.08],
    ],
    bodyFreqs: [[135, 2.2, 0.52], [320, 2.4, 0.38], [880, 2.4, 0.30]],
    drive: 2.2,
    rasp: 0.36,
    intCutoff: 1900,
    extCutoff: 6500,
    turbo: true,
    turboHz: 2100,
    mgu: true,
    popCount: 3,
    popRoleGain: 0.92,
    upshiftPop: true,
    lift: {
      popMinRpm: 4200,
      crackleMinRpm: 4000,
      downshiftPopChance: 0.72,
      popGain: 0.62,
      crackleGain: 0.40,
      downshiftGain: 0.65,
      maxBurst: 3,
      crackleRate: 4.5,
      liftDurationS: 1.1,
    },
    shift: {
      upshiftPopGain: 0.56,
      upshiftPopMinRpm: 5800,
      upshiftPopMinThrottle: 0.7,
    },
  },
  {
    id: 'sr3-xxr',
    source: 'Monzaire procedural 1.5L NA inline-4 prototype',
    seed: 0x303_444,
    cylinders: 4,
    rpms: [1600, 3200, 5200, 7400, 9800],
    orders: [
      [1.0, 0.18, 0.22],
      [2.0, 1.00, 0.85],
      [4.0, 0.76, 0.50],
      [6.0, 0.48, 0.26],
      [8.0, 0.28, 0.14],
    ],
    bodyFreqs: [[165, 2.0, 0.42], [440, 2.6, 0.40], [1280, 2.5, 0.35]],
    drive: 2.1,
    rasp: 0.38,
    intCutoff: 2800,
    extCutoff: 7600,
    turbo: false,
    popCount: 2,
    popRoleGain: 0.75,
    upshiftPop: false,
    lift: {
      popMinRpm: 5800,
      crackleMinRpm: 6200,
      downshiftPopChance: 0.58,
      popGain: 0.44,
      crackleGain: 0.28,
      downshiftGain: 0.48,
      maxBurst: 2,
      crackleRate: 3.5,
      liftDurationS: 0.8,
    },
  },
  {
    id: 'gt3-296',
    source: 'Monzaire 3.0L 120-degree V6 twin-turbo GT3',
    seed: 0x296_545,
    cylinders: 6,
    rpms: [2000, 3500, 5000, 6800, 8200],
    orders: [
      [1.5, 0.34, 0.38],
      [3.0, 1.00, 0.85],
      [4.5, 0.42, 0.24],
      [6.0, 0.78, 0.46],
      [9.0, 0.46, 0.22],
      [12.0, 0.26, 0.10],
    ],
    bodyFreqs: [[125, 2.0, 0.54], [340, 2.4, 0.44], [1120, 2.6, 0.38]],
    drive: 2.5,
    rasp: 0.44,
    bankSkew: 0.22,
    intCutoff: 2400,
    extCutoff: 8400,
    turbo: true,
    turboHz: 2350,
    mgu: false,
    popCount: 3,
    popRoleGain: 0.98,
    upshiftPop: true,
    lift: {
      popMinRpm: 4000,
      crackleMinRpm: 3800,
      downshiftPopChance: 0.78,
      popGain: 0.68,
      crackleGain: 0.44,
      downshiftGain: 0.72,
      maxBurst: 3,
      crackleRate: 5.0,
      liftDurationS: 1.0,
    },
    shift: {
      upshiftPopGain: 0.62,
      upshiftPopMinRpm: 5600,
      upshiftPopMinThrottle: 0.7,
    },
  },
];

for (const car of CARS) buildCarBank(car);
console.log('Generated all upgraded 36kHz organic audio banks (preserving existing car.json metadata).');
