/**
 * BMW M3 Competition Sedan (G80, 2021): a front-engined, rear-driven four-door with the S58 3.0 litre twin-turbo
 * in-line six, the eight-speed M Steptronic (a torque-converter automatic) and the Active M Differential.
 *
 * Built on the structure of LibreCorsa's road-car model (`SuzukiLianaConfig`: a street tyre on the brush model, strut
 * front / multi-link rear solved as wishbones, road ABS and traction control), with every number that BMW publishes
 * replaced by the M3's. The tags say where each value comes from:
 *  - [BMW]      "BMW M3 Sedan / M3 Competition Sedan – Specifications", BMW Media Information 03/2021
 *               (https://newsroom.bmwgroup.com/global/download/aa464e64-feb7-4d13-aa5d-01f0182aeb75/20260722141117267-133.pdf),
 *               pages 3–4 (M3 Competition Sedan)
 *  - [derived]  computed from [BMW] values in this file
 *  - [est]      an estimate: a value the model needs that BMW does not publish (weight distribution, inertia, springs,
 *               dampers, tyre grip, brake torque, differential locking), chosen for a car of this kind and tuned
 *               against the [BMW] performance figures (0–100 km/h 3.9 s, 80–120 km/h in 4th 2.6 s) with
 *               `npm run realism` / `npm run scenarios` (MONZAIRE_CAR=m3-g80)
 *
 * What the BMW sheet gives: 1730 kg DIN / 1805 kg EU (EU = with a 75 kg driver), 375 kW (510 PS) at 6250 rpm,
 * 650 Nm from 2750 to 5500 rpm, 2993 cm³, bore × stroke 84.0 × 90.0 mm, compression 9.3:1, gears 5.000 / 3.200 /
 * 2.143 / 1.720 / 1.313 / 1.000 / 0.823 / 0.640, reverse 3.478, final drive 3.154, wheelbase 2857 mm, tracks
 * 1617 / 1605 mm, 4794 × 1903 × 1433 mm, ground clearance 120 mm, turning circle 12.2 m, steering ratio 15.0:1,
 * tyres 275/40 ZR18 front / 285/35 ZR19 rear on 9.5J × 18 / 10.5J × 19, cd × A 0.33 × 2.34 m², fuel tank 59 l, top
 * speed 250 km/h limited (290 with the M Driver's Package). The electronic speed limiter is not modelled: the car
 * runs to its drag-limited top speed.
 */
import type { CarSimProfile } from '@/lib/sim/f12026-car/F12026CarSim';
import type { CarPhysicsConfig, TurboData, TyreGeometry, TyresCompoundData } from '@/lib/sim/f12026-car/F12026CarConfig';
import type { LutPoints } from '@/lib/sim/lut';
import { SUZUKI_LIANA_CONFIG, SUZUKI_LIANA_ELECTRONICS } from '@/lib/sim/road/SuzukiLianaConfig';
import { SUZUKI_LIANA_SIM_PROFILE } from '@/lib/sim/road/SuzukiLianaSim';

const road = SUZUKI_LIANA_CONFIG;

/** 1730 kg DIN (90 % fuel, no driver) + 75 kg driver = the EU unladen weight, 1805 kg [BMW] */
const MASS = 1805;
const WHEELBASE = 2.857; // [BMW]
/** Front-engined six, battery in the boot: 52 % on the front axle [est; BMW publishes only the axle load limits] */
const FRONT_SHARE = 0.52;
const DRIVELINE_EFFICIENCY = 0.9; // [est] torque converter locked + rear differential
const REDLINE = 7200; // [est] the S58's limiter as the tachometer shows it; BMW's sheet does not list it

/**
 * Crank torque (rpm → Nm): 650 Nm flat from 2750 to 5500 rpm, 375 kW at 6250 rpm (= 573 Nm) [BMW]; the rise to the
 * plateau and the fall past peak power to the limiter [est, a twin-turbo six's shape]
 */
