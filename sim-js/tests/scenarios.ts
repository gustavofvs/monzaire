/**
 * Monzaire's physics scenario suite: the vehicle-dynamics tests every change to the physics is measured against, on
 * LibreCorsa's flat test pad (tests/lib), with every driver aid off unless a line says otherwise.
 *
 *   npm run scenarios                       (MONZAIRE_CAR=<id>, default lmh-499)
 *   SCEN_OUT=before.json npm run scenarios  (also writes every number as JSON, to compare two builds)
 *
 * What it measures, and why:
 *  - straight acceleration and braking: time / distance, the deceleration averaged over 100 ms (a single 8 ms step's
 *    Δv/Δt is noise, not a figure), the least slip ratio seen (a wheel past −0.25 is locking)
 *  - ISO 4138 steady ramp, ISO 7401 step steer and sine steer, ISO 9816 lift-off, brake in turn, power-on exit
 *    (tests/lib/handling-tests.ts)
 *  - the tyre's state: the same steady ramp on cold, hot-new and worn tyres; the driver must feel each
 *  - numerics: one fixed driving script stepped at 30, 60, 144, 240 Hz and at a jittered frame time, against the same
 *    script at 1 kHz (where the inputs' sample-and-hold vanishes); and the same script run twice (determinism)
 *  - CPU: the player car's step, µs per 1/60 s frame
 *
 * Nothing here is tuned to pass: it prints what the car does.
 */
import { createLc26Sim } from '@/lib/sim/f12026-car/Lc26Sim';
import { carProfile } from '@/monzaire/cars';
import * as fs from 'node:fs';
import { createFlatTestTrack } from './lib/flat-track';
import { handlingCard, steadyRamp, startCar, type MakeCar } from './lib/handling-tests';

const track = createFlatTestTrack();
const carId = process.env.MONZAIRE_CAR ?? 'lmh-499';
const make: MakeCar = () => createLc26Sim(track, null, carProfile(carId)) as any;
const out: Record<string, unknown> = { car: carId };
const DT = 1 / 120;
const f = (x: number, d = 2) => (Number.isFinite(x) ? x.toFixed(d) : String(x));

// ---------------------------------------------------------------------------------------------------------------- straight
function accel() {
  const car = startCar(make, 0) as any;
  car.teleportToDistance(200, 0, 0);
  const at: Record<number, number> = {};
  let minSlip = 0;
  let maxSlip = 0;
  for (let t = 0; t < 20; t += DT) {
    car.step(DT, { throttle: 1, brake: 0, analogSteer: 0 });
    const kmh = car.vxMs * 3.6;
    for (const k of [100, 200]) if (at[k] === undefined && kmh >= k) at[k] = t + DT;
    for (const w of car.vehicle.wheels) maxSlip = Math.max(maxSlip, w.slipRatio), (minSlip = Math.min(minSlip, w.slipRatio));
  }
  return { t100: at[100] ?? NaN, t200: at[200] ?? NaN, peakDriveSlip: maxSlip };
}

function brake(fromKmh: number, abs: boolean) {
  // ABS: the car's own aids as the semi-pro preset sets them (a car whose rules ban ABS keeps none)
  const car = (abs ? make() : startCar(make, fromKmh / 3.6)) as any;
  if (abs) {
    car.setAssistPreset?.('semi_pro');
    car.teleportToDistance(1500, fromKmh / 3.6, 0);
  }
  let d = 0;
  let minSlip = 0;
  let lockKmh = 0;
  const v: number[] = [];
  for (let t = 0; t < 20 && car.vxMs > 0.3; t += DT) {
    const v0 = car.vxMs;
    car.step(DT, { throttle: 0, brake: 1, analogSteer: 0 });
    d += 0.5 * (v0 + car.vxMs) * DT;
    v.push(car.vxMs);
    for (const w of car.vehicle.wheels) {
      minSlip = Math.min(minSlip, w.slipRatio);
      if (!lockKmh && w.slipRatio < -0.3) lockKmh = car.vxMs * 3.6;
    }
  }
  // Deceleration averaged over 100 ms windows (12 steps)
  const n = 12;
  let peak = 0;
  for (let i = n; i < v.length; i++) peak = Math.max(peak, (v[i - n] - v[i]) / (n * DT) / 9.81);
  const v0 = fromKmh / 3.6;
  return { distM: d, meanG: (v0 * v0) / (2 * d) / 9.81, peakG100ms: peak, minSlipRatio: minSlip, firstLockKmh: lockKmh };
}

