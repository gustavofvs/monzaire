import { createRequire as __lcCreateRequire } from "node:module";
import { existsSync as __lcExists } from "node:fs";
import { fileURLToPath as __lcFileURLToPath, pathToFileURL as __lcPathToFileURL } from "node:url";
import { dirname as __lcDirname, join as __lcJoin } from "node:path";
const require = __lcCreateRequire(import.meta.url);
const __lcRoot = (() => { let d = __lcDirname(__lcFileURLToPath(import.meta.url)); while (!__lcExists(__lcJoin(d, "converter.json")) && __lcDirname(d) !== d) d = __lcDirname(d); return d; })();
const __lcUrlOf = (rel) => __lcPathToFileURL(__lcJoin(__lcRoot, rel)).href;
import {
  aiCheckWords,
  checkAiLines,
  circuitDefaultsNote,
  writeCircuitSettings
} from "../../_chunks/chunk-KNNDS42M.mjs";
import {
  packageCircuit
} from "../../_chunks/chunk-LU4YZU3R.mjs";
import {
  LINE_OPTIONS,
  LINE_USAGE,
  PACKAGE_USAGE,
  importTarget,
  lineArgs,
  localIdFrom,
  packageCredit,
  parseImportArgs,
  workingTrackId
} from "../../_chunks/chunk-DKAFSABB.mjs";
import {
  report,
  runPython
} from "../../_chunks/chunk-MLVZYGDU.mjs";
import "../../_chunks/chunk-OA57P4JC.mjs";
import "../../_chunks/chunk-KHJ6GSIE.mjs";
import "../../_chunks/chunk-GYIERVA6.mjs";
import "../../_chunks/chunk-UAJMXFLH.mjs";
import "../../_chunks/chunk-64VMYLPK.mjs";
import "../../_chunks/chunk-5HIUSGH6.mjs";
import "../../_chunks/chunk-M3KT3LUI.mjs";
import "../../_chunks/chunk-P7V2EJ4H.mjs";

// scripts/mods/importers/blender-track.ts
import { existsSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, join, resolve } from "node:path";
var importer = {
  summary: "a circuit you modelled in Blender (its glTF export and settings JSON)",
  usage: `<circuit.glb> [--settings <circuit.json>] [--id <circuit id>]
  --settings <file>        the circuit's settings (default: the GLB's name with .json), as build_blender_track.py reads them
  --id <id>                the circuit's id in the package (default: made from the GLB's name)
${LINE_USAGE}
${PACKAGE_USAGE}`,
  async run(argv) {
    const { values, positionals } = parseImportArgs(argv, { settings: { type: "string" }, id: { type: "string" }, ...LINE_OPTIONS });
    const glb = positionals[0] && resolve(positionals[0]);
    if (!glb || !existsSync(glb)) throw new Error("name the circuit's .glb (Blender: File > Export > glTF 2.0, .glb)");
    const settingsPath = resolve(values.settings ?? glb.replace(/\.glb$/i, ".json"));
    if (!existsSync(settingsPath)) throw new Error(`${settingsPath}: no settings file (name, layout, country, city, credit\u2026)`);
    const settings = JSON.parse(readFileSync(settingsPath, "utf8"));
    const credit = packageCredit(settings.credit ?? {});
    const localId = localIdFrom(values.id ?? basename(glb, ".glb"));
    const { info, packageDir } = importTarget(values, {
      author: credit.author,
      name: settings.name ?? localId,
      credit,
      description: settings.description
    });
    const builtId = workingTrackId(info.id, localId);
    const work = mkdtempSync(join(tmpdir(), "blender-track-"));
    try {
      const built = writeCircuitSettings(join(work, `${localId}.json`), settings);
      console.log(circuitDefaultsNote(JSON.parse(readFileSync(built, "utf8"))));
      runPython("scripts/tracks/build_blender_track.py", [builtId, "--glb", glb, "--settings", built, "--no-register", ...lineArgs(values)]);
      const checks = values["no-ai-check"] ? null : checkAiLines(builtId, work);
      if (checks) for (const line of aiCheckWords(checks)) console.log(line);
    } finally {
      rmSync(work, { recursive: true, force: true });
    }
    const out = packageCircuit({ builtId, packageDir, info, localId, removeBuild: !values["keep-build"] });
    report(packageDir, out.checked);
    if (out.skipped.length) console.log(`      left out (the track data doesn't name them): ${out.skipped.join(", ")}`);
    console.log(`      ${out.contentId} in ${packageDir}`);
    if (!out.checked.ok) throw new Error(`${packageDir}: the package fails the game's checks (above)`);
    return packageDir;
  }
};
var blender_track_default = importer;
export {
  blender_track_default as default
};
