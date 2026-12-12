import { createRequire as __lcCreateRequire } from "node:module";
import { existsSync as __lcExists } from "node:fs";
import { fileURLToPath as __lcFileURLToPath, pathToFileURL as __lcPathToFileURL } from "node:url";
import { dirname as __lcDirname, join as __lcJoin } from "node:path";
const require = __lcCreateRequire(import.meta.url);
const __lcRoot = (() => { let d = __lcDirname(__lcFileURLToPath(import.meta.url)); while (!__lcExists(__lcJoin(d, "converter.json")) && __lcDirname(d) !== d) d = __lcDirname(d); return d; })();
const __lcUrlOf = (rel) => __lcPathToFileURL(__lcJoin(__lcRoot, rel)).href;
import {
  createFlatTestTrack
} from "../../_chunks/chunk-HRPPP5UL.mjs";
import {
  ffbWords,
  fitFfbReference,
  withFfbReference
} from "../../_chunks/chunk-2ITQ4H4Z.mjs";
import {
  classOption,
  classSoundCar
} from "../../_chunks/chunk-BZBSHHEN.mjs";
import {
  packageCar
} from "../../_chunks/chunk-Y7WLNMHC.mjs";
import {
  SD_DATA_DIR,
  fetchSdCar,
  fetchedSource,
  plainFileName,
  readPins,
  sdCategoryFile,
  sdSharedFile
} from "../../_chunks/chunk-7BN3REGJ.mjs";
import {
  authorLine,
  carriedName,
  creditLicence,
  decodeText,
  isShareable,
  licenceTextFiles,
  mergeNames,
  mergeReadings,
  readLicenceEntry,
  readLicenceText,
  statementFiles,
  statementParts,
  xmlLeadingComments
} from "../../_chunks/chunk-NBUOI2H2.mjs";
import {
  PACKAGE_USAGE,
  importTarget,
  localIdFrom,
  packageCredit,
  packageIdFrom,
  parseImportArgs
} from "../../_chunks/chunk-DKAFSABB.mjs";
import {
  MOD_CAR_CLASSES,
  MOD_PHYSICS_FORMAT,
  REPO_ROOT,
  modSimProfile,
  report,
  runPython
} from "../../_chunks/chunk-MLVZYGDU.mjs";
import {
  loadGlbGeometry
} from "../../_chunks/chunk-4UKR5ZUR.mjs";
import {
  VEHICLE_MODELS
} from "../../_chunks/chunk-OA57P4JC.mjs";
import {
  F12026CarSim
} from "../../_chunks/chunk-KHJ6GSIE.mjs";
import {
  getActiveTrackData
} from "../../_chunks/chunk-GYIERVA6.mjs";
import "../../_chunks/chunk-UAJMXFLH.mjs";
import "../../_chunks/chunk-64VMYLPK.mjs";
import "../../_chunks/chunk-5HIUSGH6.mjs";
import "../../_chunks/chunk-M3KT3LUI.mjs";
import "../../_chunks/chunk-P7V2EJ4H.mjs";

// scripts/mods/importers/sd-car.ts
import { spawnSync } from "node:child_process";
import { existsSync, mkdtempSync, readdirSync, readFileSync as readFileSync2, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join, resolve, sep } from "node:path";

// scripts/mods/lib/aero-fit.ts
var DT = 1 / 120;
var isRecord = (v) => typeof v === "object" && v !== null && !Array.isArray(v);
function measureAero(profile, speed = 50) {
  const pad = createFlatTestTrack(2e4);
  const car = new F12026CarSim(pad, null, profile);
  car.assistPreset = "pro";
  car.autoGearbox = true;
  car.teleportToDistance(500, speed, 0);
  let integ = 0.5;
  const sum = { front: 0, rear: 0, drag: 0 };
  let n = 0;
  for (let t = 0; t < 4; t += DT) {
    const e = speed - car.vxMs;
    integ = Math.min(1, Math.max(0, integ + 0.3 * e * DT));
    const throttle = Math.min(1, Math.max(0, integ + 0.4 * e));
    car.step(DT, { throttle, brake: 0, analogSteer: Math.max(-0.2, Math.min(0.2, -0.08 * car.lateralOffsetM - 0.15 * car.yawRateRadS)) });
    if (t > 2.5) {
      const v2 = Math.max(1, car.vxMs * car.vxMs);
      const tel = car.telemetry;
      sum.front += tel.frontDownforceN / v2;
      sum.rear += tel.rearDownforceN / v2;
      sum.drag += tel.dragN / v2;
      n++;
    }
  }
  return { front: sum.front / n, rear: sum.rear / n, drag: sum.drag / n };
}
function deepMerge(a, b) {
  const out = { ...a };
  for (const [k, v] of Object.entries(b)) out[k] = isRecord(v) && isRecord(a[k]) ? deepMerge(a[k], v) : v;
  return out;
}
function withAero(patch, aero) {
  return deepMerge(patch, { config: { aero } });
}
function fitAero(base, patch, targets, profileOf, speed = 50) {
  const a = base.config.aero;
  const rho = a.airDensity;
  const q = 0.5 * rho;
  const notes = [];
  const isFront = (w) => w.positionZ > 0;
  const run = (aero2) => measureAero(profileOf(withAero(patch, aero2)), speed);
  if (!a.rhMap) {
    const scaled = (kF2, kR2) => ({
      wings: a.wings.map((w) => ({ area: w.area * (isFront(w) ? kF2 : kR2) })),
      front_lift: a.front_lift * kF2,
      rear_lift: a.rear_lift * kR2
    });
    const m00 = run(scaled(0, 0));
    const m10 = run(scaled(1, 0));
    const m01 = run(scaled(0, 1));
    const a11 = m10.front - m00.front;
    const a12 = m01.front - m00.front;
    const a21 = m10.rear - m00.rear;
    const a22 = m01.rear - m00.rear;
    const b1 = targets.front - m00.front;
    const b2 = targets.rear - m00.rear;
    const det = a11 * a22 - a12 * a21;
    let kF = Math.abs(det) > 1e-9 ? (b1 * a22 - a12 * b2) / det : 0;
    let kR = Math.abs(det) > 1e-9 ? (a11 * b2 - a21 * b1) / det : 0;
    kF = Math.max(0, kF);
    kR = Math.max(0, kR);
    const aero2 = scaled(kF, kR);
    const front = m00.front + kF * a11 + kR * a12;
    const rear = m00.rear + kF * a21 + kR * a22;
    aero2.front_lift = aero2.front_lift + (targets.front - front) / q;
    aero2.rear_lift = aero2.rear_lift + (targets.rear - rear) / q;
    const drag = m00.drag + kF * (m10.drag - m00.drag) + kR * (m01.drag - m00.drag);
    let body = a.drag + (targets.drag - drag) / q;
    if (body < 0) {
      const over = targets.drag > 0 ? ` (${(-body * q / targets.drag * 100).toFixed(0)} % over)` : "";
      notes.push(`the base's wings drag more than the car does at its downforce: the body's drag at 0${over}`);
      body = 0;
    }
    aero2.drag = body;
    return { aero: aero2, measured: run(aero2), notes };
  }
  const map = a.rhMap;
  const total = targets.front + targets.rear;
  const share = total !== 0 ? targets.front / total : 0.5;
  let k = total > 0 ? 1 : 0;
  let shift = 0;
  let kd = targets.drag > 0 ? 1 : 0;
  let aero = {};
  let m = run(aero);
  for (let i = 0; i < 4; i++) {
    const got = m.front + m.rear;
    if (Math.abs(got) > 1e-6 && total > 0) k *= total / got;
    if (got > 1e-6) shift += share - m.front / got;
    if (m.drag > 1e-6) kd *= targets.drag / m.drag;
    k = Math.max(0, k);
    kd = Math.max(0, kd);
    aero = {
      wings: a.wings.map((w) => ({ area: w.area * k })),
      rhMap: {
        clA: map.clA * k,
        cdA: map.cdA * kd,
        balance: map.balance.map((row) => row.map((b) => Math.min(0.95, Math.max(0.05, b + shift))))
      }
    };
    m = run(aero);
  }
  if (total <= 0) notes.push("the car makes lift overall: the map's downforce at 0");
  if (targets.drag <= 0) notes.push("the car states no drag: the map's drag at 0");
  return { aero, measured: m, notes };
}

// scripts/mods/lib/car-sanity.ts
var DT2 = 1 / 120;
var SPIN_SLIP_RAD = 0.35;
var KMH = 3.6;
var slipOf = (c) => Math.abs(Math.atan2(c.vyMs, Math.max(1, Math.abs(c.vxMs))));
var finiteState = (c) => [c.vxMs, c.vyMs, c.yawRateRadS, c.lateralOffsetM, c.sMeters].every(Number.isFinite);
var STRAIGHT = 0;
function driveSanity(profile, limits, circuit, assists = "semi_pro") {
  const problems = [];
  for (const [k, v] of Object.entries(limits)) if (!Number.isFinite(v)) throw new Error(`driveSanity: the limit ${k} is ${v}, not a finite number`);
  const pad = createFlatTestTrack(4e4);
  const car = new F12026CarSim(pad, null, profile);
  car.assistPreset = assists;
  car.autoGearbox = true;
  car.autoClutch = true;
  car.teleportToDistance(200, 0, 0);
  let t = 0;
  let zeroTo100S = null;
  let maxSlip = 0;
  let maxDrift = 0;
  let spun = false;
  let plateauV = 0;
  let plateauT = 0;
  let broke = false;
  while (t < 240) {
    car.step(DT2, { throttle: 1, brake: 0, analogSteer: STRAIGHT });
    t += DT2;
    if (!finiteState(car)) {
      problems.push(`its simulation stopped being numbers (NaN or infinite) ${t.toFixed(2)} s into the run up the straight`);
      broke = true;
      break;
    }
    const v = car.vxMs * KMH;
    if (zeroTo100S === null && v >= 100) zeroTo100S = t;
    maxSlip = Math.max(maxSlip, slipOf(car));
    maxDrift = Math.max(maxDrift, Math.abs(car.lateralOffsetM));
    if (slipOf(car) > SPIN_SLIP_RAD) {
      spun = true;
      break;
    }
    if (v > plateauV + 0.5) {
      plateauV = v;
      plateauT = t;
    } else if (t - plateauT > 8) break;
  }
  const topSpeedKmh = broke ? 0 : car.vxMs * KMH;
  if (spun) problems.push(`it spun under power on a straight, at ${topSpeedKmh.toFixed(0)} km/h`);
  if (!spun && maxDrift > 25) problems.push(`it pulled ${maxDrift.toFixed(1)} m off its line under power on a straight`);
  if (!spun && topSpeedKmh < limits.minTopSpeedKmh) problems.push(`top speed ${topSpeedKmh.toFixed(0)} km/h, under the ${limits.minTopSpeedKmh} km/h it should reach`);
  if (!spun && topSpeedKmh > limits.maxTopSpeedKmh) problems.push(`top speed ${topSpeedKmh.toFixed(0)} km/h, over the ${limits.maxTopSpeedKmh} km/h it could reach`);
  const brake = () => {
    const s0 = car.sMeters;
    let s100 = null;
    for (let tb = 0; tb < 60; tb += DT2) {
      if (s100 === null && car.vxMs * KMH <= 100) s100 = car.sMeters;
      car.step(DT2, { throttle: 0, brake: 1, analogSteer: STRAIGHT });
      if (!finiteState(car)) {
        problems.push("its simulation stopped being numbers (NaN or infinite) under braking");
        return { fromTop: null, from100: null };
      }
      maxSlip = Math.max(maxSlip, slipOf(car));
      if (slipOf(car) > SPIN_SLIP_RAD) {
        problems.push("it spun under braking on a straight");
        return { fromTop: null, from100: null };
      }
      if (car.vxMs < 0.3) return { fromTop: car.sMeters - s0, from100: s100 === null ? null : car.sMeters - s100 };
    }
    problems.push("it didn't stop within a minute of full braking");
    return { fromTop: null, from100: null };
  };
  const stops = spun || broke ? { fromTop: null, from100: null } : brake();
  if (stops.from100 !== null && stops.from100 > limits.maxStop100M) problems.push(`it took ${stops.from100.toFixed(0)} m to stop from 100 km/h (at most ${limits.maxStop100M} m)`);
  const result = {
    ok: false,
    problems,
    topSpeedKmh,
    zeroTo100S,
    stop100M: stops.from100,
    stopFromTopM: stops.fromTop,
    maxSlipDeg: maxSlip * 180 / Math.PI,
    maxDriftM: maxDrift
  };
  if (circuit) {
    const lapCar = new F12026CarSim(circuit.track, circuit.root, profile);
    lapCar.assistPreset = assists;
    lapCar.aiAutopilot = true;
    lapCar.resetToStartGrid(false);
    let lapSlip = 0;
    let offTrack = 0;
    let lapSpun = false;
    let laps = 0;
    let timeS = null;
    for (let tl = 0; tl < 900 && laps < 2; tl += DT2) {
      lapCar.step(DT2, {});
      if (!finiteState(lapCar)) {
        problems.push(`its simulation stopped being numbers (NaN or infinite) ${tl.toFixed(1)} s into the autopilot's lap`);
        break;
      }
      const tel = lapCar.telemetry;
      if (tel.offTrack) offTrack += DT2;
      lapSlip = Math.max(lapSlip, slipOf(lapCar));
      if (slipOf(lapCar) > SPIN_SLIP_RAD && lapCar.vxMs > 5) lapSpun = true;
      if (tel.lapCount > laps) {
        laps = tel.lapCount;
        if (laps === 2) timeS = tel.lastLapTimeMs === null || !Number.isFinite(tel.lastLapTimeMs) ? null : tel.lastLapTimeMs / 1e3;
      }
    }
    result.lap = { timeS, offTrackS: offTrack, maxSlipDeg: lapSlip * 180 / Math.PI, spun: lapSpun };
    if (timeS === null) problems.push("it didn't finish a lap on the autopilot within 15 minutes");
    if (lapSpun) problems.push("it spun on the autopilot's lap");
  }
  const measured = [result.topSpeedKmh, result.maxSlipDeg, result.maxDriftM, result.zeroTo100S ?? 0, result.stop100M ?? 0, result.stopFromTopM ?? 0];
  if (!broke && !measured.every(Number.isFinite)) problems.push("a measurement of the drive isn't a finite number");
  result.ok = problems.length === 0;
  return result;
}

