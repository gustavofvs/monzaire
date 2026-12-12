import { createRequire as __lcCreateRequire } from "node:module";
import { existsSync as __lcExists } from "node:fs";
import { fileURLToPath as __lcFileURLToPath, pathToFileURL as __lcPathToFileURL } from "node:url";
import { dirname as __lcDirname, join as __lcJoin } from "node:path";
const require = __lcCreateRequire(import.meta.url);
const __lcRoot = (() => { let d = __lcDirname(__lcFileURLToPath(import.meta.url)); while (!__lcExists(__lcJoin(d, "converter.json")) && __lcDirname(d) !== d) d = __lcDirname(d); return d; })();
const __lcUrlOf = (rel) => __lcPathToFileURL(__lcJoin(__lcRoot, rel)).href;
import {
  runTsx
} from "./chunk-MLVZYGDU.mjs";
import {
  VEHICLE_DISPLAY_NAME
} from "./chunk-KHJ6GSIE.mjs";

// scripts/mods/lib/circuit-build.ts
import { readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
var CIRCUIT_DEFAULTS = { colliderRowsPerSample: 5 };
var OVAL_DEFAULTS = { maxCrossfall: 0.7, roadResidualM: 1.5, bankedWalls: true };
function withCircuitDefaults(own, opts = {}) {
  const oval = opts.oval || own?.type === "oval";
  return { ...CIRCUIT_DEFAULTS, ...oval ? OVAL_DEFAULTS : {}, ...own ?? {} };
}
function writeCircuitSettings(file, own, opts = {}) {
  writeFileSync(file, `${JSON.stringify(withCircuitDefaults(own, opts), null, 2)}
`);
  return file;
}
var AI_CHECK_CARS = ["lc26", "f12026-car", "amg-gt3"];
function checkAiLines(builtId, work = tmpdir(), layout) {
  console.log(`==> Checking the AI's laps${layout ? ` (${layout})` : ""}`);
  const json = join(work, `${builtId}.ai-check.json`);
  try {
    runTsx("scripts/ai/check-lines.ts", ["--track", builtId, "--cars", AI_CHECK_CARS.join(","), "--write", "--json", json]);
    const out = JSON.parse(readFileSync(json, "utf8"));
    return AI_CHECK_CARS.filter((car) => out.checks[car]).map((car) => ({ car, ...out.checks[car] }));
  } catch (err) {
    console.log(`warning: The AI's laps of the circuit couldn't be checked (${err.message.split("\n")[0]}), so every car drives its own careful way round it.`);
    return null;
  } finally {
    rmSync(json, { force: true });
  }
}
function lapTime(s) {
  if (!Number.isFinite(s) || s <= 0) return "no lap";
  const tenths = Math.round(s * 10);
  return `${Math.floor(tenths / 600)}:${(tenths % 600 / 10).toFixed(1).padStart(4, "0")}`;
}
function aiCheckWords(checks) {
  const name = (c) => VEHICLE_DISPLAY_NAME[c.car] ?? c.car;
  const clean = checks.filter((c) => c.ok);
  const lines = [];
  if (clean.length) lines.push(`      The AI laps it cleanly on its plan: ${clean.map((c) => `${name(c)} ${lapTime(c.physicsLapS)}`).join(", ")}.`);
  for (const c of checks.filter((x) => !x.ok)) {
    const what = !(c.physicsLapS > 0) ? "didn't finish its lap" : [c.wallHits ? `hit a barrier ${c.wallHits === 1 ? "once" : `${c.wallHits} times`}` : "", c.offTrackFrames > 12 ? "ran off the road" : "", c.maxErrM >= 3 ? `strayed ${c.maxErrM.toFixed(1)} m off its line` : ""].filter(Boolean).join(", ") || "didn't lap cleanly";
    lines.push(`      The ${name(c)} AI ${what} on its plan here, so it drives its own careful way round instead.`);
  }
  return lines;
}
function circuitDefaultsNote(settings) {
  const rows = Math.max(1, Math.round(Number(settings.colliderRowsPerSample ?? 1)));
  const spacing = Number(settings.sampleSpacingM ?? 5);
  const parts = [`the road's physics in rows ${Number((spacing / rows).toFixed(1))} m apart`];
  if (settings.maxCrossfall !== void 0) parts.push(`banking up to ${Math.round(Math.atan(Number(settings.maxCrossfall)) * 180 / Math.PI)}\xB0`);
  if (settings.bankedWalls) parts.push("walls judged against the banking");
  return `      built with ${parts.join(", ")}`;
}

export {
  withCircuitDefaults,
  writeCircuitSettings,
  AI_CHECK_CARS,
  checkAiLines,
  lapTime,
  aiCheckWords,
  circuitDefaultsNote
};
