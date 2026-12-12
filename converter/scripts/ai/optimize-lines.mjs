import { createRequire as __lcCreateRequire } from "node:module";
import { existsSync as __lcExists } from "node:fs";
import { fileURLToPath as __lcFileURLToPath, pathToFileURL as __lcPathToFileURL } from "node:url";
import { dirname as __lcDirname, join as __lcJoin } from "node:path";
const require = __lcCreateRequire(import.meta.url);
const __lcRoot = (() => { let d = __lcDirname(__lcFileURLToPath(import.meta.url)); while (!__lcExists(__lcJoin(d, "converter.json")) && __lcDirname(d) !== d) d = __lcDirname(d); return d; })();
const __lcUrlOf = (rel) => __lcPathToFileURL(__lcJoin(__lcRoot, rel)).href;
import {
  candidatePasses,
  excusedJudges,
  isCleanLap,
  noWorseLap,
  timedLaps
} from "../_chunks/chunk-DIQ6DLZS.mjs";
import {
  REALISM_REF,
  loadFastLane
} from "../_chunks/chunk-LLF3GSFJ.mjs";
import {
  LineParam,
  LineWorkers,
  defaultLineJobs,
  lineBoundsFromCar,
  lineCost,
  wallPenalty
} from "../_chunks/chunk-EEJRTQTZ.mjs";
import {
  physicsLapVehicle
} from "../_chunks/chunk-ZIS7OASZ.mjs";
import {
  loadGlbGeometry
} from "../_chunks/chunk-4UKR5ZUR.mjs";
import {
  AMG_GT3_CONFIG,
  ASTON_VANTAGE_GTE_CONFIG,
  AUDI_R8_HIT_CONFIG,
  BMW_M1_PROCAR_CONFIG,
  BMW_M6_GT3_CONFIG,
  CAT04_CONFIG,
  CHAPARRAL_2D_67_CONFIG,
  CHAPARRAL_2D_CONFIG,
  CHAPARRAL_ENGINE_BRAKING,
  COPA_MONTANA_CONFIG,
  F12007_CONFIG,
  FERRARI_488_GTE_CONFIG,
  KA100_KART_CONFIG,
  LC25_CAR_CONFIG,
  LC26_TUNED_CONFIG,
  LC_GT3_CONFIG,
  LC_LMDH_CONFIG,
  LIGIER_JSP4_CONFIG,
  MTR_496R_CONFIG,
  MX5_GT4_CONFIG,
  NISSAN_GTR_GT1_CONFIG,
  NISSAN_R32_CONFIG,
  NISSAN_R33_CONFIG,
  ORECA_07_CONFIG,
  PORSCHE_911_RSR_CONFIG,
  PORSCHE_934_RSR_CONFIG,
  SUZUKI_LIANA_CONFIG,
  VANWALL_680_CONFIG,
  VW_SCIROCCO_CONFIG,
  ZONDA_C12R_CONFIG,
  factoryProAids,
  vehicleModelSpec
} from "../_chunks/chunk-OA57P4JC.mjs";
import {
  ABS_SCALE,
  ARB_DETACHED_PCT,
  CHASSIS_LIMITS,
  DEFAULT_CHASSIS_SETUP,
  F12026_CAR_CONFIG,
  FUEL_KG_PER_L,
  FUEL_LOAD,
  GGV_TABLES,
  STEER_RATIO_BASE,
  TC_SCALE,
  TIRE_COMPOUNDS,
  TrackWallQuery,
  WING_CLICK_DEG,
  absLevelOnScale,
  aiTrackFor,
  buildDoubleWishboneHardpoints,
  carLimitsFor,
  foldVehicleModelId,
  isVehicleModelId,
  racesOnBlankets,
  roadFacing,
  sampleGrid,
  solveCornerKinematics3D,
  tcLevelOnScale,
  wheelPressuresOf
} from "../_chunks/chunk-KHJ6GSIE.mjs";
import {
  aiLineOffsetM,
  getActiveTrackData,
  getActiveTrackMetadata,
  inDeadZone,
  setActiveTrack
} from "../_chunks/chunk-GYIERVA6.mjs";
import {
  SIM_REALISM_LEVELS
} from "../_chunks/chunk-UAJMXFLH.mjs";
import {
  text
} from "../_chunks/chunk-64VMYLPK.mjs";
import {
  MathUtils,
  Quaternion,
  Vector3
} from "../_chunks/chunk-5HIUSGH6.mjs";
import "../_chunks/chunk-M3KT3LUI.mjs";
import "../_chunks/chunk-P7V2EJ4H.mjs";

// scripts/ai/optimize-lines.ts
import { readFileSync as readFileSync3, writeFileSync as writeFileSync2 } from "node:fs";
import { spawnSync } from "node:child_process";

// scripts/ai/lib/ghosts.ts
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

// src/lib/net/usage-modes.ts
var USAGE_EXTRAS = {
  /** What the car is driven with: the input setting, or touch when the on-screen controls drive a keyboard setting */
  input: ["keyboard", "controller", "wheel", "touch"],
  /** The kind of screen: a fine pointer is a desktop; a coarse one a phone or a tablet by its short side; standalone VR headsets are `vr` */
  device: ["desktop", "tablet", "phone", "vr"],
  /** Water on the racing line when the stretch ended */
  weather: ["dry", "wet"],
  /** The assist preset */
  assists: ["pro", "semi_pro", "assisted"],
  /**
   * What drew the stretch: WebGL, WebGPU, or WebGL standing in for a WebGPU the player picked (Ultra) but the browser
   * or the GPU could not give
   */
  renderer: ["webgl", "webgpu", "webgl_fallback"],
  /** The graphics preset the player chose (before the automatic quality's steps) */
  quality: ["low", "medium", "high", "ultra"],
  /**
   * Frames drawn a second over the stretch's driving, in bands (usage-render.ts fpsBucket): under 30, 30-45, 45-60,
   * 60-90, 90-144, 144 and over. Left out when the stretch drew too little to say
   */
  fps: ["lt30", "30_45", "45_60", "60_90", "90_144", "144_up"],
  /** Drawn frames over 50 ms per minute of driving (usage-render.ts hitchBucket): none, under one, one to five, more */
  hitches: ["none", "lt1", "1_5", "5_up"],
  /**
   * Drawn frames far longer than the stretch's own typical frame, per minute of driving (frame-stats.ts STUTTER_*,
   * usage-render.ts hitchBucket's bands): a steady slow frame rate reads none, a fast one broken by spikes does not
   */
  stutter: ["none", "lt1", "1_5", "5_up"],
  /**
   * What held the stretch's frame rate (usage-render.ts usageHoldOf): nothing (free to run at the screen's rate), the
   * player's own 30 fps cap, or the browser or the system holding the page near 30 fps from the start (a battery
   * saver), most of the stretch's driving
   */
  hold: ["none", "own", "system30"],
  /**
   * The frame-rate band together with the kind of screen, `<device>_<fps>` (usage-render.ts usageFpsDeviceOf).
   * Left out when either is
   */
  fps_device: [
    "desktop_lt30",
    "desktop_30_45",
    "desktop_45_60",
    "desktop_60_90",
    "desktop_90_144",
    "desktop_144_up",
    "tablet_lt30",
    "tablet_30_45",
    "tablet_45_60",
    "tablet_60_90",
    "tablet_90_144",
    "tablet_144_up",
    "phone_lt30",
    "phone_30_45",
    "phone_45_60",
    "phone_60_90",
    "phone_90_144",
    "phone_144_up",
    "vr_lt30",
    "vr_30_45",
    "vr_45_60",
    "vr_60_90",
    "vr_90_144",
    "vr_144_up"
  ],
  /**
   * The frame-rate band together with the graphics preset, `<quality>_<fps>` (usage-render.ts usageFpsQualityOf).
   * Left out when either is
   */
  fps_quality: [
    "low_lt30",
    "low_30_45",
    "low_45_60",
    "low_60_90",
    "low_90_144",
    "low_144_up",
    "medium_lt30",
    "medium_30_45",
    "medium_45_60",
    "medium_60_90",
    "medium_90_144",
    "medium_144_up",
    "high_lt30",
    "high_30_45",
    "high_45_60",
    "high_60_90",
    "high_90_144",
    "high_144_up",
    "ultra_lt30",
    "ultra_30_45",
    "ultra_45_60",
    "ultra_60_90",
    "ultra_90_144",
    "ultra_144_up"
  ],
  /** Highest Automatic quality step reached during the stretch: none, partway down (mild), or hit its floor */
  auto_step: ["none", "mild", "floor"],
  /** Worst Compute Pressure CPU state seen during the stretch (Chromium only; omitted where unavailable) */
  pressure: ["nominal", "fair", "serious", "critical"],
  /** One-shot recovery noted before or during this stretch: track-load OOM kill, WebGL context loss, or WebGPU failure */
  recovery: ["oom", "gl_lost", "webgpu_fail"],
  /** Coarse browser-reported RAM band from navigator.deviceMemory (omitted where hidden, e.g. Safari/Firefox) */
  ram: ["lt4", "4", "8_up"],
  /** Coarse logical CPU core band from navigator.hardwareConcurrency */
  cores: ["le4", "5_8", "9_up"],
  /** Where the game is running: browser tab, installed web app, desktop launcher, Android app, or Apple App Store app */
  channel: ["web", "pwa", "launcher", "android", "apple"],
  /** Browser engine family */
  engine: ["chromium", "safari", "firefox", "other"],
  /** The GPU's maker only (usage-render.ts gpuClass), never its model or the renderer string */
  gpu: ["apple", "nvidia", "amd", "intel", "qualcomm", "arm", "imagination", "software", "other"]
};

// src/lib/sim/lap-types.ts
var LAP_INPUTS = USAGE_EXTRAS.input;
var isLapInput = (value) => LAP_INPUTS.includes(value);
var MAX_LAP_REVISION = 999999;
var ASSIST_PRESETS = ["pro", "semi_pro", "assisted"];
var TYRE_COMPOUNDS = TIRE_COMPOUNDS;
function parseLapConditions(raw2) {
  if (typeof raw2 !== "object" || raw2 === null || Array.isArray(raw2)) return null;
  const r = raw2;
  if (!ASSIST_PRESETS.includes(r.assists)) return null;
  if (!TYRE_COMPOUNDS.includes(r.compound)) return null;
  if (r.surface !== "dry" && r.surface !== "wet") return null;
  if (!SIM_REALISM_LEVELS.includes(r.realism)) return null;
  const v = r.physicsVersion;
  if (typeof v !== "number" || !Number.isInteger(v) || v < 1 || v > MAX_LAP_REVISION) return null;
  const out = { assists: r.assists, compound: r.compound, surface: r.surface, realism: r.realism, physicsVersion: v };
  if (isLapInput(r.input)) out.input = r.input;
  if (r.fixedSetup === true) out.fixedSetup = true;
  if (typeof r.damage === "boolean") out.damage = r.damage;
  return out;
}
var LAP_SAMPLE_FIELDS = [
  "t",
  // time since the lap started (s)
  "s",
  // track distance (m)
  "x",
  "y",
  "z",
  // world position (m)
  "qx",
  "qy",
  "qz",
  "qw",
  // world orientation quaternion
  "speedKmh",
  "throttle",
  // 0..1
  "brake",
  // 0..1
  "steer",
  // -1..1, + = right
  "gear"
];
var LAP_SAMPLE_STRIDE = LAP_SAMPLE_FIELDS.length;
var isLapModCarId = (v) => typeof v === "string" && /^mod:[a-z0-9][a-z0-9_-]{0,15}\.[a-z0-9][a-z0-9_-]{0,23}\/[a-z0-9][a-z0-9_-]{0,15}$/.test(v);