/**
 * The best a driver does without ABS on one held pedal: the shortest stop over pedal positions 0.30 to 1.00 (steps of
 * 0.05). A pedal worked step by step to hold the peak slip needs a driver model faster than the brake's hydraulics; a
 * held pedal is what the car itself gives
 */
function brakeBestPedal(fromKmh: number) {
  let best = { pedal: 1, distM: Infinity, meanG: 0 };
  for (let p = 0.3; p <= 1.0001; p += 0.05) {
    const car = startCar(make, fromKmh / 3.6) as any;
    let d = 0;
    for (let t = 0; t < 30 && car.vxMs > 0.3; t += DT) {
      const v0 = car.vxMs;
      car.step(DT, { throttle: 0, brake: p, analogSteer: 0 });
      d += 0.5 * (v0 + car.vxMs) * DT;
    }
    if (d < best.distM) best = { pedal: p, distM: d, meanG: 0 };
  }
  const v0 = fromKmh / 3.6;
  best.meanG = (v0 * v0) / (2 * best.distM) / 9.81;
  return best;
}

// ------------------------------------------------------------------------------------------------------------ tyre state
type TyreState = 'hot' | 'cold' | 'worn';
function setTyres(car: any, state: TyreState) {
  for (const w of car.vehicle.wheels) {
    if (state === 'cold') {
      const c = 20;
      for (const k of ['bandTempsC', 'bandCarcassTempsC', 'bandCoreTempsC'] as const) for (let b = 0; b < 3; b++) w[k][b] = c;
      for (let b = 0; b < 3; b++) w.bandFlashC[b] = 0;
      w.surfaceTempC = w.coreTempC = w.gasTempC = w.rimTempC = c;
      w.circumferentialTempsC?.fill(c);
    } else if (state === 'worn') {
      for (let b = 0; b < 3; b++) w.bandWear[b] = 0.85;
    }
  }
}
function tyreRamp(state: TyreState, kmh: number) {
  const mk: MakeCar = () => {
    const car = make() as any;
    const tp = car.teleportToDistance.bind(car);
    car.teleportToDistance = (...a: any[]) => {
      tp(...a);
      setTyres(car, state);
    };
    return car;
  };
  const r = steadyRamp(mk, kmh / 3.6, 8);
  return { maxG: r.maxG, understeerDegPerG: r.understeerDegPerG };
}

// --------------------------------------------------------------------------------------------------------------- numerics
/** A fixed 8 s driving script: accelerate, weave at 0.7 Hz, brake while turning */
const script = (t: number) => ({
  throttle: t < 4 ? 1 : t < 5.5 ? 0.4 : 0,
  brake: t < 5.5 ? 0 : 0.7,
  analogSteer: 0.25 * Math.sin(2 * Math.PI * 0.7 * t) * Math.min(1, t / 1.5),
});
/** `holdHz`: the inputs sampled at that rate and held (a zero-order hold), whatever the frame rate */
function runScript(frameDt: (i: number) => number, holdHz = 0) {
  const car = startCar(make, 30) as any;
  let t = 0;
  for (let i = 0; t < 8 - 1e-9; i++) {
    const dt = frameDt(i);
    car.step(dt, script(holdHz > 0 ? Math.floor(t * holdHz + 1e-9) / holdHz : t));
    t += dt;
  }
  const p = car.worldPosition;
  return { x: p.x, z: p.z, v: car.vxMs, yawRate: car.yawRateRadS, t };
}
function numerics() {
  const ref = runScript(() => 1 / 1000);
  const rows: Record<string, { posErrM: number; vErrMs: number }> = {};
  const rnd = (() => {
    let s = 12345;
    return () => ((s = (s * 1103515245 + 12345) % 2147483648) / 2147483648);
  })();
  const cases: [string, (i: number) => number][] = [
    ['30 Hz', () => 1 / 30],
    ['60 Hz', () => 1 / 60],
    ['144 Hz', () => 1 / 144],
    ['240 Hz', () => 1 / 240],
    ['60 Hz jitter ±50 %', () => (1 / 60) * (0.5 + rnd())],
  ];
  for (const [k, fn] of cases) {
    const r = runScript(fn);
    rows[k] = { posErrM: Math.hypot(r.x - ref.x, r.z - ref.z), vErrMs: r.v - ref.v };
  }
  // The physics alone: the same inputs (sampled at 60 Hz and held) stepped at other frame rates. A fixed-step core
  // gives the same car whatever the frame rate; any difference here is the frame rate leaking into the physics
  const held = runScript(() => 1 / 240, 60);
  const sameInput: Record<string, { posErrM: number; vErrMs: number }> = {};
  for (const [k, fn] of [['30 Hz (2 frames a sample)', () => 1 / 120], ['60 Hz', () => 1 / 60], ['120 Hz', () => 1 / 120], ['600 Hz', () => 1 / 600]] as [string, () => number][]) {
    const r = runScript(fn, 60);
    sameInput[k] = { posErrM: Math.hypot(r.x - held.x, r.z - held.z), vErrMs: r.v - held.v };
  }
  delete sameInput['30 Hz (2 frames a sample)'];
  const a = runScript(() => 1 / 60);
  const b = runScript(() => 1 / 60);
  const deterministic = a.x === b.x && a.z === b.z && a.v === b.v;
  return { ref, rows, sameInput, deterministic };
}

