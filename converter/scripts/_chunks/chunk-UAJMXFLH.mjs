import { createRequire as __lcCreateRequire } from "node:module";
import { existsSync as __lcExists } from "node:fs";
import { fileURLToPath as __lcFileURLToPath, pathToFileURL as __lcPathToFileURL } from "node:url";
import { dirname as __lcDirname, join as __lcJoin } from "node:path";
const require = __lcCreateRequire(import.meta.url);
const __lcRoot = (() => { let d = __lcDirname(__lcFileURLToPath(import.meta.url)); while (!__lcExists(__lcJoin(d, "converter.json")) && __lcDirname(d) !== d) d = __lcDirname(d); return d; })();
const __lcUrlOf = (rel) => __lcPathToFileURL(__lcJoin(__lcRoot, rel)).href;
import {
  text
} from "./chunk-64VMYLPK.mjs";

// src/lib/sim/sim-realism.ts
var SIM_REALISM_LEVELS = ["casual", "standard", "full"];
var SIM_REALISM_FLAGS = {
  casual: { tyreWearScale: 0, thermalGripScale: 0.25, fuelUse: false, wetSeverity: 0.5, coldGarageStart: false },
  standard: { tyreWearScale: 1, thermalGripScale: 0.5, fuelUse: false, wetSeverity: 0.75, coldGarageStart: false },
  full: { tyreWearScale: 1, thermalGripScale: 1, fuelUse: false, wetSeverity: 1, coldGarageStart: true }
};
var FULL_REALISM = SIM_REALISM_FLAGS.full;
var SIM_REALISM_LABELS = {
  casual: { get label() {
    return text("game.realism.casual");
  }, get detail() {
    return text("game.realism.casualDetail");
  } },
  standard: { get label() {
    return text("game.realism.standard");
  }, get detail() {
    return text("game.realism.standardDetail");
  } },
  full: { get label() {
    return text("game.realism.full");
  }, get detail() {
    return text("game.realism.fullDetail");
  } }
};
function realismThermalGrip(thermal, flags) {
  return 1 - (1 - thermal) * flags.thermalGripScale;
}

export {
  SIM_REALISM_LEVELS,
  SIM_REALISM_FLAGS,
  FULL_REALISM,
  SIM_REALISM_LABELS,
  realismThermalGrip
};
