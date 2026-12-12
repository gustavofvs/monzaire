import { createRequire as __lcCreateRequire } from "node:module";
import { existsSync as __lcExists } from "node:fs";
import { fileURLToPath as __lcFileURLToPath, pathToFileURL as __lcPathToFileURL } from "node:url";
import { dirname as __lcDirname, join as __lcJoin } from "node:path";
const require = __lcCreateRequire(import.meta.url);
const __lcRoot = (() => { let d = __lcDirname(__lcFileURLToPath(import.meta.url)); while (!__lcExists(__lcJoin(d, "converter.json")) && __lcDirname(d) !== d) d = __lcDirname(d); return d; })();
const __lcUrlOf = (rel) => __lcPathToFileURL(__lcJoin(__lcRoot, rel)).href;
import {
  loadGlbGeometry,
  loadTrackGeometry,
  readTrackGltfJson,
  trackModelFiles
} from "./chunk-4UKR5ZUR.mjs";
import "./chunk-5HIUSGH6.mjs";
import "./chunk-P7V2EJ4H.mjs";
export {
  loadGlbGeometry,
  loadTrackGeometry,
  readTrackGltfJson,
  trackModelFiles
};