const TORQUE: [number, number][] = [
  [0, 150],
  [1000, 300],
  [1500, 400],
  [2000, 520],
  [2500, 620],
  [2750, 650],
  [5500, 650],
  [6250, 573],
  [6800, 515],
  [REDLINE, 470],
  [REDLINE + 300, 0],
];
const POWER: LutPoints = TORQUE.map(([rpm, nm]) => [rpm, Number(((nm * rpm * Math.PI) / 30 / 1000).toFixed(2))]);

/** Two mono-scroll turbochargers [BMW]: boost arrives in ≈ 0.4 s from 2000 rpm [est] */
const TURBO: TurboData = { maxBoost: 1, referenceRpm: 2500, gamma: 1.2, spoolUpS: 0.35, spoolRefRpm: 4000, spoolDownS: 0.5, displayMaxBoostBar: 1.7 };

/** 275/40 ZR18 on 9.5J × 18 (front), 285/35 ZR19 on 10.5J × 19 (rear) [BMW]: radius = rim radius + section × aspect [derived] */
const FRONT_TYRE: TyreGeometry = { width: 0.275, radius: 0.2286 + 0.275 * 0.4, rimRadius: 0.2286, verticalRateScale: 1.15 };
const REAR_TYRE: TyreGeometry = { width: 0.285, radius: 0.2413 + 0.285 * 0.35, rimRadius: 0.2413, verticalRateScale: 1.15 };

/** Static corner loads (N) [derived from MASS and FRONT_SHARE] */
const FZ0_FRONT = (MASS * 9.81 * FRONT_SHARE) / 2;
const FZ0_REAR = (MASS * 9.81 * (1 - FRONT_SHARE)) / 2;
/**
 * An ultra-high-performance road tyre (a Y-rated 275/285 summer tyre): μ = mu0 + perRef · Fz / 2000 N, about 1.35 at the
 * static loads, so the car holds ≈ 1.0 g on a skidpad as road tests of the G80 report [est]
 */
const MU_Y0 = 1.58;
const MU_X0 = 1.85;
const MU_SLOPE = -0.1;
const mu = (mu0: number, fz: number) => mu0 + (MU_SLOPE * fz) / 2000;
const lsExp = (mu0: number, fz: number) => 1 + (MU_SLOPE * fz) / 2000 / mu(mu0, fz);
const loadCurve = (mu0: number): LutPoints => [0, 1000, 2000, 3000, 4000, 5000, 6000, 8000, 10000].map((fz) => [fz, Number(Math.max(0.6, mu(mu0, fz)).toFixed(4))]);
const street = road.tyreCompounds.PhysicsTyreCompound_Road_Street;
const PERFORMANCE_TYRE: TyresCompoundData = {
  ...street,
  name: 'Performance',
  shortName: 'P',
  front: FRONT_TYRE,
  rear: REAR_TYRE,
  modelData: {
    ...street.modelData,
    Dy0: Number(mu(MU_Y0, FZ0_FRONT).toFixed(4)),
    Dx0: Number(mu(MU_X0, FZ0_FRONT).toFixed(4)),
    lsExpY: Number(lsExp(MU_Y0, FZ0_FRONT).toFixed(4)),
    lsExpX: Number(lsExp(MU_X0, FZ0_FRONT).toFixed(4)),
    Fz0: Math.round(FZ0_FRONT),
    dyCurve: loadCurve(MU_Y0),
    dxCurve: loadCurve(MU_X0),
    // A stiffer, lower-profile tyre peaks at a smaller slip angle than the 65-series street tyre [est]
    friction_limit_angle: 9.5,
    pKy2: Number((9000 / FZ0_FRONT).toFixed(2)),
    slip_ratio_limit: 0.1,
  },
  thermalData: {
    ...street.thermalData,
    // A summer performance tyre works warmer than an economy tyre [est]
    optimalTempC: [80, 95],
  },
  pressureData: {
    ...street.pressureData,
    // ≈ 2.5 bar cold, the door-sticker figure for this size [est]
    optimalPsi: 40,
    setPsi: 36,
    pressureSpringCurve: [
      [15, 150_000],
      [25, 250_000],
      [36, 340_000],
      [42, 390_000],
      [50, 460_000],
    ],
  },
  rearOverride: {
    modelData: {
      Dy0: Number(mu(MU_Y0, FZ0_REAR).toFixed(4)),
      Dx0: Number(mu(MU_X0, FZ0_REAR).toFixed(4)),
      lsExpY: Number(lsExp(MU_Y0, FZ0_REAR).toFixed(4)),
      lsExpX: Number(lsExp(MU_X0, FZ0_REAR).toFixed(4)),
      Fz0: Math.round(FZ0_REAR),
      pKy2: Number((9000 / FZ0_REAR).toFixed(2)),
    },
    pressureData: { optimalPsi: 40, setPsi: 36, pressureSpringCurve: [[15, 155_000], [25, 255_000], [36, 350_000], [42, 400_000], [50, 470_000]] },
  },
};

