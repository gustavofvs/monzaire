import { createRequire as __lcCreateRequire } from "node:module";
import { existsSync as __lcExists } from "node:fs";
import { fileURLToPath as __lcFileURLToPath, pathToFileURL as __lcPathToFileURL } from "node:url";
import { dirname as __lcDirname, join as __lcJoin } from "node:path";
const require = __lcCreateRequire(import.meta.url);
const __lcRoot = (() => { let d = __lcDirname(__lcFileURLToPath(import.meta.url)); while (!__lcExists(__lcJoin(d, "converter.json")) && __lcDirname(d) !== d) d = __lcDirname(d); return d; })();
const __lcUrlOf = (rel) => __lcPathToFileURL(__lcJoin(__lcRoot, rel)).href;
import {
  ac_track_default,
  buildId,
  circuitIdFrom,
  circuitIds,
  kunosLicence,
  licenceNotice,
  packageVersion,
  readAutoEntries,
  readAutoEntry,
  trackLicence
} from "../../_chunks/chunk-TFPN7HXV.mjs";
import "../../_chunks/chunk-KNNDS42M.mjs";
import "../../_chunks/chunk-LU4YZU3R.mjs";
import "../../_chunks/chunk-NBUOI2H2.mjs";
import "../../_chunks/chunk-DKAFSABB.mjs";
import "../../_chunks/chunk-MLVZYGDU.mjs";
import "../../_chunks/chunk-OA57P4JC.mjs";
import "../../_chunks/chunk-KHJ6GSIE.mjs";
import "../../_chunks/chunk-GYIERVA6.mjs";
import "../../_chunks/chunk-UAJMXFLH.mjs";
import "../../_chunks/chunk-64VMYLPK.mjs";
import "../../_chunks/chunk-5HIUSGH6.mjs";
import "../../_chunks/chunk-M3KT3LUI.mjs";
import "../../_chunks/chunk-P7V2EJ4H.mjs";
export {
  buildId,
  circuitIdFrom,
  circuitIds,
  ac_track_default as default,
  kunosLicence,
  licenceNotice,
  packageVersion,
  readAutoEntries,
  readAutoEntry,
  trackLicence
};