// scripts/lib/sd-params.ts
import { readFileSync } from "node:fs";
var newSection = (name) => ({ name, attrs: /* @__PURE__ */ new Map(), sections: /* @__PURE__ */ new Map() });
var XML_ENTITIES = { amp: "&", lt: "<", gt: ">", quot: '"', apos: "'" };
var unescape = (s) => s.replace(
  /&(#x[0-9a-f]+|#\d+|\w+);/gi,
  (m, e) => e[0] === "#" ? String.fromCodePoint(e[1] === "x" || e[1] === "X" ? parseInt(e.slice(2), 16) : parseInt(e.slice(1), 10)) : XML_ENTITIES[e] ?? m
);
var numOf = (s) => {
  if (/^\s*[+-]?(inf|nan)/i.test(s)) return Number.NaN;
  const m = /^\s*[+-]?(\d+\.?\d*|\.\d+)(e[+-]?\d+)?/i.exec(s);
  const v = m ? Number(m[0]) : 0;
  return Number.isFinite(v) ? v : Number.NaN;
};
var UNIT_FACTORS = {
  deg: Math.PI / 180,
  lbs: 0.45359237,
  lb: 0.45359237,
  "%": 0.01,
  percent: 0.01,
  mm: 1e-3,
  rpm: 0.104719755,
  RPM: 0.104719755,
  kPa: 1e3,
  feet: 0.304801,
  ft: 0.304801,
  km: 1e3,
  cm: 0.01,
  in: 0.0254,
  inch: 0.0254,
  inches: 0.0254,
  psi: 6894.76,
  PSI: 6894.76,
  mph: 0.44704,
  MPH: 0.44704,
  kph: 0.277778,
  KPH: 0.277778,
  MPa: 1e6,
  h: 3600,
  hour: 3600,
  hours: 3600,
  day: 86400,
  days: 86400,
  slug: 14.59484546,
  slugs: 14.59484546,
  kN: 1e3,
  cc: 1e-3,
  ci: 0.0163871
};
var ZERO_C = 273.15;
function evalUnit(unit, value, invert) {
  if (unit === "C") return invert ? value - ZERO_C : value + ZERO_C;
  const k = UNIT_FACTORS[unit];
  if (k === void 0) return value;
  return invert ? value / k : value * k;
}
function sdUnitToSI(unit, value) {
  if (!unit) return value;
  let buf = "";
  let inv = false;
  let v = value;
  for (const ch of unit) {
    if (ch === ".") {
      v = evalUnit(buf, v, inv);
      buf = "";
    } else if (ch === "/") {
      v = evalUnit(buf, v, inv);
      buf = "";
      inv = true;
    } else if (ch === "2") {
      v = evalUnit(buf, v, inv);
      v = evalUnit(buf, v, inv);
      buf = "";
    } else buf += ch;
  }
  return evalUnit(buf, v, inv);
}
var ATTR_RE = /([\w:-]+)\s*=\s*("([^"]*)"|'([^']*)')/g;
function attributes(s) {
  const out = {};
  for (const m of s.matchAll(ATTR_RE)) out[m[1]] = unescape((m[3] ?? m[4] ?? "").replace(/[\t\n\r]/g, " "));
  return out;
}
var pathParts = (path) => path.split("/").filter(Boolean);
var SdParams = class _SdParams {
  constructor(name, root, file) {
    this.name = name;
    this.root = root;
    this.file = file;
  }
  name;
  root;
  file;
  static parse(xml, file = "params") {
    const body = xml.replace(/<!--[\s\S]*?-->/g, "").replace(/<\?[\s\S]*?\?>/g, "").replace(/<!DOCTYPE[^>[]*(\[[\s\S]*?\])?\s*>/gi, "");
    const root = newSection("");
    const stack = [];
    let name = "";
    let sawParams = false;
    for (const m of body.matchAll(/<(\/?)([\w:-]+)((?:[^>"']|"[^"]*"|'[^']*')*?)(\/?)>/g)) {
      const [, close, tag, rest, selfClose] = m;
      if (tag === "params") {
        if (!close) {
          sawParams = true;
          name = attributes(rest).name ?? "";
          stack.length = 0;
          stack.push(root);
        }
        continue;
      }
      if (!sawParams) continue;
      const cur = stack[stack.length - 1];
      if (tag === "section") {
        if (close) {
          if (stack.length > 1) stack.pop();
          continue;
        }
        const n = attributes(rest).name;
        if (n === void 0) throw new Error(`${file}: a <section> without a name`);
        let s = cur.sections.get(n);
        if (!s) {
          s = newSection(n);
          cur.sections.set(n, s);
        }
        if (!selfClose) stack.push(s);
        continue;
      }
      if (close || tag !== "attnum" && tag !== "attstr") continue;
      const a = attributes(rest);
      if (a.name === void 0 || a.val === void 0) throw new Error(`${file}: <${tag}> needs a name and a val`);
      if (stack.length < 2) throw new Error(`${file}: <${tag} name="${a.name}"> outside any section`);
      if (tag === "attnum") {
        const val = numOf(a.val);
        let min = a.min !== void 0 ? numOf(a.min) : val;
        let max = a.max !== void 0 ? numOf(a.max) : val;
        if (min > max) [min, max] = [max, min];
        min = Math.min(min, val);
        max = Math.max(max, val);
        const unit = a.unit ?? "";
        const si = { val: sdUnitToSI(unit, val), min: sdUnitToSI(unit, min), max: sdUnitToSI(unit, max) };
        if (![si.val, si.min, si.max].every(Number.isFinite)) {
          throw new Error(`${file}: <attnum name="${a.name}" val="${a.val}"${a.min !== void 0 ? ` min="${a.min}"` : ""}${a.max !== void 0 ? ` max="${a.max}"` : ""}> is not a finite number`);
        }
        cur.attrs.set(a.name, { kind: "num", ...si, unit });
      } else {
        cur.attrs.set(a.name, { kind: "str", val: a.val, within: a.in !== void 0 ? a.in.split(",") : [] });
      }
    }
    if (!sawParams) throw new Error(`${file}: not a Speed Dreams parameter file (no <params>)`);
    return new _SdParams(name, root, file);
  }
  static read(path) {
    return _SdParams.parse(readFileSync(path, "utf8"), path);
  }
  /** The section at `path`, or undefined */
  section(path) {
    let s = this.root;
    for (const p of pathParts(path)) {
      s = s?.sections.get(p);
      if (!s) return void 0;
    }
    return s;
  }
  has(path, key) {
    const s = this.section(path);
    return !!s && (key === void 0 || s.attrs.has(key));
  }
  attr(path, key) {
    return this.section(path)?.attrs.get(key);
  }
  /** A number in SI, or undefined (also for a string attribute, which the game would read as its default) */
  num(path, key) {
    const a = this.attr(path, key);
    return a?.kind === "num" ? a.val : void 0;
  }
  numOr(path, key, fallback) {
    return this.num(path, key) ?? fallback;
  }
  str(path, key) {
    const a = this.attr(path, key);
    return a?.kind === "str" ? a.val : void 0;
  }
  /** The names of the sections under `path`, in file order */
  sections(path) {
    return [...this.section(path)?.sections.keys() ?? []];
  }
  /** The attribute names in the section at `path` */
  keys(path) {
    return [...this.section(path)?.attrs.keys() ?? []];
  }
  /** Every attribute as [section path, key], depth first in file order */
  *entries() {
    const walk = function* (s, path) {
      for (const [k, a] of s.attrs) yield [path, k, a];
      for (const [n, sub] of s.sections) yield* walk(sub, path ? `${path}/${n}` : n);
    };
    yield* walk(this.root, "");
  }
  /**
   * This file merged over `ref` (a car's over its category's) as `GfParmMergeHandles(ref, this, SRC | DST)` merges
   * them: every value either has, and where both have one, `insertParamMerge`'s choice
   */
  mergeOver(ref) {
    const merge = (r, t, name) => {
      const out = newSection(name);
      for (const [k, a] of r?.attrs ?? []) out.attrs.set(k, a);
      for (const [k, a] of t?.attrs ?? []) {
        const ra = r?.attrs.get(k);
        out.attrs.set(k, ra ? mergeAttr(ra, a) : a);
      }
      const names = /* @__PURE__ */ new Set([...r?.sections.keys() ?? [], ...t?.sections.keys() ?? []]);
      for (const n of names) out.sections.set(n, merge(r?.sections.get(n), t?.sections.get(n), n));
      return out;
    };
    return new _SdParams(this.name || ref.name, merge(ref.root, this.root, ""), `${this.file} over ${ref.file}`);
  }
};
function mergeAttr(ref, tgt) {
  if (tgt.kind === "num") {
    const refMin = ref.kind === "num" ? ref.min : tgt.min;
    const refMax = ref.kind === "num" ? ref.max : tgt.max;
    let min;
    if (tgt.min <= refMin && tgt.max >= refMin) min = refMin;
    else if (refMin <= tgt.min && refMax >= tgt.min) min = tgt.min;
    else min = refMin;
    let max;
    if (tgt.max >= refMax && tgt.min <= refMax) max = refMax;
    else if (refMax >= tgt.max && refMin <= tgt.max) max = tgt.max;
    else max = refMax;
    const val = Math.min(max, Math.max(min, tgt.val));
    return { kind: "num", val, min, max, unit: tgt.unit };
  }
  const refWithin = ref.kind === "str" ? ref.within : [];
  const refVal = ref.kind === "str" ? ref.val : tgt.val;
  return {
    kind: "str",
    val: refWithin.includes(tgt.val) ? tgt.val : refVal,
    within: tgt.within.filter((w) => refWithin.includes(w))
  };
}

// scripts/cars/sd-car-physics.ts
var G = 9.81;
var RAD_S_TO_RPM = 30 / Math.PI;
var SD_RHO = 1.29;
var COMPOUND_NAMES = ["soft", "medium", "hard", "wet", "extrem wet"];
var CORNER_SECTIONS = {
  FR: ["Front Right Wheel", "Front Right Suspension", "Front Right Brake"],
  FL: ["Front Left Wheel", "Front Left Suspension", "Front Left Brake"],
  RR: ["Rear Right Wheel", "Rear Right Suspension", "Rear Right Brake"],
  RL: ["Rear Left Wheel", "Rear Left Suspension", "Rear Left Brake"]
};
var num = (p, s, k, d) => p.numOr(s, k, d);
var mean = (a, b) => (a + b) / 2;
function readTyre(p, right, left, axle) {
  const both = (k, d) => mean(num(p, right, k, d), num(p, left, k, d));
  const rim = both("rim diameter", 0.33) / 2;
  const width = both("tire width", 0.145);
  const height = both("tire height", 0) || width * both("tire height-width ratio", 0.75);
  const mu = { "": both("mu", 1) };
  for (const c of COMPOUND_NAMES) {
    const m = p.num(`${right}/Compounds/${c}`, "mu");
    if (m !== void 0) mu[c] = mean(m, p.numOr(`${left}/Compounds/${c}`, "mu", m));
  }
  const lfMin = Math.min(0.9, both("load factor min", 0.8));
  const lfMax = Math.max(1.1, both("load factor max", 1.6));
  return {
    rimRadius: rim,
    width,
    radius: rim + height,
    inertia: both("inertia", 1.5) + num(p, `${axle} Axle`, "inertia", 0) / 2,
    rideHeight: both("ride height", 0.2),
    camberDeg: both("camber", 0) * 180 / Math.PI,
    toeDeg: both("toe", 0) * 180 / Math.PI,
    stiffness: both("stiffness", 30),
    // Kept as read past 0.99 (sdCarProblems refuses it): at 100 % Speed Dreams' curve never peaks
    dynamicFriction: Math.max(0.1, both("dynamic friction", 0.8)),
    elasticity: both("elasticity factor", 0.7),
    // A raw number in N, whatever unit the file gives it (wheel.cpp); its default, 1.2 × the static corner load, below
    operatingLoadN: both("operating load", 0),
    lfMin,
    lfMax,
    mu,
    unsprungKg: p.has(right, "mass") ? both("mass", 20) : void 0
  };
}
function readSuspension(p, right, left, arb) {
  const both = (k, d) => mean(num(p, right, k, d), num(p, left, k, d));
  return {
    spring: both("spring", 175e3),
    bellcrank: both("bellcrank", 1),
    course: both("suspension course", 0.5),
    packers: both("packers", 0),
    slowBump: both("slow bump", 0),
    slowRebound: both("slow rebound", 0),
    fastBump: both("fast bump", 0),
    fastRebound: both("fast rebound", 0),
    bumpKnee: both("bump limit velocity", 0.5),
    reboundKnee: both("rebound limit velocity", 0.5),
    arb: num(p, arb, "spring", 175e3)
  };
}
function readWing(p, sec) {
  const area = p.num(sec, "area");
  if (!area) return void 0;
  const params = {};
  for (const k of p.keys(sec)) {
    const v = p.num(sec, k);
    if (v !== void 0) params[k] = v;
  }
  return { area, angleRad: num(p, sec, "angle", 0), xpos: num(p, sec, "xpos", 0), zpos: num(p, sec, "zpos", 0), type: (p.str(sec, "wing type") ?? "FLAT").toUpperCase(), params };
}
function readSdCar(p) {
  const mass = num(p, "Car", "mass", 1500);
  const frontWeight = num(p, "Car", "front-rear weight repartition", 0.5);
  const L = num(p, "Car", "body length", 4.7);
  const W = num(p, "Car", "body width", 1.9);
  const H = num(p, "Car", "body height", 1.2);
  const k = num(p, "Car", "mass repartition coefficient", 1);
  const box = (a, b) => mass * k * k * (a * a + b * b) / 12;
  const torque = [];
  for (const s of p.sections("Engine/data points")) {
    const w = p.num(`Engine/data points/${s}`, "rpm");
    const tq = p.num(`Engine/data points/${s}`, "Tq");
    if (w !== void 0 && tq !== void 0) torque.push([w * RAD_S_TO_RPM, tq]);
  }
  torque.sort((a, b) => a[0] - b[0]);
  const curve = torque.filter((pt, i) => i === 0 || pt[0] > torque[i - 1][0] + 1e-6);
  const maxRpm = Math.min(num(p, "Engine", "revs maxi", 1e3) * RAD_S_TO_RPM, curve.length ? curve[curve.length - 1][0] : Infinity);
  const limiterRpm = Math.min(num(p, "Engine", "revs limiter", 800) * RAD_S_TO_RPM, maxRpm);
  const ratios = [];
  const effs = [];
  for (let g = 1; g <= 8; g++) {
    const r = p.num(`Gearbox/gears/${g}`, "ratio");
    if (r === void 0 || r === 0) break;
    ratios.push(r);
    effs.push(Math.min(1, Math.max(0, p.numOr(`Gearbox/gears/${g}`, "efficiency", 1))));
  }
  const drive = (p.str("Drivetrain", "type") ?? "RWD").toUpperCase();
  const diffSec = drive === "FWD" ? "Front Differential" : drive === "4WD" ? "Central Differential" : "Rear Differential";
  const dtype = (p.str(diffSec, "type") ?? "NONE").toUpperCase();
  const msb = num(p, diffSec, "max slip bias", 0.75);
  const diff = {
    type: dtype,
    ratio: num(p, diffSec, "ratio", 1),
    efficiency: num(p, diffSec, "efficiency", 1),
    lockTorque: num(p, diffSec, "locking input torque", 300),
    maxSlipBias: msb,
    coastSlipBias: dtype === "1.5 WAY LSD" || dtype === "ELECTRONIC LSD" ? num(p, diffSec, "coast max slip bias", msb) : msb
  };
  const meanEff = effs.length ? effs.reduce((a, b) => a + b, 0) / effs.length : 1;
  const sideEff = drive === "4WD" ? mean(num(p, "Front Differential", "efficiency", 1), num(p, "Rear Differential", "efficiency", 1)) : 1;
  const pMax = num(p, "Brake System", "max pressure", 3e7);
  const rep = num(p, "Brake System", "front-rear brake repartition", 0.5);
  const wheelNm = (sec, share) => num(p, sec, "disk diameter", 0.38) / 2 * num(p, sec, "piston area", 5e-3) * num(p, sec, "mu", 0.3) * pMax * share;
  const front = readTyre(p, CORNER_SECTIONS.FR[0], CORNER_SECTIONS.FL[0], "Front");
  const rear = readTyre(p, CORNER_SECTIONS.RR[0], CORNER_SECTIONS.RL[0], "Rear");
  if (!front.operatingLoadN) front.operatingLoadN = 1.2 * mass * G * frontWeight * 0.5;
  if (!rear.operatingLoadN) rear.operatingLoadN = 1.2 * mass * G * (1 - frontWeight) * 0.5;
  let cliftFront = num(p, "Aerodynamics", "front Clift", 0);
  let cliftRear = num(p, "Aerodynamics", "rear Clift", 0);
  if (p.has("Aerodynamics", "Clift")) {
    const total = num(p, "Aerodynamics", "Clift", 0) / 2;
    const bias = num(p, "Aerodynamics", "Clift bias", 0.5);
    cliftFront = total * bias;
    cliftRear = total * (1 - bias);
  }
  const feature = (k2) => (p.str("Features", k2) ?? "no").toLowerCase() === "yes";
  const fuelAt = (s) => p.str("Engine", s);
  const capacity = Number.parseFloat(fuelAt("capacity") ?? "") || p.num("Engine", "capacity");
  return {
    name: p.name,
    category: p.str("Car", "category") ?? "",
    massKg: mass,
    frontWeight,
    gcHeight: num(p, "Car", "GC height", 0.5),
    xFront: num(p, "Front Axle", "xpos", 0),
    xRear: num(p, "Rear Axle", "xpos", 0),
    track: {
      front: num(p, CORNER_SECTIONS.FL[0], "ypos", 0.8) - num(p, CORNER_SECTIONS.FR[0], "ypos", -0.8),
      rear: num(p, CORNER_SECTIONS.RL[0], "ypos", 0.8) - num(p, CORNER_SECTIONS.RR[0], "ypos", -0.8)
    },
    body: { length: L, width: W, height: H },
    inertia: {
      roll: p.num("Car", "roll rotational inertia") ?? box(W, H),
      pitch: p.num("Car", "pitch rotational inertia") ?? box(L, H),
      yaw: p.num("Car", "yaw rotational inertia") ?? box(W, L)
    },
    engine: {
      torque: curve,
      limiterRpm,
      maxRpm,
      idleRpm: num(p, "Engine", "tickover", 150) * RAD_S_TO_RPM,
      inertia: num(p, "Engine", "inertia", 0.2423),
      brakeLinear: num(p, "Engine", "brake linear coefficient", 0.03),
      brakeCoeff: num(p, "Engine", "brake coefficient", 0.03),
      fuelFactor: num(p, "Engine", "fuel cons factor", 0.0622),
      turbo: (p.str("Engine", "turbo") ?? "false").toLowerCase() === "true",
      capacityL: Number.isFinite(capacity) && capacity ? capacity : void 0,
      cylinders: p.num("Engine", "cylinders"),
      shape: p.str("Engine", "shape"),
      position: p.str("Engine", "position"),
      revLimitFeature: feature("realistic rev limiter")
    },
    gears: {
      ratios,
      reverse: Math.abs(num(p, "Gearbox/gears/r", "ratio", -3)),
      efficiency: meanEff * diff.efficiency * sideEff,
      shiftTimeS: num(p, "Gearbox", "shift time", 0.2)
    },
    drive,
    diff,
    steerLockDeg: num(p, "Steer", "steer lock", 0.43) * 180 / Math.PI,
    brakes: { frontWheelNm: wheelNm(CORNER_SECTIONS.FR[2], rep), rearWheelNm: wheelNm(CORNER_SECTIONS.RR[2], 1 - rep) },
    tyres: { front, rear },
    compounds: feature("tire compounds"),
    compoundSet: Math.round(num(p, "Tires Set", "compound set", 5)),
    suspension: {
      front: readSuspension(p, CORNER_SECTIONS.FR[1], CORNER_SECTIONS.FL[1], "Front Anti-Roll Bar"),
      rear: readSuspension(p, CORNER_SECTIONS.RR[1], CORNER_SECTIONS.RL[1], "Rear Anti-Roll Bar")
    },
    aero: {
      cx: num(p, "Aerodynamics", "Cx", 0.4),
      area: num(p, "Aerodynamics", "front area", 2.5),
      cliftFront,
      cliftRear,
      wings: { front: readWing(p, "Front Wing"), rear: readWing(p, "Rear Wing") }
    }
  };
}
function sdTyreMu(t, mu, fz) {
  const k = Math.log((1 - t.lfMin) / (t.lfMax - t.lfMin));
  return mu * (t.lfMin + (t.lfMax - t.lfMin) * Math.exp(k * fz / t.operatingLoadN));
}
function sdTyreCurve(t) {
  const C = 2 - 2 * Math.asin(Math.min(1, t.dynamicFriction)) / Math.PI;
  const B = t.stiffness / C;
  const E = t.elasticity;
  const at2 = (s) => Math.sin(C * Math.atan(B * s * (1 - E) + E * Math.atan(B * s)));
  const arg = (s) => B * s * (1 - E) + E * Math.atan(B * s);
  let lo = 0;
  let hi = 2;
  const target = Math.tan(Math.PI / (2 * C));
  if (!(arg(hi) >= target)) return { at: at2, peakSlip: Number.POSITIVE_INFINITY };
  for (let i = 0; i < 80; i++) {
    const m = (lo + hi) / 2;
    if (arg(m) < target) lo = m;
    else hi = m;
  }
  return { at: at2, peakSlip: (lo + hi) / 2 };
}
var MAX_PEAK_SLIP = 1;
function sdCarProblems(car) {
  const out = [];
  const need = (what, v, ok, rule) => {
    if (!Number.isFinite(v) || !ok(v)) out.push(`${what} is ${Number.isFinite(v) ? Number(v.toPrecision(4)) : String(v)} (${rule})`);
  };
  const positive = (what, v) => need(what, v, (x) => x > 0, "it must be more than 0");
  const nonNegative = (what, v) => need(what, v, (x) => x >= 0, "it must be 0 or more");
  const finite = (what, v) => need(what, v, () => true, "it must be a finite number");
  const share = (what, v) => need(what, v, (x) => x > 0 && x <= 1, "it must be more than 0 and at most 1");
  positive("Car/mass", car.massKg);
  need("Car/front-rear weight repartition", car.frontWeight, (x) => x > 0 && x < 1, "it must be between 0 and 1");
  finite("Car/GC height", car.gcHeight);
  positive("the wheelbase (Front Axle/xpos \u2212 Rear Axle/xpos)", car.xFront - car.xRear);
  positive("the front track (Front Left \u2212 Front Right Wheel/ypos)", car.track.front);
  positive("the rear track (Rear Left \u2212 Rear Right Wheel/ypos)", car.track.rear);
  for (const k of ["roll", "pitch", "yaw"]) positive(`the ${k} inertia (Car/${k} rotational inertia, or the body's size and mass)`, car.inertia[k]);
  positive("Steer/steer lock", car.steerLockDeg);
  const e = car.engine;
  for (const [rpm, nm] of e.torque) {
    finite("Engine/data points/rpm", rpm);
    finite("Engine/data points/Tq", nm);
  }
  positive("Engine/tickover", e.idleRpm);
  need("Engine/revs limiter", e.limiterRpm, (x) => x > e.idleRpm, `it must be above the tickover, ${Math.round(e.idleRpm)} rpm`);
  const pulling = e.torque.filter(([rpm, nm]) => rpm >= e.idleRpm && rpm <= e.limiterRpm && nm > 0);
  if (e.torque.length >= 2 && !pulling.length) out.push(`Engine/data points has no torque between the tickover and the limiter (${Math.round(e.idleRpm)}\u2013${Math.round(e.limiterRpm)} rpm)`);
  positive("Engine/inertia", e.inertia);
  nonNegative("Engine/brake linear coefficient", e.brakeLinear);
  nonNegative("Engine/brake coefficient", e.brakeCoeff);
  nonNegative("Engine/fuel cons factor", e.fuelFactor);
  car.gears.ratios.forEach((r, i) => positive(`Gearbox/gears/${i + 1}/ratio`, r));
  positive("Gearbox/gears/r/ratio", car.gears.reverse);
  share("the driveline's efficiency (Gearbox/gears/*/efficiency \xD7 the differentials')", car.gears.efficiency);
  nonNegative("Gearbox/shift time", car.gears.shiftTimeS);
  positive("the driven differential's ratio", car.diff.ratio);
  nonNegative("a front wheel's brake torque (Brake System/max pressure, the disc, piston area and mu)", car.brakes.frontWheelNm);
  nonNegative("a rear wheel's brake torque (Brake System/max pressure, the disc, piston area and mu)", car.brakes.rearWheelNm);
  positive("the brakes' torque, front and rear (Brake System/max pressure \xD7 the discs)", car.brakes.frontWheelNm + car.brakes.rearWheelNm);
  for (const [A, t] of [["Front", car.tyres.front], ["Rear", car.tyres.rear]]) {
    positive(`${A} wheels/rim diameter`, t.rimRadius);
    positive(`${A} wheels/tire width`, t.width);
    positive(`${A} wheels' tyre radius`, t.radius);
    positive(`${A} wheels/inertia`, t.inertia);
    finite(`${A} wheels/ride height`, t.rideHeight);
    finite(`${A} wheels/camber`, t.camberDeg);
    finite(`${A} wheels/toe`, t.toeDeg);
    positive(`${A} wheels/stiffness`, t.stiffness);
    need(`${A} wheels/dynamic friction`, t.dynamicFriction, (x) => x < 0.99, "under 99 %: at 100 % Speed Dreams' tyre never loses grip past its peak, which the game's tyres can't do");
    need(`${A} wheels/elasticity factor`, t.elasticity, (x) => x >= 0 && x < 1, "it must be 0 or more and under 1");
    positive(`${A} wheels/operating load`, t.operatingLoadN);
    for (const [compound, mu] of Object.entries(t.mu)) positive(`${A} wheels${compound ? `/Compounds/${compound}` : ""}/mu`, mu);
    if (out.length === 0) {
      const peak = sdTyreCurve(t).peakSlip;
      need(`${A} wheels' peak slip (stiffness, dynamic friction, elasticity factor)`, peak, (x) => x < MAX_PEAK_SLIP, `the curve must peak under a slip of ${MAX_PEAK_SLIP}`);
    }
  }
  for (const [A, s] of [["Front", car.suspension.front], ["Rear", car.suspension.rear]]) {
    positive(`${A} suspensions/spring`, s.spring);
    positive(`${A} suspensions/bellcrank`, s.bellcrank);
    positive(`${A} suspensions/suspension course`, s.course);
    nonNegative(`${A} suspensions/packers`, s.packers);
    for (const [k, v] of [["slow bump", s.slowBump], ["slow rebound", s.slowRebound], ["fast bump", s.fastBump], ["fast rebound", s.fastRebound]]) nonNegative(`${A} suspensions/${k}`, v);
    positive(`${A} suspensions/bump limit velocity`, s.bumpKnee);
    positive(`${A} suspensions/rebound limit velocity`, s.reboundKnee);
    nonNegative(`${A} Anti-Roll Bar/spring`, s.arb);
  }
  nonNegative("Aerodynamics/Cx", car.aero.cx);
  positive("Aerodynamics/front area", car.aero.area);
  finite("Aerodynamics/front Clift", car.aero.cliftFront);
  finite("Aerodynamics/rear Clift", car.aero.cliftRear);
  for (const [A, w] of [["Front", car.aero.wings.front], ["Rear", car.aero.wings.rear]]) {
    if (!w) continue;
    positive(`${A} Wing/area`, w.area);
    finite(`${A} Wing/angle`, w.angleRad);
    finite(`${A} Wing/xpos`, w.xpos);
    if (w.type === "THIN") {
      positive(`${A} Wing/aspect ratio`, w.params["aspect ratio"] ?? 5);
      positive(`${A} Wing/stall width`, w.params["stall width"] ?? 0.035);
    } else if (w.type === "PROFILE") {
      positive(`${A} Wing/aoa at max + aoa offset`, (w.params["aoa at max"] ?? 0.3) + (w.params["aoa offset"] ?? 0));
    }
  }
  return out;
}
function sdWingForces(w) {
  const aoa = w.angleRad;
  const rA = SD_RHO * w.area;
  if (w.type === "THIN") {
    const ar = w.params["aspect ratio"] ?? 5;
    const zero = w.params["aoa at zero"] ?? 0;
    const stall = w.params["angle of stall"] ?? 0.26;
    const width = w.params["stall width"] ?? 0.035;
    const pre = 2 * Math.PI * ar / (ar + 2) * (aoa - zero);
    const post = 1.05 * Math.sin(2 * aoa) + 0.05;
    const blend = Math.min(1, Math.max(0, (aoa - stall) / Math.max(1e-6, width) + 0.5));
    const cl = pre * (1 - blend) + post * blend;
    const cd = (blend < 1 ? 0.6 * aoa * aoa + 6e-3 : 1 - 0.9 * Math.cos(2 * aoa)) + cl * cl / (0.9 * Math.PI * ar);
    return { lift: 0.5 * rA * cl, drag: 0.5 * rA * cd };
  }
  if (w.type === "PROFILE") {
    const deg = aoa * 180 / Math.PI;
    const atMax = (w.params["aoa at max"] ?? 0.3) * 180 / Math.PI;
    const offset = (w.params["aoa offset"] ?? 0) * 180 / Math.PI;
    const clMax = w.params["clift max"] ?? 1.5;
    const clZero = w.params["clift at zero"] ?? 0;
    const f = 90 / (atMax + offset);
    const s2 = (x) => Math.sin(x * Math.PI / 180) ** 2;
    const d = 1.8 * (s2(f * offset) * clMax - clZero);
    const cl = s2(f * (Math.min(deg, atMax) + offset)) * (clMax + d) - d;
    const zero = w.params["aoa at zero"] ?? 0;
    return { lift: rA * cl, drag: rA * Math.max(Math.abs(Math.sin(aoa - zero)), 0.02) };
  }
  const s = aoa < Math.PI / 6 ? Math.sin(aoa) : aoa < Math.PI / 2 ? 0.25 * (1 - ((aoa - Math.PI / 3) / (Math.PI / 6)) ** 3) : 0;
  return { lift: rA * s, drag: rA * Math.max(Math.abs(Math.sin(aoa)), 0.02) };
}
function sdAeroTargets(car) {
  const t = car.tyres;
  const sumRh = 2 * t.front.rideHeight + 2 * t.rear.rideHeight;
  const hm = 2 * Math.exp(-3 * (1.5 * sumRh) ** 4);
  const xCg = car.xFront * car.frontWeight + car.xRear * (1 - car.frontWeight);
  const xF = car.xFront - xCg;
  const xR = car.xRear - xCg;
  const wb = xF - xR;
  if (!(wb > 0)) throw new Error(`${car.name}: a wheelbase of ${wb} m (Front Axle/xpos \u2212 Rear Axle/xpos must be more than 0)`);
  const split = (f, x) => ({ front: f * (x - xR) / wb, rear: f * (xF - x) / wb });
  const fw = car.aero.wings.front;
  const rw = car.aero.wings.rear;
  const out = { front: 0, rear: 0, drag: 0.5 * SD_RHO * car.aero.cx * car.aero.area };
  const add = (f, x) => {
    const s = split(f, x);
    out.front += s.front;
    out.rear += s.rear;
  };
  add(car.aero.cliftFront * hm, fw ? fw.xpos : 0);
  add(car.aero.cliftRear * hm, rw ? rw.xpos : 0);
  for (const w of [fw, rw]) {
    if (!w) continue;
    const f = sdWingForces(w);
    add(f.lift, w.xpos);
    out.drag += f.drag;
  }
  return out;
}
var CATEGORY_CLASS = {
  MP1: { classId: "f1", bases: ["f12026-car"], year: 2012 },
  "22MP1": { classId: "f1", bases: ["f12026-car"], year: 2022 },
  "23MP1": { classId: "f1", bases: ["f12026-car"], year: 2023 },
  "86MP1": { classId: "f1", bases: ["f12026-car"], year: 1986 },
  "92MP1": { classId: "f1", bases: ["f12026-car"], year: 1992 },
  MP3: { classId: "f1", bases: ["f12026-car"], year: 2005 },
  MP5: { classId: "f1", bases: ["f12026-car", "chaparral-2d"], year: 2005 },
  MP10: { classId: "classic", bases: ["chaparral-2d"], year: 2010 },
  MPA1: { classId: "f1", bases: ["f12026-car"], year: 2005 },
  MPA11: { classId: "f1", bases: ["f12026-car"], year: 2011 },
  MPA12: { classId: "f1", bases: ["f12026-car"], year: 2012 },
  MPE: { classId: "f1", bases: ["f12026-car"], year: 2020 },
  "36GP": { classId: "classic", bases: ["chaparral-2d", "chaparral-2d-67"], year: 1936 },
  "67GP": { classId: "classic", bases: ["chaparral-2d", "chaparral-2d-67"], year: 1967 },
  "Fun-Racer": { classId: "classic", bases: ["chaparral-2d"], year: 2010 },
  "LS-GT1": { classId: "gt3", bases: ["amg-gt3"], year: 2010 },
  "LS-GT1v41": { classId: "gt3", bases: ["amg-gt3"], year: 2010 },
  "LS-GT2": { classId: "gt3", bases: ["amg-gt3"], year: 2010 },
  "SD-GTP": { classId: "proto", bases: ["mtr-496r", "lc-lmdh"], year: 1990 },
  "LS-P1": { classId: "proto", bases: ["lc-lmdh", "mtr-496r"], year: 2010 },
  "LS-P2": { classId: "proto", bases: ["mtr-496r", "lc-lmdh"], year: 2010 },
  SRW: { classId: "gt3", bases: ["amg-gt3", "nissan-r33-jgtc"], year: 2010 },
  TRB1: { classId: "gt3", bases: ["amg-gt3"], year: 2005 },
  SuperCup: { classId: "gt3", bases: ["amg-gt3"], year: 2005 },
  SuperTour2: { classId: "classic", bases: ["nissan-r32-jtcc", "bmw-m1-procar"], year: 1995 },
  Supercars: { classId: "road", bases: ["vw-scirocco-gtx", "liana"], year: 2e3 },
  RS: { classId: "road", bases: ["vw-scirocco-gtx", "liana"], year: 2005 },
  Preview: { classId: "road", bases: ["vw-scirocco-gtx", "liana"], year: 2010 },
  References: { classId: "road", bases: ["vw-scirocco-gtx", "liana"], year: 2010 },
  "Raid-T1": { classId: "road", bases: ["vw-scirocco-gtx", "liana"], year: 2010 },
  TA50: { classId: "classic", bases: ["porsche-934-rsr", "bmw-m1-procar"], year: 1970 },
  Stock: { classId: "classic", bases: ["porsche-934-rsr", "bmw-m1-procar"], year: 1971 },
  Nascar: { classId: "classic", bases: ["porsche-934-rsr", "bmw-m1-procar"], year: 2005 }
};
var PHYSICS_BASES = Object.keys(VEHICLE_MODELS).filter((v) => VEHICLE_MODELS[v].simProfile);
var peakPowerKw = (torque) => Math.max(0, ...torque.map(([rpm, nm]) => nm * rpm * Math.PI / 30 / 1e3));
var basePeakKw = (b) => Math.max(...b.config.engine.powerCurve.map(([, kw]) => kw));
function chooseBase(car, want) {
  const cat = CATEGORY_CLASS[car.category];
  const candidates = want ? [want] : cat?.bases ?? PHYSICS_BASES;
  const kw = peakPowerKw(car.engine.torque);
  const score = (id) => {
    const b = VEHICLE_MODELS[id].simProfile;
    const c = b.config;
    let s = Math.abs(Math.log(car.massKg / c.chassis.totalMassKg)) + Math.abs(Math.log(kw / car.massKg / (basePeakKw(b) / c.chassis.totalMassKg)));
    s += 2 * Math.abs(car.frontWeight - c.chassis.frontWeightFraction);
    if (car.drive === "FWD" && c.drivenAxle === void 0) s += 10;
    if (car.drive === "4WD" && !c.awd) s += 3;
    return s;
  };
  const ranked = [...candidates].sort((a, b) => score(a) - score(b));
  const base = ranked[0];
  const classId = cat?.classId ?? VEHICLE_MODELS[base].classId;
  const why = want ? `chosen with --base` : cat ? `its category ${car.category} is ${classId} (${cat.bases.join(" or ")}); nearest in mass, power and weight split` : `category ${car.category || "(none)"} unknown: nearest of every base in mass, power and weight split`;
  return { base, classId, year: cat?.year ?? 2010, reason: why };
}
var isRecord2 = (v) => typeof v === "object" && v !== null && !Array.isArray(v);
function at(obj, path) {
  let o = obj;
  for (const k of path.split(".")) {
    if (Array.isArray(o)) o = o[Number(k)];
    else if (isRecord2(o)) o = o[k];
    else return void 0;
  }
  return o;
}
var fmt = (v) => {
  if (typeof v === "number") return String(Number(v.toPrecision(5)));
  if (Array.isArray(v) && v.length > 6) return `[${v.length} points]`;
  return JSON.stringify(v, (_k, x) => typeof x === "number" ? Number(x.toPrecision(5)) : x);
};
var OPTIONAL_PROFILE_KEYS = /* @__PURE__ */ new Set(["understeerRadPerMs2", "fuelFlowKgS", "fuelLPerS1000Rpm", "steerRatio", "setupPressureRefC", "aiMaxKerbRiseM"]);
var PatchBuilder = class {
  constructor(base) {
    this.base = base;
  }
  base;
  patch = {};
  rows = [];
  leftOut = [];
  has(path) {
    return at(this.base, path) !== void 0;
  }
  /**
   * Sets `path` (dotted, from the profile's top) when the base has it, or it is one of the profile's optional values a
   * patch may add (mods/mod-physics.ts: `fuelLPerS1000Rpm`, `steerRatio`…); otherwise notes it
   */
  set(path, value, from, why = "the base has no such value") {
    if (!this.has(path) && !OPTIONAL_PROFILE_KEYS.has(path)) {
      this.leftOut.push(`${from} \u2192 ${path}: ${why}`);
      return false;
    }
    const keys = path.split(".");
    let o = this.patch;
    let b = this.base;
    for (let i = 0; i < keys.length - 1; i++) {
      const k = keys[i];
      b = isRecord2(b) ? b[k] : void 0;
      if (!isRecord2(o[k])) o[k] = {};
      o = o[k];
    }
    o[keys[keys.length - 1]] = value;
    this.rows.push({ from, to: path, value: fmt(value) });
    return true;
  }
};
var sample = (a, b, n, f) => Array.from({ length: n }, (_, i) => {
  const x = a + (b - a) * i / (n - 1);
  return [Number(x.toPrecision(6)), Number(f(x).toPrecision(6))];
});
function sdCarPhysics(params, opts = {}) {
  const car = readSdCar(params);
  const problems = sdCarProblems(car);
  if (problems.length) throw new Error(`${car.name || params.file}: its parameters can't be converted: ${problems.join("; ")}`);
  const choice = chooseBase(car, opts.base);
  const base = VEHICLE_MODELS[choice.base].simProfile;
  const P = new PatchBuilder(base);
  const c = base.config;
  const C = "config";
  const wb = car.xFront - car.xRear;
  const rhF = car.tyres.front.rideHeight;
  const rhR = car.tyres.rear.rideHeight;
  const cgHeight = car.gcHeight + car.frontWeight * rhF + (1 - car.frontWeight) * rhR;
  P.set(`${C}.chassis.totalMassKg`, car.massKg, "Car/mass");
  P.set(`${C}.chassis.frontWeightFraction`, car.frontWeight, "Car/front-rear weight repartition");
  P.set(`${C}.chassis.wheelbase`, wb, "Front Axle/xpos \u2212 Rear Axle/xpos");
  P.set(`${C}.chassis.trackWidthFront`, car.track.front, "Front Left \u2212 Front Right Wheel/ypos");
  P.set(`${C}.chassis.trackWidthRear`, car.track.rear, "Rear Left \u2212 Rear Right Wheel/ypos");
  P.set(`${C}.chassis.cgHeight`, cgHeight, "Car/GC height + ride heights (weighted by the front share)");
  P.set(`${C}.chassis.inertia`, car.inertia, "Car/mass, mass repartition coefficient, body length/width/height (simuv5's box)");
  if (car.tyres.front.unsprungKg !== void 0) P.set(`${C}.chassis.unsprungMassFront`, Math.max(car.tyres.front.unsprungKg, 5), "Front wheels/mass");
  else P.leftOut.push("unsprung masses: the XML has no wheel mass (Speed Dreams' default is 20 kg); the base's kept");
  if (car.tyres.rear.unsprungKg !== void 0) P.set(`${C}.chassis.unsprungMassRear`, Math.max(car.tyres.rear.unsprungKg, 5), "Rear wheels/mass");
  P.set(`${C}.chassis.wheelInertiaFront`, car.tyres.front.inertia, "Front wheels/inertia + Front Axle/inertia \xF7 2");
  P.set(`${C}.chassis.wheelInertiaRear`, car.tyres.rear.inertia, "Rear wheels/inertia + Rear Axle/inertia \xF7 2");
  P.set(`${C}.chassis.maxRoadWheelDeg`, car.steerLockDeg, "Steer/steer lock");
  const widen = (r, v) => [Math.min(r[0], Math.floor(v * 10) / 10), Math.max(r[1], Math.ceil(v * 10) / 10)];
  P.set("frontCamberRange", widen(base.frontCamberRange, car.tyres.front.camberDeg), "Front wheels/camber (the garage's range, to hold it)");
  P.set("rearCamberRange", widen(base.rearCamberRange, car.tyres.rear.camberDeg), "Rear wheels/camber (the garage's range, to hold it)");
  const e = car.engine;
  if (e.torque.length < 2) throw new Error(`${car.name}: its engine has no torque curve (Engine/data points)`);
  const power = e.torque.map(([rpm, nm]) => [Number(rpm.toPrecision(6)), Number((nm * rpm * Math.PI / 30 / 1e3).toPrecision(6))]);
  P.set(`${C}.engine.powerCurve`, power, "Engine/data points (rpm, Tq): crank power = Tq \xD7 \u03C9");
  P.set(`${C}.engine.idleRpm`, e.idleRpm, "Engine/tickover");
  P.set(`${C}.engine.inertia`, e.inertia, "Engine/inertia");
  const maxTq = Math.max(...e.torque.filter(([rpm]) => rpm >= e.idleRpm && rpm <= e.limiterRpm).map(([, nm]) => nm));
  P.set(
    `${C}.engine.coastCurve`,
    sample(0, Math.max(e.limiterRpm, e.idleRpm + 100), 6, (rpm) => rpm < e.idleRpm ? 0 : e.brakeLinear * (rpm / RAD_S_TO_RPM) + e.brakeCoeff * maxTq),
    "Engine/brake linear coefficient \xD7 \u03C9 + brake coefficient \xD7 max torque"
  );
  if (e.revLimitFeature) P.set(`${C}.engine.limiterCutS`, 0.1, "Features/realistic rev limiter (a 0.1 s cut)");
  if (c.engine.turbo) {
    P.set(`${C}.engine.turbo.spoolUpS`, 0.01, "Engine/data points (the full torque at once: simuv5 has no turbo lag)");
    P.set(`${C}.engine.turbo.spoolDownS`, 0.01, "Engine/data points (the full torque at once: simuv5 has no turbo lag)");
  }
  P.set("turbo", e.turbo, "Engine/turbo (the telemetry's boost; the torque curve already holds it)");
  const peak = power.reduce((a, b) => b[1] > a[1] ? b : a);
  const lps = 75e-9 * peak[1] * 1e3 * e.fuelFactor;
  if (lps > 0) P.set("fuelLPerS1000Rpm", lps / (peak[0] / 1e3), "Engine/fuel cons factor (at peak power)");
  const g = car.gears;
  if (!g.ratios.length) throw new Error(`${car.name}: its gearbox has no forward gears (Gearbox/gears/1\u2026)`);
  P.set(`${C}.gearbox.ratios`, g.ratios, "Gearbox/gears/1\u2026n/ratio");
  P.set(`${C}.gearbox.reverse`, g.reverse, "Gearbox/gears/r/ratio");
  const diffSec = car.drive === "FWD" ? "Front" : car.drive === "4WD" ? "Central" : "Rear";
  P.set(`${C}.gearbox.finalDrive`, car.diff.ratio, `${diffSec} Differential/ratio`);
  P.set(`${C}.gearbox.efficiency`, g.efficiency, "Gearbox/gears/*/efficiency \xD7 the differential's efficiency");
  P.set(`${C}.gearbox.shiftTimeS`, g.shiftTimeS, "Gearbox/shift time");
  if (P.has(`${C}.gearbox.downshiftTimeS`)) P.set(`${C}.gearbox.downshiftTimeS`, g.shiftTimeS, "Gearbox/shift time");
  P.set(`${C}.gearbox.shiftTorqueFraction`, 0, "Gearbox/shift time (no drive through a change)");
  if (base.config.gearSets) {
    P.set(`${C}.gearSets`, [{ ratios: g.ratios, reverse: g.reverse, finalDrive: car.diff.ratio }], "Gearbox/gears (the garage's one gear set)");
  }
  const tq = (rpm) => {
    const pts = e.torque;
    if (rpm <= pts[0][0]) return pts[0][1];
    for (let i = 1; i < pts.length; i++) if (rpm <= pts[i][0]) return pts[i - 1][1] + (pts[i][1] - pts[i - 1][1]) * (rpm - pts[i - 1][0]) / (pts[i][0] - pts[i - 1][0]);
    return 0;
  };
  const ups = [];
  for (let i = 0; i + 1 < g.ratios.length; i++) {
    const step = g.ratios[i + 1] / g.ratios[i];
    let best = e.limiterRpm;
    for (let rpm = e.limiterRpm; rpm > e.idleRpm; rpm -= 25) {
      if (tq(rpm) * g.ratios[i] >= tq(rpm * step) * g.ratios[i + 1]) break;
      best = rpm;
    }
    ups.push(best);
  }
  const upshift = Math.min(e.limiterRpm - 150, ups.length ? ups.reduce((a, b) => a + b, 0) / ups.length : e.limiterRpm - 150);
  const meanStep = g.ratios.length > 1 ? Math.pow(g.ratios[g.ratios.length - 1] / g.ratios[0], 1 / (g.ratios.length - 1)) : 0.7;
  const scaleRpm = (v) => v / c.gearbox.gears.redline_rpm * e.limiterRpm;
  P.set(`${C}.gearbox.gears.redline_rpm`, e.limiterRpm, "Engine/revs limiter");
  P.set(`${C}.gearbox.gears.upshift_rpm`, upshift, "Engine/data points, Gearbox/gears (where the next gear pulls harder)");
  P.set(`${C}.gearbox.gears.downshift_rpm`, Math.max(e.idleRpm + 300, upshift * meanStep - 300), "the up-shift point \xD7 the mean gear step");
  if (c.gearbox.gears.brake_downshift_rpm !== void 0) {
    P.set(`${C}.gearbox.gears.brake_downshift_rpm`, Math.min(e.limiterRpm - 300, scaleRpm(c.gearbox.gears.brake_downshift_rpm)), "Engine/revs limiter (the base's share of it)");
  }
  P.set(`${C}.clutch.biteRpm`, Math.max(e.idleRpm + 100, scaleRpm(c.clutch.biteRpm)), "Engine/revs limiter, tickover (the base's bite as a share)");
  P.set(`${C}.clutch.lockRpm`, Math.max(e.idleRpm + 600, scaleRpm(c.clutch.lockRpm)), "Engine/revs limiter, tickover (the base's lock as a share)");
  if (c.clutch.launchRpm !== void 0) P.set(`${C}.clutch.launchRpm`, scaleRpm(c.clutch.launchRpm), "Engine/revs limiter (the base's launch as a share)");
  if (c.clutch.maxTorqueNm < 1.2 * maxTq) P.set(`${C}.clutch.maxTorqueNm`, 1.5 * maxTq, "Engine/data points (1.5 \xD7 its maximum torque)");
  if (car.drive === "FWD") P.set(`${C}.drivenAxle`, "front", "Drivetrain/type FWD", "the base can't drive its front wheels");
  else if (c.drivenAxle !== void 0) P.set(`${C}.drivenAxle`, "rear", `Drivetrain/type ${car.drive}`);
  if (car.drive === "4WD") P.leftOut.push(`Drivetrain/type 4WD: ${c.awd ? "the base's centre coupling kept as it is" : "the base drives one axle; this car drives its rear wheels only"}`);
  const d = car.diff;
  const ramp = c.differential.settings;
  const cotRamp = (deg) => 1 / Math.tan(deg * Math.PI / 180);
  const lockGain = (share, rampDeg) => share / (ramp.friction_faces * cotRamp(rampDeg));
  let lockPower = 0;
  let lockCoast = 0;
  let preload = 0;
  if (d.type === "SPOOL") {
    preload = 2e4;
  } else if (d.type === "LIMITED SLIP") {
    lockPower = d.maxSlipBias;
  } else if (d.type === "1.5 WAY LSD" || d.type === "ELECTRONIC LSD") {
    lockPower = d.maxSlipBias;
    lockCoast = d.coastSlipBias;
  } else if (d.type === "VISCOUS COUPLER") {
    lockPower = 0.3;
    lockCoast = 0.3;
    P.leftOut.push(`${diffSec} Differential/type VISCOUS COUPLER: as a 30 % ramp lock both ways (no viscous model here)`);
  } else if (d.type !== "FREE") {
    P.leftOut.push(`${diffSec} Differential/type ${d.type}: Speed Dreams drives nothing through it; an open differential here`);
  }
  P.set(`${C}.differential.settings.power`, Math.min(1, lockGain(lockPower, ramp.power_ramp_deg)), `${diffSec} Differential/type ${d.type}, max slip bias`);
  P.set(`${C}.differential.settings.coast`, Math.min(1, lockGain(lockCoast, ramp.coast_ramp_deg)), `${diffSec} Differential/type ${d.type}, coast max slip bias`);
  P.set(`${C}.differential.settings.preload`, preload, `${diffSec} Differential/type ${d.type}`);
  const bf = car.brakes.frontWheelNm;
  const br = car.brakes.rearWheelNm;
  P.set(`${C}.brakes.maxTorqueNm`, bf + br, "Brake System/max pressure \xD7 (disk diameter / 2 \xD7 piston area \xD7 mu) of a front and a rear wheel");
  P.set(`${C}.brakes.front_bias`, Math.min(0.8, Math.max(0.3, bf / (bf + br))), "Brake System/front-rear brake repartition and the discs (front wheel's share)");
  const tF = car.tyres.front;
  const tR = car.tyres.rear;
  const curveF = sdTyreCurve(tF);
  const curveR = sdTyreCurve(tR);
  const slotMu = (t, slot) => {
    if (!car.compounds) return t.mu[""];
    const name = slot === "soft" ? "soft" : slot === "medium" ? "medium" : slot === "hard" ? "hard" : slot === "intermediate" ? "wet" : "extrem wet";
    return t.mu[name] ?? t.mu[COMPOUND_NAMES[car.compoundSet - 1] ?? "medium"] ?? t.mu[""];
  };
  const defaultName = COMPOUND_NAMES[car.compoundSet - 1] ?? "extrem wet";
  const muCurve = (t, mu) => sample(0, 3 * t.operatingLoadN, 13, (fz) => sdTyreMu(t, mu, fz));
  const slots = Object.entries(c.compoundSlots);
  const bySlot = /* @__PURE__ */ new Map();
  for (const [slot, compound] of slots) if (!bySlot.has(compound)) bySlot.set(compound, slot);
  const allSame = new Set(slots.map(([, comp]) => comp)).size === 1;
  for (const [compound, slot] of bySlot) {
    const path = `${C}.tyreCompounds.${compound}`;
    const pick = allSame ? car.compounds ? defaultName : "" : slot;
    const muF = allSame ? tF.mu[pick] ?? tF.mu[""] : slotMu(tF, slot);
    const muR = allSame ? tR.mu[pick] ?? tR.mu[""] : slotMu(tR, slot);
    const src = car.compounds ? `Wheels/Compounds/${allSame ? pick : slot === "intermediate" ? "wet" : slot === "wet" ? "extrem wet" : slot}/mu` : "Wheels/mu";
    P.set(`${path}.front`, { width: tF.width, radius: tF.radius, rimRadius: tF.rimRadius }, "Front wheels/rim diameter, tire width, tire height-width ratio");
    P.set(`${path}.rear`, { width: tR.width, radius: tR.radius, rimRadius: tR.rimRadius }, "Rear wheels/rim diameter, tire width, tire height-width ratio");
    const md2 = `${path}.modelData`;
    const front = muCurve(tF, muF);
    if (P.has(`${md2}.dyCurve`)) {
      P.set(`${md2}.dyCurve`, front, `${src} \xD7 load factor (operating load, load factor min/max)`);
      if (P.has(`${md2}.dxCurve`)) P.set(`${md2}.dxCurve`, front, `${src} \xD7 load factor (the same both ways in Speed Dreams)`);
    } else {
      const fz0 = at(base, `${md2}.Fz0`);
      const m1 = sdTyreMu(tF, muF, fz0);
      const m2 = sdTyreMu(tF, muF, 2 * fz0);
      const exp = 1 + Math.log(m2 / m1) / Math.log(2);
      P.set(`${md2}.Dy0`, m1, `${src} \xD7 load factor at the base's Fz0`);
      P.set(`${md2}.Dx0`, m1, `${src} \xD7 load factor at the base's Fz0`);
      P.set(`${md2}.lsExpY`, exp, "Wheels/load factor min/max, operating load (the load law's slope)");
      P.set(`${md2}.lsExpX`, exp, "Wheels/load factor min/max, operating load (the load law's slope)");
    }
    const alphaF = Math.asin(Math.min(0.9, curveF.peakSlip)) * 180 / Math.PI;
    P.set(`${md2}.friction_limit_angle`, alphaF, "Front wheels/stiffness, dynamic friction, elasticity factor (the magic formula's peak)");
    P.set(`${md2}.slip_ratio_limit`, curveF.peakSlip, "Front wheels/stiffness, dynamic friction, elasticity factor (the same peak slip both ways)");
    if (P.has(`${md2}.longStiffnessMult`)) P.set(`${md2}.longStiffnessMult`, Math.tan(alphaF * Math.PI / 180) / curveF.peakSlip, "the same peak slip both ways");
    if (P.has(`${md2}.peakSlipLoadGain`)) P.set(`${md2}.peakSlipLoadGain`, 0, "Speed Dreams' peak slip doesn't move with load");
    P.set(`${md2}.use_slip_falloff`, true, "Front wheels/dynamic friction");
    P.set(`${md2}.falloff_level`, tF.dynamicFriction, "Front wheels/dynamic friction (the sliding force over the peak)");
    const tanPeak = Math.tan(alphaF * Math.PI / 180);
    const f2 = curveF.at(2 * curveF.peakSlip);
    const level = tF.dynamicFriction;
    const slope = f2 > level + 1e-3 && f2 < 1 ? ((1 - level) / (f2 - level) - 1) / tanPeak : 50;
    P.set(`${md2}.falloff_slope`, slope, "Front wheels/stiffness, dynamic friction, elasticity factor (the curve at twice the peak)");
    if (P.has(`${md2}.curveFullness`)) {
      P.set(`${md2}.curveFullness`, Math.max(0, Math.min(1, tF.stiffness * tanPeak / 3 - 1)), "Front wheels/stiffness (the slope at no slip)");
    }
    const ro = `${path}.rearOverride.modelData`;
    const rearCurve = muCurve(tR, muR);
    if (P.has(`${ro}.dyCurve`)) P.set(`${ro}.dyCurve`, rearCurve, `${src} (rear) \xD7 load factor`);
    if (P.has(`${ro}.dxCurve`)) P.set(`${ro}.dxCurve`, rearCurve, `${src} (rear) \xD7 load factor`);
    if (P.has(`${ro}.friction_limit_angle`)) P.set(`${ro}.friction_limit_angle`, Math.asin(Math.min(0.9, curveR.peakSlip)) * 180 / Math.PI, "Rear wheels/stiffness, dynamic friction, elasticity factor");
    if (P.has(`${ro}.falloff_level`)) P.set(`${ro}.falloff_level`, tR.dynamicFriction, "Rear wheels/dynamic friction");
    if (P.has(`${ro}.peakSlipLoadGain`)) P.set(`${ro}.peakSlipLoadGain`, 0, "Speed Dreams' peak slip doesn't move with load");
    if (P.has(`${ro}.slip_ratio_limit`)) P.set(`${ro}.slip_ratio_limit`, curveR.peakSlip, "Rear wheels/stiffness, dynamic friction, elasticity factor");
    if (P.has(`${ro}.longStiffnessMult`)) P.set(`${ro}.longStiffnessMult`, Math.tan(Math.asin(Math.min(0.9, curveR.peakSlip))) / curveR.peakSlip, "the same peak slip both ways");
  }
  const muDiff = Math.abs(sdTyreMu(tR, tR.mu[""], tR.operatingLoadN) / sdTyreMu(tF, tF.mu[""], tF.operatingLoadN) - 1);
  if (muDiff > 0.03 && !P.has(`${C}.tyreCompounds.${slots[0][1]}.rearOverride.modelData.dyCurve`)) {
    P.leftOut.push(`Rear wheels' own grip (${(muDiff * 100).toFixed(0)} % from the front's): the base shares one grip curve between its axles`);
  }
  for (const [axle, s, t] of [["front", car.suspension.front, tF], ["rear", car.suspension.rear, tR]]) {
    const A = axle === "front" ? "Front" : "Rear";
    const b2 = s.bellcrank * s.bellcrank;
    const sp = `${C}.suspensions.${axle}`;
    P.set(`${sp}.springs.wheel_rate`, s.spring * b2, `${A} suspensions/spring \xD7 bellcrank\xB2 (Speed Dreams' N/m)`);
    if (P.has(`${sp}.springs.helper_rate`)) P.set(`${sp}.springs.helper_rate`, 0, `${A} suspensions (no helper spring)`);
    P.set(`${sp}.arb`, s.arb * s.bellcrank, `${A} Anti-Roll Bar/spring \xD7 the suspension's bellcrank`);
    P.set(`${sp}.staticCamber`, t.camberDeg, `${A} wheels/camber`);
    P.set(`${sp}.bumpStop.range`, Math.max(5e-3, t.rideHeight - s.packers), `${A} wheels/ride height \u2212 ${A} suspensions/packers`);
    const hard = at(base, `${sp}.bumpStop.hardStop`);
    const baseRange = at(base, `${sp}.bumpStop.range`);
    if (hard) P.set(`${sp}.bumpStop.hardStop.range`, Math.max(6e-3, t.rideHeight - s.packers) + Math.max(0, hard.range - baseRange), `${A} wheels/ride height (the base's second stop as far beyond)`);
    P.set(`${sp}.droopTravel`, Math.max(0.01, s.course - t.rideHeight), `${A} suspensions/suspension course \u2212 ride height`);
    if (Math.abs(t.toeDeg) > 0.01) P.leftOut.push(`${A} wheels/toe ${t.toeDeg.toFixed(2)}\xB0: Speed Dreams turns both wheels the same way (a steering offset), not a toe`);
    const dc = `${C}.suspensions.dampers_controller.${axle}`;
    P.set(`${dc}.base`, { slow_bump: s.slowBump * b2, slow_rebound: s.slowRebound * b2, fast_bump: s.fastBump * b2, fast_rebound: s.fastRebound * b2 }, `${A} suspensions/slow & fast bump & rebound \xD7 bellcrank\xB2`);
    P.set(`${dc}.fastThresholdMs`, s.bumpKnee / s.bellcrank, `${A} suspensions/bump limit velocity \xF7 bellcrank`);
    if (P.has(`${dc}.fastReboundThresholdMs`)) P.set(`${dc}.fastReboundThresholdMs`, s.reboundKnee / s.bellcrank, `${A} suspensions/rebound limit velocity \xF7 bellcrank`);
    const zero = { slow_bump: 0, slow_rebound: 0, fast_bump: 0, fast_rebound: 0 };
    for (const mode of ["heave", "roll", "pitch"]) P.set(`${dc}.${mode}`, zero, `(Speed Dreams' dampers are the corners' only: no ${mode} damper)`);
  }
  if (params.has("Front Heave Spring", "spring") && (params.num("Front Heave Spring", "spring") ?? 0) > 0) P.leftOut.push("Front Heave Spring: the base's heave element kept");
  if (params.has("Rear Heave Spring", "spring") && (params.num("Rear Heave Spring", "spring") ?? 0) > 0) P.leftOut.push("Rear Heave Spring: the base's heave element kept");
  P.set(`${C}.aero.front_target_height`, rhF, "Front wheels/ride height");
  P.set(`${C}.aero.rear_target_height`, rhR, "Rear wheels/ride height");
  const floorShift = -car.gcHeight - c.aero.floorOffsetY;
  P.set(`${C}.aero.floorOffsetY`, -car.gcHeight, "Car/GC height (the floor is the reference plane)");
  if (c.aero.plank) P.set(`${C}.aero.plank.y`, c.aero.plank.y + floorShift, "Car/GC height (the plank moves with the floor)");
  if (c.aero.rhMap) {
    P.set(`${C}.aero.rhMap.frontPickupY`, c.aero.rhMap.frontPickupY + floorShift, "Car/GC height (the pickups move with the floor)");
    P.set(`${C}.aero.rhMap.rearPickupY`, c.aero.rhMap.rearPickupY + floorShift, "Car/GC height (the pickups move with the floor)");
    P.set(`${C}.aero.rhMap.activeAero`, { dClAFront: 0, dClARear: 0, dCdA: 0 }, "(no active aero in Speed Dreams)");
  }
  if (base.hasErs) {
    P.set("hasErs", false, "(no hybrid in Speed Dreams)");
    P.set(`${C}.ers.ERS_MAX_DEPLOY`, 0, "(no hybrid in Speed Dreams)");
    P.set(`${C}.ers.maxHarvestW`, 0, "(no hybrid in Speed Dreams)");
    P.set(`${C}.ers.ERS_MAX_CHARGE`, 1, "(no hybrid in Speed Dreams: an empty store)");
    P.set(`${C}.ers.topGearLiftHarvestW`, 0, "(no hybrid in Speed Dreams)");
  }
  if (base.hasDrs) P.set("hasDrs", false, "(no DRS in Speed Dreams)");
  const muAt = (t, mu, share) => sdTyreMu(t, mu, car.massKg * G * share / 2);
  const sdMu = (muAt(tF, slotMu(tF, "medium"), car.frontWeight) + muAt(tR, slotMu(tR, "medium"), 1 - car.frontWeight)) / 2;
  const medium = c.tyreCompounds[c.compoundSlots.medium];
  const baseLoad = c.chassis.totalMassKg * G / 4;
  const baseMu = medium.modelData.dyCurve ? interp(medium.modelData.dyCurve, baseLoad) : medium.modelData.Dy0 * Math.pow(baseLoad / medium.modelData.Fz0, medium.modelData.lsExpY - 1);
  const gripRatio = sdMu / baseMu;
  P.set("padLateralMu", base.padLateralMu * gripRatio, `Wheels/mu at the static loads (${sdMu.toFixed(2)} against the base's ${baseMu.toFixed(2)})`);
  P.set("braking.lowG", base.braking.lowG * gripRatio, "Wheels/mu at the static loads (the braking guide's grip)");
  return { car, base: choice.base, classId: choice.classId, year: choice.year, reason: choice.reason, patch: P.patch, rows: P.rows, leftOut: P.leftOut };
}
function interp(pts, x) {
  if (x <= pts[0][0]) return pts[0][1];
  for (let i = 1; i < pts.length; i++) if (x <= pts[i][0]) return pts[i - 1][1] + (pts[i][1] - pts[i - 1][1]) * (x - pts[i - 1][0]) / (pts[i][0] - pts[i - 1][0]);
  return pts[pts.length - 1][1];
}
var SD_KEYS_NOT_CARRIED = [
  "Wheels/pressure, temperatures, hysteresis, wear, cooling factors: Speed Dreams' own heat and wear model; the base's tyre heat, wear and pressure model is kept",
  "Wheels/camber's grip term (1 + 0.05 sin(\u221218 \xD7 camber)): the base's camber model applies",
  "Brakes/inertia, Clutch/inertia, Drivetrain/inertia: unused or lost in simuv5",
  "Engine/turbo rpm, turbo factor, turbo lag, capacity, cylinders: unused by simuv5 (the sound's turbo only)",
  "Front & Rear Axle/roll center height: unused by simuv5 (its roll centre is the ground); the base's suspension geometry is kept",
  "Car/fuel tank, initial fuel: the base's fuel model and tank",
  "Features/enable abs, enable tcl, enable esp: the base's driver aids"
];

// scripts/mods/importers/sd-car.ts
function sharedDirs(carDir) {
  const data = [join(carDir, "..", "..", "..", "data"), join(SD_DATA_DIR, "data")];
  return {
    objects: data.map((d) => join(d, "objects")).filter(existsSync),
    textures: data.map((d) => join(d, "textures")).filter(existsSync),
    sound: data.map((d) => join(d, "sound")).filter(existsSync)
  };
}
var findIn = (dirs, file) => dirs.map((d) => join(d, file)).find((p) => existsSync(p));
function plainName(name, where, car) {
  if (!plainFileName(name)) throw new Error(`${car}: ${where} is ${JSON.stringify(name)}, which is not a plain file name`);
  return name;
}
function liveryCandidates(carDir, car) {
  const re = new RegExp(`^${car.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}-(.+)\\.(png|jpe?g|rgb|bmp|tga)$`, "i");
  const ids = /* @__PURE__ */ new Set();
  for (const f of readdirSync(carDir)) {
    const m = re.exec(f);
    if (!m) continue;
    const id = m[1].replace(/-preview$/i, "");
    if (!/^(preview|int|rpm|speed|src|template)$/i.test(id)) ids.add(id);
  }
  return [...ids].sort();
}
function subLine(car, year) {
  const e = car.engine;
  const layout = e.cylinders ? `${(e.shape ?? "").toLowerCase() === "v" ? "V" : (e.shape ?? "").toLowerCase() === "h" ? "flat-" : (e.shape ?? "").toLowerCase() === "w" ? "W" : "straight-"}${e.cylinders}` : "";
  const engine = [e.capacityL ? `${e.capacityL.toFixed(1)} L` : "", layout].filter(Boolean).join(" ");
  const drive = car.drive === "FWD" ? "front-wheel drive" : car.drive === "4WD" ? "four-wheel drive" : "rear-wheel drive";
  return [String(year), engine, drive].filter(Boolean).join(" \xB7 ");
}
function expectedTopSpeed(car, drag) {
  const kw = Math.max(...car.engine.torque.filter(([rpm]) => rpm <= car.engine.limiterRpm).map(([rpm, nm]) => nm * rpm * Math.PI / 30 / 1e3));
  const byPower = Math.cbrt(kw * 1e3 * car.gears.efficiency / Math.max(0.05, drag));
  const top = car.gears.ratios[car.gears.ratios.length - 1] * car.diff.ratio;
  const byGearing = car.engine.limiterRpm * Math.PI / 30 / top * car.tyres.rear.radius;
  return Math.min(byPower, byGearing) * 3.6;
}
function liveryLocalIds(ids) {
  const out = /* @__PURE__ */ new Map();
  const taken = /* @__PURE__ */ new Set();
  for (const id of ids) {
    let local = localIdFrom(id);
    for (let n = 2; taken.has(local); n++) local = `${localIdFrom(id).slice(0, 16 - `-${n}`.length).replace(/[-_]+$/, "")}-${n}`;
    taken.add(local);
    out.set(id, local);
  }
  return out;
}
function carLocalId(car) {
  if (car.length <= 16) return localIdFrom(car);
  return localIdFrom(car.replace(/^[a-z0-9]+-/i, ""));
}
function pinnedCar(carDir, car) {
  let recorded = null;
  try {
    recorded = fetchedSource(carDir);
  } catch {
    return null;
  }
  const pin = readPins().cars[car];
  if (!recorded || !pin || recorded.car !== car || basename(carDir) !== car) return null;
  const same = pin.commit ? recorded.pinned.repo === pin.repo && recorded.pinned.commit === pin.commit : recorded.pinned.zip === pin.zip && recorded.pinned.sha256 === pin.sha256;
  return same ? pin : null;
}
function headerReading(file) {
  if (!file || !existsSync(file)) return null;
  const notice = xmlLeadingComments(decodeText(readFileSync2(file)));
  return notice.trim() ? { ...readLicenceText(notice), holders: [] } : null;
}
var namingOne = (r, what) => r.licences.length ? r : { ...r, problems: [...r.problems, `${what} name no licence this tool knows`] };
function carLicence(carDir, car, liveryIds, opts) {
  const statements = [];
  const byLivery = {};
  for (const s of statementFiles(carDir)) {
    const parts = statementParts(s.file, car, liveryIds);
    if (!parts.length) statements.push(s);
    for (const id of parts) (byLivery[id] ??= []).push(s);
  }
  const liveries = {};
  for (const [id, files] of Object.entries(byLivery)) {
    liveries[id] = { files, reading: namingOne(mergeReadings(files.map((f) => f.reading)), files.map((f) => f.file).join(", ")) };
  }
  const fromList = !statements.length && !!opts.pin;
  const art = statements.length ? namingOne(mergeReadings(statements.map((s) => s.reading)), statements.map((s) => s.file).join(", ")) : opts.pin ? readLicenceEntry(opts.pin.license) : { licences: [], problems: ["no readme or licence file in the car's folder, and it wasn't fetched at the revision the official list pins"], holders: [] };
  const headers = [headerReading(join(carDir, `${car}.xml`)), headerReading(opts.category)].filter((r) => !!r);
  return { statements, fromList, reading: mergeReadings([art, ...headers]), liveries };
}
var SD_DATA_DEFAULT = { licences: ["FAL-1.3"], problems: [], holders: [] };
var SD_DATA_CREDITS = { sound: { folder: "sound", file: "SoundCredits.txt" } };
function sharedFileReading(path, rel) {
  const statements = statementFiles(dirname(path));
  const credits = SD_DATA_CREDITS[rel.split("/")[0]];
  if (credits) {
    try {
      const pinned = sdSharedFile(credits.folder, credits.file);
      if (!pinned) throw new Error("not in the pinned data");
      if (!statements.some((s) => s.path === pinned)) statements.push(...statementFiles(dirname(pinned)).filter((s) => s.path === pinned));
    } catch (err) {
      const from = `${credits.folder}/${credits.file}`;
      return { reading: { licences: [], problems: [`Speed Dreams' credits for it (${from}) could not be fetched: ${err.message}`], holders: [] }, from };
    }
  }
  const stem = basename(rel).replace(/\.[^.]+$/, "").replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  for (const s of statements) {
    const entry = s.text.replace(/\r/g, "").split(/\n\s*\n/).find((b) => new RegExp(`(?<![a-z0-9_-])${stem}(?![a-z0-9_-])`, "i").test(b));
    if (entry) return { reading: namingOne(readLicenceText(entry), `${s.file}'s entry for ${basename(rel)}`), from: s.file };
  }
  return { reading: SD_DATA_DEFAULT, from: "Speed Dreams' default for its data" };
}
var md = (s) => s.replace(/\|/g, "\\|");
function conversionReport(o) {
  const p = o.phys;
  const lines = [
    `# ${o.title}: converted from Speed Dreams`,
    "",
    `- Source: ${o.source}`,
    `- Authors: ${o.authors}`,
    `- Licence: ${o.licence}`,
    `- Physics: a patch on the \`${p.base}\` model (${p.reason}).`,
    `- Sound: ${o.sound}`,
    "",
    "## Aero",
    "",
    `Speed Dreams' downforce at rest height (N per (m/s)\xB2): front ${o.targets.front.toFixed(3)}, rear ${o.targets.rear.toFixed(3)}; drag ${o.targets.drag.toFixed(3)}.`,
    `Driven in the game's simulation after the fit: front ${o.fit.measured.front.toFixed(3)}, rear ${o.fit.measured.rear.toFixed(3)}; drag ${o.fit.measured.drag.toFixed(3)}.`,
    ...o.fit.notes.map((n) => `- ${n}`),
    ""
  ];
  if (o.sanity) {
    const s = o.sanity;
    lines.push(
      "## Driven headless",
      "",
      `- Top speed ${s.topSpeedKmh.toFixed(0)} km/h, 0\u2013100 km/h in ${s.zeroTo100S?.toFixed(1) ?? "\u2014"} s, stopping from 100 km/h in ${s.stop100M?.toFixed(1) ?? "\u2014"} m.`,
      s.lap ? `- A lap of the bundled circuit on the autopilot: ${s.lap.timeS?.toFixed(2) ?? "unfinished"} s, ${s.lap.offTrackS.toFixed(1)} s off track.` : "",
      ""
    );
  }
  lines.push("## Mapping", "", "| Speed Dreams | Profile | Value |", "| --- | --- | --- |");
  for (const r of p.rows) lines.push(`| ${md(r.from)} | \`${r.to}\` | ${md(r.value)} |`);
  lines.push("", "## Not carried", "");
  for (const l of [...p.leftOut, ...SD_KEYS_NOT_CARRIED, ...o.leftOutLiveries]) lines.push(`- ${l}`);
  return `${lines.join("\n")}
`;
}
var importer = {
  summary: "a Speed Dreams car (its folder, or --fetch <car> from the official repositories)",
  usage: `<car folder> | --fetch <car> [--base <model>] [--id <car id>] [--class <class>] [--year <year>] [--personal]
  --fetch <car>            download the car (its folder's name, e.g. ls2-cavallo-360r) at its pinned revision first
  --base <model>           the vehicle model to build its physics on (default: the closest to the car)
  --id <id>                the car's id in the package (default: its folder's name)
  --class <class>          the game's class it joins: ${MOD_CAR_CLASSES.join(", ")} (default: by its Speed Dreams
                           category)
  --year <year>            its year in the menus (default: by its category)
  --category <file>        its category's XML, when it isn't beside the car (\u2026/cars/categories/<category>.xml)
  --personal               convert a car whose licence doesn't let it be shared; the package says so
  --no-lap                 skip the autopilot lap of the bundled circuit (the straight-line checks still run)
  --skip-drive-check       package it even when the headless drive finds a problem
${PACKAGE_USAGE}
  Default package id: sd.<car>.`,
  async run(argv) {
    const work = mkdtempSync(join(tmpdir(), "sd-car-"));
    try {
      return await importer.convert(argv, work);
    } finally {
      if (argv.includes("--keep-build")) console.log(`      the working copy is kept in ${work}`);
      else rmSync(work, { recursive: true, force: true });
    }
  },
  async convert(argv, work) {
    const { values, positionals } = parseImportArgs(argv, {
      fetch: { type: "string" },
      base: { type: "string" },
      id: { type: "string" },
      class: { type: "string" },
      year: { type: "string" },
      category: { type: "string" },
      personal: { type: "boolean" },
      "no-lap": { type: "boolean" },
      "skip-drive-check": { type: "boolean" }
    });
    if (values.fetch && positionals.length) throw new Error("give a car folder or --fetch <car>, not both");
    const carDir = values.fetch ? await fetchSdCar(values.fetch) : positionals[0] && resolve(positionals[0]);
    if (!carDir || !existsSync(carDir)) throw new Error("name the car's folder (\u2026/cars/models/<car>), or --fetch <car>");
    const car = basename(carDir);
    const xml = join(carDir, `${car}.xml`);
    if (!existsSync(xml)) throw new Error(`${carDir}: no ${car}.xml (the folder must keep the car's own name)`);
    if (values.base && !PHYSICS_BASES.includes(values.base)) throw new Error(`--base must be one of ${PHYSICS_BASES.join(", ")}`);
    const chosenClass = classOption(values.class);
    if (values.year !== void 0 && !/^\d{4}$/.test(values.year)) throw new Error(`--year must be a year (1890 to 2100), not "${values.year}"`);
    const own = SdParams.read(xml);
    const ownCategory = own.str("Car", "category");
    const category = ownCategory === void 0 ? void 0 : plainName(ownCategory, "Car/category", car);
    let params = own;
    let categoryFile = values.category && resolve(values.category);
    if (!categoryFile && category) {
      const beside = join(carDir, "..", "..", "categories", `${category}.xml`);
      try {
        categoryFile = existsSync(beside) ? beside : sdCategoryFile(category);
      } catch (err) {
        throw new Error(`${car}: its category ${category} is not beside it and could not be fetched (${err.message}); pass --category <file>`);
      }
    }
    if (categoryFile && existsSync(categoryFile)) params = own.mergeOver(SdParams.read(categoryFile));
    else if (category) throw new Error(`${car}: no category file ${categoryFile}`);
    const pinned = pinnedCar(carDir, car);
    const liveryIds = liveryCandidates(carDir, car);
    const lic = carLicence(carDir, car, liveryIds, { pin: pinned, category: categoryFile });
    const personal = !!values.personal;
    if (!isShareable(lic.reading) && !personal) {
      throw new Error(
        `${car}: not converted, its licence doesn't clearly let it be shared (${lic.reading.problems.join("; ")}). Ask its authors, or convert it for yourself with --personal (the package then says it is for personal use only).`
      );
    }
    const leftOutLiveries = [];
    const liveriesOk = liveryIds.filter((id) => {
      const own2 = lic.liveries[id];
      if (!own2 || isShareable(own2.reading) || personal) return true;
      leftOutLiveries.push(`livery ${id}: its statement (${own2.files.map((f) => f.file).join(", ")}) doesn't clearly let it be shared (${own2.reading.problems.join("; ")})`);
      return false;
    });
    const sharedParts = [];
    const phys = sdCarPhysics(params, { base: values.base });
    const classId = chosenClass ?? phys.classId;
    const year = values.year ? Number(values.year) : phys.year;
    if (!(year >= 1890 && year <= 2100)) throw new Error(`--year must be a year (1890 to 2100), not ${year}`);
    const baseProfile = VEHICLE_MODELS[phys.base].simProfile;
    const pkgCarId = carLocalId(values.id ?? car);
    const profileOf = (patch2) => {
      const r = modSimProfile(baseProfile, { format: MOD_PHYSICS_FORMAT, profile: patch2 }, `mod:sd/${pkgCarId}`);
      if (!r.ok) throw new Error(`${car}: the physics patch breaks the game's rules (a converter bug):
  ${r.errors.join("\n  ")}`);
      return r.profile;
    };
    profileOf(phys.patch);
    const targets = sdAeroTargets(phys.car);
    const fit = fitAero(baseProfile, phys.patch, targets, profileOf);
    let patch = withAero(phys.patch, fit.aero);
    let profile = profileOf(patch);
    console.log(`      physics: ${phys.base} (${phys.reason}); ${phys.rows.length} values from the XML, ${phys.leftOut.length} left at the base's`);
    const expected = expectedTopSpeed(phys.car, targets.drag);
    const circuit = values["no-lap"] ? void 0 : bundledCircuit();
    const sanity = driveSanity(profile, { minTopSpeedKmh: 0.75 * expected, maxTopSpeedKmh: 1.1 * expected + 10, maxStop100M: 60 }, circuit);
    console.log(
      `      driven: ${sanity.topSpeedKmh.toFixed(0)} km/h top (power and gearing allow ${expected.toFixed(0)}), 0\u2013100 in ${sanity.zeroTo100S?.toFixed(1) ?? "\u2014"} s, 100\u20130 in ${sanity.stop100M?.toFixed(1) ?? "\u2014"} m${sanity.lap ? `, a lap in ${sanity.lap.timeS?.toFixed(2) ?? "\u2014"} s` : ""}`
    );
    if (!sanity.ok) {
      const msg = `${car}: the converted car fails the headless drive: ${sanity.problems.join("; ")}`;
      if (!values["skip-drive-check"]) throw new Error(`${msg} (--skip-drive-check packages it anyway)`);
      console.log(`      ${msg}`);
    }
    const ffb = await fitFfbReference(profile);
    if (!("why" in ffb)) {
      patch = withFfbReference(patch, ffb.referenceNm);
      profile = profileOf(patch);
    }
    console.log(ffbWords(ffb));
    const paramsJson = join(work, "params.json");
    const sections = {};
    for (const [path, key, a] of params.entries()) (sections[path] ??= {})[key] = a.val;
    writeFileSync(paramsJson, JSON.stringify({ sections }));
    const shared = sharedDirs(carDir);
    const G2 = "Graphic Objects";
    for (const prefix of new Set([params.str(G2, "3d front wheel"), params.str(G2, "3d rear wheel"), params.str(G2, "3d wheel") ?? "wheel"].filter(Boolean))) {
      const f = plainName(`${prefix}0.acc`, `its wheel model (${G2}/3d \u2026 wheel "${prefix}")`, car);
      if (!existsSync(join(carDir, f)) && !findIn(shared.objects, f)) sdSharedFile("objects", f);
      const sharedWheel = existsSync(join(carDir, f)) ? void 0 : findIn(sharedDirs(carDir).objects, f);
      if (sharedWheel) {
        const w = sharedFileReading(sharedWheel, `objects/${f}`);
        if (!isShareable(w.reading) && !personal) throw new Error(`${car}: its wheels are Speed Dreams' shared ${f}, which can't be shared (${w.reading.problems.join("; ")}, ${w.from}); --personal converts it for you alone`);
        sharedParts.push({ what: `the shared wheel ${f}`, ...w });
      }
    }
    const glb = join(work, `${pkgCarId}.glb`);
    const skinsOut = join(work, "skins");
    const thumb = join(work, "thumb.webp");
    const info = join(work, "info.json");
    const sharedArgs = [...sharedDirs(carDir).objects, ...sharedDirs(carDir).textures].flatMap((d) => ["--shared", d]);
    runPython("scripts/cars/port_sd_car.py", [carDir, glb, "--params", paramsJson, ...sharedArgs, "--skins-out", skinsOut, "--thumb", thumb, "--info", info], {
      requirements: null,
      withPackages: ["numpy==2.4.3", "pillow==13.0.0"]
    });
    const ported = JSON.parse(readFileSync2(info, "utf8"));
    const sample2 = plainName(params.str("Sound", "engine sample") ?? "engine-1.wav", "Sound/engine sample", car);
    let samplePath = existsSync(join(carDir, sample2)) ? join(carDir, sample2) : findIn(shared.sound, sample2);
    if (!samplePath) {
      try {
        samplePath = sdSharedFile("sound", sample2) ?? void 0;
      } catch (err) {
        console.log(`      its engine sample ${sample2}: ${err.message}`);
      }
    }
    let sampleLeftOut = "";
    if (samplePath && !samplePath.startsWith(carDir + sep)) {
      const smp = sharedFileReading(samplePath, `sound/${sample2}`);
      if (isShareable(smp.reading) || personal) sharedParts.push({ what: `the shared engine sample ${sample2}`, ...smp });
      else {
        sampleLeftOut = `Speed Dreams' shared engine sample ${sample2} (${smp.reading.problems.join("; ")}, ${smp.from})`;
        samplePath = void 0;
      }
    }
    let sound = { car: classSoundCar(classId) };
    let soundNote = "";
    const rpmScale = params.num("Sound", "rpm scale") ?? 1;
    const ffmpeg = spawnSync("ffmpeg", ["-version"], { stdio: "ignore" }).status === 0 ? "ffmpeg" : null;
    if (!samplePath) soundNote = `the game's ${classSoundCar(classId)} (${sampleLeftOut ? `${sampleLeftOut} can't be shared` : `the engine sample ${sample2} was not found`})`;
    else if (!ffmpeg) soundNote = `the game's ${classSoundCar(classId)} (ffmpeg isn't installed, so its engine sample ${sample2} couldn't be converted)`;
    else if (!(rpmScale > 0)) soundNote = `the game's ${classSoundCar(classId)} (Sound/rpm scale is ${rpmScale}, so its engine sample has no pitch)`;
    else {
      const audio = join(work, "audio");
      try {
        runPython(
          "scripts/audio/port_sd_sound.py",
          [samplePath, audio, "--rpm-scale", String(rpmScale), "--limiter", String(Math.round(phys.car.engine.limiterRpm)), "--idle", String(Math.round(phys.car.engine.idleRpm)), "--source", `Speed Dreams: ${car} (${sample2})`, "--ffmpeg", ffmpeg],
          { requirements: null, withPackages: ["numpy==2.4.3", "scipy==1.18.1", "fsb5"] }
        );
        sound = { dir: audio, limiterRpm: phys.car.engine.limiterRpm };
        soundNote = `its own engine sample (${sample2}), resampled to Speed Dreams' pitch at each rpm of the bank (rpm scale ${rpmScale}: the sample's own pitch at ${Math.round(5729.58 / rpmScale)} rpm), at Speed Dreams' loudness on and off throttle`;
      } catch (err) {
        soundNote = `the game's ${classSoundCar(classId)} (its engine sample ${sample2} couldn't be converted: ${err.message})`;
      }
    }
    const title = (phys.car.name || car).trim();
    const sourceUrl = pinned?.commit ? `${pinned.repo.replace(/\.git$/, "")}/src/commit/${pinned.commit}` : pinned?.zip;
    const keptLiveries = ported.liveries.filter((l) => liveriesOk.includes(l.id)).map((l) => lic.liveries[l.id]).filter((l) => !!l);
    const held = mergeReadings([lic.reading, ...keptLiveries.map((l) => l.reading), ...sharedParts.map((p) => p.reading)]);
    const terms = creditLicence(held);
    const authorList = mergeNames(
      mergeReadings([...lic.statements, ...keptLiveries.flatMap((l) => l.files)].map((s) => s.reading)).holders,
      (pinned?.author ?? "").split(/\s*,\s*|\s+and\s+/).filter(Boolean)
    );
    const authors = authorLine(authorList);
    const credit = packageCredit(
      {
        author: authors || "Speed Dreams contributors",
        license: terms.license,
        url: sourceUrl ?? "https://www.speed-dreams.net/",
        licenseUrl: terms.licenseUrl,
        note: terms.note ?? `Speed Dreams' ${title}, converted to LibreCorsa (model, liveries, sound and physics on the ${phys.base} model).`
      },
      { authorUrl: "https://www.speed-dreams.net/" }
    );
    const { info: pkgInfo, packageDir } = importTarget(
      { ...values, package: values.package ?? packageIdFrom("sd", car) },
      {
        author: "sd",
        name: values.name ?? `${title} (Speed Dreams)`,
        credit,
        description: `${title}, a ${phys.car.category} car from Speed Dreams, converted with its liveries and sound; physics on the ${phys.base} model.`
      }
    );
    const kept = ported.liveries.filter((l) => liveriesOk.includes(l.id));
    const localIds = liveryLocalIds(kept.map((l) => l.id));
    const skins = kept.map((l) => ({ id: localIds.get(l.id), name: l.name, swatch: l.swatch, dir: l.dir }));
    const extraFiles = licenceTextFiles(held).map((f) => ({ from: f.from, to: `cars/${pkgCarId}/${f.name}` }));
    const statements = [...new Map([...lic.statements, ...keptLiveries.flatMap((l) => l.files)].map((s) => [s.path, s])).values()];
    for (const s of statements.filter((x) => x.readable)) extraFiles.push({ from: s.path, to: `cars/${pkgCarId}/${carriedName("speed-dreams", s.file)}` });
    const conversion = join(work, "CONVERSION.md");
    writeFileSync(
      conversion,
      conversionReport({
        car,
        title,
        source: sourceUrl ?? carDir,
        phys,
        fit,
        targets,
        sanity,
        sound: soundNote,
        authors: authorList.join(", ") || "Speed Dreams contributors",
        licence: [
          `${credit.license}${lic.fromList ? " (from Speed Dreams' official asset list: the car's folder has no licence file)" : ""}${terms.personal ? `. ${terms.note}: ${held.problems.join("; ")}` : ""}`,
          ...sharedParts.map((p) => `${p.what}: ${p.reading.licences.join(", ") || "no licence"} (${p.from})`)
        ].join("; "),
        leftOutLiveries: [...leftOutLiveries, ...sampleLeftOut ? [`${sampleLeftOut}: the game's ${classSoundCar(classId)} sound instead`] : []]
      })
    );
    extraFiles.push({ from: conversion, to: `cars/${pkgCarId}/CONVERSION.md` });
    const out = packageCar({
      packageDir,
      info: pkgInfo,
      car: {
        localId: pkgCarId,
        title: title.slice(0, 80),
        sub: subLine(phys.car, year).slice(0, 120),
        badge: (title.split(/\s+/).pop() ?? title).slice(0, 16),
        classId,
        year,
        base: phys.base,
        physicsPatch: patch,
        ...ported.bodyPlan ? { bodyPlan: ported.bodyPlan } : {},
        credit
      },
      model: glb,
      thumb: ported.thumb ?? void 0,
      paint: ported.paint,
      skins,
      sound,
      extraFiles
    });
    report(packageDir, out.checked);
    for (const w of ported.warnings) console.log(`      note: ${w}`);
    for (const l of leftOutLiveries) console.log(`      left out: ${l}`);
    if (out.skipped.length) console.log(`      left out: ${out.skipped.join(", ")}`);
    console.log(`      licence: ${credit.license}${lic.fromList ? " (from the official asset list)" : ""}${terms.personal ? `. ${terms.note} (${held.problems.join("; ")})` : ""}`);
    console.log(`      sound: ${soundNote}`);
    console.log(`      ${out.contentId} in ${packageDir}`);
    if (!out.checked.ok) throw new Error(`${packageDir}: the package fails the game's checks`);
    return packageDir;
  }
};
function bundledCircuit() {
  const track = getActiveTrackData(1200);
  const file = track.meshUrl && join(REPO_ROOT, "public", track.meshUrl.replace(/^\//, ""));
  return file && existsSync(file) ? { track, root: loadGlbGeometry(file) } : void 0;
}
var sd_car_default = importer;
export {
  carLicence,
  sd_car_default as default,
  liveryLocalIds,
  pinnedCar
};