// src/lib/sim/setup-sheet.ts
var SETUP_CLASS = {
  lc26: "f1",
  lc25: "f1",
  "f12026-car": "f1",
  "f1-2007": "f1",
  "amg-gt3": "gt3",
  "lc-gt3": "gt3",
  "bmw-m6-gt3": "gt3",
  "mx5-gt4": "gt3",
  "aston-vantage-gte": "gt3",
  "porsche-911-rsr": "gt3",
  "ferrari-488-gte": "gt3",
  "nissan-gtr-gt1": "gt3",
  "lc-lmdh": "gt3",
  "mtr-496r": "gt3",
  "zonda-c12r": "gt3",
  "ligier-jsp4": "gt3",
  "audi-r8-hit": "gt3",
  "oreca-07": "gt3",
  "vanwall-680": "gt3",
  // A closed-wheel car on a rear wing: the GT3 sheet
  "copa-montana": "gt3",
  // No wings, no ERS: the GT3 sheet
  cat04: "gt3",
  "nissan-r33-jgtc": "classic",
  "nissan-r32-jtcc": "classic",
  "bmw-m1-procar": "classic",
  "chaparral-2d": "classic",
  "chaparral-2d-67": "classic",
  "porsche-934-rsr": "classic",
  liana: "road",
  "vw-scirocco-gtx": "road",
  ka100: "kart"
};
function baselineFrontCasterDeg(cfg) {
  const f = cfg.suspensions.front;
  const hp = buildDoubleWishboneHardpoints(f.hardpoints, true, f.actuation, {
    geometry: f.actuation === "pull_rod" ? "f1" : "gt3",
    isStrut: f.type === "SuspensionType_Strut",
    rockerProgressivityPerM: f.rockerProgressivityPerM
  });
  const r = cfg.tyreCompounds[cfg.compoundSlots.soft].front.radius;
  const deg = solveCornerKinematics3D(hp, 0, 0, true, r).casterRad * 180 / Math.PI;
  return Number(deg.toFixed(1));
}
var rigidBaseline = (cfg, vehicle) => ({
  rideFrontMm: cfg.aero.front_target_height * 1e3,
  rideRearMm: cfg.aero.rear_target_height * 1e3,
  toeFrontDeg: 0,
  toeRearDeg: 0,
  casterFrontDeg: baselineFrontCasterDeg(cfg),
  wheelRateFrontNmm: cfg.suspensions.front.springs.wheel_rate / 1e3,
  wheelRateRearNmm: cfg.suspensions.rear.springs.wheel_rate / 1e3,
  bumpStopRateFrontNmm: cfg.suspensions.front.bumpStop.rate / 1e3,
  bumpStopRateRearNmm: cfg.suspensions.rear.bumpStop.rate / 1e3,
  bumpStopRangeFrontMm: cfg.suspensions.front.bumpStop.range * 1e3,
  bumpStopRangeRearMm: cfg.suspensions.rear.bumpStop.range * 1e3,
  diffPreloadNm: cfg.differential.settings.preload,
  diffPowerPct: Math.round(cfg.differential.settings.power * 100),
  diffCoastPct: Math.round(cfg.differential.settings.coast * 100),
  finalDrive: cfg.gearbox.finalDrive,
  trackWidthFrontMm: Math.round(cfg.chassis.trackWidthFront * 1e3),
  trackWidthRearMm: Math.round(cfg.chassis.trackWidthRear * 1e3),
  steerRatio: STEER_RATIO_BASE[vehicle],
  brakeBiasPct: Number((cfg.brakes.front_bias * 100).toFixed(1))
});
var CONFIGS = {
  lc26: LC26_TUNED_CONFIG,
  lc25: LC25_CAR_CONFIG,
  "f12026-car": F12026_CAR_CONFIG,
  "amg-gt3": AMG_GT3_CONFIG,
  "lc-gt3": LC_GT3_CONFIG,
  "bmw-m6-gt3": BMW_M6_GT3_CONFIG,
  "mx5-gt4": MX5_GT4_CONFIG,
  "aston-vantage-gte": ASTON_VANTAGE_GTE_CONFIG,
  "porsche-911-rsr": PORSCHE_911_RSR_CONFIG,
  "ferrari-488-gte": FERRARI_488_GTE_CONFIG,
  "nissan-gtr-gt1": NISSAN_GTR_GT1_CONFIG,
  liana: SUZUKI_LIANA_CONFIG,
  "mtr-496r": MTR_496R_CONFIG,
  "zonda-c12r": ZONDA_C12R_CONFIG,
  "ligier-jsp4": LIGIER_JSP4_CONFIG,
  "audi-r8-hit": AUDI_R8_HIT_CONFIG,
  "oreca-07": ORECA_07_CONFIG,
  "vanwall-680": VANWALL_680_CONFIG,
  "lc-lmdh": LC_LMDH_CONFIG,
  "nissan-r33-jgtc": NISSAN_R33_CONFIG,
  "nissan-r32-jtcc": NISSAN_R32_CONFIG,
  "bmw-m1-procar": BMW_M1_PROCAR_CONFIG,
  "vw-scirocco-gtx": VW_SCIROCCO_CONFIG,
  "chaparral-2d": CHAPARRAL_2D_CONFIG,
  "chaparral-2d-67": CHAPARRAL_2D_67_CONFIG,
  "porsche-934-rsr": PORSCHE_934_RSR_CONFIG,
  "copa-montana": COPA_MONTANA_CONFIG,
  "f1-2007": F12007_CONFIG,
  cat04: CAT04_CONFIG,
  ka100: KA100_KART_CONFIG
};
var F1_MODERN_WING = { base: 25, min: 0, max: 50, step: 1, unit: "click" };
var BASELINES = {
  lc26: { ...rigidBaseline(CONFIGS.lc26, "lc26"), brakeBiasRangePct: [50, 70], frontWing: F1_MODERN_WING, rearWing: F1_MODERN_WING },
  "f12026-car": { ...rigidBaseline(CONFIGS["f12026-car"], "f12026-car"), brakeBiasRangePct: [50, 70], frontWing: F1_MODERN_WING, rearWing: F1_MODERN_WING },
  lc25: { ...rigidBaseline(CONFIGS.lc25, "lc25"), brakeBiasRangePct: [50, 70], frontWing: F1_MODERN_WING, rearWing: F1_MODERN_WING },
  // 2007 F1 wings: front 0–100 in steps of 5 (base 45), rear 0–100 in steps of 10 (base 60) [spec setup.ini WING_1/2]
  "f1-2007": {
    ...rigidBaseline(CONFIGS["f1-2007"], "f1-2007"),
    brakeBiasRangePct: [53, 62],
    frontWing: { base: 45, min: 0, max: 100, step: 5, perClick: 5, unit: "click" },
    rearWing: { base: 60, min: 0, max: 100, step: 10, perClick: 10, unit: "click" }
  },
  // AMG GT3 Evo (shared by M4 GT3 Evo): 0–10 wing clicks (base 5, 0.6° per click)
  "amg-gt3": {
    ...rigidBaseline(CONFIGS["amg-gt3"], "amg-gt3"),
    brakeBiasRangePct: [56, 70],
    rearWing: { base: 5, min: 0, max: 10, step: 1, unit: "click" }
  },
  // LC-GT3: the AMG's bias range and its 0–10 wing clicks (base 5)
  "lc-gt3": {
    ...rigidBaseline(CONFIGS["lc-gt3"], "lc-gt3"),
    brakeBiasRangePct: [56, 70],
    rearWing: { base: 5, min: 0, max: 10, step: 1, unit: "click" }
  },
  // BMW M6 GT3: rear wing 0–10° (base 7°) [spec setup.ini WING_3]; torque bias 63.4–86.2% in 0.3% steps (base 66.1%)
  "bmw-m6-gt3": {
    ...rigidBaseline(CONFIGS["bmw-m6-gt3"], "bmw-m6-gt3"),
    brakeBiasRangePct: [63.4, 86.2],
    rearWing: { base: 7, min: 0, max: 10, step: 1, unit: "deg" }
  },
  // Mazda MX-5 NE GT4: bias 40–80 % [spec setup.ini FRONT_BIAS]; the rear wing in 0–10 clicks (base 5)
  "mx5-gt4": { ...rigidBaseline(CONFIGS["mx5-gt4"], "mx5-gt4"), brakeBiasRangePct: [40, 80], rearWing: { base: 5, min: 0, max: 10, step: 1, unit: "click" } },
  // Aston Martin V8 Vantage GTE: bias 52–80 % [spec setup.ini FRONT_BIAS]; front splitter 0–4° (base 2°), rear wing 0–10°
  // (base 6°) [spec setup.ini WING_1, WING_2]
  "aston-vantage-gte": {
    ...rigidBaseline(CONFIGS["aston-vantage-gte"], "aston-vantage-gte"),
    brakeBiasRangePct: [52, 80],
    frontWing: { label: "frontSplitter", base: 2, min: 0, max: 4, step: 1, unit: "deg" },
    rearWing: { base: 6, min: 0, max: 10, step: 1, unit: "deg" }
  },
  // Porsche 911 RSR: bias 55–70 % [spec setup.ini FRONT_BIAS]; front splitter 0–5° (base 4°), rear wing 0–20° (base
  // 7°) [spec setup.ini WING_1, WING_2]
  "porsche-911-rsr": {
    ...rigidBaseline(CONFIGS["porsche-911-rsr"], "porsche-911-rsr"),
    brakeBiasRangePct: [55, 70],
    frontWing: { label: "frontSplitter", base: 4, min: 0, max: 5, step: 1, unit: "deg" },
    rearWing: { base: 7, min: 0, max: 20, step: 1, unit: "deg" }
  },
  // Ferrari 488 GTE Evo: bias 50–80 % [spec setup.ini FRONT_BIAS]; the front element at 1° or 5° (base 5°), the rear
  // wing 1–12° (base 8°) [spec setup.ini WING_1, WING_2]
  "ferrari-488-gte": {
    ...rigidBaseline(CONFIGS["ferrari-488-gte"], "ferrari-488-gte"),
    brakeBiasRangePct: [50, 80],
    frontWing: { base: 5, min: 1, max: 5, step: 4, unit: "deg" },
    rearWing: { base: 8, min: 1, max: 12, step: 1, unit: "deg" }
  },
  // Nissan GT-R NISMO GT1: its bias set in the cockpit in 0.5 % steps [spec brakes.ini ADJUST_STEP], over the class's
  // range (the data names none); no wing adjusters [spec setup.ini]
  "nissan-gtr-gt1": rigidBaseline(CONFIGS["nissan-gtr-gt1"], "nissan-gtr-gt1"),
  // LC-LMDH: rear wing 1.0–9.0° in 0.5° clicks (base 5.5°), BBW bias 48–68% (0.2% steps)
  "lc-lmdh": {
    ...rigidBaseline(CONFIGS["lc-lmdh"], "lc-lmdh"),
    brakeBiasRangePct: [48, 68],
    toeFrontDeg: -0.12,
    toeRearDeg: 0.12,
    rearWing: { base: 5.5, min: 1, max: 9, step: 0.5, perClick: 0.5, unit: "deg" }
  },
  // MTRacing 496R: rear wing 1–15° (base 8°) [spec setup.ini WING_2]; bias 52–78%
  "mtr-496r": {
    ...rigidBaseline(CONFIGS["mtr-496r"], "mtr-496r"),
    brakeBiasRangePct: [52, 78],
    rearWing: { base: 8, min: 1, max: 15, step: 1, unit: "deg" }
  },
  // Pagani Zonda C12R: rear brakes only (no bias), fixed aero [spec setup.ini]
  "zonda-c12r": rigidBaseline(CONFIGS["zonda-c12r"], "zonda-c12r"),
  // Ligier JS P4: its adjuster, 40–80 % in 0.2 % clicks [spec setup.ini FRONT_BIAS]; the rear wing in 0–10 clicks (base 5)
  "ligier-jsp4": { ...rigidBaseline(CONFIGS["ligier-jsp4"], "ligier-jsp4"), brakeBiasRangePct: [40, 80], rearWing: { base: 5, min: 0, max: 10, step: 1, unit: "click" } },
  // Audi R8 Hypercar: its adjuster, 40–80 % in 0.2 % clicks [spec setup.ini FRONT_BIAS]; its static toe
  // (AUDI_R8_HIT_SIM_PROFILE); the rear element in 0–10 clicks (base 5)
  "audi-r8-hit": {
    ...rigidBaseline(CONFIGS["audi-r8-hit"], "audi-r8-hit"),
    brakeBiasRangePct: [40, 80],
    toeFrontDeg: -0.04,
    toeRearDeg: 0.06,
    rearWing: { base: 5, min: 0, max: 10, step: 1, unit: "click" }
  },
  // Oreca 07: its adjuster, 52–80 % [spec setup.ini FRONT_BIAS]; its static toe (ORECA_07_SIM_PROFILE); the rear wing
  // 0–100 in steps of 20 (base 80) [spec setup.ini WING_2, aero.ini WING_2 ANGLE]
  "oreca-07": {
    ...rigidBaseline(CONFIGS["oreca-07"], "oreca-07"),
    brakeBiasRangePct: [52, 80],
    toeFrontDeg: 0,
    toeRearDeg: 0.2,
    rearWing: { base: 80, min: 0, max: 100, step: 20, perClick: 20, unit: "click" }
  },
  // Vanwall Vandervell 680: its adjuster, 50–80 % [spec setup.ini FRONT_BIAS]; its static toe (VANWALL_680_SIM_PROFILE);
  // the splitter 0–6° and the rear wing 1–10° in 1° clicks, both set 4 [spec setup.ini WING_1, WING_2, aero.ini ANGLE]
  "vanwall-680": {
    ...rigidBaseline(CONFIGS["vanwall-680"], "vanwall-680"),
    brakeBiasRangePct: [50, 80],
    toeFrontDeg: -0.08,
    toeRearDeg: 0,
    frontWing: { base: 4, min: 0, max: 6, step: 1, unit: "deg" },
    rearWing: { base: 4, min: 1, max: 10, step: 1, unit: "deg" }
  },
  // Chevrolet Copa Montana: its adjuster [spec setup.ini FRONT_BIAS]: the setup's 40-80 % is of the line pressure, on
  // the bigger front pistons 61.6-90.6 % of the torque, here on the 0.2 % clicks through the default 79.0; the rear
  // wing in 0–10 clicks (base 5)
  "copa-montana": { ...rigidBaseline(CONFIGS["copa-montana"], "copa-montana"), brakeBiasRangePct: [61.6, 90.6], rearWing: { base: 5, min: 0, max: 10, step: 1, unit: "click" } },
  // ETSEIB CAT04: its adjuster [spec setup.ini FRONT_BIAS]; no wings
  cat04: { ...rigidBaseline(CONFIGS.cat04, "cat04"), brakeBiasRangePct: [55, 71] },
  // Nissan Skyline R33 JGTC GT500: front splitter 0–6° (base 2°), rear wing 0–10° (base 4°) [spec setup.ini WING_0/1]
  "nissan-r33-jgtc": {
    ...rigidBaseline(CONFIGS["nissan-r33-jgtc"], "nissan-r33-jgtc"),
    brakeBiasRangePct: [50, 80],
    frontWing: { label: "frontSplitter", base: 2, min: 0, max: 6, step: 1, unit: "deg" },
    rearWing: { base: 4, min: 0, max: 10, step: 1, unit: "deg" }
  },
  // Nissan Skyline R32 JTCC Group A: fixed homologated bodywork, bias 52–80%
  "nissan-r32-jtcc": { ...rigidBaseline(CONFIGS["nissan-r32-jtcc"], "nissan-r32-jtcc"), brakeBiasRangePct: [52, 80] },
  // BMW M1 Procar: fixed front spoiler, rear wing 1–6° (base 3°) [spec setup.ini WING_2], bias 48–80%
  "bmw-m1-procar": {
    ...rigidBaseline(CONFIGS["bmw-m1-procar"], "bmw-m1-procar"),
    brakeBiasRangePct: [48, 80],
    rearWing: { base: 3, min: 1, max: 6, step: 1, unit: "deg" }
  },
  // Chaparral 2D 1966 & 1967: aero kits are switches (Aero Package), mechanical bias 48–80%, overrun engine braking
  "chaparral-2d": {
    ...rigidBaseline(CONFIGS["chaparral-2d"], "chaparral-2d"),
    brakeBiasRangePct: [48, 80],
    engineBrakingPct: 100 * CHAPARRAL_ENGINE_BRAKING
  },
  "chaparral-2d-67": {
    ...rigidBaseline(CONFIGS["chaparral-2d-67"], "chaparral-2d-67"),
    brakeBiasRangePct: [48, 80],
    engineBrakingPct: 100 * CHAPARRAL_ENGINE_BRAKING
  },
  // Porsche 934 Turbo RSR: fixed spoiler & whale-tail wing, mechanical bias 52–80%, wastegate boost adjuster
  "porsche-934-rsr": { ...rigidBaseline(CONFIGS["porsche-934-rsr"], "porsche-934-rsr"), brakeBiasRangePct: [52, 80] },
  // Production road cars: no cockpit brake bias, no wings
  liana: rigidBaseline(CONFIGS.liana, "liana"),
  "vw-scirocco-gtx": rigidBaseline(CONFIGS["vw-scirocco-gtx"], "vw-scirocco-gtx"),
  // KA100 Senior sprint kart: no wings, rear brake only, solid live axle
  ka100: rigidBaseline(CONFIGS.ka100, "ka100")
};
var clampTo = (v, r) => Math.max(r.min, Math.min(r.max, v));
var TC_SLIP_ANGLE_CARS = /* @__PURE__ */ new Set(["amg-gt3", "lc-gt3", "lc-lmdh"]);
var ENGINE_MAP_CARS = /* @__PURE__ */ new Set([
  "lc26",
  "lc25",
  "f12026-car",
  "f1-2007",
  "amg-gt3",
  "lc-gt3",
  "bmw-m6-gt3",
  "mx5-gt4",
  "ferrari-488-gte",
  "nissan-gtr-gt1",
  "lc-lmdh",
  "audi-r8-hit",
  "oreca-07",
  "mtr-496r",
  "ligier-jsp4",
  "copa-montana",
  "cat04",
  "nissan-r33-jgtc"
]);
var HOMOLOGATED_PRELOAD_ONLY_DIFF = /* @__PURE__ */ new Set(["amg-gt3", "lc-gt3", "bmw-m6-gt3"]);
var CORNER_PACKER_CARS = /* @__PURE__ */ new Set([
  "amg-gt3",
  "lc-gt3",
  "bmw-m6-gt3",
  "mx5-gt4",
  "aston-vantage-gte",
  "porsche-911-rsr",
  "ferrari-488-gte",
  "nissan-gtr-gt1",
  "lc-lmdh",
  "mtr-496r",
  "ligier-jsp4",
  "audi-r8-hit",
  "oreca-07",
  "vanwall-680",
  "copa-montana",
  "cat04"
]);
var TURBO_BOOST_CARS = /* @__PURE__ */ new Set(["porsche-934-rsr", "nissan-r32-jtcc", "nissan-r33-jgtc"]);
function arbParam(key, label2, detachable, fx) {
  const lim = CHASSIS_LIMITS[key];
  return {
    id: key,
    get label() {
      return text(`game.setupSheet.${label2}`);
    },
    min: detachable ? 0 : 1,
    max: 21,
    step: 1,
    base: 11,
    get: (st) => st.chassis[key] <= ARB_DETACHED_PCT + 1e-6 ? 0 : Math.max(1, 11 + st.chassis[key] / 5),
    set: (st, v) => ({
      ...st,
      chassis: { ...st.chassis, [key]: Math.round(v) <= 0 && detachable ? ARB_DETACHED_PCT : clampTo((Math.max(1, Math.round(v)) - 11) * 5, lim) }
    }),
    format: (v) => v <= 0 ? text("game.setupSheet.detached") : int(v),
    fx,
    writes: "chassis"
  };
}
function chassisParam(key, o) {
  const k = o.perUnit ?? 1;
  const lim = CHASSIS_LIMITS[key];
  const lo = Math.max(o.min, o.base + Math.min(lim.min * k, lim.max * k));
  const hi = Math.min(o.max, o.base + Math.max(lim.min * k, lim.max * k));
  const eps = 1e-6;
  return {
    id: o.id ?? key,
    get label() {
      return text(`game.setupSheet.${o.label}`);
    },
    min: Number((o.base + Math.ceil((lo - o.base) / o.step - eps) * o.step).toFixed(4)),
    max: Number((o.base + Math.floor((hi - o.base) / o.step + eps) * o.step).toFixed(4)),
    step: o.step,
    base: o.base,
    get: (st) => Number((o.base + st.chassis[key] * k).toFixed(4)),
    set: (st, v) => ({ ...st, chassis: { ...st.chassis, [key]: clampTo(Number(((v - o.base) / k).toFixed(4)), lim) } }),
    format: o.format,
    fx: o.fx,
    writes: "chassis"
  };
}
function tunerParam(key, o) {
  return {
    id: key,
    get label() {
      return text(`game.setupSheet.${o.label}`);
    },
    min: o.min,
    max: o.max,
    step: o.step,
    base: o.base,
    get: (st) => st.tuner[key] ?? o.base,
    set: (st, v) => ({ ...st, tuner: { ...st.tuner, [key]: v } }),
    format: o.format,
    fx: o.fx,
    writes: "tuner"
  };
}
function tyreParam(id, label2, r, base, get, put, format, fx, invert = false) {
  return {
    id,
    get label() {
      return text(`game.setupSheet.${label2}`);
    },
    ...r,
    base,
    get: (st) => get(st.tyre),
    set: (st, v) => ({ ...st, tyre: put(st.tyre, v) }),
    format,
    fx,
    invert,
    writes: "tyre"
  };
}
var psi = (v) => `${v.toFixed(1)} psi`;
var deg1 = (v) => `${v.toFixed(1)}\xB0`;
var degInt = (v) => `${Math.round(v)}\xB0`;
var camber = (v) => `${v.toFixed(1)}\xB0`;
var toe = (v) => Math.abs(v) < 5e-3 ? "0.00\xB0" : text(v > 0 ? "game.setupSheet.toeIn" : "game.setupSheet.toeOut", { angle: `${Math.abs(v).toFixed(2)}\xB0` });
var pct = (v) => `${Math.round(v)}%`;
var signedPct = (v) => `${v > 0 ? "+" : ""}${Math.round(v)}%`;
var mm = (v) => `${Math.round(v)} mm`;
var int = (v) => String(Math.round(v));
var diffPct = (lvl) => `${Math.round(10 + (lvl - 1) * 90 / 11)}%`;
var effect = (key) => ({
  get more() {
    return text(`game.setupFx.${key}.more`);
  },
  get less() {
    return text(`game.setupFx.${key}.less`);
  }
});
var FX = {
  frontWing: effect("frontWing"),
  rearWing: effect("rearWing"),
  diffOn: effect("diffOn"),
  diffMid: effect("diffMid"),
  diffOff: effect("diffOff"),
  diffPower: effect("diffPower"),
  diffCoast: effect("diffCoast"),
  engineBraking: effect("engineBraking"),
  camberFront: effect("camberFront"),
  camberRear: effect("camberRear"),
  casterFront: effect("casterFront"),
  toeFront: effect("toeFront"),
  toeRear: effect("toeRear"),
  springFront: effect("springFront"),
  springRear: effect("springRear"),
  arbFront: effect("arbFront"),
  arbRear: effect("arbRear"),
  rideFront: effect("rideFront"),
  rideRear: effect("rideRear"),
  brakePressure: effect("brakePressure"),
  bias: effect("bias"),
  migration: effect("migration"),
  coldPsi: effect("coldPsi"),
  blankets: effect("blankets"),
  tc: effect("tc"),
  tc2: effect("tc2"),
  abs: effect("abs"),
  map: effect("map"),
  steerRatio: effect("steerRatio"),
  wheelRateFront: effect("wheelRateFront"),
  wheelRateRear: effect("wheelRateRear"),
  bumpStopRate: effect("bumpStopRate"),
  bumpStopRange: effect("bumpStopRange"),
  preload: effect("preload"),
  bump: effect("bump"),
  fastBump: effect("fastBump"),
  rebound: effect("rebound"),
  fastRebound: effect("fastRebound"),
  ductFront: effect("ductFront"),
  ductRear: effect("ductRear"),
  radiator: effect("radiator"),
  gearSet: effect("gearSet"),
  finalDrive: effect("finalDrive"),
  rearSprocket: effect("rearSprocket"),
  turboBoost: effect("turboBoost"),
  awdCentreLock: effect("awdCentreLock"),
  frontTorsionBar: effect("frontTorsionBar"),
  frontTrackWidth: effect("frontTrackWidth"),
  rearTrackWidth: effect("rearTrackWidth"),
  heaveSpring: effect("heaveSpring"),
  heavePacker: effect("heavePacker"),
  cornerPacker: effect("cornerPacker"),
  tcSlipAngle: effect("tcSlipAngle"),
  motorDeploy: effect("motorDeploy"),
  regen: effect("regen"),
  fuel: effect("fuel")
};
var ENGINE_MAP_LABELS = Object.defineProperties(["", "1 \xB7 Max", "2 \xB7 Race", "3 \xB7 Smooth", "4 \xB7 Lean", "5 \xB7 Save"], {
  1: { get: () => text("game.setupSheet.engineMapMax"), enumerable: true },
  2: { get: () => text("game.setupSheet.engineMapRace"), enumerable: true },
  3: { get: () => text("game.setupSheet.engineMapSmooth"), enumerable: true },
  4: { get: () => text("game.setupSheet.engineMapLean"), enumerable: true },
  5: { get: () => text("game.setupSheet.engineMapSave"), enumerable: true }
});
function wingParam(key, w, fallbackLabel, fx) {
  const format = w.unit === "deg" ? w.step < 1 ? deg1 : degInt : int;
  return chassisParam(key, {
    label: w.label ?? fallbackLabel,
    base: w.base,
    perUnit: w.perClick ?? 1,
    min: w.min,
    max: w.max,
    step: w.step,
    format,
    fx
  });
}
function casterParam(b, step = 0.2, minusMax = 3, plusMax = 4) {
  return chassisParam("casterFrontDeg", {
    label: "frontCaster",
    base: b.casterFrontDeg,
    min: Math.max(0, Number((b.casterFrontDeg - minusMax).toFixed(1))),
    max: Number((b.casterFrontDeg + plusMax).toFixed(1)),
    step,
    format: deg1,
    fx: FX.casterFront
  });
}
function lsdRampParams(b) {
  const step = b.diffPowerPct < 15 || b.diffCoastPct < 15 ? 2 : 5;
  return [
    chassisParam("diffPowerPct", {
      label: "diffPower",
      base: b.diffPowerPct,
      min: Math.max(4, b.diffPowerPct - 40),
      max: Math.min(95, b.diffPowerPct + 40),
      step,
      format: pct,
      fx: FX.diffPower
    }),
    chassisParam("diffCoastPct", {
      label: "diffCoast",
      base: b.diffCoastPct,
      min: Math.max(4, b.diffCoastPct - 40),
      max: Math.min(95, b.diffCoastPct + 40),
      step,
      format: pct,
      fx: FX.diffCoast
    })
  ];
}
function finalDriveParam(b) {
  return chassisParam("finalDrivePct", {
    label: "finalDrive",
    base: 0,
    min: -12,
    max: 12,
    step: 1,
    format: (v) => (b.finalDrive * (1 + v / 100)).toFixed(2),
    fx: FX.finalDrive
  });
}
function turboBoostParam(cfg) {
  const bar = cfg.engine.turbo?.displayMaxBoostBar ?? 0;
  if (bar <= 0) return null;
  return chassisParam("turboBoostPct", {
    label: "turboBoost",
    base: 0,
    min: -35,
    max: 0,
    step: 5,
    format: (v) => `${(bar * (1 + v / 100)).toFixed(2)} bar`,
    fx: FX.turboBoost
  });
}
var dampers = () => {
  const damper = (key, label2, fx) => chassisParam(key, { label: label2, base: 8, perUnit: 1 / 5, min: 0, max: 16, step: 1, format: int, fx });
  return [
    damper("bumpFrontPct", "frontBump", FX.bump),
    damper("bumpRearPct", "rearBump", FX.bump),
    damper("fastBumpFrontPct", "frontFastBump", FX.fastBump),
    damper("fastBumpRearPct", "rearFastBump", FX.fastBump),
    damper("reboundFrontPct", "frontRebound", FX.rebound),
    damper("reboundRearPct", "rearRebound", FX.rebound),
    damper("fastReboundFrontPct", "frontFastRebound", FX.fastRebound),
    damper("fastReboundRearPct", "rearFastRebound", FX.fastRebound)
  ];
};
function packerParam(key, label2, gapM) {
  const base = Math.round(1e3 * gapM);
  return chassisParam(key, { label: label2, base, min: 1, max: Math.max(80, base), step: 1, format: mm, fx: FX.heavePacker });
}
var pctOf = (key, label2, fx) => chassisParam(key, { label: label2, base: 0, min: -100, max: 100, step: CHASSIS_LIMITS[key].step, format: signedPct, fx });
var rateParam = (key, label2, baseNmm, fx) => chassisParam(key, { label: label2, base: 0, min: -100, max: 100, step: CHASSIS_LIMITS[key].step, format: (v) => `${Math.round(baseNmm * (1 + v / 100))} N/mm`, fx });
function electronicsParams(vehicle, assistPreset) {
  const cfg = CONFIGS[vehicle];
  const dials = cfg.hybridDials;
  const factory = factoryProAids(vehicle);
  const pro = assistPreset === "pro";
  const showTc = !pro || factory.tc;
  const showAbs = !pro || factory.abs;
  const showMap = ENGINE_MAP_CARS.has(vehicle);
  const off = (v) => v === 0 ? text("game.setupSheet.dialOff") : int(v);
  const params = [];
  if (showTc) {
    params.push(
      tunerParam("tcLevel", { label: TC_SLIP_ANGLE_CARS.has(vehicle) ? "tcSlip" : "tc1", base: factory.tc ? factory.tcLevel : 5, min: 0, max: 12, step: 1, format: off, fx: FX.tc }),
      tunerParam("tc2Level", { label: TC_SLIP_ANGLE_CARS.has(vehicle) ? "tcCut" : "tc2", base: 6, min: 1, max: 12, step: 1, format: int, fx: FX.tc2 })
    );
    if (TC_SLIP_ANGLE_CARS.has(vehicle)) {
      params.push(tunerParam("tcSlipAngleLevel", { label: "tcSlipAngle", base: 10, min: 0, max: 12, step: 1, format: off, fx: FX.tcSlipAngle }));
    }
  }
  if (showAbs) {
    params.push(tunerParam("absLevel", { label: "abs", base: factory.abs ? factory.absLevel : 5, min: 0, max: 12, step: 1, format: off, fx: FX.abs }));
  }
  if (showMap) {
    params.push(tunerParam("engineMap", { label: "engineMap", base: 2, min: 1, max: 5, step: 1, format: (v) => ENGINE_MAP_LABELS[v] ?? int(v), fx: FX.map }));
  }
  if (dials) {
    params.push(
      tunerParam("motorDeployKw", {
        label: "motorDeployment",
        base: dials.deployStepsKw[dials.defaultDeployIndex],
        min: Math.min(...dials.deployStepsKw),
        max: Math.max(...dials.deployStepsKw),
        step: 10,
        format: (v) => `${Math.round(v)} kW`,
        fx: FX.motorDeploy
      }),
      tunerParam("regenKw", {
        label: "regeneration",
        base: dials.regenStepsKw[dials.defaultRegenIndex],
        min: Math.min(...dials.regenStepsKw),
        max: Math.max(...dials.regenStepsKw),
        step: 10,
        format: (v) => `${Math.round(v)} kW`,
        fx: FX.regen
      })
    );
  }
  return params;
}
function electronicsGroup(vehicle, assistPreset) {
  const params = electronicsParams(vehicle, assistPreset);
  if (assistPreset === "pro" && params.length === 0) return [];
  return [
    {
      id: "electronics",
      get label() {
        return text("game.setupGroups.electronics");
      },
      get short() {
        return text("game.setupGroups.electronicsShort");
      },
      extras: ["assists"],
      params
    }
  ];
}
var tyrePressures = (r, d) => [
  ["fl", "psiFL", "frontLeftPressure"],
  ["fr", "psiFR", "frontRightPressure"],
  ["rl", "psiRL", "rearLeftPressure"],
  ["rr", "psiRR", "rearRightPressure"]
].map(
  ([k, key, label2]) => tyreParam(key, label2, r.pressurePsi, d.coldPressurePsi[k], (t2) => t2.coldPressurePsi[k], (t2, v) => ({ ...t2, coldPressurePsi: { ...t2.coldPressurePsi, [k]: v } }), psi, FX.coldPsi)
);
var cambers = (r, d, includeRear = true) => [
  ...r.camberFrontDeg.max > r.camberFrontDeg.min ? [tyreParam("camberFront", "frontCamber", r.camberFrontDeg, d.camberDeg.front, (t2) => t2.camberDeg.front, (t2, v) => ({ ...t2, camberDeg: { ...t2.camberDeg, front: v } }), camber, FX.camberFront, true)] : [],
  ...includeRear && r.camberRearDeg.max > r.camberRearDeg.min ? [tyreParam("camberRear", "rearCamber", r.camberRearDeg, d.camberDeg.rear, (t2) => t2.camberDeg.rear, (t2, v) => ({ ...t2, camberDeg: { ...t2.camberDeg, rear: v } }), camber, FX.camberRear, true)] : []
];
var blanketParam = (vehicle) => {
  const cfg = CONFIGS[vehicle];
  const base = vehicle === "lc26" || racesOnBlankets(cfg.tyreCompounds[cfg.compoundSlots.soft].pressureData) ? 1 : 0;
  return {
    id: "tyreBlankets",
    get label() {
      return text("game.setupSheet.tyreBlankets");
    },
    min: 0,
    max: 1,
    step: 1,
    base,
    get: (st) => st.chassis.tyreBlankets === 0 ? base : st.chassis.tyreBlankets > 0 ? 1 : 0,
    set: (st, v) => ({ ...st, chassis: { ...st.chassis, tyreBlankets: Math.round(v) === base ? 0 : Math.round(v) >= 1 ? 1 : -1 } }),
    format: (v) => v >= 1 ? text("game.setupSheet.blanketsOn") : text("game.setupSheet.blanketsOff"),
    fx: FX.blankets,
    writes: "chassis",
    toggle: true
  };
};
var fuelGroup = (vehicle) => {
  const f = FUEL_LOAD[vehicle];
  const litres = SETUP_CLASS[vehicle] !== "f1";
  const format = (v) => litres ? `${Math.round(v / FUEL_KG_PER_L)} L \xB7 ${v < 10 ? v.toFixed(1) : Math.round(v)} kg` : `${Math.round(v)} kg`;
  const step = vehicle === "ka100" ? 0.5 : 1;
  return {
    id: "fuel",
    get label() {
      return text("game.setupGroups.fuel");
    },
    get short() {
      return text("game.setupGroups.fuelShort");
    },
    params: [chassisParam("fuelDeltaKg", { label: "startingFuel", base: f.defaultKg, min: f.minKg, max: f.maxKg, step, format, fx: FX.fuel })]
  };
};
function brakeBiasParam(vehicle, b, defaultRange) {
  const cfg = CONFIGS[vehicle];
  const step = cfg.brakes.ebbStep && cfg.brakes.ebbStep < 5e-3 ? Number((cfg.brakes.ebbStep * 100).toFixed(2)) : 0.5;
  return tunerParam("brakeBiasPct", {
    label: SETUP_CLASS[vehicle] === "f1" ? "frontBrakeBias" : "brakeBias",
    base: b.brakeBiasPct ?? 60,
    min: b.brakeBiasRangePct?.[0] ?? defaultRange[0],
    max: b.brakeBiasRangePct?.[1] ?? defaultRange[1],
    step,
    format: (v) => `${v.toFixed(1)}%`,
    fx: FX.bias
  });
}
var RIDE_LOWEST_MM = {
  lc26: { front: 5, rear: 5 }
};
function f1Sheet(vehicle, b, r, d, assistPreset) {
  const cfg = CONFIGS[vehicle];
  const lowest = RIDE_LOWEST_MM[vehicle] ?? { front: 8, rear: 10 };
  const susp = cfg.suspensions;
  const hasThird = susp.front.heave.rate > 0 || susp.rear.heave.rate > 0;
  const hasBbw = cfg.brakes.brakeByWire !== false;
  const hasThreePhaseDiff = cfg.differential.threePhase === true;
  const fw = b.frontWing ?? F1_MODERN_WING;
  const rw = b.rearWing ?? F1_MODERN_WING;
  return [
    {
      id: "aero",
      get label() {
        return text("game.setupGroups.aerodynamics");
      },
      get short() {
        return text("game.setupGroups.aerodynamicsShort");
      },
      extras: ["aeroPackage"],
      params: [
        wingParam("frontWingClicks", fw, "frontWing", FX.frontWing),
        wingParam("rearWingClicks", rw, "rearWing", FX.rearWing),
        ...cfg.aero.cooling ? [chassisParam("radiatorTapeSteps", { label: "radiatorOpening", base: 3, min: 1, max: 7, step: 1, format: int, fx: FX.radiator })] : []
      ]
    },
    {
      id: "transmission",
      get label() {
        return text("game.setupGroups.transmission");
      },
      get short() {
        return text("game.setupGroups.transmissionShort");
      },
      params: [
        tunerParam("diffExit", { label: "diffOnThrottle", base: 5, min: 1, max: 12, step: 1, format: diffPct, fx: FX.diffOn }),
        ...hasThreePhaseDiff ? [tunerParam("diffMid", { label: "diffMidCorner", base: 5, min: 1, max: 12, step: 1, format: diffPct, fx: FX.diffMid })] : [],
        tunerParam("diffEntry", { label: "diffOffThrottle", base: 3, min: 1, max: 12, step: 1, format: diffPct, fx: FX.diffOff }),
        ...vehicle === "f1-2007" ? [chassisParam("diffPreloadNm", { label: "diffPreload", base: b.diffPreloadNm, min: 5, max: 120, step: 5, format: (v) => `${Math.round(v)} Nm`, fx: FX.preload })] : [],
        chassisParam("engineBrakingPct", { label: "engineBraking", base: 100, min: 50, max: 100, step: 5, format: pct, fx: FX.engineBraking })
      ]
    },
    {
      id: "geometry",
      get label() {
        return text("game.setupGroups.suspensionGeometry");
      },
      get short() {
        return text("game.setupGroups.suspensionGeometryShort");
      },
      params: [
        ...cambers(r, d),
        chassisParam("toeFrontDeg", { label: "frontToe", base: b.toeFrontDeg, min: -0.5, max: 0.3, step: 0.01, format: toe, fx: FX.toeFront }),
        chassisParam("toeRearDeg", { label: "rearToe", base: b.toeRearDeg, min: -0.1, max: 0.5, step: 0.01, format: toe, fx: FX.toeRear }),
        casterParam(b, 0.2, 2, 3)
      ]
    },
    {
      id: "suspension",
      get label() {
        return text("game.setupGroups.suspension");
      },
      get short() {
        return text("game.setupGroups.suspensionShort");
      },
      params: [
        chassisParam("springFrontPct", { label: "frontSuspension", base: 21, perUnit: 1 / 1.5, min: 1, max: 41, step: 1, format: int, fx: FX.springFront }),
        chassisParam("springRearPct", { label: "rearSuspension", base: 21, perUnit: 1 / 1.5, min: 1, max: 41, step: 1, format: int, fx: FX.springRear }),
        chassisParam("arbFrontPct", { label: "frontAntiRollBar", base: 11, perUnit: 1 / 5, min: 1, max: 21, step: 1, format: int, fx: FX.arbFront }),
        chassisParam("arbRearPct", { label: "rearAntiRollBar", base: 11, perUnit: 1 / 5, min: 1, max: 21, step: 1, format: int, fx: FX.arbRear }),
        chassisParam("rideHeightFrontMm", { label: "frontRideHeight", base: Math.round(b.rideFrontMm), min: Math.round(b.rideFrontMm) - lowest.front, max: Math.round(b.rideFrontMm) + 10, step: 1, format: mm, fx: FX.rideFront }),
        chassisParam("rideHeightRearMm", { label: "rearRideHeight", base: Math.round(b.rideRearMm), min: Math.round(b.rideRearMm) - lowest.rear, max: Math.round(b.rideRearMm) + 15, step: 1, format: mm, fx: FX.rideRear }),
        ...hasThird ? [
          pctOf("heaveSpringFrontPct", "frontThirdSpring", FX.heaveSpring),
          pctOf("heaveSpringRearPct", "rearThirdSpring", FX.heaveSpring),
          packerParam("heavePackerFrontMm", "frontThirdPacker", susp.front.heave.packerGap),
          packerParam("heavePackerRearMm", "rearThirdPacker", susp.rear.heave.packerGap)
        ] : []
      ]
    },
    {
      id: "dampers",
      get label() {
        return text("game.setupGroups.dampers");
      },
      get short() {
        return text("game.setupGroups.dampersShort");
      },
      params: dampers()
    },
    {
      id: "brakes",
      get label() {
        return text("game.setupGroups.brakes");
      },
      get short() {
        return text("game.setupGroups.brakesShort");
      },
      params: [
        chassisParam("brakePowerPct", { label: "brakePressure", base: 100, min: 80, max: 100, step: 1, format: pct, fx: FX.brakePressure }),
        brakeBiasParam(vehicle, b, [50, 70]),
        // Electronic brake migration only on BBW modern F1 cars (never mechanical-balance F1 2007)
        ...hasBbw ? [tunerParam("brakeMigrationPct", { label: "brakeMigration", base: Number(((cfg.brakes.migration?.amount ?? 0.025) * 100).toFixed(1)), min: 0, max: 6, step: 0.5, format: (v) => `${v.toFixed(1)}%`, fx: FX.migration })] : [],
        chassisParam("brakeDuctFront", { label: "frontBrakeDucts", base: 3, min: 0, max: 6, step: 1, format: int, fx: FX.ductFront }),
        chassisParam("brakeDuctRear", { label: "rearBrakeDucts", base: 3, min: 0, max: 6, step: 1, format: int, fx: FX.ductRear })
      ]
    },
    {
      id: "tyres",
      get label() {
        return text("game.setupGroups.tyres");
      },
      get short() {
        return text("game.setupGroups.tyresShort");
      },
      extras: ["compound", "liveTyres"],
      params: [blanketParam(vehicle), ...tyrePressures(r, d)]
    },
    ...electronicsGroup(vehicle, assistPreset),
    fuelGroup(vehicle)
  ];
}
function cornerPackerParam(key, label2, baseMm, bumpStopRangeMm) {
  const maxSafe = Math.max(baseMm, Math.min(60, Math.round(bumpStopRangeMm) - 4));
  return chassisParam(key, {
    label: label2,
    base: baseMm,
    min: 0,
    max: maxSafe,
    step: 1,
    format: mm,
    fx: FX.cornerPacker
  });
}
function gt3Sheet(vehicle, b, r, d, assistPreset) {
  const cfg = CONFIGS[vehicle];
  const susp = cfg.suspensions;
  const hasThird = susp.front.heave.rate > 0 || susp.rear.heave.rate > 0;
  const rearBrakesOnly = cfg.brakes.front_bias < 0.05;
  const hasCornerPackers = CORNER_PACKER_CARS.has(vehicle);
  const preloadOnlyDiff = HOMOLOGATED_PRELOAD_ONLY_DIFF.has(vehicle);
  const frontPackerBase = Math.round(1e3 * (susp.front.bumpStop.packerGap ?? 0));
  const rearPackerBase = Math.round(1e3 * (susp.rear.bumpStop.packerGap ?? 0));
  return [
    {
      id: "tyres",
      get label() {
        return text("game.setupGroups.tyres");
      },
      get short() {
        return text("game.setupGroups.tyresShort");
      },
      extras: ["compound", "liveTyres"],
      params: [
        blanketParam(vehicle),
        ...tyrePressures(r, d),
        chassisParam("toeFrontDeg", { label: "frontToe", base: b.toeFrontDeg, min: -0.4, max: 0.4, step: 0.01, format: toe, fx: FX.toeFront }),
        chassisParam("toeRearDeg", { label: "rearToe", base: b.toeRearDeg, min: -0.4, max: 0.4, step: 0.01, format: toe, fx: FX.toeRear }),
        ...cambers(r, d),
        casterParam(b, 0.2, 3, 4)
      ]
    },
    ...electronicsGroup(vehicle, assistPreset),
    {
      id: "mechanical",
      get label() {
        return text("game.setupGroups.mechanicalGrip");
      },
      get short() {
        return text("game.setupGroups.mechanicalGripShort");
      },
      params: [
        arbParam("arbFrontPct", "frontAntiRollBar", susp.front.allowNoArb === true, FX.arbFront),
        arbParam("arbRearPct", "rearAntiRollBar", susp.rear.allowNoArb === true, FX.arbRear),
        chassisParam("brakePowerPct", { label: "brakePower", base: 100, min: 80, max: 100, step: 1, format: pct, fx: FX.brakePressure }),
        ...rearBrakesOnly ? [] : [brakeBiasParam(vehicle, b, [56, 78])],
        ...cfg.brakes.brakeByWire !== false && cfg.brakes.migration ? [tunerParam("brakeMigrationPct", { label: "brakeMigration", base: Number((cfg.brakes.migration.amount * 100).toFixed(1)), min: 0, max: 3, step: 0.1, format: (v) => `${v.toFixed(1)}%`, fx: FX.migration })] : [],
        chassisParam("steerRatioDelta", { label: "steeringRatio", base: b.steerRatio, min: Math.min(10, b.steerRatio), max: Math.max(16, b.steerRatio), step: 0.2, format: (v) => v.toFixed(1), fx: FX.steerRatio }),
        rateParam("springFrontPct", "frontWheelRate", b.wheelRateFrontNmm, FX.wheelRateFront),
        rateParam("springRearPct", "rearWheelRate", b.wheelRateRearNmm, FX.wheelRateRear),
        rateParam("bumpStopRateFrontPct", "frontBumpStopRate", b.bumpStopRateFrontNmm, FX.bumpStopRate),
        rateParam("bumpStopRateRearPct", "rearBumpStopRate", b.bumpStopRateRearNmm, FX.bumpStopRate),
        chassisParam("bumpStopRangeFrontMm", { label: "frontBumpStopRange", base: Math.round(b.bumpStopRangeFrontMm), min: 5, max: Math.max(70, Math.round(b.bumpStopRangeFrontMm) + 10), step: 1, format: mm, fx: FX.bumpStopRange }),
        chassisParam("bumpStopRangeRearMm", { label: "rearBumpStopRange", base: Math.round(b.bumpStopRangeRearMm), min: 5, max: Math.max(70, Math.round(b.bumpStopRangeRearMm) + 10), step: 1, format: mm, fx: FX.bumpStopRange }),
        chassisParam("diffPreloadNm", { label: "diffPreload", base: b.diffPreloadNm, min: Math.min(20, b.diffPreloadNm), max: 300, step: 10, format: (v) => `${Math.round(v)} Nm`, fx: FX.preload }),
        // Prototypes tune LSD power/coast ramps; FIA GT3 homologates ramp angles and only adjusts preload
        ...preloadOnlyDiff ? [] : lsdRampParams(b),
        ...hasCornerPackers ? [
          cornerPackerParam("cornerPackerFrontMm", "frontCornerPackers", frontPackerBase, b.bumpStopRangeFrontMm),
          cornerPackerParam("cornerPackerRearMm", "rearCornerPackers", rearPackerBase, b.bumpStopRangeRearMm)
        ] : [],
        ...cfg.gearSets && cfg.gearSets.length > 1 ? [
          chassisParam("gearRatioSet", {
            label: "gearSet",
            base: 0,
            min: 0,
            max: cfg.gearSets.length - 1,
            step: 1,
            format: (v) => cfg.gearSets?.[Math.round(v)]?.label ?? int(v),
            fx: FX.gearSet
          })
        ] : !preloadOnlyDiff ? [finalDriveParam(b)] : []
      ]
    },
    ...hasThird ? [
      {
        id: "third",
        get label() {
          return text("game.setupGroups.thirdElements");
        },
        get short() {
          return text("game.setupGroups.thirdElementsShort");
        },
        params: [
          pctOf("heaveSpringFrontPct", "frontThirdSpring", FX.heaveSpring),
          pctOf("heaveSpringRearPct", "rearThirdSpring", FX.heaveSpring),
          packerParam("heavePackerFrontMm", "frontThirdPacker", susp.front.heave.packerGap),
          packerParam("heavePackerRearMm", "rearThirdPacker", susp.rear.heave.packerGap),
          pctOf("heaveBumpFrontPct", "frontThirdBump", FX.bump),
          pctOf("heaveBumpRearPct", "rearThirdBump", FX.bump),
          pctOf("heaveFastBumpFrontPct", "frontThirdFastBump", FX.fastBump),
          pctOf("heaveFastBumpRearPct", "rearThirdFastBump", FX.fastBump),
          pctOf("heaveReboundFrontPct", "frontThirdRebound", FX.rebound),
          pctOf("heaveReboundRearPct", "rearThirdRebound", FX.rebound),
          pctOf("heaveFastReboundFrontPct", "frontThirdFastRebound", FX.fastRebound),
          pctOf("heaveFastReboundRearPct", "rearThirdFastRebound", FX.fastRebound)
        ]
      }
    ] : [],
    {
      id: "dampers",
      get label() {
        return text("game.setupGroups.dampers");
      },
      get short() {
        return text("game.setupGroups.dampersShort");
      },
      params: dampers()
    },
    {
      id: "aero",
      get label() {
        return text("game.setupGroups.aero");
      },
      get short() {
        return text("game.setupGroups.aeroShort");
      },
      extras: ["aeroPackage"],
      params: [
        chassisParam("rideHeightFrontMm", { label: "frontRideHeight", base: Math.round(b.rideFrontMm), min: Math.round(b.rideFrontMm) - 15, max: Math.round(b.rideFrontMm) + 15, step: 1, format: mm, fx: FX.rideFront }),
        chassisParam("rideHeightRearMm", { label: "rearRideHeight", base: Math.round(b.rideRearMm), min: Math.round(b.rideRearMm) - 15, max: Math.round(b.rideRearMm) + 15, step: 1, format: mm, fx: FX.rideRear }),
        ...b.frontWing && WING_CLICK_DEG[vehicle].front > 0 ? [wingParam("frontWingClicks", b.frontWing, "frontWing", FX.frontWing)] : [],
        ...b.rearWing && WING_CLICK_DEG[vehicle].rear > 0 ? [wingParam("rearWingClicks", b.rearWing, "rearWing", FX.rearWing)] : [],
        chassisParam("brakeDuctFront", { label: "frontBrakeDucts", base: 3, min: 0, max: 6, step: 1, format: int, fx: FX.ductFront }),
        chassisParam("brakeDuctRear", { label: "rearBrakeDucts", base: 3, min: 0, max: 6, step: 1, format: int, fx: FX.ductRear }),
        ...cfg.aero.cooling ? [chassisParam("radiatorTapeSteps", { label: "radiatorOpening", base: 3, min: 1, max: 7, step: 1, format: int, fx: FX.radiator })] : []
      ]
    },
    fuelGroup(vehicle)
  ];
}
function classicSheet(vehicle, b, r, d, assistPreset) {
  const cfg = CONFIGS[vehicle];
  const susp = cfg.suspensions;
  const boost = TURBO_BOOST_CARS.has(vehicle) ? turboBoostParam(cfg) : null;
  return [
    {
      id: "tyres",
      get label() {
        return text("game.setupGroups.tyres");
      },
      get short() {
        return text("game.setupGroups.tyresShort");
      },
      extras: ["compound", "liveTyres"],
      params: [
        blanketParam(vehicle),
        ...tyrePressures(r, d),
        ...cambers(r, d),
        chassisParam("toeFrontDeg", { label: "frontToe", base: b.toeFrontDeg, min: -0.4, max: 0.4, step: 0.01, format: toe, fx: FX.toeFront }),
        chassisParam("toeRearDeg", { label: "rearToe", base: b.toeRearDeg, min: -0.4, max: 0.4, step: 0.01, format: toe, fx: FX.toeRear }),
        casterParam(b, 0.2, 3, 4)
      ]
    },
    {
      id: "chassis",
      get label() {
        return text("game.setupGroups.chassis");
      },
      get short() {
        return text("game.setupGroups.chassisShort");
      },
      params: [
        rateParam("springFrontPct", "frontWheelRate", b.wheelRateFrontNmm, FX.wheelRateFront),
        rateParam("springRearPct", "rearWheelRate", b.wheelRateRearNmm, FX.wheelRateRear),
        arbParam("arbFrontPct", "frontAntiRollBar", susp.front.allowNoArb === true, FX.arbFront),
        arbParam("arbRearPct", "rearAntiRollBar", susp.rear.allowNoArb === true, FX.arbRear),
        chassisParam("rideHeightFrontMm", { label: "frontRideHeight", base: Math.round(b.rideFrontMm), min: Math.round(b.rideFrontMm) - 15, max: Math.round(b.rideFrontMm) + 15, step: 1, format: mm, fx: FX.rideFront }),
        chassisParam("rideHeightRearMm", { label: "rearRideHeight", base: Math.round(b.rideRearMm), min: Math.round(b.rideRearMm) - 15, max: Math.round(b.rideRearMm) + 15, step: 1, format: mm, fx: FX.rideRear }),
        rateParam("bumpStopRateFrontPct", "frontBumpStopRate", b.bumpStopRateFrontNmm, FX.bumpStopRate),
        rateParam("bumpStopRateRearPct", "rearBumpStopRate", b.bumpStopRateRearNmm, FX.bumpStopRate),
        chassisParam("bumpStopRangeFrontMm", { label: "frontBumpStopRange", base: Math.round(b.bumpStopRangeFrontMm), min: 5, max: Math.max(70, Math.round(b.bumpStopRangeFrontMm) + 10), step: 1, format: mm, fx: FX.bumpStopRange }),
        chassisParam("bumpStopRangeRearMm", { label: "rearBumpStopRange", base: Math.round(b.bumpStopRangeRearMm), min: 5, max: Math.max(70, Math.round(b.bumpStopRangeRearMm) + 10), step: 1, format: mm, fx: FX.bumpStopRange })
      ]
    },
    {
      id: "dampers",
      get label() {
        return text("game.setupGroups.dampers");
      },
      get short() {
        return text("game.setupGroups.dampersShort");
      },
      params: dampers()
    },
    {
      id: "drivetrain",
      get label() {
        return text("game.setupGroups.drivetrain");
      },
      get short() {
        return text("game.setupGroups.drivetrainShort");
      },
      params: [
        ...lsdRampParams(b),
        chassisParam("diffPreloadNm", { label: "diffPreload", base: b.diffPreloadNm, min: Math.min(5, b.diffPreloadNm), max: 250, step: 5, format: (v) => `${Math.round(v)} Nm`, fx: FX.preload }),
        ...cfg.awd ? [pctOf("awdCentreLockPct", "awdCentreLock", FX.awdCentreLock)] : [],
        ...boost ? [boost] : [],
        finalDriveParam(b),
        ...b.engineBrakingPct !== void 0 ? [chassisParam("engineBrakingPct", { label: "engineBraking", base: b.engineBrakingPct, perUnit: b.engineBrakingPct / 100, min: 25, max: 100, step: 5, format: pct, fx: FX.engineBraking })] : []
      ]
    },
    {
      id: "brakesAero",
      get label() {
        return text("game.setupGroups.brakesAero");
      },
      get short() {
        return text("game.setupGroups.brakesAeroShort");
      },
      extras: ["aeroPackage"],
      params: [
        chassisParam("brakePowerPct", { label: "brakePower", base: 100, min: 80, max: 100, step: 1, format: pct, fx: FX.brakePressure }),
        brakeBiasParam(vehicle, b, [48, 80]),
        chassisParam("brakeDuctFront", { label: "frontBrakeDucts", base: 3, min: 0, max: 6, step: 1, format: int, fx: FX.ductFront }),
        chassisParam("brakeDuctRear", { label: "rearBrakeDucts", base: 3, min: 0, max: 6, step: 1, format: int, fx: FX.ductRear }),
        ...b.frontWing && WING_CLICK_DEG[vehicle].front > 0 ? [wingParam("frontWingClicks", b.frontWing, "frontWing", FX.frontWing)] : [],
        ...b.rearWing && WING_CLICK_DEG[vehicle].rear > 0 ? [wingParam("rearWingClicks", b.rearWing, "rearWing", FX.rearWing)] : []
      ]
    },
    ...electronicsGroup(vehicle, assistPreset),
    fuelGroup(vehicle)
  ];
}
function roadSheet(vehicle, b, r, d, assistPreset) {
  return [
    {
      id: "tyres",
      get label() {
        return text("game.setupGroups.tyres");
      },
      get short() {
        return text("game.setupGroups.tyresShort");
      },
      extras: ["compound", "liveTyres"],
      params: [
        blanketParam(vehicle),
        ...tyrePressures(r, d),
        ...cambers(r, d),
        chassisParam("toeFrontDeg", { label: "frontToe", base: b.toeFrontDeg, min: -0.3, max: 0.3, step: 0.01, format: toe, fx: FX.toeFront }),
        chassisParam("toeRearDeg", { label: "rearToe", base: b.toeRearDeg, min: -0.2, max: 0.4, step: 0.01, format: toe, fx: FX.toeRear })
      ]
    },
    ...electronicsGroup(vehicle, assistPreset),
    fuelGroup(vehicle)
  ];
}
function kartSheet(vehicle, b, r, d, assistPreset) {
  const baseTeeth = Math.round(b.finalDrive * 10);
  return [
    {
      id: "tyres",
      get label() {
        return text("game.setupGroups.tyres");
      },
      get short() {
        return text("game.setupGroups.tyresShort");
      },
      extras: ["compound", "liveTyres"],
      params: [
        blanketParam(vehicle),
        ...tyrePressures(r, d),
        // Front eccentric kingpin pills only (solid live rear axle has fixed 0° camber and 0° toe)
        ...cambers(r, d, false),
        chassisParam("toeFrontDeg", { label: "frontToe", base: b.toeFrontDeg, min: -0.5, max: 0.5, step: 0.05, format: toe, fx: FX.toeFront }),
        casterParam(b, 0.5, 4, 4)
      ]
    },
    {
      id: "chassis",
      get label() {
        return text("game.setupGroups.chassis");
      },
      get short() {
        return text("game.setupGroups.chassisShort");
      },
      params: [
        pctOf("chassisTorsionPct", "frontTorsionBar", FX.frontTorsionBar),
        chassisParam("trackWidthFrontMm", { label: "frontTrackWidth", base: b.trackWidthFrontMm, min: b.trackWidthFrontMm - 20, max: b.trackWidthFrontMm + 20, step: 2, format: mm, fx: FX.frontTrackWidth }),
        chassisParam("trackWidthRearMm", { label: "rearTrackWidth", base: b.trackWidthRearMm, min: b.trackWidthRearMm - 30, max: b.trackWidthRearMm + 30, step: 5, format: mm, fx: FX.rearTrackWidth }),
        chassisParam("rideHeightFrontMm", { label: "frontRideHeight", base: Math.round(b.rideFrontMm), min: Math.round(b.rideFrontMm) - 6, max: Math.round(b.rideFrontMm) + 6, step: 2, format: mm, fx: FX.rideFront }),
        chassisParam("rideHeightRearMm", { label: "rearRideHeight", base: Math.round(b.rideRearMm), min: Math.round(b.rideRearMm) - 6, max: Math.round(b.rideRearMm) + 6, step: 2, format: mm, fx: FX.rideRear }),
        chassisParam("brakePowerPct", { label: "brakePressure", base: 100, min: 80, max: 100, step: 1, format: pct, fx: FX.brakePressure })
      ]
    },
    {
      id: "drivetrain",
      get label() {
        return text("game.setupGroups.drivetrain");
      },
      get short() {
        return text("game.setupGroups.drivetrainShort");
      },
      params: [
        // 1 tooth on an 84T sprocket ≈ 1.2 % of final drive (exact 0.2 % step multiple on CHASSIS_LIMITS.finalDrivePct)
        chassisParam("finalDrivePct", {
          label: "rearSprocket",
          base: baseTeeth,
          perUnit: 1 / 1.2,
          min: baseTeeth - 10,
          max: baseTeeth + 10,
          step: 1,
          format: (t2) => `${Math.round(t2)}T (${(Math.round(t2) / 10).toFixed(1)}:1)`,
          fx: FX.rearSprocket
        })
      ]
    },
    ...electronicsGroup(vehicle, assistPreset),
    fuelGroup(vehicle)
  ];
}
function setupSheet(vehicle, tyreRanges, tyreDefaults, assistPreset) {
  const b = BASELINES[vehicle];
  switch (SETUP_CLASS[vehicle]) {
    case "f1":
      return f1Sheet(vehicle, b, tyreRanges, tyreDefaults, assistPreset);
    case "gt3":
      return gt3Sheet(vehicle, b, tyreRanges, tyreDefaults, assistPreset);
    case "classic":
      return classicSheet(vehicle, b, tyreRanges, tyreDefaults, assistPreset);
    case "road":
      return roadSheet(vehicle, b, tyreRanges, tyreDefaults, assistPreset);
    case "kart":
      return kartSheet(vehicle, b, tyreRanges, tyreDefaults, assistPreset);
  }
}
var DUMMY_TYRE_RANGES = {
  pressurePsi: { min: 15, max: 35, step: 0.5 },
  camberFrontDeg: { min: -5, max: 0, step: 0.1 },
  camberRearDeg: { min: -5, max: 0, step: 0.1 }
};
var DUMMY_TYRE_SETUP = {
  coldPressurePsi: { fl: 25, fr: 25, rl: 25, rr: 25 },
  camberDeg: { front: -2, rear: -1.5 }
};
function clampSetupToSheet(vehicle, state, tyreRanges, tyreDefaults) {
  const sheet = setupSheet(vehicle, tyreRanges, tyreDefaults);
  const input = {
    chassis: { ...DEFAULT_CHASSIS_SETUP, ...state.chassis },
    tyre: state.tyre,
    tuner: state.tuner ?? {}
  };
  let out = {
    chassis: { ...DEFAULT_CHASSIS_SETUP },
    tyre: {
      coldPressurePsi: { ...state.tyre.coldPressurePsi },
      camberDeg: { ...state.tyre.camberDeg }
    },
    tuner: {}
  };
  for (const group of sheet) {
    for (const param2 of group.params) {
      if (param2.writes === "tuner") {
        const key = param2.id;
        const rawVal = input.tuner[key];
        if (rawVal === void 0) continue;
        const safe2 = Number.isFinite(rawVal) ? Math.min(param2.max, Math.max(param2.min, rawVal)) : param2.base;
        out = param2.set(out, Number(safe2.toFixed(3)));
        continue;
      }
      const v = param2.get(input);
      const clamped = Number.isFinite(v) ? Math.min(param2.max, Math.max(param2.min, v)) : param2.base;
      const safe = param2.writes === "chassis" && param2.step > 0 ? Math.min(param2.max, Math.max(param2.min, Number((param2.min + Math.round((clamped - param2.min) / param2.step) * param2.step).toFixed(4)))) : clamped;
      out = param2.set(out, safe);
    }
  }
  for (const diffKey of ["diffEntry", "diffMid", "diffExit"]) {
    if (SETUP_CLASS[vehicle] !== "f1") {
      if (out.tuner[diffKey] !== void 0) {
        out.tuner = { ...out.tuner };
        delete out.tuner[diffKey];
      }
    } else if (out.tuner[diffKey] === void 0 && input.tuner[diffKey] !== void 0 && Number.isFinite(input.tuner[diffKey])) {
      out.tuner = { ...out.tuner, [diffKey]: Math.min(12, Math.max(1, Math.round(input.tuner[diffKey]))) };
    }
  }
  return out;
}
function clampChassisToCarSheet(vehicle, chassis) {
  return clampSetupToSheet(
    vehicle,
    { chassis: { ...DEFAULT_CHASSIS_SETUP, ...chassis }, tyre: DUMMY_TYRE_SETUP, tuner: {} },
    DUMMY_TYRE_RANGES,
    DUMMY_TYRE_SETUP
  ).chassis;
}
function clampTunerToCarSheet(vehicle, tuner) {
  return clampSetupToSheet(
    vehicle,
    { chassis: DEFAULT_CHASSIS_SETUP, tyre: DUMMY_TYRE_SETUP, tuner },
    DUMMY_TYRE_RANGES,
    DUMMY_TYRE_SETUP
  ).tuner;
}

