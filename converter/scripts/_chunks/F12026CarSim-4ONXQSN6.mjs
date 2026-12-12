import { createRequire as __lcCreateRequire } from "node:module";
import { existsSync as __lcExists } from "node:fs";
import { fileURLToPath as __lcFileURLToPath, pathToFileURL as __lcPathToFileURL } from "node:url";
import { dirname as __lcDirname, join as __lcJoin } from "node:path";
const require = __lcCreateRequire(import.meta.url);
const __lcRoot = (() => { let d = __lcDirname(__lcFileURLToPath(import.meta.url)); while (!__lcExists(__lcJoin(d, "converter.json")) && __lcDirname(d) !== d) d = __lcDirname(d); return d; })();
const __lcUrlOf = (rel) => __lcPathToFileURL(__lcJoin(__lcRoot, rel)).href;
import {
  ABS_MIN_SPEED_MS,
  DEFAULT_AID_CONTROL,
  ENDURANCE_ABS_MAPS,
  F12026CarSim,
  F12026_ELECTRONICS,
  F12026_SIM_PROFILE,
  F1_ASSIST_DIALS,
  F1_AUTOPILOT_ABS,
  F1_AUTOPILOT_TC,
  ROAD_TC,
  TC_BLEND_MS,
  TrackSampleGroundQuery
} from "./chunk-KHJ6GSIE.mjs";
import "./chunk-GYIERVA6.mjs";
import "./chunk-UAJMXFLH.mjs";
import "./chunk-64VMYLPK.mjs";
import "./chunk-5HIUSGH6.mjs";
import "./chunk-P7V2EJ4H.mjs";
export {
  ABS_MIN_SPEED_MS,
  DEFAULT_AID_CONTROL,
  ENDURANCE_ABS_MAPS,
  F12026CarSim,
  F12026_ELECTRONICS,
  F12026_SIM_PROFILE,
  F1_ASSIST_DIALS,
  F1_AUTOPILOT_ABS,
  F1_AUTOPILOT_TC,
  ROAD_TC,
  TC_BLEND_MS,
  TrackSampleGroundQuery
};
