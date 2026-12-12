import { createRequire as __lcCreateRequire } from "node:module";
import { existsSync as __lcExists } from "node:fs";
import { fileURLToPath as __lcFileURLToPath, pathToFileURL as __lcPathToFileURL } from "node:url";
import { dirname as __lcDirname, join as __lcJoin } from "node:path";
const require = __lcCreateRequire(import.meta.url);
const __lcRoot = (() => { let d = __lcDirname(__lcFileURLToPath(import.meta.url)); while (!__lcExists(__lcJoin(d, "converter.json")) && __lcDirname(d) !== d) d = __lcDirname(d); return d; })();
const __lcUrlOf = (rel) => __lcPathToFileURL(__lcJoin(__lcRoot, rel)).href;
import {
  HOSTED_ORIGIN
} from "./chunk-OA57P4JC.mjs";

// scripts/mods/lib/ffb-fit.ts
import { existsSync, readFileSync } from "node:fs";
var RISE_TRACK_PATH = "/tracks/rwanda_official_short/track_data.json";
var FETCH_TIMEOUT_MS = 2e4;
var isTrackJson = (v) => {
  const t = v;
  return !!t && Array.isArray(t.samples) && t.samples.length > 10 && typeof t.metadata?.lengthMeters === "number";
};
async function riseTrackData(opts = {}) {
  const { DEFAULT_TRACK_FILE } = await import("./track-data-H53YTCSH.mjs");
  const local = opts.localFile === void 0 ? DEFAULT_TRACK_FILE : opts.localFile;
  if (local && existsSync(local)) {
    try {
      const raw = JSON.parse(readFileSync(local, "utf8"));
      if (isTrackJson(raw)) return { raw, from: "this copy's RISE Motordrome" };
    } catch {
    }
  }
  const sites = opts.sites ?? [
    ...process.env.LIBRECORSA_SITE ? [{ url: process.env.LIBRECORSA_SITE, name: "the launcher's copy of the site" }] : [],
    { url: HOSTED_ORIGIN, name: "librecorsa.org" }
  ];
  const failed = [];
  for (const site of sites) {
    try {
      const res = await fetch(`${site.url.replace(/\/+$/, "")}${RISE_TRACK_PATH}`, { signal: AbortSignal.timeout(FETCH_TIMEOUT_MS) });
      if (!res.ok) {
        failed.push(`${site.name} answered ${res.status}`);
        continue;
      }
      const raw = await res.json();
      if (isTrackJson(raw)) return { raw, from: `RISE Motordrome from ${site.name}` };
      failed.push(`${site.name} sent something that isn't the circuit's data`);
    } catch (err) {
      failed.push(`${site.name} couldn't be reached (${err.name === "TimeoutError" ? "no answer" : err.message})`);
    }
  }
  return { why: `RISE Motordrome's circuit data, which the fit laps, couldn't be had: ${failed.join("; ") || "no site to ask"}` };
}
var riseOnce = null;
var riseForFit = () => riseOnce ??= riseTrackData();
var FFB_P98_TARGET = 0.6;
var GAME_REFERENCE_NM = 600;
async function fitFfbReference(profile, rise) {
  const data = rise ?? await riseForFit();
  if ("why" in data) return data;
  const { DEFAULT_TRACK_ID, getActiveTrackData, setActiveTrack } = await import("./track-data-H53YTCSH.mjs");
  const { F12026CarSim } = await import("./F12026CarSim-4ONXQSN6.mjs");
  const { SIM_REALISM_FLAGS } = await import("./sim-realism-Q3E4ON7C.mjs");
  setActiveTrack(DEFAULT_TRACK_ID, data.raw);
  const track = getActiveTrackData(1200);
  const own = profile.config.chassis.ffbReferenceNm ?? GAME_REFERENCE_NM;
  const wide = 8 * own;
  const measured = { ...profile, config: { ...profile.config, chassis: { ...profile.config.chassis, ffbReferenceNm: wide } } };
  const sim = new F12026CarSim(track, null, measured);
  sim.setSimRealism?.(SIM_REALISM_FLAGS.standard);
  sim.resetToStartGrid(true);
  sim.aiAutopilot = true;
  const lap0 = sim.telemetry.lapCount;
  const samples = [];
  for (let t = 0; t < 240 && sim.telemetry.lapCount < lap0 + 1; t += 1 / 60) {
    sim.step(1 / 60, {});
    if (![sim.vxMs, sim.vyMs, sim.sMeters].every(Number.isFinite)) return { why: "its simulation stopped being numbers on the fit's lap of RISE" };
    samples.push(Math.abs(sim.telemetry.ffbTorqueNorm ?? 0) * wide);
  }
  if (sim.telemetry.lapCount < lap0 + 1 || !samples.length) return { why: "the autopilot didn't finish the fit's lap of RISE" };
  samples.sort((a, b) => a - b);
  const p98Nm = samples[Math.min(samples.length - 1, Math.floor(0.98 * (samples.length - 1)))];
  if (!(p98Nm > 0)) return { why: "its wheel gave no force on the fit's lap of RISE" };
  return { referenceNm: Math.min(3e3, Math.max(150, Math.round(p98Nm / FFB_P98_TARGET / 10) * 10)), p98Nm, before: p98Nm / own, from: data.from };
}
function withFfbReference(patch, referenceNm) {
  const config = patch.config ?? {};
  const chassis = config.chassis ?? {};
  return { ...patch, config: { ...config, chassis: { ...chassis, ffbReferenceNm: referenceNm } } };
}
var ffbWords = (fit) => "why" in fit ? `warning: Its wheel force isn't fitted, so it keeps its base's: ${fit.why}.` : ffbFitWords(fit);
var ffbFitWords = (fit) => `      wheel force: full force at ${fit.referenceNm} Nm of rack torque, its RISE lap's 98th percentile (${fit.p98Nm.toFixed(0)} Nm) at ${FFB_P98_TARGET} of it as on the game's cars (it was at ${fit.before.toFixed(2)} on its base's), on ${fit.from}`;

export {
  fitFfbReference,
  withFfbReference,
  ffbWords
};
