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
  withCircuitDefaults,
  writeCircuitSettings
} from "./chunk-KNNDS42M.mjs";
import {
  packageCircuit,
  readCircuitEntry
} from "./chunk-LU4YZU3R.mjs";
import {
  PERSONAL_USE_NOTE,
  carriedName,
  creditLicence,
  licenceTextFiles,
  mergeReadings,
  readLicenceText,
  statementFiles
} from "./chunk-NBUOI2H2.mjs";
import {
  LINE_OPTIONS,
  LINE_USAGE,
  PACKAGE_USAGE,
  importTarget,
  lineArgs,
  localIdFrom,
  packageCredit,
  parseImportArgs
} from "./chunk-DKAFSABB.mjs";
import {
  BUILT_TRACKS_DIR,
  report,
  runPython
} from "./chunk-MLVZYGDU.mjs";

// scripts/mods/importers/ac-track.ts
import { createHash } from "node:crypto";
import { existsSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
var PORTER = "scripts/tracks/port_ac_track.py";
var sourceArgs = (folder, values) => [
  "--src",
  folder,
  // As --layout=<name>, so that a folder named like an option ("-reverse") stays a name
  ...values.layout !== void 0 ? [`--layout=${values.layout}`] : [],
  ...values.settings ? ["--settings", resolve(values.settings)] : []
];
function porterJson(folder, values, flag) {
  const tmp = mkdtempSync(join(tmpdir(), "ac-track-"));
  try {
    const out = join(tmp, "entry.json");
    runPython(PORTER, ["modimport_entry", ...sourceArgs(folder, values), flag, out]);
    return JSON.parse(readFileSync(out, "utf8"));
  } finally {
    rmSync(tmp, { recursive: true, force: true });
  }
}
var readAutoEntry = (folder, values) => porterJson(folder, values, "--entry-only");
var readAutoEntries = (folder, values) => porterJson(folder, values, "--entries-only");
var packageVersion = (v) => {
  const m = /\d+(?:\.\d+){0,3}(?:[-+][\w.]+)?/.exec(v ?? "");
  return m ? m[0].slice(0, 32) : void 0;
};
function circuitIdFrom(entry) {
  const lay = entry.layout_dir;
  const folderWords = new Set(entry.folder.toLowerCase().split(/[-_ .]+/).filter(Boolean));
  const words = [...lay.matchAll(/[^-_ .]+/g)];
  const k = words.findIndex((w) => !folderWords.has(w[0].toLowerCase()) && w[0].toLowerCase() !== "layout");
  const rest = k >= 0 ? lay.slice(words[k].index) : "";
  return localIdFrom(/[a-z0-9]/i.test(rest) ? rest : lay || entry.folder);
}
function circuitIds(entries) {
  const taken = /* @__PURE__ */ new Set();
  return entries.map((e) => {
    const base = circuitIdFrom(e);
    let id = base;
    for (let k = 2; taken.has(id); k++) id = `${base.slice(0, 16 - `-${k}`.length).replace(/[-_]+$/, "")}-${k}`;
    taken.add(id);
    return id;
  });
}
function buildId(packageId, localId, from) {
  const slug = packageId.replace(/[^a-z0-9]+/g, "_").replace(/^_+|_+$/g, "");
  const hash = createHash("sha1").update(from === void 0 ? packageId : `${packageId}
${from.toLowerCase()}`).digest("hex").slice(0, 6);
  const part = from === void 0 && slug.length <= 20 ? slug : `${slug.slice(0, 13).replace(/_+$/, "")}_${hash}`;
  return `modimport_${part}_${localId.replace(/[^a-z0-9]+/g, "_")}`;
}
function kunosLicence(lic, kunos) {
  return kunos ? { ...lic, license: "unknown", licenseUrl: void 0, note: PERSONAL_USE_NOTE, personal: true, kunos } : lic;
}
function trackLicence(folder, layoutDirs, settings) {
  const dirs = [...new Set((typeof layoutDirs === "string" ? [layoutDirs] : layoutDirs).filter(Boolean))];
  const statements = [folder, ...dirs.map((d) => join(folder, d))].flatMap(
    (d, i) => statementFiles(d, { anyText: true }).map((s) => i === 0 ? s : { ...s, file: `${dirs[i - 1]}/${s.file}` })
  );
  const mod = mergeReadings(statements.map((s) => s.reading));
  if (!mod.licences.length && !mod.problems.length) mod.problems.push("the mod states no licence");
  const own = settings?.license?.trim();
  if (own && own.toLowerCase() !== "unknown") {
    const r = readLicenceText(own);
    if (!r.licences.length && !r.problems.length) {
      return { statements, reading: r, fromSettings: true, license: own, licenseUrl: settings?.licenseUrl ?? void 0, note: settings?.note ?? void 0, personal: false };
    }
    const terms2 = creditLicence(r);
    return { statements, reading: r, fromSettings: true, ...terms2, note: terms2.note ?? settings?.note ?? void 0 };
  }
  const terms = creditLicence(mod);
  return { statements, reading: mod, fromSettings: false, ...terms, note: terms.note ?? settings?.note ?? void 0 };
}
function licenceNotice(entry, lic, gameCircuits = entry._auto.gameCircuit ? [entry._auto.gameCircuit] : []) {
  const lines = [];
  for (const g of gameCircuits) {
    lines.push(`LibreCorsa hosts this circuit as "${g.id}", with ${g.author}'s permission for the game. That permission is the game's: it doesn't cover your copy.`);
  }
  if (lic.kunos) {
    lines.push(
      `FOR PERSONAL USE ONLY. ${entry.name} is Kunos Simulazioni's own circuit (${lic.kunos}), converted from your copy of`,
      "Assetto Corsa. Keep it on your own machine: don't upload, host or share it."
    );
  } else if (lic.personal) {
    lines.push(
      `FOR PERSONAL USE ONLY. ${entry.name} by ${entry.credit.author ?? "an unknown author"} ${lic.fromSettings ? "has a licence in your settings that" : "names no licence that"} lets a converted copy be shared, and the package's credit says "${PERSONAL_USE_NOTE}".`,
      ...lic.reading.problems.map((p) => `  ${p}`),
      "Keep it on your own machine: don't upload, host or share it without the author's permission. With it, add the",
      'licence to your settings and import again: --settings <file> with {"credit": {"license": "Used with permission"}}.'
    );
  } else if (lic.fromSettings) {
    lines.push(`Licence from your settings: ${lic.license}. Keep a record of the author's permission with the package.`);
  } else {
    lines.push(`Licence named by the mod: ${lic.license}. Its statements and the licence's text are in the package: credit it as they ask.`);
  }
  return lines;
}
function packageDescription(first, layouts) {
  const guessed = first._auto.facts?.some((f) => f.key === "description" && f.from.startsWith("guessed")) ?? false;
  if (!guessed || layouts < 2) return first.description;
  const by = first.credit.author && first.credit.author !== "Unknown" ? `${first.credit.author}'s` : "an";
  return `${first.name}, ${layouts} layouts, converted from ${by} Assetto Corsa mod.`;
}
var km = (m) => `${(m / 1e3).toFixed(3)} km`;
var importer = {
  summary: "an Assetto Corsa circuit mod (its track folder), every layout, set up from the mod itself",
  usage: `<track folder> [--layout <name>] [--settings <overrides.json>] [--id <circuit id>]
  <track folder>           the mod's folder in content/tracks: the one holding the .kn5 models, ui/ and data/ or the layout folders
  --layout <name>          only this layout (its folder, or its name in the game); by default every layout of the mod is
                           converted, each a circuit of the package
  --settings <file>        values to use over the ones read from the mod, for every layout (the keys AC_TRACKS entries
                           take in scripts/tracks/port_ac_track.py: name, layout, country, city, baseAltitudeM, credit\u2026)
  --id <id>                the circuit's id in the package, for a mod with one layout or with --layout (default: made
                           from the layout's folder)
${LINE_USAGE}
${PACKAGE_USAGE}`,
  async run(argv) {
    const { values, positionals } = parseImportArgs(argv, {
      layout: { type: "string" },
      settings: { type: "string" },
      id: { type: "string" },
      ...LINE_OPTIONS
    });
    const folder = positionals[0] && resolve(positionals[0]);
    if (!folder || !existsSync(folder)) throw new Error("name the mod's track folder (Assetto Corsa's content/tracks/<circuit>)");
    if (values.settings && !existsSync(resolve(values.settings))) throw new Error(`${values.settings}: no such settings file`);
    console.log("==> Reading the mod's layouts and settings");
    const read = readAutoEntries(folder, values);
    const todo = read.entries.filter((r) => !!r.entry);
    const unread = read.entries.filter((r) => r.error);
    const twins = read.entries.filter((r) => r.sameAs !== void 0);
    const keyOf = (layout) => read.layouts.find((l) => l.layout === layout)?.key ?? layout;
    for (const r of unread) console.log(`warning: The layout ${keyOf(r.layout)} can't be converted: ${r.error}`);
    for (const r of twins) console.log(`      ${keyOf(r.layout)}: the same circuit as ${keyOf(r.sameAs ?? "")} (the same road and models), converted once`);
    if (!todo.length) {
      throw new Error(
        unread.length === 1 ? unread[0].error ?? "the layout can't be converted" : `None of the mod's ${unread.length} layouts can be converted (above).`
      );
    }
    if (values.id !== void 0 && todo.length > 1) {
      throw new Error(`--id names one circuit, and this mod has ${todo.length} layouts to convert: pick one with --layout, or leave --id out`);
    }
    const first = todo[0].entry;
    const own = values.settings ? JSON.parse(readFileSync(resolve(values.settings), "utf8")).credit : void 0;
    const kunos = todo.map((r) => r.entry._auto.kunos).find(Boolean);
    if (kunos) console.log(`  Kunos Simulazioni's own circuit (${kunos}): converted from your copy of Assetto Corsa, for your own use only`);
    const lic = kunosLicence(trackLicence(read.src, todo.map((r) => r.entry.layout_dir), own && typeof own === "object" ? own : void 0), kunos);
    const credit = packageCredit({ ...first.credit, license: lic.license, licenseUrl: lic.licenseUrl ?? null, note: lic.note ?? null });
    const { info, packageDir } = importTarget(
      { ...values, version: values.version ?? packageVersion(first._auto.version) },
      { author: credit.author, name: first.name, credit, description: packageDescription(first, todo.length), folder: read.src }
    );
    const localIds = values.id !== void 0 ? [localIdFrom(values.id)] : circuitIds(todo.map((r) => r.entry));
    const builtIds = /* @__PURE__ */ new Set();
    const circuits = todo.map((r, i) => {
      let builtId = buildId(info.id, localIds[i], info.importedFrom);
      for (let k = 2; builtIds.has(builtId); k++) builtId = `${buildId(info.id, localIds[i], info.importedFrom)}_${k}`;
      builtIds.add(builtId);
      return { ...r, localId: localIds[i], builtId };
    });
    console.log(circuits.length === 1 ? "      the circuit to convert, a few minutes" : `      ${circuits.length} layouts to convert, a few minutes each`);
    const tmp = mkdtempSync(join(tmpdir(), "ac-track-"));
    const resultsFile = join(tmp, "results.json");
    let results = [];
    try {
      const ownSettings = values.settings ? JSON.parse(readFileSync(resolve(values.settings), "utf8")) : void 0;
      const oval = circuits.some((c) => c.entry.type === "oval");
      const buildSettings = writeCircuitSettings(join(tmp, "settings.json"), ownSettings, { oval });
      console.log(circuitDefaultsNote(withCircuitDefaults(ownSettings, { oval })));
      try {
        runPython(PORTER, [
          circuits.map((c) => c.builtId).join(","),
          "--src",
          read.src,
          ...circuits.map((c) => `--layout=${c.layout}`),
          "--settings",
          buildSettings,
          "--no-register",
          "--results",
          resultsFile,
          ...lineArgs(values)
        ]);
      } catch (e) {
        if (!existsSync(resultsFile)) throw new Error(`The circuit converter stopped before converting any layout (its message is above).
      ${e.message}`);
      }
      if (existsSync(resultsFile)) results = JSON.parse(readFileSync(resultsFile, "utf8"));
    } finally {
      rmSync(tmp, { recursive: true, force: true });
    }
    if (!values["no-ai-check"]) {
      for (const c of circuits) {
        if (!results.find((r) => r.id === c.builtId)?.ok) continue;
        try {
          if (readCircuitEntry(join(BUILT_TRACKS_DIR, c.builtId), c.builtId).type === "hillclimb") continue;
        } catch {
          continue;
        }
        const checks = checkAiLines(c.builtId, void 0, circuits.length > 1 ? c.key : void 0);
        if (checks) for (const line of aiCheckWords(checks)) console.log(line);
      }
    }
    console.log("==> Packaging");
    const packaged = [];
    const failed = unread.map((r) => ({ key: keyOf(r.layout), why: r.error ?? "" }));
    let checked;
    for (const c of circuits) {
      const res = results.find((r) => r.id === c.builtId);
      if (!res?.ok) {
        failed.push({ key: c.key, why: res?.error ?? "the converter stopped before it" });
        continue;
      }
      try {
        const built = readCircuitEntry(join(BUILT_TRACKS_DIR, c.builtId), c.builtId);
        const extraFiles = [
          ...lic.statements.filter((s) => s.readable).map((s) => ({ from: s.path, to: `${c.localId}/${carriedName("assetto-corsa", s.file)}` })),
          ...(lic.kunos ? [] : licenceTextFiles(lic.reading)).map((f) => ({ from: f.from, to: `${c.localId}/${f.name}` }))
        ];
        const out = packageCircuit({ builtId: c.builtId, packageDir, info, localId: c.localId, credit, extraFiles, removeBuild: !values["keep-build"] });
        if (out.skipped.length) console.log(`      ${c.localId}: left out (the track data doesn't name them): ${out.skipped.join(", ")}`);
        checked = out.checked;
        packaged.push({ c, built, contentId: out.contentId });
      } catch (e) {
        failed.push({ key: c.key, why: `it could not be packaged: ${e.message}` });
        console.log(`warning: The layout ${c.key} could not be packaged: ${e.message}`);
      }
    }
    if (!packaged.length || !checked) {
      throw new Error(
        failed.length === 1 ? `The circuit could not be converted: ${failed[0].why}` : `None of the ${failed.length} layouts could be converted:
${failed.map((f) => `      ${f.key}: ${f.why}`).join("\n")}`
      );
    }
    report(packageDir, checked);
    const found = read.layouts.length;
    const same = twins.length ? ` (and ${twins.length} the same circuit as one of them)` : "";
    console.log(`  ${packaged.length} of ${found} layout${found === 1 ? "" : "s"} converted${same}:`);
    for (const { c, built, contentId } of packaged) {
      const said = c.entry._auto.uiLengthM;
      const res = results.find((r) => r.id === c.builtId);
      console.log(
        `      ${contentId}  ${built.name}, ${built.layout}: ${km(built.lengthM)}${said ? ` (the mod says ${km(said)})` : ""}, ${built.turns} turns, ${built.direction}${built.type === "hillclimb" ? ", point to point" : ""}${res?.seconds ? `, ${Math.round(res.seconds)} s` : ""}`
      );
      for (const w of res?.warnings ?? []) console.log(`        ${w}`);
    }
    for (const r of twins) console.log(`      ${keyOf(r.layout)}: the same circuit as ${keyOf(r.sameAs ?? "")}`);
    for (const f of failed) console.log(`      ${f.key}: not converted: ${f.why}`);
    const games = packaged.flatMap((p) => p.c.entry._auto.gameCircuit ? [p.c.entry._auto.gameCircuit] : []);
    console.log(`
${licenceNotice(first, lic, games).join("\n")}`);
    if (!checked.ok) throw new Error("The package fails the game's checks (above).");
    return packageDir;
  }
};
var ac_track_default = importer;

export {
  readAutoEntry,
  readAutoEntries,
  packageVersion,
  circuitIdFrom,
  circuitIds,
  buildId,
  kunosLicence,
  trackLicence,
  licenceNotice,
  ac_track_default
};
