import { createRequire as __lcCreateRequire } from "node:module";
import { existsSync as __lcExists } from "node:fs";
import { fileURLToPath as __lcFileURLToPath, pathToFileURL as __lcPathToFileURL } from "node:url";
import { dirname as __lcDirname, join as __lcJoin } from "node:path";
const require = __lcCreateRequire(import.meta.url);
const __lcRoot = (() => { let d = __lcDirname(__lcFileURLToPath(import.meta.url)); while (!__lcExists(__lcJoin(d, "converter.json")) && __lcDirname(d) !== d) d = __lcDirname(d); return d; })();
const __lcUrlOf = (rel) => __lcPathToFileURL(__lcJoin(__lcRoot, rel)).href;
import {
  MAX_LIVERIES,
  ac_car_default,
  carModel,
  carTitle,
  previewOf,
  soundBanks,
  soundCarFor,
  uiFile
} from "../../_chunks/chunk-L5AIHLWT.mjs";
import "../../_chunks/chunk-IXKHOHOM.mjs";
import "../../_chunks/chunk-ZH5DIOW6.mjs";
import "../../_chunks/chunk-2ITQ4H4Z.mjs";
import "../../_chunks/chunk-BZBSHHEN.mjs";
import "../../_chunks/chunk-Y7WLNMHC.mjs";
import "../../_chunks/chunk-NBUOI2H2.mjs";
import "../../_chunks/chunk-DKAFSABB.mjs";
import "../../_chunks/chunk-MLVZYGDU.mjs";
import "../../_chunks/chunk-LLF3GSFJ.mjs";
import "../../_chunks/chunk-OA57P4JC.mjs";
import "../../_chunks/chunk-KHJ6GSIE.mjs";
import "../../_chunks/chunk-GYIERVA6.mjs";
import "../../_chunks/chunk-UAJMXFLH.mjs";
import "../../_chunks/chunk-64VMYLPK.mjs";
import "../../_chunks/chunk-5HIUSGH6.mjs";
import "../../_chunks/chunk-M3KT3LUI.mjs";
import "../../_chunks/chunk-P7V2EJ4H.mjs";
export {
  MAX_LIVERIES,
  carModel,
  carTitle,
  ac_car_default as default,
  previewOf,
  soundBanks,
  soundCarFor,
  uiFile
};
