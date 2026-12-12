import { createRequire as __lcCreateRequire } from "node:module";
import { existsSync as __lcExists } from "node:fs";
import { fileURLToPath as __lcFileURLToPath, pathToFileURL as __lcPathToFileURL } from "node:url";
import { dirname as __lcDirname, join as __lcJoin } from "node:path";
const require = __lcCreateRequire(import.meta.url);
const __lcRoot = (() => { let d = __lcDirname(__lcFileURLToPath(import.meta.url)); while (!__lcExists(__lcJoin(d, "converter.json")) && __lcDirname(d) !== d) d = __lcDirname(d); return d; })();
const __lcUrlOf = (rel) => __lcPathToFileURL(__lcJoin(__lcRoot, rel)).href;
import {
  VEHICLE_MODELS,
  createAmgGt3Sim,
  createAstonVantageGteSim,
  createAudiR8HitSim,
  createBmwM1ProcarSim,
  createBmwM6Gt3Sim,
  createCat04Sim,
  createChaparral2d67Sim,
  createChaparral2dSim,
  createCopaMontanaSim,
  createF12007Sim,
  createFerrari488GteSim,
  createLc25Sim,
  createLc26Sim,
  createLcLmdhSim,
  createLigierJsp4Sim,
  createMtr496rSim,
  createMx5Gt4Sim,
  createNissanGtrGt1Sim,
  createNissanR32Sim,
  createNissanR33Sim,
  createOreca07Sim,
  createPorsche911RsrSim,
  createPorsche934RsrSim,
  createSuzukiLianaSim,
  createVanwall680Sim,
  createVwSciroccoSim,
  createZondaC12rSim
} from "./chunk-OA57P4JC.mjs";
import {
  F12026CarSim,
  aiTrackFor,
  carLimitsFor,
  makeDrivePlan
} from "./chunk-KHJ6GSIE.mjs";
import {
  getActiveTrackMetadata,
  tracksOwnPlanChecks
} from "./chunk-GYIERVA6.mjs";