/** Sprung corner masses (kg): forged wheels and aluminium uprights, ≈ 50 / 55 kg unsprung a corner [est] */
const UNSPRUNG_F = 50;
const UNSPRUNG_R = 55;
const SPRUNG_F = (MASS * FRONT_SHARE) / 2 - UNSPRUNG_F;
const SPRUNG_R = (MASS * (1 - FRONT_SHARE)) / 2 - UNSPRUNG_R;
/** Wheel rate for a ride frequency (Hz): k = m (2πf)² [derived]; 1.6 Hz front, 1.75 Hz rear, a sports saloon's [est] */
const rate = (m: number, hz: number) => Math.round(m * (2 * Math.PI * hz) ** 2);
const K_F = rate(SPRUNG_F, 1.6);
const K_R = rate(SPRUNG_R, 1.75);
/** Dampers at ≈ 0.3 / 0.6 of critical in bump / rebound (adaptive M dampers in Sport) [est] */
const crit = (k: number, m: number) => 2 * Math.sqrt(k * m);
const damp = (k: number, m: number) => {
  const c = crit(k, m);
  return { slow_bump: Math.round(0.3 * c), fast_bump: Math.round(0.22 * c), slow_rebound: Math.round(0.6 * c), fast_rebound: Math.round(0.45 * c) };
};
const NO_DAMPER = { slow_bump: 0, fast_bump: 0, slow_rebound: 0, fast_rebound: 0 };
const susp = road.suspensions;
const stops = { range: 0.055, rate: 60_000, progression: 0, hardStop: { range: 0.075, rate: 500_000 } };

const SUSPENSIONS = {
  ...susp,
  front: {
    ...susp.front,
    // Double-joint spring strut [BMW]; the road model's strut geometry [est]
    staticCamber: -1.3,
    springs: { wheel_rate: K_F, helper_rate: 0, helper_range: 0 },
    bumpStop: stops,
    droopTravel: 0.08,
    rollCentreHeight: 0.06,
    arb: 38_000,
    camberComplianceDegPerKN: 0.06,
  },
  rear: {
    ...susp.rear,
    // Five-link axle [BMW], solved as a double wishbone [est]
    staticCamber: -1.6,
    springs: { wheel_rate: K_R, helper_rate: 0, helper_range: 0 },
    bumpStop: { ...stops, hardStop: { range: 0.075, rate: 500_000 } },
    droopTravel: 0.08,
    rollCentreHeight: 0.11,
    arb: 22_000,
    camberComplianceDegPerKN: 0.05,
    latToeComplianceDegPerKN: 0.03,
    longToeComplianceDegPerKN: 0.03,
  },
  dampers_controller: {
    front: { base: damp(K_F, SPRUNG_F), heave: NO_DAMPER, roll: NO_DAMPER, pitch: NO_DAMPER, fastThresholdMs: 0.1, fastReboundThresholdMs: 0.14 },
    rear: { base: damp(K_R, SPRUNG_R), heave: NO_DAMPER, roll: NO_DAMPER, pitch: NO_DAMPER, fastThresholdMs: 0.1, fastReboundThresholdMs: 0.14 },
  },
};