// src/lib/sim/setup-share.ts
var MAX_SHARED_SETUP_BYTES = 4096;
var MAX_SETUP_NAME_LEN = 40;
var VALID_COMPOUNDS = TIRE_COMPOUNDS;
var VALID_AERO = ["low_downforce", "balanced", "high_downforce"];
var TUNER_BOUNDS = {
  tcLevel: { min: 0, max: 12, step: 1 },
  tc2Level: { min: 1, max: 12, step: 1 },
  tcSlipAngleLevel: { min: 0, max: 12, step: 1 },
  absLevel: { min: 0, max: 12, step: 1 },
  brakeBiasPct: { min: 45, max: 88, step: 0.1 },
  brakeMigrationPct: { min: 0, max: 6, step: 0.1 },
  diffEntry: { min: 1, max: 12, step: 1 },
  diffMid: { min: 1, max: 12, step: 1 },
  diffExit: { min: 1, max: 12, step: 1 },
  engineMap: { min: 1, max: 5, step: 1 },
  motorDeployKw: { min: 0, max: 500, step: 5 },
  regenKw: { min: 0, max: 500, step: 5 }
};
var isRecord = (v) => typeof v === "object" && v !== null && !Array.isArray(v);
var isFiniteNum = (v) => typeof v === "number" && Number.isFinite(v);
var clampStep = (n, min, max, step) => Number(Math.max(min, Math.min(max, Math.round(n / step) * step)).toFixed(3));
function parseSharedSetup(raw2) {
  if (!isRecord(raw2)) return null;
  if (raw2.v !== void 0 && raw2.v !== 1) return null;
  const folded = foldVehicleModelId(raw2.vehicle);
  if (!isVehicleModelId(folded)) return null;
  const out = { v: 1, vehicle: folded };
  if (typeof raw2.name === "string") {
    const clean = raw2.name.replace(/[\u202A-\u202E\u2066-\u2069\u200E\u200F\r\n\t]+/g, " ").trim().slice(0, MAX_SETUP_NAME_LEN);
    if (clean) out.name = clean;
  }
  if (raw2.chassis !== void 0) {
    if (!isRecord(raw2.chassis)) return null;
    const rawChassis = {};
    for (const k of Object.keys(CHASSIS_LIMITS)) {
      const rawVal = raw2.chassis[k];
      if (rawVal === void 0) continue;
      if (!isFiniteNum(rawVal)) return null;
      rawChassis[k] = (k === "arbFrontPct" || k === "arbRearPct") && rawVal <= ARB_DETACHED_PCT ? ARB_DETACHED_PCT : rawVal;
    }
    const clamped = clampChassisToCarSheet(folded, rawChassis);
    const diff = {};
    for (const k of Object.keys(CHASSIS_LIMITS)) {
      if (clamped[k] !== DEFAULT_CHASSIS_SETUP[k]) diff[k] = clamped[k];
    }
    if (Object.keys(diff).length > 0) out.chassis = diff;
  }
  if (raw2.tyre !== void 0) {
    if (!isRecord(raw2.tyre)) return null;
    const p = wheelPressuresOf(raw2.tyre.coldPressurePsi);
    const c = isRecord(raw2.tyre.camberDeg) ? raw2.tyre.camberDeg : null;
    if (!p || !c || !isFiniteNum(c.front) || !isFiniteNum(c.rear)) return null;
    out.tyre = {
      coldPressurePsi: {
        fl: clampStep(p.fl, 10, 50, 0.1),
        fr: clampStep(p.fr, 10, 50, 0.1),
        rl: clampStep(p.rl, 10, 50, 0.1),
        rr: clampStep(p.rr, 10, 50, 0.1)
      },
      camberDeg: {
        front: clampStep(c.front, -8, 2, 0.1),
        rear: clampStep(c.rear, -8, 2, 0.1)
      }
    };
  }
  if (raw2.compound !== void 0) {
    if (typeof raw2.compound !== "string" || !VALID_COMPOUNDS.includes(raw2.compound)) return null;
    out.compound = raw2.compound;
  }
  if (raw2.aero !== void 0) {
    if (typeof raw2.aero !== "string" || !VALID_AERO.includes(raw2.aero)) return null;
    out.aero = raw2.aero;
  }
  if (raw2.tuner !== void 0) {
    if (!isRecord(raw2.tuner)) return null;
    const rawTuner = {};
    for (const k of Object.keys(TUNER_BOUNDS)) {
      const val = raw2.tuner[k];
      if (val === void 0) continue;
      if (!isFiniteNum(val)) return null;
      const b = TUNER_BOUNDS[k];
      rawTuner[k] = clampStep(val, b.min, b.max, b.step);
    }
    if (rawTuner.tcLevel !== void 0) rawTuner.tcLevel = tcLevelOnScale(folded, rawTuner.tcLevel, raw2.tcScale);
    if (rawTuner.absLevel !== void 0) rawTuner.absLevel = absLevelOnScale(folded, rawTuner.absLevel, raw2.absScale);
    const clampedTuner = clampTunerToCarSheet(folded, rawTuner);
    if (Object.keys(clampedTuner).length > 0) out.tuner = clampedTuner;
    if (clampedTuner.tcLevel !== void 0) out.tcScale = TC_SCALE;
    if (clampedTuner.absLevel !== void 0) out.absScale = ABS_SCALE;
  }
  const json = JSON.stringify(out);
  if (json.length > MAX_SHARED_SETUP_BYTES) return null;
  return out;
}

