/**
 * The LC26 against a real 2026 F1 car: straight-line acceleration, top speed, braking and cornering grip, measured
 * on LibreCorsa's flat test pad with its handling harness (tests/lib), and printed next to public figures.
 *
 *   npm run realism
 */
import { createLc26Sim } from '@/lib/sim/f12026-car/Lc26Sim';
import { carProfile } from '@/monzaire/cars';
import * as fs from 'node:fs';
import * as path from 'node:path';
import { createFlatTestTrack } from './lib/flat-track';
import { steadyRamp } from './lib/handling-tests';

const track = createFlatTestTrack();
const carId = process.env.MONZAIRE_CAR ?? 'lc26';
const make = () => createLc26Sim(track, null, carProfile(carId)) as any;
const DT = 1 / 120;

/** The real car's figures: tests/refs/<car>.json */
const R = JSON.parse(fs.readFileSync(path.join(__dirname, 'refs', `${carId}.json`), 'utf8'));

function launch() {
  const car = make();
  car.resetToStartGrid(false, 0);
  // the pad's start: put it on the long straight, standing
  car.teleportToDistance(200, 0, 0);
  let t = 0;
  const at: Record<number, number> = {};
  let vmax = 0;
  for (; t < 60; t += DT) {
    const x = t > 1 && car.vxMs > 50; // straight mode once rolling fast
    car.step(DT, { throttle: 1, brake: 0, analogSteer: 0, toggleXMode: false });
    if (x && car.telemetry.activeAeroMode !== 'X_MODE') car.step(0, { toggleXMode: true });
    const kmh = car.vxMs * 3.6;
    for (const k of [100, 200, 300]) if (at[k] === undefined && kmh >= k) at[k] = t;
    vmax = Math.max(vmax, kmh);
  }
  return { at, vmax };
}

function brake(fromKmh: number) {
  const car = make();
  car.teleportToDistance(500, fromKmh / 3.6, 0);
  let d = 0;
  let peak = 0;
  for (let t = 0; t < 20 && car.vxMs > 0.3; t += DT) {
    const v0 = car.vxMs;
    car.step(DT, { throttle: 0, brake: 1, analogSteer: 0 });
    d += 0.5 * (v0 + car.vxMs) * DT;
    peak = Math.max(peak, (v0 - car.vxMs) / DT / 9.81);
  }
  return { d, peak };
}

const fmt = (ours: number, ref: number, unit: string, d = 2) => `${ours.toFixed(d).padStart(7)} ${unit}   real ${ref.toFixed(d).padStart(7)} ${unit}   ${(((ours - ref) / ref) * 100).toFixed(0).padStart(4)} %`;
const l = launch();
console.log(`${carId} vs ${R.car}`);
console.log('0-100 km/h   ' + fmt(l.at[100] ?? NaN, R.t100, 's'));
console.log('0-200 km/h   ' + fmt(l.at[200] ?? NaN, R.t200, 's'));
console.log('top speed    ' + fmt(l.vmax, R.vmaxKmh, 'km/h', 0) + '   (flat pad: no straight-mode zone, so energy-limited)');
const b2 = brake(200), b3 = brake(300);
console.log('200-0 km/h   ' + fmt(b2.d, R.brake200m, 'm', 1));
console.log('300-0 km/h   ' + fmt(b3.d, R.brake300m, 'm', 1));
console.log('peak brake   ' + fmt(b3.peak, R.peakBrakeG, 'g'));
for (const kmh of [90, 180, 250]) {
  const r = steadyRamp(make, kmh / 3.6, 12);
  console.log(`lat ${kmh} km/h ` + fmt(r.maxG, R.latG[String(kmh)], 'g') + `   (understeer ${r.understeerDegPerG.toFixed(2)} deg/g, lock used ${(r.steerAtMax * 100).toFixed(0)} %)`);
}