/** CG 0.50 m up [est]; aero reference heights at the 120 mm ground clearance [BMW] */
const CG_HEIGHT = 0.5;
const RIDE = 0.12;

/** Equivalent box of the 1903 × 1433 mm body over 4.40 m (the overhangs carry less mass than the middle) [BMW dims, est length] */
const box = (a: number, b: number) => (MASS / 12) * (a * a + b * b);

export const M3_G80_CONFIG = {
  ...road,
  screenName: 'BMW M3 Competition',
  drivenAxle: 'rear',
  chassis: {
    ...road.chassis,
    totalMassKg: MASS,
    frontWeightFraction: FRONT_SHARE,
    wheelbase: WHEELBASE,
    trackWidthFront: 1.617, // [BMW]
    trackWidthRear: 1.605, // [BMW]
    cgHeight: CG_HEIGHT,
    inertia: { pitch: box(1.433, 4.4), roll: box(1.903, 1.433), yaw: box(1.903, 4.4) },
    unsprungMassFront: UNSPRUNG_F,
    unsprungMassRear: UNSPRUNG_R,
    // 59 l tank [BMW] under the rear seat, ≈ 0.9 m behind the CG [est]
    fuelTank: { y: -0.25, z: -0.9 },
    // Forged wheel + tyre + disc [est]
    wheelInertiaFront: 1.9,
    wheelInertiaRear: 2.1,
    // Turning circle 12.2 m on a 2.857 m wheelbase: asin(2.857 / 6.1) ≈ 28° at the outer wheel, ≈ 31° inner [derived]
    maxRoadWheelDeg: 30,
    steerComplianceDegPerKN: 0.15,
    ffbMechanicalTrailM: 0.025,
    // Electromechanical EPS with Servotronic, 15.0:1 overall [BMW]; its assist curve [est]
    powerSteering: { steeringRatio: 15, deadbandNm: 1, rampNm: 8, maxRatio: 2.2, speedFadeMs: [20 / 3.6, 120 / 3.6] },
    ffbReferenceNm: 600,
    // Plan at barrier height around the CG: 4794 × 1903 mm, front overhang ≈ 0.87 m [BMW dims; est overhang split]
    bodyPlan: [[0.0, 2.24], [0.7, 2.18], [0.95, 1.6], [0.95, -1.9], [0.85, -2.5], [0.0, -2.55]],
    chassisTorsion: { torsionalStiffnessNmPerDeg: 30_000, torsionalDampingNmsPerDeg: 250, frontRollInertiaShare: 0.5 },
  },
  engine: {
    powerCurve: POWER,
    // Overrun from the six's pumping and friction [est]
    coastCurve: [[0, 0], [800, 20], [REDLINE, 95], [REDLINE + 300, 100]] as LutPoints,
    throttleResponseCurve: [[0, 0], [0.25, 0.3], [0.5, 0.56], [0.75, 0.8], [1, 1]] as LutPoints,
    torqueResponseS: { rise: 0.12, fall: 0.05 },
    turbo: TURBO,
    idleRpm: 750,
    inertia: 0.2,
    limiterCutS: 0.03,
    airDensitySensitivity: 0.3,
  },
  /**
   * Eight-speed M Steptronic with Drivelogic [BMW ratios]: a torque converter locked from first, ≈ 0.1 s shifts with
   * partial torque held through them, an automatic blip on the way down [est]
   */
  gearbox: {
    ratios: [5.0, 3.2, 2.143, 1.72, 1.313, 1.0, 0.823, 0.64],
    reverse: 3.478,
    finalDrive: 3.154,
    shiftTimeS: 0.1,
    downshiftTimeS: 0.15,
    shiftTorqueFraction: 0.35,
    downshift: { neutralS: 0.1, clutchReleaseS: 0.08, clutchHomeS: 0.3, blip: { level: 1, riseS: 0.02 } },
    efficiency: DRIVELINE_EFFICIENCY,
    gears: { redline_rpm: REDLINE, upshift_rpm: 7000, downshift_rpm: 3000, brake_downshift_rpm: 5500 },
  },
  // The converter's lock-up clutch and its slip on a launch [est]
  clutch: { maxTorqueNm: 1200, biteRpm: 900, lockRpm: 1800, launchRpm: 3000, antiStall: true },
  // Active M Differential: an electronically controlled multi-plate lock [BMW]; its locking as a ramp LSD [est]
  differential: {
    type: 'LSD_Ramp',
    settings: { power: 0.35, coast: 0.2, preload: 60, friction_faces: 1, power_ramp_deg: 45, coast_ramp_deg: 45 },
    halfshaft: { stiffnessNmPerRad: 12_000, dampingNmsPerRad: 30 },
  },
  // M Compound brakes: six-piston fixed callipers front, single-piston floating rear [BMW]; torque and balance [est]
  brakes: {
    ...road.brakes,
    maxTorqueNm: 3600,
    front_bias: 0.64,
    handbrakeTorqueNm: 1500,
  },
  suspensions: SUSPENSIONS,
  aero: {
    ...road.aero,
    // cd × A = 0.33 × 2.34 m² [BMW]; a little lift at each axle [est]
    drag: 0.33 * 2.34,
    front_lift: -0.06,
    rear_lift: -0.03,
    front_target_height: RIDE,
    rear_target_height: RIDE,
    floorOffsetY: -(CG_HEIGHT - RIDE),
  },
  tyreCompounds: { PhysicsTyreCompound_Road_Street: PERFORMANCE_TYRE },
} satisfies CarPhysicsConfig;