// src/lib/sim/lap-recorder.ts
var MIN_LAP_MS = 2e4;
var MAX_LAP_MS = 9e5;
var MAX_NUMBERS = 2e4 * LAP_SAMPLE_STRIDE;
var DRIVER_CODE_RE = /^[A-Z]{3}$/;
var MAX_IMPLIED_KMH = 420;
function cleanDriverName(raw2) {
  return raw2.replace(/[\x00-\x1f\x7f<>]/g, "").trim().slice(0, 16);
}
function outLapPrefixRows(data) {
  const S = LAP_SAMPLE_STRIDE;
  const n = data.length / S;
  for (let i = 1; i <= n / 2; i++) {
    const o = i * S;
    const dt = data[o] - data[o - S];
    if (dt < 0.02) continue;
    const dist = Math.hypot(data[o + 2] - data[o - S + 2], data[o + 3] - data[o - S + 3], data[o + 4] - data[o - S + 4]);
    if (dist / dt * 3.6 > MAX_IMPLIED_KMH && data[o - S + 1] - data[o + 1] > 1e3) return i;
  }
  return 0;
}
function validateLapRecording(raw2) {
  if (typeof raw2 !== "object" || raw2 === null || Array.isArray(raw2)) return null;
  const r = raw2;
  const finite = (v) => typeof v === "number" && Number.isFinite(v);
  if (r.version !== 1) return null;
  const { trackId: trackId2, driverName, driverCode, lapTimeMs, recordedAt, sampleHz } = r;
  const vehicle = foldVehicleModelId(r.vehicle);
  if (typeof trackId2 !== "string" || trackId2.length > 64) return null;
  if (!isVehicleModelId(vehicle)) return null;
  if (typeof driverName !== "string") return null;
  if (typeof driverCode !== "string") return null;
  const code = driverCode.toUpperCase();
  if (!DRIVER_CODE_RE.test(code)) return null;
  if (!finite(lapTimeMs) || lapTimeMs < MIN_LAP_MS || lapTimeMs > MAX_LAP_MS) return null;
  if (!finite(recordedAt)) return null;
  if (!finite(sampleHz) || sampleHz < 1 || sampleHz > 120) return null;
  const sectorsRaw = Array.isArray(r.sectorTimesMs) ? r.sectorTimesMs : [];
  if (sectorsRaw.length !== 3) return null;
  const sectors = [];
  for (const v of sectorsRaw) {
    if (!finite(v) || v <= 0) return null;
    sectors.push(v);
  }
  const src = Array.isArray(r.data) ? r.data : [];
  if (src.length === 0 || src.length > MAX_NUMBERS) return null;
  if (src.length % LAP_SAMPLE_STRIDE !== 0 || src.length / LAP_SAMPLE_STRIDE < 2) return null;
  const data = [];
  for (const v of src) {
    if (!finite(v)) return null;
    data.push(v);
  }
  for (let i = 1; i < data.length / LAP_SAMPLE_STRIDE; i++) {
    if (data[i * LAP_SAMPLE_STRIDE] < data[(i - 1) * LAP_SAMPLE_STRIDE]) return null;
  }
  data.splice(0, outLapPrefixRows(data) * LAP_SAMPLE_STRIDE);
  const samples = data.length / LAP_SAMPLE_STRIDE;
  if (samples < 2) return null;
  if (Math.abs(data[(samples - 1) * LAP_SAMPLE_STRIDE] - lapTimeMs / 1e3) > 1.5) return null;
  const conditions = r.conditions === void 0 ? null : parseLapConditions(r.conditions);
  if (r.conditions !== void 0 && !conditions) return null;
  const [sector1, sector2, sector3] = sectors;
  const out = {
    version: 1,
    trackId: trackId2,
    vehicle,
    driverName: cleanDriverName(driverName),
    driverCode: code,
    lapTimeMs,
    sectorTimesMs: [sector1, sector2, sector3],
    recordedAt,
    sampleHz,
    data
  };
  if (conditions) out.conditions = conditions;
  if (r.mod === true) out.mod = true;
  if (isLapModCarId(r.modCar)) {
    out.mod = true;
    out.modCar = r.modCar;
  }
  if (r.wallHit === true) out.wallHit = true;
  if (typeof r.trackGeometry === "string" && /^[0-9a-f]{8}$/.test(r.trackGeometry)) out.trackGeometry = r.trackGeometry;
  if (finite(r.trackLengthM) && r.trackLengthM > 100 && r.trackLengthM < 1e5) out.trackLengthM = r.trackLengthM;
  if (r.setup !== void 0) {
    const setup2 = parseSharedSetup(r.setup);
    if (setup2 && setup2.vehicle === out.vehicle) out.setup = setup2;
  }
  return out;
}