// scripts/ai/lib/physics-lap.ts
var physicsLapVehicle = (car) => {
  const vehicle = car === "f1" ? "f12026-car" : car === "gt3" ? "amg-gt3" : car;
  if (!(vehicle in VEHICLE_MODELS)) throw new Error(`unknown car "${car}" (a vehicle model id, or f1 / gt3)`);
  return vehicle;
};
function physicsLapLine(car, track) {
  return simFor(physicsLapVehicle(car), track, null).racingLineId ?? "f1";
}
function physicsLapProfileLine(car, track) {
  const sim = simFor(physicsLapVehicle(car), track, null);
  return sim.profile?.racingLine ?? sim.racingLineId ?? "f1";
}
function simFor(vehicle, track, root) {
  switch (vehicle) {
    case "amg-gt3":
      return createAmgGt3Sim(track, root);
    case "lc26":
      return createLc26Sim(track, root);
    case "lc25":
      return createLc25Sim(track, root);
    case "liana":
      return createSuzukiLianaSim(track, root);
    case "mtr-496r":
      return createMtr496rSim(track, root);
    case "zonda-c12r":
      return createZondaC12rSim(track, root);
    case "ligier-jsp4":
      return createLigierJsp4Sim(track, root);
    case "audi-r8-hit":
      return createAudiR8HitSim(track, root);
    case "oreca-07":
      return createOreca07Sim(track, root);
    case "vanwall-680":
      return createVanwall680Sim(track, root);
    case "lc-lmdh":
      return createLcLmdhSim(track, root);
    case "nissan-r33-jgtc":
      return createNissanR33Sim(track, root);
    case "nissan-r32-jtcc":
      return createNissanR32Sim(track, root);
    case "bmw-m1-procar":
      return createBmwM1ProcarSim(track, root);
    case "vw-scirocco-gtx":
      return createVwSciroccoSim(track, root);
    case "chaparral-2d":
      return createChaparral2dSim(track, root);
    case "chaparral-2d-67":
      return createChaparral2d67Sim(track, root);
    case "porsche-934-rsr":
      return createPorsche934RsrSim(track, root);
    case "copa-montana":
      return createCopaMontanaSim(track, root);
    case "bmw-m6-gt3":
      return createBmwM6Gt3Sim(track, root);
    case "mx5-gt4":
      return createMx5Gt4Sim(track, root);
    case "aston-vantage-gte":
      return createAstonVantageGteSim(track, root);
    case "porsche-911-rsr":
      return createPorsche911RsrSim(track, root);
    case "ferrari-488-gte":
      return createFerrari488GteSim(track, root);
    case "nissan-gtr-gt1":
      return createNissanGtrGt1Sim(track, root);
    case "f1-2007":
      return createF12007Sim(track, root);
    case "cat04":
      return createCat04Sim(track, root);
    default:
      return new F12026CarSim(track, root);
  }
}
function physicsLap(track, root, line, offsets, gripScale = 0.95, maxS, opts = {}) {
  if (!opts.line) return driveLap(track, root, line, offsets, gripScale, maxS, opts.plan !== false, opts.progress, opts.deadline, opts.onFrame);
  const vehicle = physicsLapVehicle(line);
  const meta = getActiveTrackMetadata();
  const hadByLine = meta.aiPlansByLine !== void 0;
  const road = (meta.aiPlansByLine ??= {}).road ??= {};
  const had = Object.prototype.hasOwnProperty.call(road, vehicle);
  const was = road[vehicle];
  road[vehicle] = { ok: opts.line === "road", physicsLapS: 0, planLapS: 0, wallHits: 0, offTrackFrames: 0, maxErrM: 0, checked: "" };
  try {
    return driveLap(track, root, line, offsets, gripScale, maxS, opts.plan !== false, opts.progress, opts.deadline, opts.onFrame);
  } finally {
    if (had) road[vehicle] = was;
    else delete road[vehicle];
    if (!hadByLine) delete meta.aiPlansByLine;
    else if (!Object.keys(road).length) delete meta.aiPlansByLine?.road;
  }
}
function driveLap(track, root, line, offsets, gripScale, maxS, onPlan, progress, deadline, onFrame) {
  const t = aiTrackFor(track);
  const vehicle = physicsLapVehicle(line);
  const plan = makeDrivePlan(t, offsets, carLimitsFor(vehicle, gripScale));
  const limitS = maxS ?? Math.max(400, 2.6 * plan.lapS + 60);
  const car = simFor(vehicle, track, root);
  car.assistPreset = "pro";
  car.aiAutopilot = true;
  car.aiPaceScale = onPlan ? 1 : 0.999;
  car.aiKickdown = tracksOwnPlanChecks(vehicle);
  car.aiPlan = onPlan ? plan : null;
  const p2p = track.pointToPoint;
  if (p2p) car.resetToStartGrid(false, 0);
  else {
    car.resetToStartGrid(true, 0);
    let i0 = Math.floor(0.6 * t.n);
    for (let i = i0; i < Math.floor(0.97 * t.n); i++) if (plan.vExpected[i] < plan.vExpected[i0]) i0 = i;
    car.teleportToDistance(i0 * t.ds, plan.vExpected[i0], plan.n[i0]);
  }
  const L = track.totalLengthM;
  const n = new Float64Array(t.n).fill(NaN), v = new Float64Array(t.n).fill(NaN), tAt = new Float64Array(t.n).fill(NaN);
  const gear = new Float64Array(t.n).fill(NaN);
  let laps = 0, prev = car.sMeters, lapStart = 0, time = 0, off = 0, maxErr = 0, sumErr = 0, cnt = 0;
  let walls = 0, lastWallMs = 0, prevVx = car.vxMs, inHit = false, maxImpact = 0;
  let contactS = 0, prevContactS = car.telemetry.f12026?.wallContactS, lastTouchT = -Infinity;
  const touches = [];
  let runS = Infinity;
  const dt = 1 / 120;
  const s0 = prev;
  const runIn = p2p ? 0 : (L - s0 + L) % L;
  let frame = 0;
  let timedOut = false, checks = 0, stallS = car.sMeters;
  while (laps < 2 && time < limitS) {
    car.step(dt, {});
    time += dt;
    const s = car.sMeters;
    if ((deadline !== void 0 || p2p) && ++checks % 120 === 0) {
      if (deadline !== void 0 && Date.now() > deadline) {
        timedOut = true;
        break;
      }
      if (p2p && checks % 7200 === 0) {
        if (Math.abs(((s - stallS + L / 2) % L + L) % L - L / 2) < 10) {
          timedOut = true;
          break;
        }
        stallS = s;
      }
    }
    if (progress && ++frame % 120 === 0) {
      const driven = p2p ? laps === 1 ? s : 0 : laps === 0 ? Math.max(0, Math.min(runIn, (s - s0 + L) % L)) : runIn + s;
      progress(Math.min(1, driven / ((p2p ? p2p.finishS : L) + runIn)));
    }
    if (s < prev - L / 2) {
      laps++;
      if (laps === 1) lapStart = time;
    }
    prev = s;
    onFrame?.(car, laps, dt);
    if (p2p && laps === 1 && s >= p2p.finishS) {
      runS = time - lapStart;
      break;
    }
    const wall = car.telemetry.f12026?.wallImpact;
    const rigidHit = !!wall && wall.atMs !== lastWallMs && wall.speedMs > 2;
    const lastSeenWallMs = lastWallMs;
    lastWallMs = wall?.atMs ?? lastWallMs;
    const decelHit = !car.telemetry.f12026 && (car.vxMs - prevVx) / dt < -75;
    prevVx = car.vxMs;
    const cs = car.telemetry.f12026?.wallContactS;
    const touched = cs !== void 0 && prevContactS !== void 0 && cs > prevContactS;
    if (laps === 1 && touched) {
      contactS += cs - prevContactS;
      if (time - lastTouchT > 0.5) touches.push({ s, n: car.lateralOffsetM, speedMs: car.vxMs });
    }
    if (touched) lastTouchT = time;
    prevContactS = cs;
    if (laps === 1) {
      if (wall && wall.atMs !== lastSeenWallMs) maxImpact = Math.max(maxImpact, wall.speedMs);
      const i = (Math.round(s / t.ds) % t.n + t.n) % t.n;
      n[i] = car.lateralOffsetM;
      v[i] = car.vxMs;
      if (!Number.isFinite(tAt[i])) tAt[i] = time - lapStart;
      gear[i] = car.telemetry.gear;
      if (car.telemetry.offTrack) off++;
      if (rigidHit || decelHit && !inHit) walls++;
      const e = Math.abs(car.lateralOffsetM - plan.n[i]);
      maxErr = Math.max(maxErr, e);
      sumErr += e;
      cnt++;
    }
    inHit = decelHit;
  }
  const lap = { lapS: p2p ? runS : laps >= 2 ? time - lapStart : Infinity, offTrackFrames: off, maxErrM: maxErr, meanErrM: cnt ? sumErr / cnt : NaN, wallHits: walls, maxWallImpactMs: maxImpact, wallContactS: contactS, wallTouches: touches, plan, n, v, t: tAt, gear };
  if (timedOut) {
    lap.lapS = Infinity;
    lap.timedOut = true;
  }
  return lap;
}

export {
  physicsLapVehicle,
  physicsLapLine,
  physicsLapProfileLine,
  physicsLap
};
