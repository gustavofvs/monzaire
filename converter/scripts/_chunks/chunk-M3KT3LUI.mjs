import { createRequire as __lcCreateRequire } from "node:module";
import { existsSync as __lcExists } from "node:fs";
import { fileURLToPath as __lcFileURLToPath, pathToFileURL as __lcPathToFileURL } from "node:url";
import { dirname as __lcDirname, join as __lcJoin } from "node:path";
const require = __lcCreateRequire(import.meta.url);
const __lcRoot = (() => { let d = __lcDirname(__lcFileURLToPath(import.meta.url)); while (!__lcExists(__lcJoin(d, "converter.json")) && __lcDirname(d) !== d) d = __lcDirname(d); return d; })();
const __lcUrlOf = (rel) => __lcPathToFileURL(__lcJoin(__lcRoot, rel)).href;

// src/lib/sim/mod-suspension.ts
function modCornerStops(c) {
  const kHeave = c.heave ? 0.5 * c.heave.springRate : 0;
  const p = c.progressiveRate ?? 0;
  let d = (c.staticLoadN - c.springRate * c.rodLength - kHeave * (c.heave?.rodLength ?? 0)) / (c.springRate + kHeave);
  if (p > 0) {
    const rest = c.staticLoadN - kHeave * ((c.heave?.rodLength ?? 0) - c.rodLength);
    const kLin = c.springRate + kHeave;
    d = 2 * rest / (kLin + Math.sqrt(kLin * kLin + 4 * p * rest)) - c.rodLength;
  }
  return {
    staticOffsetM: d,
    packerGapM: c.packerRange - c.rodLength - d,
    bumpStopGapM: c.bumpStopUp - d,
    droopM: c.bumpStopDn + d,
    heavePackerGapM: c.heave ? c.heave.packerRange - c.heave.rodLength - d : NaN,
    heaveBumpStopGapM: c.heave ? c.heave.bumpStopUp - d : NaN
  };
}
function modBodyHeightM(tyreRadiusM, tyreDeflectionM, baseY, staticOffsetM) {
  return tyreRadiusM - tyreDeflectionM - (baseY + staticOffsetM);
}

export {
  modCornerStops,
  modBodyHeightM
};
