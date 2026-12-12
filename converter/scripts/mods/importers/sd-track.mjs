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
} from "../../_chunks/chunk-KNNDS42M.mjs";
import {
  packageCircuit
} from "../../_chunks/chunk-LU4YZU3R.mjs";
import {
  circuitCatalogue,
  fetchSdCircuit,
  fetchSdTextures,
  readSdSource,
  sdBaseData
} from "../../_chunks/chunk-7BN3REGJ.mjs";
import {
  PERSONAL_USE_NOTE,
  authorLine,
  carriedName,
  creditLicence,
  decodeText,
  isShareable,
  licenceTextFiles,
  mergeReadings,
  readLicenceEntry,
  readLicenceText,
  statementFiles,
  xmlLeadingComments
} from "../../_chunks/chunk-NBUOI2H2.mjs";
import {
  LINE_OPTIONS,
  LINE_USAGE,
  PACKAGE_USAGE,
  importTarget,
  lineArgs,
  localIdFrom,
  packageCredit,
  packageIdFrom,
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

// scripts/mods/importers/sd-track.ts
import { existsSync, mkdtempSync, readdirSync, readFileSync, rmSync, statSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join, resolve } from "node:path";
function trackdefOf(folder) {
  const own = join(folder, `${basename(folder)}.xml`);
  if (existsSync(own)) return own;
  const xml = readdirSync(folder).filter((f) => /\.xml$/i.test(f) && !/\.prj\.xml$/i.test(f) && /Track Segments/.test(readFileSync(join(folder, f), "latin1")));
  if (xml.length !== 1) throw new Error(`${folder}: ${xml.length ? `several trackdef XMLs (${xml.join(", ")})` : "no Speed Dreams trackdef (<name>.xml with Track Segments)"}`);
  return join(folder, xml[0]);
}
function includesResolve(xml) {
  const text = readFileSync(xml, "latin1");
  const files = [...text.matchAll(/<!ENTITY\s+[\w.-]+\s+SYSTEM\s+"([^"]+)"/g)].map((m) => m[1]);
  return files.length > 0 && files.every((f) => existsSync(resolve(dirname(xml), f)));
}
function trackHeader(xml) {
  const text = decodeText(readFileSync(xml));
  const header = /<section\s+name="Header"\s*>([\s\S]*?)<\/section>/.exec(text)?.[1] ?? "";
  const attr = (n) => new RegExp(`<attstr\\s+name="${n}"[^>]*\\bval="([^"]*)"`).exec(header)?.[1]?.trim() || void 0;
  return { name: attr("name"), author: attr("author"), description: attr("description") };
}
function pinnedCircuit(folder, source) {
  if (source?.from !== "asset-database" || source.directory !== basename(folder)) return null;
  return circuitCatalogue().find((e) => e.directory === source.directory && e.sha256 === source.sha256 && e.archive === source.archive) ?? null;
}
function circuitLicence(folder, opts) {
  const statements = statementFiles(folder);
  const pinned = statements.length ? null : pinnedCircuit(folder, opts.source);
  const dbAuthors = pinned && !pinned.author.startsWith("(") ? pinned.author.split(/\s*,\s*/) : null;
  let art;
  let via;
  if (statements.length) {
    art = mergeReadings(statements.map((s) => s.reading));
    via = statements.map((s) => s.file).join(", ");
    if (!art.licences.length) art.problems.push(`${via} name${statements.length === 1 ? "s" : ""} no licence this tool knows`);
  } else if (pinned && dbAuthors) {
    art = readLicenceEntry(pinned.license);
    via = "Speed Dreams' asset database";
  } else {
    art = { licences: [], problems: [pinned ? `it has no readme or licence file, and Speed Dreams' asset database names no author for it ("${pinned.author}")` : "it has no readme or licence file that names one"], holders: [] };
    via = "";
  }
  const header = opts.trackdef && existsSync(opts.trackdef) ? xmlLeadingComments(decodeText(readFileSync(opts.trackdef))) : "";
  const data = header ? readLicenceText(header) : null;
  const reading = mergeReadings(data ? [art, { ...data, holders: [] }] : [art]);
  const shareable = isShareable(reading);
  const source = opts.source;
  const page = source?.page;
  const author = authorLine(art.holders.length ? art.holders : dbAuthors ?? [opts.headerAuthor || "Unknown"]);
  const from = source?.from === "asset-database" ? `From Speed Dreams' asset database (revision ${source.revision}, sha256 ${source.sha256.slice(0, 12)}\u2026).` : source?.from === "speed-dreams-data" ? `From Speed Dreams' base data (speed-dreams-data ${source.commit.slice(0, 12)}).` : "From Speed Dreams.";
  const statementCopies = statements.filter((s) => s.readable).map((s) => ({ from: s.path, name: carriedName("speed-dreams", s.file) }));
  const terms = creditLicence(reading);
  if (shareable) {
    return {
      credit: {
        title: opts.title,
        author,
        url: page,
        license: terms.license,
        licenseUrl: terms.licenseUrl,
        note: `${from} Converted to LibreCorsa; the circuit's licence statements and the licences' texts are in its folder.`
      },
      files: [...statementCopies, ...licenceTextFiles(reading)],
      personal: false,
      summary: `${terms.license}, as ${[via, data?.licences.length ? "its trackdef's header" : ""].filter(Boolean).join(" and ")} state${statements.length === 1 && !data?.licences.length ? "s" : ""}`
    };
  }
  const why = `${opts.title}'s licence doesn't let a converted copy be shared: ${reading.problems.join("; ")}`;
  if (!opts.personal) {
    throw new Error(`${why}.
It is not converted. With --personal it is, for you alone: the package's credit then says "${PERSONAL_USE_NOTE}".`);
  }
  return {
    credit: { title: opts.title, author, url: page, license: terms.license, note: terms.note },
    files: statementCopies,
    personal: true,
    summary: `for personal use only (${reading.problems.join("; ")})`
  };
}
var displayName = (name) => name === name.toLowerCase() ? name.replace(new RegExp("(^|[\\s_-])(\\p{L})", "gu"), (_, a, b) => `${a}${b.toUpperCase()}`) : name;
var importer = {
  summary: "a Speed Dreams circuit (its folder, or --fetch <circuit> from Speed Dreams' own)",
  usage: `<circuit folder> | --fetch <circuit> [--id <circuit id>] [--sd-data <folder>] [--personal]
  <circuit folder>         a circuit's folder: its trackdef XML (<name>.xml) and AC3D model, e.g. data/tracks/circuit/brno in an install
  --fetch <circuit>        download one of Speed Dreams' circuits by its folder name (brno, e-track-4, ...) into scripts/mods/.cache/speed-dreams/ first
  --sd-data <folder>       Speed Dreams' base data (data/tracks/surfaces.xml, data/textures/); default: the install the circuit sits in, else fetched once
  --id <id>                the circuit's id in the package (default: made from its folder name)
  --country <name>         where it is (default: its weather station's country, or one its description names, else Speed Dreams)
  --city <name>            (default: Speed Dreams; a trackdef names none)
  --personal               convert a circuit whose licence doesn't allow sharing, its credit marked "${PERSONAL_USE_NOTE}"
${LINE_USAGE}
${PACKAGE_USAGE}
  The package id defaults to sd.<circuit>.`,
  async run(argv) {
    const { values, positionals } = parseImportArgs(argv, {
      fetch: { type: "string" },
      "sd-data": { type: "string" },
      id: { type: "string" },
      country: { type: "string" },
      city: { type: "string" },
      personal: { type: "boolean" },
      ...LINE_OPTIONS
    });
    if (values.fetch && positionals.length) throw new Error("give a circuit folder or --fetch <circuit>, not both");
    const folder = values.fetch ? await fetchSdCircuit(values.fetch) : positionals[0] && resolve(positionals[0]);
    if (!folder || !existsSync(folder) || !statSync(folder).isDirectory()) throw new Error("name a Speed Dreams circuit's folder, or --fetch <circuit>");
    const xml = trackdefOf(folder);
    const source = readSdSource(folder);
    const header = trackHeader(xml);
    const directory = basename(folder);
    const listed = circuitCatalogue().find((e) => e.directory === directory && source?.sha256 === e.sha256);
    const title = displayName(listed?.name ?? header.name ?? directory);
    const licence = circuitLicence(folder, { title, source, headerAuthor: header.author, personal: !!values.personal, trackdef: xml });
    console.log(`      licence: ${licence.summary}`);
    const credit = packageCredit(licence.credit);
    const localId = localIdFrom(values.id ?? directory);
    const { info, packageDir } = importTarget(
      { ...values, package: values.package ?? packageIdFrom("sd", directory) },
      { author: credit.author, name: title, credit, description: header.description }
    );
    const fetchBase = !values["sd-data"] && !includesResolve(xml);
    const sdData = values["sd-data"] ? resolve(values["sd-data"]) : fetchBase ? sdBaseData() : null;
    const work = mkdtempSync(join(tmpdir(), "sd-track-"));
    try {
      const glb = join(work, `${localId}.glb`);
      const settingsPath = join(work, `${localId}.json`);
      const extract = [folder, "--out-glb", glb, "--out-settings", settingsPath, ...sdData ? ["--sd-data", sdData] : []];
      if (fetchBase) {
        const needs = join(work, "needs.json");
        runPython("scripts/tracks/extract_sd_track.py", [...extract, "--needs-json", needs]);
        fetchSdTextures(JSON.parse(readFileSync(needs, "utf8")).textures);
      }
      runPython("scripts/tracks/extract_sd_track.py", extract);
      const settings = JSON.parse(readFileSync(settingsPath, "utf8"));
      settings.name = title;
      settings.credit = licence.credit;
      if (values.country) settings.country = values.country;
      if (values.city) settings.city = values.city;
      writeCircuitSettings(settingsPath, settings);
      console.log(circuitDefaultsNote(withCircuitDefaults(settings)));
      const builtId = workingTrackId(info.id, localId);
      runPython("scripts/tracks/build_blender_track.py", [builtId, "--glb", glb, "--settings", settingsPath, "--no-register", ...lineArgs(values)]);
      const checks = values["no-ai-check"] ? null : checkAiLines(builtId, work);
      if (checks) for (const line of aiCheckWords(checks)) console.log(line);
      const out = packageCircuit({
        builtId,
        packageDir,
        info,
        localId,
        extraFiles: licence.files.map((f) => ({ from: f.from, to: `${localId}/${f.name}` })),
        removeBuild: !values["keep-build"]
      });
      report(packageDir, out.checked);
      if (out.skipped.length) console.log(`      left out (the track data doesn't name them): ${out.skipped.join(", ")}`);
      console.log(`      ${out.contentId} in ${packageDir}${licence.personal ? ` (${PERSONAL_USE_NOTE})` : ""}`);
      if (!out.checked.ok) throw new Error("the package doesn't pass the game's checks");
      return packageDir;
    } finally {
      rmSync(work, { recursive: true, force: true });
    }
  }
};
var sd_track_default = importer;
export {
  circuitLicence,
  sd_track_default as default,
  includesResolve,
  pinnedCircuit,
  trackHeader,
  trackdefOf
};