/** The fastest of 5 runs of 200 frames: other work on the machine only ever adds time */
function cpu() {
  const car = startCar(make, 60) as any;
  for (let i = 0; i < 120; i++) car.step(1 / 60, { throttle: 0.8, brake: 0, analogSteer: 0.1 });
  let best = Infinity;
  for (let r = 0; r < 5; r++) {
    const N = 200;
    const t0 = performance.now();
    for (let i = 0; i < N; i++) car.step(1 / 60, { throttle: 0.6, brake: 0, analogSteer: 0.1 * Math.sin(i / 30) });
    best = Math.min(best, (performance.now() - t0) / N);
  }
  return { usPerFrame60: best * 1000 };
}

/**
 * Ride on the pad's road texture, straight at `kmh` for 4 s: how much each tyre's load swings about its mean (the
 * coefficient of variation of Fz: the grip a stiff car loses over bumps), and the body's vertical acceleration (RMS, g)
 */
function ride(kmh: number) {
  const car = startCar(make, kmh / 3.6) as any;
  const hold = (c: any) => Math.min(1, Math.max(0, 0.3 + 0.5 * (kmh / 3.6 - c.vxMs)));
  for (let t = 0; t < 1; t += DT) car.step(DT, { throttle: hold(car), brake: 0, analogSteer: 0 });
  const fz: number[][] = [[], [], [], []];
  let vy0 = car.vehicle.velocity.y;
  let az2 = 0;
  let n = 0;
  for (let t = 0; t < 4; t += DT) {
    car.step(DT, { throttle: hold(car), brake: 0, analogSteer: 0 });
    car.vehicle.wheels.forEach((w: any, i: number) => fz[i].push(w.fz));
    const vy = car.vehicle.velocity.y;
    az2 += ((vy - vy0) / DT / 9.81) ** 2;
    vy0 = vy;
    n++;
  }
  const cv = fz.map((xs) => {
    const m = xs.reduce((a, b) => a + b, 0) / xs.length;
    return Math.sqrt(xs.reduce((a, b) => a + (b - m) ** 2, 0) / xs.length) / Math.max(1, m);
  });
  return { fzCvFront: (cv[0] + cv[1]) / 2, fzCvRear: (cv[2] + cv[3]) / 2, bodyAzRmsG: Math.sqrt(az2 / n) };
}

