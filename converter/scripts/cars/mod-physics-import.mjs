import { createRequire as __lcCreateRequire } from "node:module";
import { existsSync as __lcExists } from "node:fs";
import { fileURLToPath as __lcFileURLToPath, pathToFileURL as __lcPathToFileURL } from "node:url";
import { dirname as __lcDirname, join as __lcJoin } from "node:path";
const require = __lcCreateRequire(import.meta.url);
const __lcRoot = (() => { let d = __lcDirname(__lcFileURLToPath(import.meta.url)); while (!__lcExists(__lcJoin(d, "converter.json")) && __lcDirname(d) !== d) d = __lcDirname(d); return d; })();
const __lcUrlOf = (rel) => __lcPathToFileURL(__lcJoin(__lcRoot, rel)).href;
import {
  ModData
} from "../_chunks/chunk-ZH5DIOW6.mjs";
import "../_chunks/chunk-LLF3GSFJ.mjs";
import {
  modBodyHeightM,
  modCornerStops
} from "../_chunks/chunk-M3KT3LUI.mjs";
import "../_chunks/chunk-P7V2EJ4H.mjs";

// scripts/cars/mod-physics-import.ts
var dir = process.argv[2];
if (!dir) {
  console.error("usage: npx tsx scripts/cars/mod-physics-import.ts <car or data folder>");
  process.exit(1);
}
var mod = new ModData(dir);
if (!mod.present) {
  console.error(`no car data in ${dir} (looked for car.ini in it, in its data/ folder and in its data.acd)`);
  process.exit(1);
}
var G = 9.81;
var DRIVELINE_EFFICIENCY = 0.92;
var out = [];
var p = (line = "") => out.push(line);
var n = (v, digits = 6) => Number.isFinite(v) ? String(Number(v.toPrecision(digits))) : "NaN /* TODO: not in the data */";
var lut = (points, indent = "  ") => `[
${points.map(([x, y]) => `${indent}  [${n(x)}, ${n(y)}],`).join("\n")}
${indent}]`;
var car = (sec, key) => mod.num("car.ini", sec, key);
var sus = (sec, key) => mod.num("suspensions.ini", sec, key);
var drv = (sec, key) => mod.num("drivetrain.ini", sec, key);
var eng = (sec, key) => mod.num("engine.ini", sec, key);
var tyr = (sec, key) => mod.num("tyres.ini", sec, key);
var mass = car("BASIC", "TOTALMASS");
var [boxW, boxH, boxL] = mod.vec("car.ini", "BASIC", "INERTIA");
var wheelbase = sus("BASIC", "WHEELBASE");
var frontShare = sus("BASIC", "CG_LOCATION");
var hubF = sus("FRONT", "HUB_MASS");
var hubR = sus("REAR", "HUB_MASS");
var sprungKg = mass - 2 * hubF - 2 * hubR;
var tank = mod.vec("car.ini", "FUELTANK", "POSITION");
function axle(name) {
  const share = name === "FRONT" ? frontShare : 1 - frontShare;
  const heave = `HEAVE_${name}`;
  const hasHeave = Number.isFinite(sus(heave, "SPRING_RATE"));
  const staticLoadN = sprungKg * G * share / 2;
  const stops = modCornerStops({
    staticLoadN,
    springRate: sus(name, "SPRING_RATE"),
    rodLength: sus(name, "ROD_LENGTH"),
    packerRange: sus(name, "PACKER_RANGE"),
    bumpStopUp: sus(name, "BUMPSTOP_UP"),
    bumpStopDn: sus(name, "BUMPSTOP_DN"),
    heave: hasHeave ? { springRate: sus(heave, "SPRING_RATE"), rodLength: sus(heave, "ROD_LENGTH"), packerRange: sus(heave, "PACKER_RANGE"), bumpStopUp: sus(heave, "BUMPSTOP_UP") } : void 0
  });
  const rate = tyr(name, "RATE") + (tyr(name, "PRESSURE_SPRING_GAIN") || 0) * ((tyr(name, "PRESSURE_IDEAL") || tyr(name, "PRESSURE_STATIC")) - tyr(name, "PRESSURE_STATIC"));
  const cornerN = staticLoadN + (name === "FRONT" ? hubF : hubR) * G;
  const bodyHeight = modBodyHeightM(tyr(name, "RADIUS"), cornerN / rate, sus(name, "BASEY"), stops.staticOffsetM);
  return { name, heave, hasHeave, stops, bodyHeight, strut: mod.text("suspensions.ini", name, "TYPE") === "STRUT" };
}
var front = axle("FRONT");
var rear = axle("REAR");
var cgHeight = front.bodyHeight + (rear.bodyHeight - front.bodyHeight) * (1 - frontShare);
p(`// Drafted by scripts/cars/mod-physics-import.ts from ${mod.text("car.ini", "INFO", "SCREEN_NAME") ?? "a car"}'s data.`);
p("// [spec] = taken from the data (file and key named); TODO = what the data does not state.");
p();
p("// ---- chassis");
p(`const MASS = ${n(mass)}; // [spec car.ini TOTALMASS] with driver, no fuel`);
p(`const WHEELBASE = ${n(wheelbase)}; // [spec suspensions.ini WHEELBASE]`);
p(`const FRONT_WEIGHT = ${n(frontShare)}; // [spec CG_LOCATION] share of the sprung weight on the front axle`);
p(`/** Equivalent box ${n(boxW)} \xD7 ${n(boxH)} \xD7 ${n(boxL)} m [spec car.ini INERTIA] */`);
p("const box = (a: number, b: number) => (MASS / 12) * (a * a + b * b);");
p("const chassis = {");
p("  totalMassKg: MASS,");
p("  frontWeightFraction: FRONT_WEIGHT,");
p("  wheelbase: WHEELBASE,");
p(`  trackWidthFront: ${n(sus("FRONT", "TRACK"))}, // [spec TRACK]`);
p(`  trackWidthRear: ${n(sus("REAR", "TRACK"))},`);
p(`  // Body ${n(front.bodyHeight * 1e3, 4)} mm up at the front axle, ${n(rear.bodyHeight * 1e3, 4)} mm at the rear [derived: BASEY, RADIUS, RATE, static offsets]`);
p(`  cgHeight: ${n(cgHeight, 4)},`);
p(`  inertia: { pitch: box(${n(boxH)}, ${n(boxL)}), roll: box(${n(boxW)}, ${n(boxH)}), yaw: box(${n(boxW)}, ${n(boxL)}) },`);
p(`  unsprungMassFront: ${n(hubF)}, // [spec HUB_MASS]`);
p(`  unsprungMassRear: ${n(hubR)},`);
if (tank.length === 3 && tank.every(Number.isFinite)) p(`  fuelTank: { y: ${n(tank[1])}, z: ${n(tank[2])} }, // [spec car.ini FUELTANK POSITION]`);
p(`  wheelInertiaFront: ${n(tyr("FRONT", "ANGULAR_INERTIA"))}, // [spec tyres.ini ANGULAR_INERTIA]`);
p(`  wheelInertiaRear: ${n(tyr("REAR", "ANGULAR_INERTIA"))},`);
p(`  maxRoadWheelDeg: ${n(car("CONTROLS", "STEER_LOCK"))} / ${n(car("CONTROLS", "STEER_RATIO"))}, // [spec STEER_LOCK, STEER_RATIO]`);
p("  // TODO ffbMechanicalTrailM: the kingpin trail the solver reports");
p("};");
p(`// Ride-height pickups [spec car.ini RIDE]: ${n((front.bodyHeight + car("RIDE", "PICKUP_FRONT_HEIGHT")) * 1e3, 4)} mm front, ${n((rear.bodyHeight + car("RIDE", "PICKUP_REAR_HEIGHT")) * 1e3, 4)} mm rear off the ground at rest`);
p();
p("// ---- engine and driveline");
p(`const DRIVELINE_EFFICIENCY = ${DRIVELINE_EFFICIENCY}; // this sim's; the data's torque is after the driveline`);
p(`/** Torque after the driveline (rpm \u2192 Nm) [spec power.lut] */`);
p(`const WHEEL_TORQUE: [number, number][] = ${lut(mod.lut("power.lut"), "")};`);
p("const POWER_CURVE = WHEEL_TORQUE.map(([rpm, nm]) => [rpm, ((nm / DRIVELINE_EFFICIENCY) * rpm * Math.PI) / 30 / 1000] as const);");
p("const engine = {");
p("  powerCurve: POWER_CURVE,");
p(`  // Linear overrun torque [spec engine.ini COAST_REF]`);
p(`  coastCurve: [[0, 0], [${n(eng("COAST_REF", "RPM"))}, ${n(eng("COAST_REF", "TORQUE"))}]],`);
if (mod.has("throttle.lut")) p(`  throttleResponseCurve: ${lut(mod.lut("throttle.lut").map(([x, y]) => [x / 100, y / 100]))}, // [spec throttle.lut]`);
p(`  idleRpm: ${n(eng("ENGINE_DATA", "MINIMUM"))}, // [spec MINIMUM]`);
p(`  inertia: ${n(eng("ENGINE_DATA", "INERTIA") + (drv("GEARBOX", "INERTIA") || 0))}, // engine + gearbox [spec INERTIA]`);
p(`  limiterCutS: ${n(1 / eng("ENGINE_DATA", "LIMITER_HZ"))}, // one cycle of the limiter, as verify-mod-parity checks it [spec LIMITER_HZ]`);
p("};");
var gears = Array.from({ length: drv("GEARS", "COUNT") }, (_, i) => drv("GEARS", `GEAR_${i + 1}`));
var cutS = Math.max(drv("GEARBOX", "CHANGE_UP_TIME") || 0, drv("GEARBOX", "AUTO_CUTOFF_TIME") || 0) / 1e3;
p("const gearbox = {");
p(`  ratios: [${gears.map((g) => n(g)).join(", ")}], // [spec drivetrain.ini GEARS]`);
p(`  reverse: ${n(Math.abs(drv("GEARS", "GEAR_R")))},`);
p(`  finalDrive: ${n(drv("GEARS", "FINAL"))},`);
p(`  shiftTimeS: ${n(cutS)}, // the longer of the change and the ignition cut [spec CHANGE_UP_TIME, AUTO_CUTOFF_TIME]`);
p(`  downshiftTimeS: ${n(drv("GEARBOX", "CHANGE_DN_TIME") / 1e3)}, // [spec CHANGE_DN_TIME]`);
p("  shiftTorqueFraction: 0, // TODO: torque kept through a shift");
p("  efficiency: DRIVELINE_EFFICIENCY,");
p(`  gears: { redline_rpm: ${n(eng("ENGINE_DATA", "LIMITER"))}, upshift_rpm: ${n(drv("AUTO_SHIFTER", "UP"))}, downshift_rpm: ${n(drv("AUTO_SHIFTER", "DOWN"))}, brake_downshift_rpm: NaN /* TODO */ },`);
p("};");
p(`const clutch = { maxTorqueNm: ${n(drv("CLUTCH", "MAX_TORQUE"))}, biteRpm: ${n(drv("AUTOCLUTCH", "MIN_RPM"))}, lockRpm: ${n(drv("AUTOCLUTCH", "MAX_RPM"))} }; // [spec CLUTCH, AUTOCLUTCH]`);
var traction = mod.text("drivetrain.ini", "TRACTION", "TYPE") ?? "RWD";
if (traction === "AWD2") {
  const awd = (key) => drv("AWD2", key);
  p("// AWD2: the rear diff and the centre coupling to the fronts (`CarPhysicsConfig.awd`) [spec AWD2]");
  p("const differential = {");
  p("  type: 'LSD_Ramp',");
  p(`  settings: { power: ${n(awd("REAR_DIFF_POWER"))}, coast: ${n(awd("REAR_DIFF_COAST"))}, preload: ${n(awd("REAR_DIFF_PRELOAD"))}, friction_faces: 1, power_ramp_deg: 45, coast_ramp_deg: 45 }, // [spec REAR_DIFF_*]`);
  p("};");
  p("const awd = {");
  p(`  centre: { rampNmPerRadS: ${n(awd("CENTRE_RAMP_TORQUE"))}, maxTorqueNm: ${n(awd("CENTRE_MAX_TORQUE"))} }, // [spec CENTRE_RAMP_TORQUE, CENTRE_MAX_TORQUE]`);
  p(`  secondaryDiff: { power: ${n(awd("FRONT_DIFF_POWER"))}, coast: ${n(awd("FRONT_DIFF_COAST"))}, preload: ${n(awd("FRONT_DIFF_PRELOAD"))}, friction_faces: 1, power_ramp_deg: 45, coast_ramp_deg: 45 }, // [spec FRONT_DIFF_*]`);
  p("};");
} else {
  p(`// ${traction}: ${traction === "AWD" ? "TODO: AWD (a centre differential) has no model here; " : ""}set drivenAxle: 'front' for a front-driven car`);
  p("const differential = {");
  p("  type: 'LSD_Ramp',");
  p(`  settings: { power: ${n(drv("DIFFERENTIAL", "POWER"))}, coast: ${n(drv("DIFFERENTIAL", "COAST"))}, preload: ${n(drv("DIFFERENTIAL", "PRELOAD"))}, friction_faces: 1, power_ramp_deg: 45, coast_ramp_deg: 45 }, // [spec DIFFERENTIAL]`);
  p("};");
}
var handbrake = mod.num("brakes.ini", "DATA", "HANDBRAKE_TORQUE");
p(
  `const brakes = { maxTorqueNm: ${n(mod.num("brakes.ini", "DATA", "MAX_TORQUE"))}, front_bias: ${n(mod.num("brakes.ini", "DATA", "FRONT_SHARE"))}, ${handbrake > 0 ? `handbrakeTorqueNm: ${n(handbrake)}, ` : ""}ebbStep: ${n((mod.num("brakes.ini", "DATA", "ADJUST_STEP") || 0.5) / 100)}, brakeByWire: false }; // [spec brakes.ini] TODO discMaterial`
);
p();
p("// ---- suspension (rates at the wheel; stops as gaps from static ride)");
var KEYS = ["WBCAR_TOP_FRONT", "WBCAR_TOP_REAR", "WBCAR_BOTTOM_FRONT", "WBCAR_BOTTOM_REAR", "WBTYRE_TOP", "WBTYRE_BOTTOM", "WBCAR_STEER", "WBTYRE_STEER"];
for (const a of [front, rear]) {
  const s = (key) => sus(a.name, key);
  const st = a.stops;
  const packerFirst = st.packerGapM <= st.bumpStopGapM;
  const together = Math.abs(st.packerGapM - st.bumpStopGapM) < 1e-4;
  const stopRate = a.strut ? 5e5 : s("BUMP_STOP_RATE");
  const first = together ? s("BUMP_STOP_RATE") + stopRate : packerFirst ? s("BUMP_STOP_RATE") : stopRate;
  const second = packerFirst ? stopRate : s("BUMP_STOP_RATE");
  p(`const ${a.name.toLowerCase()}Suspension = {`);
  p(`  type: '${a.strut ? "SuspensionType_Strut" : "SuspensionType_DoubleWishbone"}', // [spec TYPE]`);
  p(`  staticCamber: ${n(s("STATIC_CAMBER"))}, // [spec STATIC_CAMBER]`);
  p(`  springs: { wheel_rate: ${n(s("SPRING_RATE"))}, helper_rate: 0, helper_range: 0 }, // [spec SPRING_RATE]${s("PROGRESSIVE_SPRING_RATE") ? " TODO: the data has a progressive rate this model does not" : ""}`);
  p(`  arb: ${n(sus("ARB", a.name))}, // [spec ARB]`);
  p(`  // Static ride sits ${n(st.staticOffsetM * 1e3, 3)} mm into the travel from the design position [derived ROD_LENGTH, SPRING_RATE]`);
  p(
    `  bumpStop: { range: ${n(Math.min(st.packerGapM, st.bumpStopGapM), 4)}, rate: ${n(first)}, progression: 0` + (together ? "" : `, hardStop: { range: ${n(Math.max(st.packerGapM, st.bumpStopGapM), 4)}, rate: ${n(second)} }`) + " }, // [spec PACKER_RANGE, BUMPSTOP_UP, BUMP_STOP_RATE]"
  );
  p(`  droopTravel: ${n(st.droopM, 4)}, // [spec BUMPSTOP_DN]`);
  if (a.hasHeave) {
    const h = (key) => sus(a.heave, key);
    const packerNearer = st.heavePackerGapM <= st.heaveBumpStopGapM;
    p(
      `  heave: { rate: ${n(h("SPRING_RATE"))}, gap: 0, packerGap: ${n(Math.min(st.heavePackerGapM, st.heaveBumpStopGapM), 4)}, packerRate: ${n(packerNearer ? h("BUMP_STOP_RATE") : 5e5)}, progressiveRate: ${n(h("PROGRESSIVE_SPRING_RATE") || 0)} }, // [spec ${a.heave}]`
    );
  } else {
    p("  heave: { rate: 0, gap: 1, packerGap: 1, packerRate: 0 },");
  }
  p("  // [x inboard, y up, z forward] from the wheel centre [spec]");
  p("  hardpoints: [");
  for (const key of KEYS) {
    const strutKey = a.strut && key === "WBTYRE_TOP" ? "STRUT_CAR" : a.strut && key === "WBTYRE_BOTTOM" ? "STRUT_TYRE" : key;
    const v = mod.vec("suspensions.ini", a.name, strutKey);
    p(v.length === 3 && v.every(Number.isFinite) ? `    [${v.map((x) => n(x)).join(", ")}], // ${strutKey}` : `    [NaN, NaN, NaN], // TODO ${key}: a strut has no upper arm; use a long virtual one square to the strut`);
  }
  p("  ],");
  p("  // TODO camberGainKinematic, rollCentreHeight: what the kinematic solver gives on these points");
  p("};");
  p(
    `const ${a.name.toLowerCase()}Dampers = { base: { slow_bump: ${n(s("DAMP_BUMP"))}, fast_bump: ${n(s("DAMP_FAST_BUMP"))}, slow_rebound: ${n(s("DAMP_REBOUND"))}, fast_rebound: ${n(s("DAMP_FAST_REBOUND"))} }, fastThresholdMs: ${n(s("DAMP_FAST_BUMPTHRESHOLD"))}, fastReboundThresholdMs: ${n(s("DAMP_FAST_REBOUNDTHRESHOLD"))}` + (a.hasHeave ? `, heave: { slow_bump: ${n(sus(a.heave, "DAMP_BUMP"))}, fast_bump: ${n(sus(a.heave, "DAMP_FAST_BUMP"))}, slow_rebound: ${n(sus(a.heave, "DAMP_REBOUND"))}, fast_rebound: ${n(sus(a.heave, "DAMP_FAST_REBOUND"))} }, heaveFastThresholdMs: ${n(sus(a.heave, "DAMP_FAST_BUMPTHRESHOLD"))}, heaveFastReboundThresholdMs: ${n(sus(a.heave, "DAMP_FAST_REBOUNDTHRESHOLD"))}` : "") + " }; // [spec DAMP_*]"
  );
}
p();
p("// ---- tyres (one block per compound and axle; the rear goes in `rearOverride` where it differs)");
var version = mod.num("tyres.ini", "HEADER", "VERSION");
var loadScaled = mod.num("tyres.ini", "VIRTUALKM", "USE_LOAD") === 1;
for (const name of mod.sections("tyres.ini").filter((s) => /^(FRONT|REAR)(_\d+)?$/.test(s))) {
  const t = (key) => tyr(name, key);
  const thermal = `THERMAL_${name}`;
  p(`// ${name}: ${mod.text("tyres.ini", name, "NAME") ?? ""} (${mod.text("tyres.ini", name, "SHORT_NAME") ?? ""})`);
  p(`const tyre_${name} = {`);
  p(
    `  geometry: { width: ${n(t("WIDTH"))}, radius: ${n(t("RADIUS"))}, rimRadius: ${n(t("RIM_RADIUS"))}, verticalRateScale: 1` + (Number.isFinite(t("RADIUS_ANGULAR_K")) ? `, radiusGrowthPerRadS: ${n(t("RADIUS_ANGULAR_K") / 1e3)}` : "") + " }, // [spec WIDTH, RADIUS, RIM_RADIUS, RADIUS_ANGULAR_K]"
  );
  p("  modelData: {");
  p("    curve: 'brush',");
  p(`    friction_limit_angle: ${n(t("FRICTION_LIMIT_ANGLE"))}, // [spec FRICTION_LIMIT_ANGLE]`);
  if (version >= 10) {
    p(`    Fz0: ${n(t("FZ0"))}, lsExpY: ${n(t("LS_EXPY"))}, lsExpX: ${n(t("LS_EXPX"))}, // [spec FZ0, LS_EXPY, LS_EXPX]`);
    const dy = mod.lutOf("tyres.ini", name, "DY_CURVE");
    const dx = mod.lutOf("tyres.ini", name, "DX_CURVE");
    if (dy.length) p(`    dyCurve: ${lut(dy, "    ")}, // [spec DY_CURVE] peak \u03BC against load (N)`);
    if (dx.length) p(`    dxCurve: ${lut(dx, "    ")}, // [spec DX_CURVE]`);
    if (!dy.length) p(`    Dy0: ${n(t("DY_REF"))}, Dx0: ${n(t("DX_REF"))}, // [spec DY_REF, DX_REF]`);
    p(`    peakSlipLoadGain: ${n(t("FLEX_GAIN"))}, peakSlipPressureGain: ${n(t("PRESSURE_FLEX_GAIN"))}, // [spec FLEX_GAIN, PRESSURE_FLEX_GAIN]`);
    p(`    combinedExponent: ${n(t("COMBINED_FACTOR") || 2)}, longStiffnessMult: ${n(t("CX_MULT") || 1)}, // [spec COMBINED_FACTOR, CX_MULT]`);
    p(`    use_slip_falloff: true, falloff_level: ${n(t("FALLOFF_LEVEL"))}, falloff_slope: ${n(t("FALLOFF_SPEED"))}, // [spec FALLOFF_LEVEL, FALLOFF_SPEED]`);
    const sigma = Math.tan(t("FRICTION_LIMIT_ANGLE") * Math.PI / 180) / (t("CX_MULT") || 1);
    p(`    slip_ratio_limit: ${n(sigma / (1 - sigma), 3)}, // [derived] slip ratio at the peak of the drive force`);
    p(`    brakeDxMod: ${n(t("BRAKE_DX_MOD") || 0)}, // [spec BRAKE_DX_MOD]`);
  } else {
    p(`    // An older tyre data version: \u03BC = DY0 + DY1 per 2000 N of load [spec DY0 ${n(t("DY0"))} / DY1 ${n(t("DY1"))}, DX0 ${n(t("DX0"))} / DX1 ${n(t("DX1"))}]`);
    p(`    dyCurve: ${lut([0, 1e3, 2e3, 3e3, 4e3, 5e3, 6e3, 8e3, 1e4].map((fz) => [fz, Math.max(0.5, t("DY0") + t("DY1") * fz / 2e3)]), "    ")},`);
    p(`    dxCurve: ${lut([0, 1e3, 2e3, 3e3, 4e3, 5e3, 6e3, 8e3, 1e4].map((fz) => [fz, Math.max(0.5, t("DX0") + t("DX1") * fz / 2e3)]), "    ")},`);
    p(`    curveFullness: ${n(t("XMU"))}, // [spec XMU]`);
    p("    peakSlipLoadRefN: 2000, // TODO peakSlipLoadGain: the peak angle's growth per 2 kN, from FLEX");
    p("    longStiffnessMult: 1, use_slip_falloff: false, falloff_level: 1, falloff_slope: 0, // no falloff in this data version");
    p("    // TODO Dy0, Dx0, lsExpY, lsExpX, Fz0 at the static corner load; slip_ratio_limit");
  }
  p(`    speedSensitivity: ${n(t("SPEED_SENSITIVITY"))}, // [spec SPEED_SENSITIVITY]`);
  p(`    relaxationLengthX: ${n(t("RELAXATION_LENGTH"))}, relaxationLengthY: ${n(t("RELAXATION_LENGTH"))}, // [spec RELAXATION_LENGTH]`);
  p(
    `    rollingResistance: ${n(t("ROLLING_RESISTANCE_0") / 1e3)}, rollingResistanceSpeedSq: ${n(t("ROLLING_RESISTANCE_1") / 1e3)}, rollingResistanceSlipGain: ${n(t("ROLLING_RESISTANCE_SLIP") / 1e3)}, // [spec ROLLING_RESISTANCE_0 / _1 / _SLIP]`
  );
  p(`    verticalDamping: ${n(t("DAMP"))}, // [spec DAMP]`);
  p("    // pKy2 is unused by a brush tyre");
  p("  },");
  p("  pressureData: {");
  p(`    optimalPsi: ${n(t("PRESSURE_IDEAL"))}, // [spec PRESSURE_IDEAL]`);
  const pStatic = t("PRESSURE_STATIC");
  p(`    // RATE ${n(t("RATE"))} N/m at the ${n(pStatic)} psi static pressure + ${n(t("PRESSURE_SPRING_GAIN"))} N/m per psi [spec]`);
  p(`    pressureSpringCurve: ${lut([pStatic - 10, pStatic, t("PRESSURE_IDEAL"), t("PRESSURE_IDEAL") + 10].map((psi) => [psi, Math.round(t("RATE") + t("PRESSURE_SPRING_GAIN") * (psi - pStatic))]), "    ")},`);
  p(`    pressureRollingGain: ${n(t("PRESSURE_RR_GAIN"))}, pressureGripLossPerPsi: ${n(t("PRESSURE_D_GAIN"))}, // [spec PRESSURE_RR_GAIN, PRESSURE_D_GAIN]`);
  p("    // TODO coldRefC: blankets or garage temperature");
  p("  },");
  p(`  camberData: { camberGain: ${n(t("CAMBER_GAIN"))}, dcamber0: ${n(t("DCAMBER_0"))}, dcamber1: ${n(t("DCAMBER_1"))} }, // [spec CAMBER_GAIN, DCAMBER_0, DCAMBER_1]`);
  const perf = mod.lutOf("tyres.ini", thermal, "PERFORMANCE_CURVE");
  if (perf.length) p(`  thermalPerformanceCurve: ${lut(perf)}, // [spec ${thermal} PERFORMANCE_CURVE] grip against temperature (\xB0C)`);
  const tread = (key) => mod.num("tyres.ini", thermal, key);
  if (Number.isFinite(tread("GRAIN_GAIN"))) p(`  tread: { grainGain: ${n(tread("GRAIN_GAIN"))}, grainGamma: ${n(tread("GRAIN_GAMMA"))}, blisterGain: ${n(tread("BLISTER_GAIN"))}, blisterGamma: ${n(tread("BLISTER_GAMMA"))} }, // [spec ${thermal}]`);
  const wear = mod.lutOf("tyres.ini", name, "WEAR_CURVE");
  if (wear.length) p(`  wear: { curve: ${lut(wear)}${loadScaled ? ", loadScaled: true" : ""} }, // [spec WEAR_CURVE${loadScaled ? ", VIRTUALKM USE_LOAD" : ""}] grip (% of new) against km slid`);
  p("  // TODO thermalData heat capacities and cooling (this sim's own model), optimalTempC (the curve's 100 % span)");
  p("};");
}
p();
p("// ---- aero (each element: area, position behind / ahead of the CG, angle, tables with their gains folded in)");
for (const sec of mod.sections("aero.ini").filter((s) => /^WING_\d+$/.test(s))) {
  const a = (key) => mod.num("aero.ini", sec, key);
  const pos = mod.vec("aero.ini", sec, "POSITION");
  const scale = (points, k) => points.map(([x, y]) => [x, y * k]);
  const cl = scale(mod.lutOf("aero.ini", sec, "LUT_AOA_CL"), a("CL_GAIN"));
  const cd = scale(mod.lutOf("aero.ini", sec, "LUT_AOA_CD"), a("CD_GAIN"));
  p(`// ${sec}: ${mod.text("aero.ini", sec, "NAME") ?? ""}, ${n(pos[1])} m above the CG`);
  p(`const aero_${sec} = {`);
  p(`  area: ${n(a("CHORD") * a("SPAN"))}, positionZ: ${n(pos[2])}, angleDeg: ${n(a("ANGLE"))}, // [spec CHORD \xD7 SPAN, POSITION, ANGLE]`);
  p(`  lutAOA_CL: ${lut(cl)}, // [spec LUT_AOA_CL \xD7 CL_GAIN ${n(a("CL_GAIN"))}]`);
  p(`  lutAOA_CD: ${lut(cd)}, // [spec LUT_AOA_CD \xD7 CD_GAIN ${n(a("CD_GAIN"))}]`);
  const ghCl = mod.lutOf("aero.ini", sec, "LUT_GH_CL");
  const ghCd = mod.lutOf("aero.ini", sec, "LUT_GH_CD");
  if (ghCl.length) p(`  lutGH_CL_mult: ${lut(ghCl)}, // [spec LUT_GH_CL] against the element's own height: move it by the element's height below its pickup`);
  if (ghCd.length) p(`  lutGH_CD_mult: ${lut(ghCd)}, // [spec LUT_GH_CD]`);
  p(`  // YAW_CL_GAIN ${n(a("YAW_CL_GAIN"))}: CL \xD7 (1 + gain \xD7 |yaw| in radians), as a table`);
  p("};");
}
if (mod.has("electronics.ini")) {
  const e = (sec, key) => mod.num("electronics.ini", sec, key);
  p();
  p("// ---- electronics [spec electronics.ini]");
  if (e("ABS", "PRESENT") === 1) p(`// ABS: ${n(e("ABS", "SLIP_RATIO_LIMIT"))} slip, ${n(e("ABS", "RATE_HZ"))} Hz`);
  if (e("TRACTION_CONTROL", "PRESENT") === 1) p(`// TC: ${n(e("TRACTION_CONTROL", "SLIP_RATIO_LIMIT"))} slip, ${n(e("TRACTION_CONTROL", "RATE_HZ"))} Hz, off under ${n(e("TRACTION_CONTROL", "MIN_SPEED_KMH"))} km/h`);
}
console.log(out.join("\n"));