// src/lib/sim/ghost-align.ts
var FIT_POINTS = 96;
var OFF_ROAD_SHARE = 0.25;
var OFF_ROAD_M = 15;
function trackGeometryKey(track2) {
  const L = track2.totalLengthM;
  const parts = [L.toFixed(1), String(track2.samples.length)];
  for (let k = 0; k < 8; k++) {
    const p = track2.getSampleAtDistance(k * L / 8).position;
    parts.push(p.x.toFixed(1), p.z.toFixed(1));
  }
  let h = 2166136261;
  for (const ch of parts.join("|")) {
    h ^= ch.charCodeAt(0);
    h = Math.imul(h, 16777619) >>> 0;
  }
  return h.toString(16).padStart(8, "0");
}
function fitGroundTransform(A, B) {
  const n = Math.min(A.length, B.length);
  let ax = 0;
  let az = 0;
  let bx = 0;
  let bz = 0;
  for (let i = 0; i < n; i++) {
    ax += A[i].x;
    az += A[i].z;
    bx += B[i].x;
    bz += B[i].z;
  }
  ax /= n;
  az /= n;
  bx /= n;
  bz /= n;
  let sc = 0;
  let ss = 0;
  let na = 0;
  let nb = 0;
  for (let i = 0; i < n; i++) {
    const x1 = A[i].x - ax;
    const z1 = A[i].z - az;
    const x2 = B[i].x - bx;
    const z2 = B[i].z - bz;
    sc += x1 * x2 + z1 * z2;
    ss += x1 * z2 - z1 * x2;
    na += x1 * x1 + z1 * z1;
    nb += x2 * x2 + z2 * z2;
  }
  return { theta: Math.atan2(ss, sc), scale: na > 0 ? Math.sqrt(nb / na) : 1, ax, az, bx, bz };
}
function applyGroundTransform(T, x, z) {
  const c = Math.cos(T.theta);
  const s = Math.sin(T.theta);
  const dx = (x - T.ax) * T.scale;
  const dz = (z - T.az) * T.scale;
  return { x: T.bx + c * dx - s * dz, z: T.bz + s * dx + c * dz };
}
var isNearIdentity = (T) => Math.abs(T.theta) < 0.2 * Math.PI / 180 && Math.abs(T.scale - 1) < 2e-3 && Math.hypot(T.bx - T.ax, T.bz - T.az) < 0.5;
function pathAtFractions(rec, lapLengthM) {
  const d = rec.data;
  const n = Math.floor(d.length / LAP_SAMPLE_STRIDE);
  const out = [];
  let j = 0;
  const S = LAP_SAMPLE_STRIDE;
  for (let k = 0; k < FIT_POINTS; k++) {
    const target = k / FIT_POINTS * lapLengthM;
    while (j < n - 1 && d[(j + 1) * S + 1] < target) j++;
    const a = j * S;
    const b = Math.min(j + 1, n - 1) * S;
    const span = d[b + 1] - d[a + 1];
    const f = span > 0 ? MathUtils.clamp((target - d[a + 1]) / span, 0, 1) : 0;
    out.push({ x: d[a + 2] + (d[b + 2] - d[a + 2]) * f, z: d[a + 4] + (d[b + 4] - d[a + 4]) * f });
  }
  return out;
}
function offRoadShare(rec, track2) {
  const d = rec.data;
  const n = Math.floor(d.length / LAP_SAMPLE_STRIDE);
  if (n === 0) return 0;
  const step = Math.max(1, Math.floor(n / 64));
  let off = 0;
  let seen = 0;
  for (let i = 0; i < n; i += step) {
    const o = i * LAP_SAMPLE_STRIDE;
    const p = track2.projectWorldToTrack(d[o + 2], d[o + 4], d[o + 1]);
    if (Math.abs(p.lateralOffset) > OFF_ROAD_M) off++;
    seen++;
  }
  return off / seen;
}
function alignGhostToTrack(rec, track2) {
  const key = trackGeometryKey(track2);
  if (rec.trackGeometry === key) return { recording: rec, aligned: false };
  if (rec.trackGeometry === void 0 && offRoadShare(rec, track2) < OFF_ROAD_SHARE) return { recording: rec, aligned: false };
  const n = Math.floor(rec.data.length / LAP_SAMPLE_STRIDE);
  if (n < FIT_POINTS / 2) return { recording: rec, aligned: false };
  const lastS = rec.data[(n - 1) * LAP_SAMPLE_STRIDE + 1];
  const L = track2.totalLengthM;
  const oldL = rec.trackLengthM ?? (Math.abs(lastS - L) < 0.01 * L ? L : lastS);
  const line2 = [];
  for (let k = 0; k < FIT_POINTS; k++) {
    const smp = track2.getSampleAtDistance(k / FIT_POINTS * L);
    const p = smp.racingLinePos ?? smp.position;
    line2.push({ x: p.x, z: p.z });
  }
  const T = fitGroundTransform(pathAtFractions(rec, oldL), line2);
  if (isNearIdentity(T)) return { recording: { ...rec, trackGeometry: key, trackLengthM: L }, aligned: false };
  const turn = new Quaternion().setFromAxisAngle(new Vector3(0, 1, 0), -T.theta);
  const q = new Quaternion();
  const data = rec.data.slice();
  const sScale = oldL > 0 ? L / oldL : 1;
  for (let i = 0; i < n; i++) {
    const o = i * LAP_SAMPLE_STRIDE;
    const p = applyGroundTransform(T, data[o + 2], data[o + 4]);
    data[o + 1] *= sScale;
    data[o + 2] = p.x;
    data[o + 4] = p.z;
    q.set(data[o + 5], data[o + 6], data[o + 7], data[o + 8]).premultiply(turn);
    data[o + 5] = q.x;
    data[o + 6] = q.y;
    data[o + 7] = q.z;
    data[o + 8] = q.w;
  }
  return { recording: { ...rec, data, trackGeometry: key, trackLengthM: L }, aligned: true };
}