// ------------------------------------------------------------------------------------------------------------------ run
const only = process.env.SCEN_ONLY?.split(',');
const want = (k: string) => !only || only.includes(k);
console.log(`=== ${carId}`);
if (want('straight')) {
  const a = accel();
  const b200 = brake(200, false);
  const b200abs = brake(200, true);
  const b300 = brake(300, false);
  const th200 = brakeBestPedal(200);
  const th300 = brakeBestPedal(300);
  out.straight = { accel: a, brake200: b200, brake200abs: b200abs, brake300: b300, bestPedal200: th200, bestPedal300: th300 };
  console.log(`0-100 ${f(a.t100)} s   0-200 ${f(a.t200)} s   peak drive slip ${f(a.peakDriveSlip, 3)}`);
  for (const [k, b] of [['200-0 best pedal', th200], ['300-0 best pedal', th300]] as const)
    console.log(`${k} ${f(b.distM, 1)} m   mean ${f(b.meanG)} g   at pedal ${f(b.pedal)}`);
  for (const [k, b] of [['200-0      ', b200], ['200-0 ABS  ', b200abs], ['300-0      ', b300]] as const)
    console.log(`${k} ${f(b.distM, 1)} m   mean ${f(b.meanG)} g   peak(100ms) ${f(b.peakG100ms)} g   min slip ${f(b.minSlipRatio, 3)}, first lock at ${f(b.firstLockKmh, 0)} km/h`);
}
if (want('handling')) {
  const c = handlingCard(carId, make, 160 / 3.6, 90 / 3.6);
  out.handling = c;
  console.log(`ramp 160: ${f(c.ramp.maxG)} g, understeer ${f(c.ramp.understeerDegPerG)} deg/g, late gain ${f(c.ramp.lateGainShare)}`);
  console.log(`ramp  90: ${f(c.slowRamp.maxG)} g, understeer ${f(c.slowRamp.understeerDegPerG)} deg/g`);
  console.log(`step steer: r_ss ${f(c.step.rSsDegS, 1)} deg/s, T90 ${f(c.step.responseTimeS, 3)} s, peak ${f(c.step.peakTimeS, 3)} s, overshoot ${f(c.step.overshootPct, 1)} %`);
  for (const s of c.sines) console.log(`sine ${s.hz} Hz: gain ${f(s.gain, 3)}, yaw lag ${f(s.lagDeg, 1)} deg, ay lag ${f(s.ayLagDeg, 1)} deg`);
  for (const [k, m] of [['lift-off', c.liftOff], ['brake-in-turn', c.brakeInTurn], ['power-on (90)', c.powerOn]] as const)
    console.log(`${k.padEnd(14)} curvature x${f(m.curvatureRatio)}, peak slip ${f(m.peakSlipDeg, 1)} deg, to 10 deg ${f(m.timeTo10degS)} s${m.spun ? ' SPUN' : ''}`);
}
if (want('tyres')) {
  const r: Record<string, unknown> = {};
  for (const s of ['hot', 'cold', 'worn'] as const) {
    const x = tyreRamp(s, 120);
    r[s] = x;
    console.log(`tyres ${s.padEnd(4)} @120: ${f(x.maxG)} g, understeer ${f(x.understeerDegPerG)} deg/g`);
  }
  out.tyres = r;
}
if (want('ride')) {
  const r: Record<string, unknown> = {};
  for (const kmh of [120, 220]) {
    const x = ride(kmh);
    r[kmh] = x;
    console.log(`ride ${kmh}: tyre load swing front ${f(x.fzCvFront * 100, 1)} %, rear ${f(x.fzCvRear * 100, 1)} % (of mean Fz), body vertical ${f(x.bodyAzRmsG, 3)} g RMS`);
  }
  out.ride = r;
}
if (want('numerics')) {
  const n = numerics();
  out.numerics = n;
  for (const [k, r] of Object.entries(n.rows)) console.log(`frame ${k.padEnd(20)} position off ${f(r.posErrM, 3)} m, speed off ${f(r.vErrMs, 3)} m/s (vs 1 kHz input)`);
  for (const [k, r] of Object.entries(n.sameInput)) console.log(`same 60 Hz inputs, frames at ${k.padEnd(7)} position off ${f(r.posErrM, 4)} m, speed off ${f(r.vErrMs, 4)} m/s (vs 240 Hz frames)`);
  console.log(`deterministic at 60 Hz: ${n.deterministic}`);
}
if (want('cpu')) {
  const c = cpu();
  out.cpu = c;
  console.log(`cpu: ${f(c.usPerFrame60, 0)} us per 1/60 s frame (player car alone)`);
}
if (process.env.SCEN_OUT) fs.writeFileSync(process.env.SCEN_OUT, JSON.stringify(out, null, 1));
