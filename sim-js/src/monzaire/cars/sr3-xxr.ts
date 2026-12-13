/**
 * A Radical-SR3-XXR-style club prototype: a 1.5 litre naturally aspirated four in the back, six-speed paddle-shift
 * sequential, an open cockpit, and about 350 bhp a tonne. Built on LibreCorsa's LMDh prototype model (its tyre model,
 * suspension layout and aero map shapes), scaled to what makes this car so different from a Hypercar:
 *  - light: about 660 kg dry, so it changes direction and brakes far sooner than its power suggests
 *  - an engine that revs: little torque low down, the power from 6500 to 10 000 rpm, no turbo, no hybrid
 *  - smaller tyres and wheels (15 inch), a shorter wheelbase and far less downforce: the slow corners are won on
 *    mechanical grip, the fast ones on a car that still sticks
 *  - no ABS: the driver modulates the brake
 *
 * Sources: Radical (RPE 1.5 litre, 232 bhp, gains from 6500 to 10 000 rpm, six-speed sequential, Quaife limited-slip
 * differential, 350 bhp/tonne); the wheel geometry measured off the converted model (wheelbase 2.474 m, tracks
 * 1.544 / 1.490 m, tyre radii 0.302 / 0.316 m). [est] marks values nothing public gives.
 */
import type { CarSimProfile } from '@/lib/sim/f12026-car/F12026CarSim';
import type { LutPoints } from '@/lib/sim/lut';
import { LC_LMDH_SIM_PROFILE } from '@/lib/sim/proto/LcLmdhSim';

const base = LC_LMDH_SIM_PROFILE;
const cfg = base.config;

/** 662 kg (350 bhp/tonne at 232 bhp) + 80 kg driver */
const MASS = 742;
/** The LMDh's mass, to scale what the lighter car needs less of */
const SCALE = MASS / cfg.chassis.totalMassKg;
const REDLINE = 10500;

/**
 * Crank power (rpm → kW) from the mod's own published curve: `ui/ui_car.json` of URD's SR3 XXR v1.4 (plain JSON beside its
 * encrypted data, not decrypted) gives the torque against rpm, here P = T · ω: 186.5 Nm from 7500 to 8000 rpm, 172.8 kW
 * (232 bhp, Radical's figure) at 10 000 rpm. Below 2000 rpm the curve is AC's flat extension of its table. Above the
 * limiter the power drops to nothing over 400 rpm, as before
 */
const POWER: LutPoints = [
  [0, 0],
  [500, 6.8],
  [2000, 27.8],
  [3000, 43.8],
  [3500, 51.9],
  [5000, 80.8],
  [5500, 92.6],
  [6000, 106.4],
  [6500, 120.4],
  [7000, 132.8],
  [7500, 146.5],
  [8000, 156.2],
  [8500, 162.2],
  [9000, 166.7],
  [9500, 171.7],
  [10000, 172.8],
  [REDLINE, 169.7],
  [REDLINE + 400, 0],
];

/** Six forward gears [Radical]; close ratios for a peaky engine [est]. Sixth reaches ≈ 245 km/h at the limiter */
const RATIOS = [2.92, 2.12, 1.68, 1.39, 1.19, 1.04];
const FINAL_DRIVE = 4.6;

const { turbo: _turbo, outputPowerCap: _cap, ...naEngine } = cfg.engine as typeof cfg.engine & { turbo?: unknown; outputPowerCap?: unknown };

/** Front and rear tyre sizes off the model (200/580 and 240/610 R15 slicks) */
const TYRES = Object.fromEntries(
  Object.entries(cfg.tyreCompounds).map(([k, c]) => [
    k,
    c ? { ...c, front: { ...c.front, width: 0.224, radius: 0.302 }, rear: { ...c.rear, width: 0.281, radius: 0.316 } } : c,
  ])
) as typeof cfg.tyreCompounds;

/** About 40 % of the LMDh's downforce and 65 % of its drag: CL·A ≈ 1.7 m², CD·A ≈ 0.65 m² [est] */
const DF = 0.4;
const DRAG = 0.65;
const scaleLut = (lut: LutPoints, k: number): LutPoints => lut.map(([x, v]) => [x, Number((v * k).toFixed(4))]);
const AERO = {
  ...cfg.aero,
  drag: cfg.aero.drag * DRAG,
  wings: cfg.aero.wings.map((w) => ({
    ...w,
    // The car is 0.67 m shorter: its splitter and wing sit closer to the axles
    positionZ: w.positionZ * 0.82,
    lutAOA_CL: scaleLut(w.lutAOA_CL, DF),
    lutAOA_CD: scaleLut(w.lutAOA_CD, DRAG),
  })),
};