// scripts/ai/lib/ghosts.ts
var GHOST_DIR = join(REALISM_REF, "ghosts");
var OUT_M = 1.2;
var MAX_OFF_ROAD_SHARE = 0.03;
var wrap = (s, L) => (s % L + L) % L;
function ghostIndex() {
  const p = join(GHOST_DIR, "index.json");
  return existsSync(p) ? JSON.parse(readFileSync(p, "utf8")) : [];
}
function loadGhostLines(track2, trackId2, opts) {
  const rows = ghostIndex().filter(
    (r) => r.track === trackId2 && opts.vehicles.includes(r.vehicle) && (opts.wet || r.surface !== "wet") && (!opts.physics || opts.physics.includes(r.physics))
  );
  const out = [];
  for (const row of rows) {
    const file = join(GHOST_DIR, trackId2, `${row.id}.json`);
    if (!existsSync(file)) continue;
    const rec = validateLapRecording(JSON.parse(readFileSync(file, "utf8")));
    if (!rec) continue;
    const { recording, aligned } = alignGhostToTrack(rec, track2);
    const g = ghostOnGrid(track2, recording.data, recording.lapTimeMs / 1e3, opts.n, opts.ds);
    const line2 = {
      source: `ghost ${row.vehicle} ${(row.lapTimeMs / 1e3).toFixed(3)} s (${row.assists ?? "?"}, p${row.physics})`,
      id: row.id,
      vehicle: row.vehicle,
      physics: row.physics,
      assists: row.assists,
      lapS: row.lapTimeMs / 1e3,
      aligned,
      ...g
    };
    if (line2.coverage < 0.95) continue;
    if (!opts.keepOffRoad && line2.offRoadShare > MAX_OFF_ROAD_SHARE) continue;
    out.push(line2);
  }
  return out.sort((a, b) => a.lapS - b.lapS);
}
function ghostOnGrid(track2, data, lapS, N, ds) {
  const L = track2.totalLengthM;
  const count = Math.floor(data.length / LAP_SAMPLE_STRIDE);
  const pts = [];
  let hint = data[1] ?? 0;
  for (let i = 0; i < count; i++) {
    const o = i * LAP_SAMPLE_STRIDE;
    const p = track2.projectWorldToTrack(data[o + 2], data[o + 4], hint);
    hint = p.s;
    pts.push({ s: wrap(p.s, L), n: p.lateralOffset, v: data[o + 9] / 3.6, t: data[o], b: data[o + 11] });
  }
  pts.sort((a, b) => a.s - b.s);
  const n = new Float64Array(N).fill(NaN), v = new Float64Array(N).fill(NaN), t2 = new Float64Array(N).fill(NaN);
  const brake = new Float64Array(N).fill(NaN);
  const out = new Uint8Array(N);
  let covered = 0, outCount = 0, worstOut = 0;
  if (pts.length >= 2) {
    let j = 0;
    for (let i = 0; i < N; i++) {
      const s = i * ds;
      while (j < pts.length && pts[j].s < s) j++;
      const hi = pts[j % pts.length], lo = pts[(j - 1 + pts.length) % pts.length];
      const sHi = j >= pts.length ? hi.s + L : hi.s;
      const sLo = j === 0 ? lo.s - L : lo.s;
      const gap = sHi - sLo;
      if (!(gap > 0) || gap > 30) continue;
      const f = (s - sLo) / gap;
      n[i] = lo.n + (hi.n - lo.n) * f;
      v[i] = lo.v + (hi.v - lo.v) * f;
      brake[i] = lo.b + (hi.b - lo.b) * f;
      const tHi = hi.t < lo.t ? hi.t + lapS : hi.t;
      t2[i] = wrap(lo.t + (tHi - lo.t) * f, lapS);
      covered++;
      const past = Math.abs(n[i]) - track2.getSampleAtDistance(s).width / 2;
      worstOut = Math.max(worstOut, past);
      if (past > OUT_M) {
        out[i] = 1;
        outCount++;
      }
    }
  }
  return { ds, n, v, t: t2, brake, out, coverage: covered / N, offRoadShare: outCount / N, worstOutM: worstOut };
}
function segmentTime(t2, lapS, i0, i1) {
  const a = t2[i0], b = t2[i1];
  if (!Number.isFinite(a) || !Number.isFinite(b)) return NaN;
  return wrap(b - a, lapS);
}
function cornerMinima(v, ds, winM = 60, wideM = 250) {
  const N = v.length;
  const out = [];
  const win = Math.round(winM / ds), wide = Math.round(wideM / ds);
  for (let i = 0; i < N; i++) {
    const vi = v[i];
    if (!Number.isFinite(vi)) continue;
    let isMin = true, maxAround = vi;
    for (let k = -wide; k <= wide; k++) {
      const vk = v[(i + k + N) % N];
      if (!Number.isFinite(vk)) continue;
      if (Math.abs(k) <= win && vk < vi) isMin = false;
      if (vk > maxAround) maxAround = vk;
    }
    if (isMin && vi < 0.9 * maxAround && (!out.length || i - out[out.length - 1] > win)) out.push(i);
  }
  return out;
}
function cornerSegments(v, corners) {
  const N = v.length;
  if (corners.length < 2) return [[0, N - 1]];
  const cuts = [];
  for (let c = 0; c < corners.length; c++) {
    const a = corners[c], b = corners[(c + 1) % corners.length];
    const span = (b - a + N) % N || N;
    let best = a, bestV = -Infinity;
    for (let k = 1; k < span; k++) {
      const i = (a + k) % N;
      if (Number.isFinite(v[i]) && v[i] > bestV) {
        bestV = v[i];
        best = i;
      }
    }
    cuts.push(best);
  }
  const segs = [];
  for (let c = 0; c < cuts.length; c++) segs.push([cuts[c], cuts[(c + 1) % cuts.length]]);
  return segs;
}
function stitchFastest(laps, segs, fallback, blendM = 40) {
  const N = fallback.length;
  const ds = laps[0].ds;
  const picks = [];
  let idealS = 0;
  const base = new Float64Array(N);
  for (let i = 0; i < N; i++) base[i] = fallback[i];
  const owner = new Int32Array(N).fill(-1);
  for (const [a, b] of segs) {
    let best = -1, bestT = Infinity;
    laps.forEach((g, k) => {
      const dt = segmentTime(g.t, g.lapS, a, b);
      let off = false;
      for (let i = a; i !== b; i = (i + 1) % N) if (g.out[i]) off = true;
      if (!off && dt < bestT) {
        bestT = dt;
        best = k;
      }
    });
    picks.push(best);
    if (best >= 0) idealS += bestT;
    for (let i = a; i !== b; i = (i + 1) % N) owner[i] = best;
  }
  const own = (k, i) => {
    const x = k >= 0 ? laps[k].n[i] : NaN;
    return Number.isFinite(x) ? x : base[i];
  };
  const out = new Float64Array(N);
  for (let i = 0; i < N; i++) out[i] = own(owner[i], i);
  const half = Math.max(1, Math.round(blendM / 2 / ds));
  for (let c = 0; c < segs.length; c++) {
    const cut = segs[c][0];
    const prev = owner[(cut - 1 + N) % N], next = owner[cut];
    if (prev === next) continue;
    for (let k = -half; k < half; k++) {
      const i = (cut + k + N) % N;
      const w = 0.5 * (1 - Math.cos(Math.PI * (k + half) / (2 * half)));
      out[i] = own(prev, i) * (1 - w) + own(next, i) * w;
    }
  }
  return { n: out, picks, idealS };
}
function smoothLine(n, ds, halfM = 6) {
  const N = n.length;
  const h = Math.max(1, Math.round(halfM / ds));
  const out = new Float64Array(N);
  for (let i = 0; i < N; i++) {
    let sum = 0, cnt = 0;
    for (let k = -h; k <= h; k++) {
      const x = n[(i + k + N) % N];
      if (Number.isFinite(x)) {
        sum += x;
        cnt++;
      }
    }
    out[i] = cnt ? sum / cnt : NaN;
  }
  return out;
}
function filled(line2, fallback) {
  const out = new Float64Array(line2.length);
  for (let i = 0; i < line2.length; i++) out[i] = Number.isFinite(line2[i]) ? line2[i] : fallback[i];
  return out;
}

