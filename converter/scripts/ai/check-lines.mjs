import { createRequire as __lcCreateRequire } from "node:module";
import { existsSync as __lcExists } from "node:fs";
import { fileURLToPath as __lcFileURLToPath, pathToFileURL as __lcPathToFileURL } from "node:url";
import { dirname as __lcDirname, join as __lcJoin } from "node:path";
const require = __lcCreateRequire(import.meta.url);
const __lcRoot = (() => { let d = __lcDirname(__lcFileURLToPath(import.meta.url)); while (!__lcExists(__lcJoin(d, "converter.json")) && __lcDirname(d) !== d) d = __lcDirname(d); return d; })();
const __lcUrlOf = (rel) => __lcPathToFileURL(__lcJoin(__lcRoot, rel)).href;
import {
  isCleanLap
} from "../_chunks/chunk-DIQ6DLZS.mjs";
import {
  physicsLap,
  physicsLapLine,
  physicsLapProfileLine,
  physicsLapVehicle
} from "../_chunks/chunk-ZIS7OASZ.mjs";
import {
  loadGlbGeometry
} from "../_chunks/chunk-4UKR5ZUR.mjs";
import "../_chunks/chunk-OA57P4JC.mjs";
import {
  aiTrackFor
} from "../_chunks/chunk-KHJ6GSIE.mjs";
import {
  aiLineOffsetM,
  getActiveTrackData,
  planCheckFor,
  setActiveTrack,
  tracksOwnPlanChecks
} from "../_chunks/chunk-GYIERVA6.mjs";
import "../_chunks/chunk-UAJMXFLH.mjs";
import "../_chunks/chunk-64VMYLPK.mjs";
import "../_chunks/chunk-5HIUSGH6.mjs";
import "../_chunks/chunk-M3KT3LUI.mjs";
import "../_chunks/chunk-P7V2EJ4H.mjs";