/** The car's mass and its split [Radical, est as marked in the chassis below] */
const FRONT_WEIGHT = 0.42;
const UNSPRUNG_FRONT = 17;
const UNSPRUNG_REAR = 19;

/** Sprung mass over one axle (kg): the car's weight on it less the axle's two wheels, hubs and brakes */
const sprungAxleKg = (mass: number, frontShare: number, unsprungCorner: number) => mass * frontShare - 2 * unsprungCorner;

/**
 * The suspension: the LMDh's platform (springs, third springs, bars, bump rubbers, dampers) re-rated for this car's sprung
 * mass, axle by axle. A rate k on a mass m rings at f = √(k/m) / 2π, and a damper c damps it at ζ = c / (2√(k·m)); scaling
 * k and c by the same m'/m keeps both f and ζ, and the static and aero sag (m·g / k) the packers and bump rubbers were
 * placed for. Taken unscaled, the LMDh's 265 N/mm a wheel in heave on 139 kg a front corner rang near 7 Hz (the LMDh 5.4)
 * and the front ran stiffer than the rear, the reverse of the base car. Nothing public gives the SR3's own rates, so it
 * keeps the base car's ride frequencies and damping ratios (≈ 5.4 Hz front, 4.9 Hz rear; ζ ≈ 0.55-0.72) [derived]
 */
const RATE_SCALE = {
  front: sprungAxleKg(MASS, FRONT_WEIGHT, UNSPRUNG_FRONT) / sprungAxleKg(cfg.chassis.totalMassKg, cfg.chassis.frontWeightFraction, cfg.chassis.unsprungMassFront),
  rear: sprungAxleKg(MASS, 1 - FRONT_WEIGHT, UNSPRUNG_REAR) / sprungAxleKg(cfg.chassis.totalMassKg, 1 - cfg.chassis.frontWeightFraction, cfg.chassis.unsprungMassRear),
};
type Susp = typeof cfg.suspensions;
type Damp = Susp['dampers_controller']['front'];
const scaleDamper = (d: Damp['base'], k: number): Damp['base'] => ({
  slow_bump: d.slow_bump * k,
  fast_bump: d.fast_bump * k,
  slow_rebound: d.slow_rebound * k,
  fast_rebound: d.fast_rebound * k,
});
const scaleAxle = (a: Susp['front'], k: number): Susp['front'] => ({
  ...a,
  springs: { ...a.springs, wheel_rate: a.springs.wheel_rate * k, helper_rate: a.springs.helper_rate * k },
  heave: a.heave && {
    ...a.heave,
    rate: a.heave.rate * k,
    packerRate: a.heave.packerRate * k,
    ...(a.heave.progressiveRate !== undefined ? { progressiveRate: a.heave.progressiveRate * k } : {}),
  },
  bumpStop: {
    ...a.bumpStop,
    rate: a.bumpStop.rate * k,
    progression: a.bumpStop.progression * k,
    ...(a.bumpStop.hardStop ? { hardStop: { ...a.bumpStop.hardStop, rate: a.bumpStop.hardStop.rate * k } } : {}),
    ...(a.bumpStop.damper !== undefined ? { damper: a.bumpStop.damper * k } : {}),
    ...(a.bumpStop.risingDamper !== undefined ? { risingDamper: a.bumpStop.risingDamper * k } : {}),
  },
  arb: a.arb * k,
});
const scaleDampers = (d: Damp, k: number): Damp => ({
  ...d,
  base: scaleDamper(d.base, k),
  heave: scaleDamper(d.heave, k),
  roll: scaleDamper(d.roll, k),
  pitch: scaleDamper(d.pitch, k),
});
const SUSPENSIONS: Susp = {
  ...cfg.suspensions,
  front: scaleAxle(cfg.suspensions.front, RATE_SCALE.front),
  rear: scaleAxle(cfg.suspensions.rear, RATE_SCALE.rear),
  dampers_controller: {
    ...cfg.suspensions.dampers_controller,
    front: scaleDampers(cfg.suspensions.dampers_controller.front, RATE_SCALE.front),
    rear: scaleDampers(cfg.suspensions.dampers_controller.rear, RATE_SCALE.rear),
  },
};