// scripts/ai/lib/mintime.ts
import { spawn } from "node:child_process";
import { mkdtempSync, readFileSync as readFileSync2, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join as join2 } from "node:path";
function mintimeProblem(t2, bounds2, start, startV, vehicle, chassis, opts = {}) {
  const table = GGV_TABLES[vehicle];
  if (!table) return null;
  const neg = (a) => Array.from(a, (x) => -x);
  return {
    ds: t2.ds,
    kappa: neg(t2.kappa),
    lo: neg(bounds2.hi),
    hi: neg(bounds2.lo),
    slope: Array.from(t2.slope),
    bank: Array.from(t2.bank),
    vcurv: Array.from(t2.vcurv),
    n0: neg(start),
    v0: Array.from(startV),
    step: opts.step ?? 2,
    closed: !opts.run,
    ...opts.run ? { finishI: opts.run.finishI } : {},
    maxIter: opts.maxIter ?? 3e3,
    verbose: !!opts.verbose,
    car: {
      mass: chassis.totalMassKg,
      frontWeightFraction: chassis.frontWeightFraction,
      wheelbase: chassis.wheelbase,
      cgHeight: chassis.cgHeight,
      yawInertia: chassis.inertia.yaw,
      // Full lock less the slip a hairpin needs and room to correct, as the speed plan's `maxKappa`
      deltaMax: Math.atan(table.lockKappa * 0.85 * chassis.wheelbase),
      speeds: table.speedsMs,
      latG: table.latG,
      brakeG: table.brakeG,
      accelG: table.accelG,
      grip: opts.grip ?? 0.95,
      alphaPeak: opts.alphaPeak ?? 0.1
    }
  };
}
function runSolver(args, verbose2) {
  return new Promise((resolve) => {
    const p = spawn("uv", args, { stdio: ["ignore", verbose2 ? "inherit" : "pipe", "pipe"] });
    let stderr = "";
    p.stdout?.resume();
    p.stderr.setEncoding("utf8").on("data", (d) => stderr += d);
    p.on("error", (error) => resolve({ status: null, stderr, error }));
    p.on("close", (status) => resolve({ status, stderr }));
  });
}
async function mintimeLine(t2, bounds2, start, startV, vehicle, chassis, opts = {}) {
  const problem = mintimeProblem(t2, bounds2, start, startV, vehicle, chassis, opts);
  if (!problem) return null;
  const dir = mkdtempSync(join2(tmpdir(), "mintime-"));
  try {
    const inPath = join2(dir, "problem.json"), outPath = join2(dir, "line.json");
    writeFileSync(inPath, JSON.stringify(problem));
    const r = await runSolver(
      ["run", "--no-project", "--python", "3.12", "--with-requirements", "scripts/ai/mintime/requirements.txt", "python", "-I", "scripts/ai/mintime/solve.py", inPath, outPath],
      !!opts.verbose
    );
    const tail = (r.stderr ?? "").split("\n").filter((l) => l.startsWith("mintime:"));
    for (const l of tail) (opts.log ?? console.log)(l);
    if (r.status !== 0) {
      (opts.log ?? console.log)(`mintime: the solver failed (${r.error?.message ?? `exit ${r.status}`}): ${(r.stderr ?? "").slice(-600)}`);
      return null;
    }
    const out = JSON.parse(readFileSync2(outPath, "utf8"));
    return { n: Float64Array.from(out.n, (x) => -x), v: Float64Array.from(out.v), lapS: out.lapS, solved: out.status === "solved", status: out.status };
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

// scripts/ai/lib/line-progress.ts
var LineProgress = class {
  constructor(what, print = (l) => console.log(l), everyMs = 2e3) {
    this.what = what;
    this.print = print;
    this.everyMs = everyMs;
    this.timer = setInterval(() => this.tick(true), everyMs);
    this.timer.unref();
  }
  what;
  print;
  everyMs;
  tasks = [];
  lastPrint = 0;
  lastPct = -1;
  phase = "";
  armed = false;
  started = Date.now();
  timer;
  /** A task of `weight` (seconds of work on one core, roughly) */
  task(weight) {
    const t2 = { weight: Math.max(1e-3, weight), done: 0, dropped: false };
    this.tasks.push(t2);
    return {
      set: (d) => {
        t2.done = Math.max(t2.done, Math.min(1, d));
        this.tick();
      },
      finish: () => {
        t2.done = 1;
        this.tick();
      },
      drop: () => {
        t2.dropped = true;
        this.tick();
      }
    };
  }
  /** Starts printing, once the work ahead is all in (a figure before that would be a share of too little) */
  arm() {
    this.armed = true;
    this.tick(true);
  }
  /** What the optimiser is doing now ("searching", "test-driving the lines") */
  setPhase(phase) {
    this.phase = phase;
    this.tick(true);
  }
  /** Share of the work done */
  get fraction() {
    let all = 0, done = 0;
    for (const t2 of this.tasks) {
      if (t2.dropped) continue;
      all += t2.weight;
      done += t2.weight * t2.done;
    }
    return all > 0 ? done / all : 0;
  }
  /** Prints the line if it is due (`force`: due on the timer, if a couple of seconds have passed) */
  tick(force = false) {
    const now = Date.now();
    if (!this.armed || now - this.lastPrint < (force ? this.everyMs - 100 : this.everyMs)) return;
    this.lastPrint = now;
    const f = this.fraction;
    const pct2 = Math.max(this.lastPct, Math.min(99, Math.floor(100 * f)));
    this.lastPct = pct2;
    this.print(`progress: ${pct2}% ${this.what}${this.phase ? `, ${this.phase}` : ""}${this.timeLeft(f, now)}`);
  }
  /** The last line: done */
  finish() {
    clearInterval(this.timer);
    if (this.lastPct < 100) this.print(`progress: 100% ${this.what}, done in ${minutes((Date.now() - this.started) / 1e3)}`);
    this.lastPct = 100;
  }
  timeLeft(f, now) {
    const elapsed = (now - this.started) / 1e3;
    if (f < 0.03 || elapsed < 4) return "";
    const left = elapsed * (1 - f) / f;
    return `, about ${minutes(left)} left`;
  }
};
function minutes(s) {
  if (s < 50) return `${Math.max(5, Math.round(s / 5) * 5)} s`;
  if (s < 90) return "1 min";
  return `${Math.round(s / 60)} min`;
}

// scripts/ai/optimize-lines.ts
var processStart = Date.now();
var argv = process.argv.slice(2);
var opt = (name, fallback) => {
  const i = argv.indexOf(`--${name}`);
  return i >= 0 && argv[i + 1] !== void 0 ? argv[i + 1] : fallback;
};
if (argv.includes("--all")) {
  const named = ["--track", "--car", "--line", "--judges"];
  const pass = argv.filter((a, i) => a !== "--all" && !named.includes(a) && !named.includes(argv[i - 1]));
  if (!pass.includes("--strict")) pass.push("--strict");
  const ids = JSON.parse(readFileSync3("public/tracks/index.json", "utf8")).map((e) => e.id);
  const failed = [];
  for (const id of ids) {
    for (const car of ["f1", "gt3"]) {
      console.log(`
===== ${id} / ${car} =====`);
      const r = spawnSync(process.execPath, [...process.execArgv, process.argv[1], "--track", id, "--line", car, ...pass], { stdio: "inherit" });
      if (r.status !== 0) failed.push(`${id}/${car}`);
    }
  }
  console.log(failed.length ? `
Failed: ${failed.join(", ")}` : "\nAll circuits done.");
  process.exit(failed.length ? 1 : 0);
}
var trackId = opt("track", "spielberg");
var line = opt("line", opt("car", "f1"));
var label = line === "gt3" ? "GT3" : line === "road" ? "road cars" : "F1";
console.log(`==> Finding the AI's racing line (${label})`);
var progress = new LineProgress(`racing line (${label})`);
var jobs = Math.max(0, Math.floor(Number(opt("jobs", String(defaultLineJobs())))));
var timeLimitS = Number(opt("time-limit", "0"));
var DEFAULT_JUDGES = { f1: ["f12026-car", "lc26"], gt3: ["amg-gt3"], road: ["liana", "vw-scirocco-gtx"] };
if (!(line in DEFAULT_JUDGES)) throw new Error(`--line ${line}: one of ${Object.keys(DEFAULT_JUDGES).join(", ")}`);
var judges = opt("judges", DEFAULT_JUDGES[line].join(",")).split(",").map((c) => physicsLapVehicle(c));
var strict = argv.includes("--strict");
var iters = Number(opt("iters", "3"));
var grip = Number(opt("grip", "0.95"));
var write = argv.includes("--write");
var ghostsOn = argv.includes("--ghosts");
var preferAcPct = Number(opt("prefer-ac", "0"));
var acLineOn = argv.includes("--ac-line") || preferAcPct > 0;
var straightW = Number(opt("straighten", "0"));
var slackS = Number(opt("slack", straightW > 0 ? "0.1" : "0"));
var verbose = argv.includes("--verbose");
var replace = argv.includes("--replace");
var robustGrip = Number(opt("robust-grip", "1"));
var path = `public/tracks/${trackId}/track_data.json`;
var raw = JSON.parse(readFileSync3(path, "utf8"));
setActiveTrack(trackId, raw);
var track = getActiveTrackData(1200);
var t = aiTrackFor(track);
var setup = progress.task(4e-4 * t.n);
var limits = carLimitsFor(judges[0], grip);
var root = loadGlbGeometry(`public${track.meshUrl}`);
var judgeSims = judges.map((j) => vehicleModelSpec(j).createSim(track, root));
var boundsCar = judgeSims[0];
var bounds = lineBoundsFromCar(t, (s) => {
  let lo = -Infinity, hi = Infinity;
  for (const car of judgeSims) {
    const r = car.lateralRangeAt?.(s);
    if (!r) continue;
    lo = Math.max(lo, r[0]);
    hi = Math.min(hi, r[1]);
  }
  return lo <= hi ? [lo, hi] : [0.5 * (lo + hi), 0.5 * (lo + hi)];
});
var edgeM = Number(opt("edge", "0"));
if (edgeM > 0) {
  for (let i = 0; i < t.n; i++) {
    const half = Math.max(0, t.width[i] / 2 - edgeM);
    bounds.lo[i] = Math.max(bounds.lo[i], -half);
    bounds.hi[i] = Math.min(bounds.hi[i], half);
    if (bounds.lo[i] > bounds.hi[i]) bounds.lo[i] = bounds.hi[i] = 0.5 * (bounds.lo[i] + bounds.hi[i]);
  }
}
var p2p = track.pointToPoint;
var run = p2p ? { finishI: Math.min(t.n - 1, Math.round(p2p.finishS / t.ds)) } : void 0;
if (p2p) {
  for (let i = 0; i < t.n; i++) if (inDeadZone(p2p, i * t.ds)) bounds.lo[i] = bounds.hi[i] = 0;
}
var param = new LineParam(t, 6);
var meshMeta = getActiveTrackMetadata().mesh;
var wallQ = root ? TrackWallQuery.fromTrackRoot(root, meshMeta?.barrierMeshes, roadFacing, void 0, meshMeta?.barrierAreas) : null;
var walls = wallQ && wallQ.segmentCount > 0 ? (() => {
  const ids = new Int32Array(8);
  const scan = (i, side) => {
    for (let d = 0; d <= 12; d += 0.05) if (wallQ.near(t.x[i] + t.rx[i] * d * side, t.z[i] + t.rz[i] * d * side, 0.05, ids) > 0) return d;
    return Infinity;
  };
  const left = new Float64Array(t.n), right = new Float64Array(t.n);
  for (let i = 0; i < t.n; i++) {
    left[i] = scan(i, -1);
    right[i] = scan(i, 1);
  }
  const probes = boundsCar.vehicle.wallProbePoints.map((p) => ({ x: p.x, z: p.z }));
  return { left, right, probes, marginM: Number(opt("margin", "0.4")) };
})() : void 0;
var log = (m) => console.log(m);
var current = new Float64Array(t.n);
for (let i = 0; i < t.n; i++) current[i] = aiLineOffsetM(track.getSampleAtDistance(i * t.ds), line);
console.log(`${trackId} \xB7 ${line} \xB7 ${t.n} grid points \xB7 ${param.m} controls \xB7 grip ${grip} \xB7 ${jobs ? `${jobs} worker threads` : "no worker threads"}`);
var started = Date.now();
var secs = () => ((Date.now() - started) / 1e3).toFixed(0);
if (walls) console.log(`barriers: ${walls.probes.length} probes, current line ${wallPenalty(t, current, walls).toFixed(3)} m\xB3 into the ${walls.marginM} m margin`);
setup.finish();
var W_REFINE = 1e-3 * t.n * (iters <= 1 ? 1 : 2.5);
var W_MINCURV = 1.5 * (t.n / 2670) ** 2;
var W_LAP = 0.03 * lineCost(t, current, limits, 0, void 0, 0, run).lapS;
var W_MINTIME = 60;
var deadline = timeLimitS > 0 ? processStart + 0.6 * timeLimitS * 1e3 : void 0;
var timedOut = false;
var lapDeadline = () => timeLimitS > 0 ? Math.max(processStart + 2 * timeLimitS * 1e3, Date.now() + 0.5 * timeLimitS * 1e3) : void 0;
var lapsCut = false;
async function main() {
  const workers = new LineWorkers(jobs, { trackId, trackPath: path }, { raw, track, root });
  progress.setPhase("searching for the quickest line");
  const expectLaps = (count = 1) => progress.task(count * judges.length * W_LAP);
  const drive = (n, g = grip, readBack, expected) => {
    expected?.drop();
    return Promise.all(
      judges.map((car) => {
        const task = progress.task(W_LAP);
        return workers.run({ kind: "lap", car, offsets: Float64Array.from(n), grip: g, line, readBack, deadline: lapDeadline() }, (f) => task.set(f)).then((l) => {
          task.finish();
          if (l.timedOut && !lapsCut) {
            lapsCut = true;
            console.log(
              `warning: The ${label} racing line's test laps were cut short to keep the import quick: the AI drives the best line that was checked in time, or the line this circuit already has.`
            );
          }
          return l;
        });
      })
    );
  };
  const oldLapsP = drive(current);
  const oldRobustP = drive(current, robustGrip);
  const expectRobust = expectLaps();
  const expectReadBack = expectLaps(2);
  const candidates = [];
  const addCandidate = (cand) => {
    const expected = expectLaps();
    candidates.push({
      cand,
      laps: cand.then((c) => {
        if (c) return drive(c.n, grip, void 0, expected);
        expected.drop();
        return null;
      })
    });
  };
  const refine = (name, startC, locked, minCurvature = false) => {
    const task = progress.task(W_REFINE + (minCurvature ? W_MINCURV : 0));
    const job = { kind: "refine", t, spacingM: 6, bounds, vehicle: judges[0], grip, start: startC, minCurvature, iters, walls, straightW, run, locked, deadline, verbose };
    addCandidate(
      workers.run(job, (f) => task.set(f)).then((r) => {
        task.finish();
        if (r.timedOut && !timedOut) {
          timedOut = true;
          console.log(
            `warning: The ${label} racing line search was cut short to keep the import quick: the AI drives the best line found in that time, which may cost it a little time a lap.`
          );
        }
        console.log(`${name}: plan ${r.lapS.toFixed(3)} s (${r.iters} sweeps, ${secs()} s)`);
        return { name, n: r.n, planS: r.lapS };
      })
    );
  };
  const asDrivenAndRefined = (name, n, locked) => {
    const c = param.fromGrid(smoothLine(filled(n, current), t.ds));
    const asIs = param.toGrid(c, bounds);
    const plan = lineCost(t, asIs, limits, 40, walls, 0, run);
    console.log(`${name}, as driven: plan ${plan.lapS.toFixed(3)} s`);
    addCandidate(Promise.resolve({ name: `${name}, as driven`, n: asIs, planS: plan.lapS }));
    refine(`${name}, refined`, c, locked);
  };
  const seedPath = opt("seed", "");
  const lockRanges = opt("lock", "").split(",").filter(Boolean).map((r) => r.split(":").map(Number));
  if (lockRanges.length && !seedPath) throw new Error("--lock keeps a seeded shape: give the line with --seed");
  const seedName = "seed";
  if (seedPath) {
    const seed = JSON.parse(readFileSync3(seedPath, "utf8"));
    const ns = seed.length, Ls = track.totalLengthM;
    const onGrid = new Float64Array(t.n);
    for (let i = 0; i < t.n; i++) {
      const x = i * t.ds % Ls / Ls * ns;
      const k = Math.floor(x) % ns, f = x - Math.floor(x);
      onGrid[i] = seed[k] * (1 - f) + seed[(k + 1) % ns] * f;
    }
    const locked = new Uint8Array(param.m);
    for (let k = 0; k < param.m; k++) {
      const sk = k * t.lengthM / param.m;
      locked[k] = lockRanges.some(([a, b]) => sk >= a && sk <= b) ? 1 : 0;
    }
    if (lockRanges.length) console.log(`Locked to the seed: ${lockRanges.map(([a, b]) => `${a}-${b} m`).join(", ")} (${locked.reduce((x, y) => x + y, 0)} of ${param.m} controls)`);
    asDrivenAndRefined(`${seedName} (${seedPath.split("/").pop()})`, onGrid, lockRanges.length ? locked : void 0);
  }
  const mintimeOn = !argv.includes("--no-mintime") && !(preferAcPct > 0) && !lockRanges.length;
  let mintimeDone = () => {
  };
  if (mintimeOn) addCandidate(new Promise((resolve) => mintimeDone = resolve));
  if (!(preferAcPct > 0) && !lockRanges.length) {
    refine("from the current line", param.fromGrid(current));
    refine("from minimum curvature", new Float64Array(param.m), void 0, true);
  }
  progress.arm();
  if (mintimeOn) {
    const task = progress.task(W_MINTIME);
    progress.tick(true);
    const chassis = boundsCar.config?.chassis;
    const vehicle = judges[0];
    const startV = lineCost(t, current, limits, 0, void 0, 0, run).plan.v;
    const mt = chassis ? await mintimeLine(t, bounds, current, startV, vehicle, chassis, { grip, run, step: Math.max(1, Math.round(4 / t.ds)), verbose, log }) : null;
    task.finish();
    if (!chassis) console.log("mintime: no chassis data for this car");
    else if (mt?.solved) {
      const plan = lineCost(t, mt.n, limits, 40, walls, 0, run);
      console.log(`minimum lap time (single-track car): solver ${mt.lapS.toFixed(3)} s, plan ${plan.lapS.toFixed(3)} s (${secs()} s)`);
      mintimeDone({ name: "minimum lap time (single-track car), as solved", n: mt.n, planS: plan.lapS });
    } else if (mt) console.log(`mintime: ${mt.status}; not a candidate`);
    mintimeDone(null);
  }
  if (acLineOn) {
    const ref = loadFastLane(track, trackId, raw.metadata.modelOffset ?? [0, 0, 0], t.ds);
    if (!ref || ref.n.length !== t.n) console.log("--ac-line: no fast_lane.ai for this circuit on this machine");
    else {
      const known = ref.n.reduce((a, v) => a + (Number.isFinite(v) ? 1 : 0), 0);
      const c = param.fromGrid(smoothLine(filled(ref.n, current), t.ds));
      const asIs = param.toGrid(c, bounds);
      const plan = lineCost(t, asIs, limits, 40, walls, 0, run);
      console.log(`AC author's line (${(100 * known / t.n).toFixed(0)} % of the lap), as driven: plan ${plan.lapS.toFixed(3)} s`);
      addCandidate(Promise.resolve({ name: "AC author's line, as driven", n: asIs, planS: plan.lapS }));
      refine("AC author's line, refined", c);
    }
  }
  if (!ghostsOn) void Promise.all(candidates.map((c) => c.cand)).then(() => progress.setPhase("test-driving the lines on the full physics"));
  const oldLaps = await oldLapsP;
  if (ghostsOn) {
    const vehicles = line === "gt3" ? ["lc-lmdh", "amg-gt3", "bmw-m6-gt3", "mx5-gt4", "nissan-gtr-gt1", "ferrari-488-gte", "porsche-911-rsr", "aston-vantage-gte", "mtr-496r", "zonda-c12r", "ligier-jsp4", "audi-r8-hit", "oreca-07", "vanwall-680", "bmw-m1-procar", "porsche-934-rsr", "copa-montana", "nissan-r33-jgtc", "nissan-r32-jtcc", "chaparral-2d", "chaparral-2d-67", "vw-scirocco-gtx", "liana"] : ["lc26", "f12026-car"];
    const segs = cornerSegments(oldLaps[0].v, cornerMinima(oldLaps[0].v, t.ds));
    for (const vehicle of vehicles) {
      const laps = loadGhostLines(track, trackId, { vehicles: [vehicle], n: t.n, ds: t.ds });
      if (!laps.length) continue;
      const starts = [[`${vehicle} fastest player (${laps[0].lapS.toFixed(3)} s)`, laps[0].n]];
      if (laps.length > 1) {
        const st = stitchFastest(laps, segs, current);
        starts.push([`${vehicle} players stitched (${laps.length} laps, ideal ${st.idealS.toFixed(3)} s)`, st.n]);
      }
      for (const [name, n] of starts) asDrivenAndRefined(name, n);
    }
  }
  const found = await Promise.all(candidates.map((c) => c.cand));
  progress.setPhase("test-driving the lines on the full physics");
  const foundLaps = await Promise.all(candidates.map((c) => c.laps));
  const cands = found.filter((c) => c !== null);
  const candLaps = foundLaps.filter((l) => l !== null);
  const oldRobust = await oldRobustP;
  const fmt = (l) => `${l.lapS.toFixed(3)} s (${p2p ? "" : `plan ${l.plan.lapS.toFixed(3)} s, `}${l.offTrackFrames} off, ${l.wallHits} hits, worst ${l.maxErrM.toFixed(2)} m)`;
  const isClean = (l) => isCleanLap(l);
  const excused = excusedJudges(oldLaps, strict);
  const currentClean = candidatePasses(oldLaps, oldLaps, excused);
  console.log(`current line: ${oldLaps.map(fmt).join(" \xB7 ")}`);
  if (excused.some(Boolean)) console.log(`excused (unclean on the current line): ${judges.filter((_, k) => excused[k]).join(", ")}`);
  console.log(`current line at grip ${robustGrip}: ${oldRobust.map(fmt).join(" \xB7 ")}`);
  const holdsAtRobust = (robust) => robust.every((l, k) => isClean(l) || !strict && !isClean(oldRobust[k]) && noWorseLap(l, oldRobust[k]));
  const quick = [];
  cands.forEach((cand, k) => {
    const laps = candLaps[k];
    const clean = candidatePasses(laps, oldLaps, excused);
    const wp = walls ? `, ${wallPenalty(t, cand.n, walls).toFixed(3)} m\xB3 into the barrier margin` : "";
    console.log(`${cand.name}: ${laps.map(fmt).join(" \xB7 ")}${wp}${clean ? "" : " \xB7 NOT CLEAN"}`);
    if (clean) quick.push({ name: cand.name, n: cand.n, laps });
  });
  const timed = (ls) => timedLaps(ls, excused);
  let best = null;
  let notQuicker = false;
  const acWithin = (cand) => cand.name.startsWith("AC author's line") && timed(cand.laps) <= timed(oldLaps) * (1 + preferAcPct / 100);
  const pool = lockRanges.length ? quick.filter((c) => c.name.startsWith(seedName)) : preferAcPct > 0 ? quick.filter(acWithin) : quick;
  if (preferAcPct > 0) console.log(`AC author's lines within ${preferAcPct} % of the current line (${timed(oldLaps).toFixed(3)} s): ${pool.length}`);
  const notQuickerThan = (cand) => !(preferAcPct > 0) && !lockRanges.length && !replace && currentClean && timed(cand.laps) >= timed(oldLaps) - 0.05 + slackS;
  pool.sort((a, b) => timed(a.laps) - timed(b.laps));
  expectRobust.drop();
  const robustOf = /* @__PURE__ */ new Map();
  for (const cand of pool) {
    if (notQuickerThan(cand)) break;
    robustOf.set(cand, drive(cand.n, robustGrip));
  }
  if (robustOf.size) progress.setPhase("checking the quickest line at more grip");
  for (const cand of pool) {
    if (notQuickerThan(cand)) {
      notQuicker = true;
      break;
    }
    const robust = await robustOf.get(cand);
    const holds = holdsAtRobust(robust);
    console.log(`${cand.name} at grip ${robustGrip}: ${robust.map(fmt).join(" \xB7 ")}${holds ? "" : " \xB7 NOT CLEAN"}`);
    if (holds) {
      best = cand;
      break;
    }
  }
  const better = !!best && (preferAcPct > 0 || lockRanges.length > 0 || replace || timed(best.laps) < timed(oldLaps) - 0.05 + slackS || !currentClean);
  if (opt("dump", "") && best) writeFileSync2(opt("dump", ""), JSON.stringify({ n: Array.from(best.n), ds: t.ds, name: best.name }));
  console.log(
    best && better ? `Using: ${best.name} (${timed(oldLaps).toFixed(3)} \u2192 ${timed(best.laps).toFixed(3)} s${judges.length > 1 ? ", laps summed" : ""}).` : `Keeping the current line (${!pool.length ? lockRanges.length ? "no clean seeded line" : preferAcPct > 0 ? `no clean AC line within ${preferAcPct} %` : "nothing clean" : notQuicker ? "nothing quicker" : `nothing clean at grip ${robustGrip}`}).`
  );
  const changed = !!best && better;
  const chosen = changed && best ? best : { name: "current line", n: current, laps: oldLaps };
  const noRoadLine = line === "road" && !raw.samples.some((smp) => smp.roRoad !== void 0);
  if (write && noRoadLine && !changed) console.log(`No road line written: the road cars keep the GT3's.`);
  if (!(write && changed)) expectReadBack.drop();
  if (write && !(noRoadLine && !changed)) {
    progress.setPhase("saving the line");
    const L = raw.samples[raw.samples.length - 1].s + (raw.samples[1].s - raw.samples[0].s);
    const scale = t.lengthM / L;
    const r1 = (x) => Math.round(x * 10) / 10;
    const r3 = (x) => Math.round(x * 1e3) / 1e3;
    const fin = (x) => Number.isFinite(x) ? r3(x) : null;
    const final = lineCost(t, chosen.n, limits, 0, void 0, 0, run);
    const v = final.plan.v;
    const seg = final.plan.geometry.seg;
    const N = t.n;
    const accel = (i) => (v[(i + 1) % N] ** 2 - v[i] ** 2) / (2 * Math.max(1e-3, seg[i]));
    const zones = [];
    {
      const brakingAt = (i) => accel(i) < -6;
      let first = -1;
      for (let k = 0; k < N; k++) if (!brakingAt(k) && brakingAt((k + 1) % N)) {
        first = (k + 1) % N;
        break;
      }
      if (first >= 0) {
        for (let cnt = 0, i = first; cnt < N; ) {
          if (!brakingAt(i)) {
            i = (i + 1) % N;
            cnt++;
            continue;
          }
          const i0 = i;
          while (brakingAt(i) && cnt < N) {
            i = (i + 1) % N;
            cnt++;
          }
          if (v[i0] - v[i] > 30 / 3.6) zones.push({ startS: i0 * t.ds / scale, endS: i * t.ds / scale, entryKmh: v[i0] * 3.6, minKmh: v[i] * 3.6 });
        }
      }
      zones.sort((a, b) => a.startS - b.startS);
      for (let k = zones.length - 1; k > 0; k--) {
        const a = zones[k - 1], b = zones[k];
        if (b.startS - a.endS < 40) {
          a.endS = b.endS;
          a.entryKmh = Math.max(a.entryKmh, b.entryKmh);
          a.minKmh = b.minKmh;
          zones.splice(k, 1);
        }
      }
      if (p2p) {
        for (let k = zones.length - 1; k >= 0; k--) if (zones[k].startS > p2p.finishS) zones.splice(k, 1);
      }
    }
    for (const smp of raw.samples) {
      const s = smp.s * scale;
      if (changed) {
        const nOff = r3(sampleGrid(chosen.n, s, t.ds));
        if (line === "gt3") smp.roGt3 = nOff;
        else if (line === "road") smp.roRoad = nOff;
        else {
          smp.ro = nOff;
          const i = Math.round(s / t.ds) % t.n;
          smp.r = [smp.p[0] + t.rx[i] * nOff, smp.p[1] - Math.tan(smp.b) * nOff, smp.p[2] + t.rz[i] * nOff].map(r3);
        }
      }
      if (line === "f1") {
        const i = (Math.round(s / t.ds) % N + N) % N;
        const a = accel(i);
        smp.v = r1(sampleGrid(v, s, t.ds) * 3.6);
        smp.gas = a > 0.5 ? 1 : a > -6 ? 0.35 : 0;
        smp.brk = a < -6 ? Math.round(Math.min(1, -a / 40) * 100) / 100 : 0;
      }
    }
    if (line === "f1") {
      const lap = chosen.laps[0];
      const reach = Math.round(60 / t.ds);
      for (const turn of raw.turns ?? []) {
        const c = Math.round(turn.sApprox * scale / t.ds);
        let minV = Infinity, minPhys = Infinity, gear;
        for (let d = -reach; d <= reach; d++) {
          const i = ((c + d) % N + N) % N;
          minV = Math.min(minV, v[i]);
          if (Number.isFinite(lap.v[i]) && lap.v[i] < minPhys && Number.isFinite(lap.gear[i])) {
            minPhys = lap.v[i];
            gear = lap.gear[i];
          }
        }
        turn.apexSpeedKmh = Math.round(minV * 3.6);
        if (gear !== void 0 && gear > 0) turn.gear = gear;
        turn.description = turn.description?.replace(/apex \d+ km\/h in gear \d+/, `apex ${turn.apexSpeedKmh} km/h in gear ${turn.gear}`);
      }
    }
    const key = line === "gt3" ? "racingLineGt3" : line === "road" ? "racingLineRoad" : "racingLine";
    const meta = { ...raw.metadata[key] ?? {} };
    if (changed) {
      meta.method = "lap-time optimised on the car's measured limits (scripts/ai/optimize-lines.ts)";
      meta.start = chosen.name.replace(/ \(.*?\)/g, "");
      meta.planGrip = grip;
      if (straightW > 0) meta.straightW = straightW;
      else delete meta.straightW;
    }
    meta.modelLapS = fin(final.lapS);
    let laps = chosen.laps;
    if (changed) {
      progress.setPhase("checking the line as saved");
      const text2 = JSON.stringify(raw);
      setActiveTrack(trackId, JSON.parse(text2));
      const back = getActiveTrackData(1200);
      const tb = aiTrackFor(back);
      const nBack = new Float64Array(tb.n);
      for (let i = 0; i < tb.n; i++) nBack[i] = aiLineOffsetM(back.getSampleAtDistance(i * tb.ds), line);
      const [drove, droveRobust] = await Promise.all([drive(nBack, grip, text2, expectReadBack), drive(nBack, robustGrip, text2)]);
      let worst = 0;
      for (let i = 0; i < tb.n; i++) worst = Math.max(worst, Math.abs(nBack[i] - chosen.n[i]));
      console.log(`read back (worst ${worst.toFixed(2)} m from the grid line): ${drove.map(fmt).join(" \xB7 ")} \xB7 at grip ${robustGrip}: ${droveRobust.map(fmt).join(" \xB7 ")}`);
      const byTime = !(preferAcPct > 0 || lockRanges.length > 0 || replace) && currentClean;
      const why = !candidatePasses(drove, oldLaps, excused) ? "not clean" : !holdsAtRobust(droveRobust) ? `not clean at grip ${robustGrip}` : byTime && !(timed(drove) < timed(oldLaps) - 0.05 + slackS) ? `no longer quicker (${timed(oldLaps).toFixed(3)} \u2192 ${timed(drove).toFixed(3)} s)` : "";
      if (why) {
        console.error(`Not written: the line read back from the file is ${why}. ${path} is unchanged.`);
        console.log(`warning: The ${label} racing line found was not saved: as the game reads it from the circuit's file it is ${why}, so the AI keeps the line it had.`);
        await workers.close();
        process.exit(1);
      }
      laps = drove;
    }
    const lapOf = (car) => fin(laps[judges.indexOf(car)].lapS);
    if (line === "road") {
      meta.physicsLapS = fin(laps[0].lapS);
      meta.judges = Object.fromEntries(judges.map((car) => [car, lapOf(car)]));
    } else if (line === "gt3") {
      meta.physicsLapS = fin(laps[0].lapS);
      delete meta.physicsAiLapS;
    } else {
      meta.physicsAiLapS = fin(laps[0].lapS);
      if (judges.includes("lc26")) meta.physicsLc26LapS = lapOf("lc26");
    }
    meta.brakingZones = zones.map((z) => ({ startS: r1(z.startS), endS: r1(z.endS), entryKmh: Math.round(z.entryKmh), minKmh: Math.round(z.minKmh) }));
    raw.metadata[key] = meta;
    writeFileSync2(path, JSON.stringify(raw));
    console.log(`Wrote ${path} (${changed ? "new line" : "line kept"}; ${zones.length} braking zones, model ${final.lapS.toFixed(3)} s)`);
  }
  await workers.close();
  progress.finish();
}
main().catch((e) => {
  console.error(e instanceof Error ? e.stack ?? e.message : e);
  process.exit(1);
});