// scripts/ai/check-lines.ts
import { readFileSync, writeFileSync } from "node:fs";
var argv = process.argv.slice(2);
var opt = (name, fallback) => {
  const i = argv.indexOf(`--${name}`);
  return i >= 0 && argv[i + 1] !== void 0 ? argv[i + 1] : fallback;
};
var trackId = opt("track", "spielberg");
var cars = opt("cars", "lc26,f12026-car,amg-gt3").split(",").map((c) => physicsLapVehicle(c));
var grip = Number(opt("grip", "0.95"));
var ceiling = opt("ceiling", "").split(",").filter(Boolean).map(Number).filter((g) => g > grip).sort((a, b) => a - b);
var forcedLine = opt("line", "");
var write = argv.includes("--write");
var path = `public/tracks/${trackId}/track_data.json`;
var raw = JSON.parse(readFileSync(path, "utf8"));
setActiveTrack(trackId, raw);
var track = getActiveTrackData(1200);
var t = aiTrackFor(track);
var root = loadGlbGeometry(`public${track.meshUrl}`);
var offsetsOf = (line) => {
  const o = new Float64Array(t.n);
  for (let i = 0; i < t.n; i++) o[i] = aiLineOffsetM(track.getSampleAtDistance(i * t.ds), line);
  return o;
};
var lines = /* @__PURE__ */ new Map();
var legacyPlans = { ...raw.metadata.aiPlans ?? {} };
var byLine = structuredClone(raw.metadata.aiPlansByLine ?? {});
var storeFor = (line, car) => (line === "f1" || line === "gt3") && !tracksOwnPlanChecks(car) ? legacyPlans : byLine[line] ??= {};
var checks = {};
var checkedOn = /* @__PURE__ */ new Map();
for (const car of cars) {
  const own = physicsLapProfileLine(car, track);
  const line = forcedLine || physicsLapLine(car, track);
  if (write && !(line === own || own === "road" && line === "gt3"))
    throw new Error(`--write: ${car} never drives the ${line} line (its profile's is the ${own} line); leave it out or drop --write`);
}
var ownLaps = {};
for (const car of cars) {
  const line = forcedLine || physicsLapLine(car, track);
  checkedOn.set(car, line);
  let offsets = lines.get(line);
  if (!offsets) lines.set(line, offsets = offsetsOf(line));
  const lap = physicsLap(track, root, car, offsets, grip, void 0, { line });
  const ok = isCleanLap(lap, 3);
  const r3 = (x) => Math.round(x * 1e3) / 1e3;
  checks[car] = storeFor(line, car)[car] = {
    ok,
    physicsLapS: r3(lap.lapS),
    planLapS: r3(lap.plan.lapS),
    wallHits: lap.wallHits,
    offTrackFrames: lap.offTrackFrames,
    maxErrM: r3(lap.maxErrM),
    checked: (/* @__PURE__ */ new Date()).toISOString().slice(0, 10)
  };
  console.log(
    `${trackId} \xB7 ${car} (${line} line): ${ok ? "PASS" : "FAIL"} ${lap.lapS.toFixed(3)} s (plan ${lap.plan.lapS.toFixed(3)} s), ${lap.wallHits} barrier hits, ${lap.offTrackFrames} off-track frames, worst ${lap.maxErrM.toFixed(2)} m off the line`
  );
  if (ok && ceiling.length) {
    let best = grip;
    for (const g of ceiling) {
      const l = physicsLap(track, root, car, offsets, g, void 0, { line });
      const clean = isCleanLap(l, 2.5) && l.lapS < lap.lapS;
      console.log(`  grip ${g}: ${clean ? "clean" : "not clean"} ${l.lapS.toFixed(3)} s, ${l.wallHits} barrier hits, ${l.offTrackFrames} off-track frames, worst ${l.maxErrM.toFixed(2)} m`);
      if (!clean) break;
      best = g;
    }
    checks[car].maxGrip = best;
  } else if (!ok) delete checks[car].maxGrip;
  if (argv.includes("--own")) {
    const o = physicsLap(track, root, car, offsets, grip, void 0, { plan: false, line });
    ownLaps[car] = { lapS: o.lapS, offTrackFrames: o.offTrackFrames, wallHits: o.wallHits, maxErrM: o.maxErrM };
    console.log(`  own driver: ${o.lapS.toFixed(3)} s, ${o.wallHits} barrier hits, ${o.offTrackFrames} off-track frames, worst ${o.maxErrM.toFixed(2)} m`);
  }
}
if (opt("json", "")) {
  const mine = Object.fromEntries(cars.map((c) => [c, { ...checks[c], line: checkedOn.get(c), ownLapS: ownLaps[c]?.lapS, own: ownLaps[c] }]));
  writeFileSync(opt("json", ""), JSON.stringify({ track: trackId, grip, ceiling, checks: mine }, null, 1));
}
if (write) {
  const meta = raw.metadata;
  meta.aiPlans = legacyPlans;
  if (Object.keys(byLine).length) meta.aiPlansByLine = byLine;
  const out = JSON.stringify(raw);
  setActiveTrack(trackId, JSON.parse(out));
  const back = getActiveTrackData(1200);
  for (const [line, was] of lines) {
    let worst = 0;
    for (let i = 0; i < t.n; i++) worst = Math.max(worst, Math.abs(aiLineOffsetM(back.getSampleAtDistance(i * t.ds), line) - was[i]));
    if (!(worst < 1e-6)) {
      console.error(`Not written: read back, the ${line} line is ${worst.toFixed(3)} m from the one checked`);
      process.exit(1);
    }
  }
  for (const car of cars) {
    const line = checkedOn.get(car);
    const got = planCheckFor(car, line);
    const want = checks[car];
    const lapMatches = got !== void 0 && got.ok === want.ok && (Number.isFinite(want.physicsLapS) ? got.physicsLapS === want.physicsLapS : !Number.isFinite(got.physicsLapS));
    if (lapMatches) continue;
    console.error(`Not written: read back, ${car}'s check on the ${line} line is not where the game reads it`);
    process.exit(1);
  }
  writeFileSync(path, out);
  console.log(`Wrote ${path}`);
}
process.exit(0);
