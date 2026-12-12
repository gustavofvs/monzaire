import { createRequire as __lcCreateRequire } from "node:module";
import { existsSync as __lcExists } from "node:fs";
import { fileURLToPath as __lcFileURLToPath, pathToFileURL as __lcPathToFileURL } from "node:url";
import { dirname as __lcDirname, join as __lcJoin } from "node:path";
const require = __lcCreateRequire(import.meta.url);
const __lcRoot = (() => { let d = __lcDirname(__lcFileURLToPath(import.meta.url)); while (!__lcExists(__lcJoin(d, "converter.json")) && __lcDirname(d) !== d) d = __lcDirname(d); return d; })();
const __lcUrlOf = (rel) => __lcPathToFileURL(__lcJoin(__lcRoot, rel)).href;
import {
  BUILT_IN_CAR_IDS,
  MOD_CAR_CLASSES
} from "./chunk-MLVZYGDU.mjs";
import {
  VEHICLE_MODELS
} from "./chunk-OA57P4JC.mjs";
import {
  VEHICLE_CLASS_META,
  VEHICLE_CLASS_OF,
  VEHICLE_MODEL_IDS,
  isVehicleClassId
} from "./chunk-KHJ6GSIE.mjs";

// scripts/mods/lib/car-classes.ts
var PHYSICS_BASES = VEHICLE_MODEL_IDS.filter((id) => VEHICLE_MODELS[id].simProfile);
var PREFERRED_BASES = [
  "f12026-car",
  "amg-gt3",
  "mtr-496r",
  "lc-lmdh",
  "copa-montana",
  "bmw-m1-procar",
  "vw-scirocco-gtx",
  "cat04"
];
var NOT_A_DEFAULT = /* @__PURE__ */ new Set(["ka100"]);
function classBase(cls) {
  const order = [.../* @__PURE__ */ new Set([...PREFERRED_BASES, ...PHYSICS_BASES])];
  return order.find((id) => VEHICLE_CLASS_OF[id] === cls && PHYSICS_BASES.includes(id) && !NOT_A_DEFAULT.has(id)) ?? null;
}
var CLASS_SOUND = { f1: "lc26", classic: "porsche-934-rsr" };
function classSoundCar(cls) {
  const own = CLASS_SOUND[cls];
  if (own && BUILT_IN_CAR_IDS.has(own)) return own;
  const base = classBase(cls);
  return base && BUILT_IN_CAR_IDS.has(base) ? base : "lc26";
}
function classOption(value) {
  if (value === void 0) return void 0;
  if (!isVehicleClassId(value)) throw new Error(`--class ${value}: the game's classes are ${MOD_CAR_CLASSES.join(", ")}`);
  return value;
}
var classLabel = (cls) => VEHICLE_CLASS_META[cls].label;

export {
  classBase,
  classSoundCar,
  classOption,
  classLabel
};