export const SR3_XXR: CarSimProfile = {
  ...base,
  id: 'sr3-xxr',
  hasErs: false,
  turbo: false,
  motorOnGearbox: false,
  // No ABS on the car: the aids add the simulator's on the easier presets only, as on the prototype
  assistDials: {
    pro: { tcLevel: 0, tc2Level: 0, absLevel: 0 },
    semi_pro: { tcLevel: 6, tc2Level: 6, absLevel: 6 },
    assisted: { tcLevel: 9, tc2Level: 9, absLevel: 9 },
  },
  steerRatio: 11,
  braking: { lowG: 1.45, aeroG: 1.6, refMs: 60 },
  // ≈ 0.014 kg/s flat out at 10 000 rpm [est]
  fuelLPerS1000Rpm: 0.0021,
  speedProfile: {
    ...base.speedProfile,
    massKg: MASS,
    downforceCoef: 2.2 * DF,
    dragCoef: 0.53 * DRAG,
    rearDownforceShare: 0.56,
    rearWeightFraction: 0.58,
    muLat: 1.3,
    muLong: 1.25,
    maxBrakeForceN: 2 * 3900 * (0.62 / 0.302 + 0.38 / 0.316),
    maxDrivePowerW: 160_000,
    vMaxMs: 70,
  },
  config: {
    ...cfg,
    screenName: 'SR3 XXR',
    chassis: {
      ...cfg.chassis,
      totalMassKg: MASS,
      // The engine and gearbox behind the driver [est, typical for the class]
      frontWeightFraction: FRONT_WEIGHT,
      wheelbase: 2.474,
      trackWidthFront: 1.544,
      trackWidthRear: 1.49,
      cgHeight: 0.27,
      // The LMDh's, scaled by the mass and a body about 0.8 as long and 0.9 as wide [est]
      inertia: { pitch: Math.round(1650 * SCALE * 0.68), roll: Math.round(420 * SCALE * 0.8), yaw: Math.round(1780 * SCALE * 0.68) },
      unsprungMassFront: UNSPRUNG_FRONT,
      unsprungMassRear: UNSPRUNG_REAR,
      wheelInertiaFront: 0.75,
      wheelInertiaRear: 0.9,
      // No power steering: a quick, heavy rack [est]
      maxRoadWheelDeg: 220 / 11,
      powerSteering: { steeringRatio: 11, deadbandNm: 1, rampNm: 10, maxRatio: 1 },
      // The body's plan at barrier height off the converted model (half widths against z, m)
      bodyPlan: [[0.0, 2.2], [0.55, 2.12], [0.85, 1.9], [0.92, 1.4], [0.92, 0.6], [0.88, -1.9], [0.0, -2.0]],
    },
    engine: {
      ...naEngine,
      powerCurve: POWER,
      // Engine braking from a small four: ≈ 25 Nm at the limiter [est]
      coastCurve: [
        [0, 0],
        [2000, 0],
        [9800, 22],
        [REDLINE + 400, 25],
      ],
      // A throttle body per cylinder: instant response [est]
      torqueResponseS: { rise: 0.02, fall: 0.015 },
      idleRpm: 1400,
      // Light crank and flywheel [est]
      inertia: 0.05,
      limiterCutS: 0.035,
    } as typeof cfg.engine,
    ers: { ...cfg.ers, ERS_MAX_DEPLOY: 0, maxHarvestW: 0, torqueLut: [[0, 0], [20000, 0]], coastLut: [[0, 0], [20000, 0]] },
    gearbox: {
      ...cfg.gearbox,
      ratios: RATIOS,
      finalDrive: FINAL_DRIVE,
      shiftTimeS: 0.05,
      upshiftNeutralS: 0.04,
      upshiftCutS: 0.05,
      gears: { ...cfg.gearbox.gears, redline_rpm: REDLINE, upshift_rpm: 10200, downshift_rpm: 6200, brake_downshift_rpm: 8600 },
    },
    clutch: { maxTorqueNm: 500, biteRpm: 1300, lockRpm: 1400, launchRpm: 6500 },
    // Smaller discs on a car half the LMDh's weight; no brake-by-wire without a hybrid [est]
    brakes: { ...cfg.brakes, maxTorqueNm: 3900, front_bias: 0.62, brakeByWire: false },
    aero: AERO as typeof cfg.aero,
    suspensions: SUSPENSIONS,
    tyreCompounds: TYRES,
  },
};
