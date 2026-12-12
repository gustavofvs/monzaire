/**
 * A 2023-on Ferrari-296-style GT3 (mid-engine, 3.0 twin-turbo V6), built on LibreCorsa's Mercedes-AMG GT3 Evo model,
 * whose tyres, aero, suspension and electronics are fitted to real GT3 telemetry. What changes is what makes this car
 * behave differently from a front-engined V8 GT3:
 *  - weight further back (mid engine) and a lower, more central mass: less yaw inertia, so it turns in sharper and,
 *    past the limit, rotates faster (a snappier rear than the AMG's)
 *  - a turbo engine: flat torque from low revs, with a short lag building boost, instead of a peaky naturally
 *    aspirated V8; the driver feels the boost arrive on the exit
 *  - a slightly longer wheelbase than the road car's, which Ferrari stretched for stability
 *
 * Sources: Ferrari (600 cv / 441 kW, 710 Nm, six-speed transverse sequential, wheels 12.5 x 18 / 13 x 18, all
 * subject to balance of performance); the FIA GT3 minimum weight. [est] marks values nothing public gives.
 */
import type { CarSimProfile } from '@/lib/sim/f12026-car/F12026CarSim';
import type { LutPoints } from '@/lib/sim/lut';
import { AMG_GT3_SIM_PROFILE } from '@/lib/sim/gt3/AmgGt3Sim';

const base = AMG_GT3_SIM_PROFILE;
const cfg = base.config;

/** Crank torque (rpm → Nm): a turbo V6 detuned to its 710 Nm, flat from 3500 to 6500, 441 kW at 7250 [Ferrari, est shape] */
const TORQUE: [number, number][] = [
  [0, 120],
  [1000, 300],
  [2000, 470],
  [3000, 640],
  [3500, 705],
  [4500, 710],
  [5500, 710],
  [6500, 690],
  [7250, 581],
  [7800, 520],
  [8200, 400],
  [8600, 0],
];
/**
 * Balance of performance: race weekends run the car around 420 kW, not the 441 kW it is homologated at (the AMG model
 * it is built on runs its BoP's 406 kW) [est]
 */
const BOP_SCALE = 0.95;
const POWER: LutPoints = TORQUE.map(([rpm, nm]) => [rpm, (nm * BOP_SCALE * rpm * Math.PI) / 30 / 1000]);

/** 1250 kg FIA minimum + 75 kg driver + typical BoP ballast [est] */
const MASS = 1330;
const box = (a: number, b: number) => (MASS / 12) * (a * a + b * b);

export const GT3_296: CarSimProfile = {
  ...base,
  id: 'gt3-296',
  config: {
    ...cfg,
    screenName: 'GT3 296',
    chassis: {
      ...cfg.chassis,
      totalMassKg: MASS,
      // Mid engine behind the driver [est, typical mid-engined GT3]
      frontWeightFraction: 0.445,
      wheelbase: 2.66,
      // Low, central mass: the V6 sits low between the axles [est]
      // A mid-engined car's mass sits nearer its centre: ~10 % less yaw and pitch inertia than a front-engined GT3 [est]
      inertia: { pitch: box(0.95, 3.6), roll: box(1.75, 0.95), yaw: box(1.75, 3.6) },
    },
    engine: {
      ...cfg.engine,
      powerCurve: POWER,
      idleRpm: 1800,
      // Boost builds in ~0.25 s on a squeeze of throttle, falls quicker on a lift [est]
      torqueResponseS: { rise: 0.18, fall: 0.06 },
      turbo: { maxBoost: 1, referenceRpm: 3000, gamma: 1.4, spoolUpS: 0.3, spoolRefRpm: 4500, spoolDownS: 0.45, displayMaxBoostBar: 1.6 },
    },
    gearbox: {
      ...cfg.gearbox,
      gears: { ...cfg.gearbox.gears, redline_rpm: 8000 },
    },
  },
};
