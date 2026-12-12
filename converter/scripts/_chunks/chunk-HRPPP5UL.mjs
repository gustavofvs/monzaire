import { createRequire as __lcCreateRequire } from "node:module";
import { existsSync as __lcExists } from "node:fs";
import { fileURLToPath as __lcFileURLToPath, pathToFileURL as __lcPathToFileURL } from "node:url";
import { dirname as __lcDirname, join as __lcJoin } from "node:path";
const require = __lcCreateRequire(import.meta.url);
const __lcRoot = (() => { let d = __lcDirname(__lcFileURLToPath(import.meta.url)); while (!__lcExists(__lcJoin(d, "converter.json")) && __lcDirname(d) !== d) d = __lcDirname(d); return d; })();
const __lcUrlOf = (rel) => __lcPathToFileURL(__lcJoin(__lcRoot, rel)).href;
import {
  CatmullRomCurve3,
  Vector3
} from "./chunk-5HIUSGH6.mjs";

// scripts/lib/flat-track.ts
function createFlatTestTrack(lengthM = 2e4, widthM = 600, numSamples = 4e3) {
  const ds = lengthM / numSamples;
  const tangent = new Vector3(0, 0, 1);
  const normal = new Vector3(0, 1, 0);
  const binormal = new Vector3(-1, 0, 0);
  const makeSample = (index, s) => ({
    index,
    s,
    t: s / lengthM,
    position: new Vector3(0, 0, s),
    racingLinePos: new Vector3(0, 0, s),
    tangent: tangent.clone(),
    normal: normal.clone(),
    binormal: binormal.clone(),
    bankingRad: 0,
    width: widthM,
    curvature: 0,
    verticalCurvature: 0,
    slopeSin: 0,
    sector: 1,
    turnNumber: 0,
    turnName: "Flat test pad",
    runoffStyle: "main_straight",
    kerbLeft: false,
    kerbRight: false,
    drsZone: false,
    racingLineOffset: 0,
    optimalSpeedKmh: 350,
    brakingZone: 0,
    gripMultiplier: 1
  });
  const samples = [];
  for (let i = 0; i < numSamples; i++) samples.push(makeSample(i, i * ds));
  const wrap = (s) => (s % lengthM + lengthM) % lengthM;
  const getSampleAtDistance = (s) => {
    const w = wrap(s);
    return makeSample(Math.floor(w / ds) % numSamples, w);
  };
  const locateWorldPoint = (worldX, worldZ) => {
    const s = wrap(worldZ);
    const i0 = Math.floor(s / ds) % numSamples;
    return { i0, i1: (i0 + 1) % numSamples, t: s / ds - Math.floor(s / ds), s, lateralH: -worldX };
  };
  return {
    samples,
    totalLengthM: lengthM,
    // Sea level, like the reference data the pad tests compare against
    baseAltitudeM: 0,
    spline: new CatmullRomCurve3([new Vector3(0, 0, 0), new Vector3(0, 0, lengthM)]),
    getSampleAtDistance,
    projectWorldToTrack: (worldX, worldZ) => {
      const loc = locateWorldPoint(worldX, worldZ);
      return { sample: getSampleAtDistance(loc.s), s: loc.s, lateralOffset: loc.lateralH, distSq: worldX * worldX };
    },
    locateWorldPoint,
    // No exported grid: the sims fall back to a slot just behind the line
    spawnGrid: []
  };
}

export {
  createFlatTestTrack
};