const C = M3_G80_CONFIG;
const AIR = 0.5 * C.aero.airDensity;

export const M3_G80: CarSimProfile = {
  ...SUZUKI_LIANA_SIM_PROFILE,
  id: 'm3-g80',
  config: C,
  turbo: true,
  coldPsiRange: [26, 45],
  frontCamberRange: [-2.5, -0.5],
  rearCamberRange: [-2.5, -0.8],
  tcMinSpeedMs: SUZUKI_LIANA_ELECTRONICS.tcMinSpeedKmh / 3.6,
  padLateralMu: 1.0,
  // 15.0:1 overall [BMW]
  steerRatio: 15,
  braking: { lowG: 1.05, aeroG: 0.1, refMs: 60 },
  understeerRadPerMs2: 0.006,
  speedProfile: {
    massKg: MASS,
    downforceCoef: AIR * (C.aero.front_lift + C.aero.rear_lift),
    dragCoef: AIR * C.aero.drag,
    rearDownforceShare: C.aero.rear_lift / (C.aero.front_lift + C.aero.rear_lift),
    rearWeightFraction: 1 - FRONT_SHARE,
    muLat: 0.98,
    muLong: 0.95,
    maxBrakeForceN: (2 * C.brakes.maxTorqueNm) / FRONT_TYRE.radius,
    maxDrivePowerW: 375_000 * DRIVELINE_EFFICIENCY,
    vMaxMs: 90,
  },
  // A road car with ABS and DSC [BMW]: Pro keeps a light ABS, as on the road car
  assistDials: {
    pro: { tcLevel: 0, tc2Level: 6, absLevel: 10 },
    semi_pro: { tcLevel: 4, tc2Level: 6, absLevel: 12 },
    assisted: { tcLevel: 10, tc2Level: 9, absLevel: 12 },
  },
  // ≈ 10 l/100 km WLTP [BMW]; flat out far more: 0.003 l/s per 1000 rpm [est]
  fuelLPerS1000Rpm: 0.003,
};
