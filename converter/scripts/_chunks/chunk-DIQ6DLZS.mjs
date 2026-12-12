import { createRequire as __lcCreateRequire } from "node:module";
import { existsSync as __lcExists } from "node:fs";
import { fileURLToPath as __lcFileURLToPath, pathToFileURL as __lcPathToFileURL } from "node:url";
import { dirname as __lcDirname, join as __lcJoin } from "node:path";
const require = __lcCreateRequire(import.meta.url);
const __lcRoot = (() => { let d = __lcDirname(__lcFileURLToPath(import.meta.url)); while (!__lcExists(__lcJoin(d, "converter.json")) && __lcDirname(d) !== d) d = __lcDirname(d); return d; })();
const __lcUrlOf = (rel) => __lcPathToFileURL(__lcJoin(__lcRoot, rel)).href;

// scripts/ai/lib/line-judging.ts
function isCleanLap(l, maxErrM = 2.5) {
  return Number.isFinite(l.lapS) && l.wallHits === 0 && l.offTrackFrames <= 12 && l.maxErrM < maxErrM;
}
function noWorseLap(l, than) {
  return (Number.isFinite(l.lapS) || !Number.isFinite(than.lapS)) && l.wallHits <= than.wallHits && l.offTrackFrames <= than.offTrackFrames;
}
function excusedJudges(current, strict, maxErrM = 2.5) {
  const clean = current.map((l) => isCleanLap(l, maxErrM));
  const anyClean = clean.some(Boolean);
  return clean.map((c) => !strict && anyClean && !c);
}
function candidatePasses(cand, current, excused, maxErrM = 2.5) {
  return cand.every((l, k) => isCleanLap(l, maxErrM) || excused[k] && noWorseLap(l, current[k]));
}
function timedLaps(laps, excused) {
  return laps.reduce((a, l, k) => a + (excused[k] ? 0 : l.lapS), 0);
}

export {
  isCleanLap,
  noWorseLap,
  excusedJudges,
  candidatePasses,
  timedLaps
};
