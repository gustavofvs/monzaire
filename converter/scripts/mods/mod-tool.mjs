import { createRequire as __lcCreateRequire } from "node:module";
import { existsSync as __lcExists } from "node:fs";
import { fileURLToPath as __lcFileURLToPath, pathToFileURL as __lcPathToFileURL } from "node:url";
import { dirname as __lcDirname, join as __lcJoin } from "node:path";
const require = __lcCreateRequire(import.meta.url);
const __lcRoot = (() => { let d = __lcDirname(__lcFileURLToPath(import.meta.url)); while (!__lcExists(__lcJoin(d, "converter.json")) && __lcDirname(d) !== d) d = __lcDirname(d); return d; })();
const __lcUrlOf = (rel) => __lcPathToFileURL(__lcJoin(__lcRoot, rel)).href;
import {
  packageCar
} from "../_chunks/chunk-Y7WLNMHC.mjs";
import {
  packageCircuit,
  readCircuitEntry
} from "../_chunks/chunk-LU4YZU3R.mjs";
import {
  PERSONAL_USE_NOTE
} from "../_chunks/chunk-NBUOI2H2.mjs";
import {
  PACKAGE_ONLY_USAGE,
  importTarget,
  localIdFrom,
  packageCredit,
  parsePackageArgs
} from "../_chunks/chunk-DKAFSABB.mjs";
import {
  BUILT_TRACKS_DIR,
  DEFAULT_MODS_DIR,
  MODS_PATH,
  ZIP_MAX_TOTAL_BYTES,
  checkPackage,
  crc32,
  hashFolder,
  isArchiveJunk,
  isModPackageId,
  isSha256Hex,
  modDefinitions,
  packageFileProblems,
  packageRoot,
  readZip,
  report,
  validateModManifest
} from "../_chunks/chunk-MLVZYGDU.mjs";
import "../_chunks/chunk-OA57P4JC.mjs";
import "../_chunks/chunk-KHJ6GSIE.mjs";
import "../_chunks/chunk-GYIERVA6.mjs";
import "../_chunks/chunk-UAJMXFLH.mjs";
import "../_chunks/chunk-64VMYLPK.mjs";
import "../_chunks/chunk-5HIUSGH6.mjs";
import "../_chunks/chunk-M3KT3LUI.mjs";
import "../_chunks/chunk-P7V2EJ4H.mjs";

// scripts/mods/mod-tool.ts
import { readdirSync as readdirSync3, readFileSync as readFileSync3, statSync as statSync2, writeFileSync as writeFileSync3 } from "node:fs";
import { basename as basename2, dirname as dirname2, join as join4, resolve as resolve2 } from "node:path";
import { parseArgs } from "node:util";

// scripts/mods/lib/catalogue.ts
import { createHash } from "node:crypto";
import { createReadStream, mkdirSync, mkdtempSync, openAsBlob, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, extname, join } from "node:path";

// src/lib/mods/sha256-stream.ts
var K = new Int32Array([
  1116352408,
  1899447441,
  3049323471,
  3921009573,
  961987163,
  1508970993,
  2453635748,
  2870763221,
  3624381080,
  310598401,
  607225278,
  1426881987,
  1925078388,
  2162078206,
  2614888103,
  3248222580,
  3835390401,
  4022224774,
  264347078,
  604807628,
  770255983,
  1249150122,
  1555081692,
  1996064986,
  2554220882,
  2821834349,
  2952996808,
  3210313671,
  3336571891,
  3584528711,
  113926993,
  338241895,
  666307205,
  773529912,
  1294757372,
  1396182291,
  1695183700,
  1986661051,
  2177026350,
  2456956037,
  2730485921,
  2820302411,
  3259730800,
  3345764771,
  3516065817,
  3600352804,
  4094571909,
  275423344,
  430227734,
  506948616,
  659060556,
  883997877,
  958139571,
  1322822218,
  1537002063,
  1747873779,
  1955562222,
  2024104815,
  2227730452,
  2361852424,
  2428436474,
  2756734187,
  3204031479,
  3329325298
]);

// src/lib/mods/mod-catalogue.ts
var CATALOGUE_FORMAT = 1;
var CATALOGUE_DIR = `${MODS_PATH}/_catalogue`;
var CATALOGUE_PATH = `${CATALOGUE_DIR}/catalogue.json`;
var CATALOGUE_MAX_PACKAGES = 500;
var CATALOGUE_MAX_BYTES = 1024 * 1024;
var CATALOGUE_MAX_ZIP_BYTES = ZIP_MAX_TOTAL_BYTES;
var CONFIGURED_CATALOGUE = (process.env.NEXT_PUBLIC_MOD_CATALOGUE_URL ?? "").trim();
var isRecord = (v) => typeof v === "object" && v !== null && !Array.isArray(v);
function catalogueLink(value, base, pageOrigin) {
  if (typeof value !== "string" || value.length === 0 || value.length > 1e3 || /[\s\p{Cc}\\]/u.test(value)) return null;
  let url;
  try {
    url = new URL(value, base);
  } catch {
    return null;
  }
  if (url.username || url.password) return null;
  if (url.protocol === "https:") return url.href;
  return url.protocol === "http:" && url.origin === pageOrigin ? url.href : null;
}
var text = (v, max) => typeof v === "string" && v.trim().length > 0 && v.length <= max ? v : null;
var count = (v) => typeof v === "number" && Number.isInteger(v) && v >= 0 && v <= 1e3 ? v : null;
function parseCatalogue(raw, url, pageOrigin) {
  const problems = [];
  if (!isRecord(raw)) return { packages: [], problems: ["the catalogue must be a JSON object"] };
  if (raw.format !== CATALOGUE_FORMAT) return { packages: [], problems: [`format: must be ${CATALOGUE_FORMAT} (this game reads catalogue format ${CATALOGUE_FORMAT})`] };
  if (!Array.isArray(raw.packages)) return { packages: [], problems: ["packages: must be a list"] };
  if (raw.packages.length > CATALOGUE_MAX_PACKAGES) problems.push(`packages: only the first ${CATALOGUE_MAX_PACKAGES} are read`);
  const packages = [];
  const seen = /* @__PURE__ */ new Set();
  raw.packages.slice(0, CATALOGUE_MAX_PACKAGES).forEach((v, i) => {
    const where = `packages[${i}]`;
    if (!isRecord(v)) return void problems.push(`${where}: must be an object`);
    const wrong = [];
    const required = (key, value, rule) => {
      if (value === null || value === void 0) wrong.push(`${key} ${rule}`);
      return value ?? void 0;
    };
    const optional = (key, value, rule) => v[key] === void 0 ? void 0 : required(key, value, rule);
    const TEXT = (max) => `must be text of at most ${max} characters`;
    const LINK = "must be an https:// address, or a link on the game's own site";
    const COUNT = "must be a whole number from 0 to 1000";
    const id = required("id", isModPackageId(v.id) ? v.id : null, 'must be a package id ("author.name")');
    const entry = {
      id: id ?? "",
      name: required("name", text(v.name, 80), TEXT(80)) ?? "",
      version: required("version", text(v.version, 32), TEXT(32)) ?? "",
      description: optional("description", text(v.description, 1e3), TEXT(1e3)),
      author: required("author", text(v.author, 80), TEXT(80)) ?? "",
      license: required("license", text(v.license, 120), TEXT(120)) ?? "",
      licenseUrl: optional("licenseUrl", typeof v.licenseUrl === "string" && /^https:\/\//i.test(v.licenseUrl) ? catalogueLink(v.licenseUrl, url, pageOrigin) : null, "must be an https:// address"),
      url: required("url", catalogueLink(v.url, url, pageOrigin), LINK) ?? "",
      bytes: required(
        "bytes",
        typeof v.bytes === "number" && Number.isInteger(v.bytes) && v.bytes > 0 && v.bytes <= CATALOGUE_MAX_ZIP_BYTES ? v.bytes : null,
        `must be the zip's size in bytes (at most ${CATALOGUE_MAX_ZIP_BYTES})`
      ) ?? 0,
      sha256: required("sha256", isSha256Hex(v.sha256) ? v.sha256 : null, "must be the zip's SHA-256 in lowercase hex") ?? "",
      hash: required("hash", isSha256Hex(v.hash) ? v.hash : null, "must be the package's content hash in lowercase hex") ?? "",
      circuits: optional("circuits", count(v.circuits), COUNT),
      cars: optional("cars", count(v.cars), COUNT),
      liveries: optional("liveries", count(v.liveries), COUNT),
      preview: optional("preview", catalogueLink(v.preview, url, pageOrigin), LINK)
    };
    if (wrong.length) return void problems.push(`${where}${id ? ` (${id})` : ""}: ${wrong.join("; ")}`);
    if (seen.has(entry.id)) return void problems.push(`${where} (${entry.id}): listed twice; the first is kept`);
    seen.add(entry.id);
    packages.push(stripUndefined(entry));
  });
  return { packages, problems };
}
var stripUndefined = (o) => Object.fromEntries(Object.entries(o).filter(([, v]) => v !== void 0));
var BLOB_PART_BYTES = 8 * 1024 * 1024;

// scripts/mods/lib/catalogue.ts
function personalUseParts(m) {
  const marked = (note) => !!note?.includes(PERSONAL_USE_NOTE);
  return [
    ...marked(m.credit.note) ? ["credit"] : [],
    ...(m.tracks ?? []).filter((t) => marked(t.credit?.note)).map((t) => `circuit ${t.id}`),
    ...(m.cars ?? []).filter((c) => marked(c.credit?.note)).map((c) => `car ${c.id}`)
  ];
}
var PREVIEW_TYPES = [".webp", ".png", ".jpg", ".jpeg"];
function linkBase(base) {
  if (!base) return "";
  const withSlash = base.endsWith("/") ? base : `${base}/`;
  if (/\s|\\/.test(base) || base.startsWith("//")) throw new Error(`--base-url ${base}: not a link the game follows`);
  const scheme = /^([a-z][a-z0-9+.-]*):/i.exec(base)?.[1]?.toLowerCase();
  if (!scheme) return withSlash;
  if (scheme === "https") return withSlash;
  if (scheme === "http" && /^http:\/\/(127\.0\.0\.1|localhost)(:\d+)?\//i.test(withSlash)) return withSlash;
  throw new Error(`--base-url ${base}: the game downloads packages over https:// or from its own site (a path such as /mods/_catalogue/)`);
}
async function sha256File(file) {
  const hash = createHash("sha256");
  for await (const chunk of createReadStream(file)) hash.update(chunk);
  return hash.digest("hex");
}
async function packedEntry(file, link) {
  const bytes = statSync(file).size;
  if (bytes > CATALOGUE_MAX_ZIP_BYTES) return { ok: false, problems: ["the zip is larger than 2 GB, more than the game imports"] };
  let entries;
  try {
    entries = (await readZip(await openAsBlob(file))).filter((e) => !isArchiveJunk(e.path));
  } catch (err) {
    return { ok: false, problems: [`not a zip the game reads: ${err.message}`] };
  }
  const root = packageRoot(entries.map((e) => e.path));
  if (root === null) return { ok: false, problems: ["no mod.json at the top of the archive (or in its one folder)"] };
  const files = entries.filter((e) => e.path.startsWith(root)).map((e) => ({ entry: e, path: e.path.slice(root.length) }));
  const pathProblems = packageFileProblems(files.map((f) => f.path));
  if (pathProblems.length) return { ok: false, problems: pathProblems };
  const dir = mkdtempSync(join(tmpdir(), "mod-catalogue-"));
  try {
    for (const f of files) {
      const out = join(dir, ...f.path.split("/"));
      mkdirSync(dirname(out), { recursive: true });
      try {
        writeFileSync(out, await f.entry.read());
      } catch (err) {
        return { ok: false, problems: [err.message] };
      }
    }
    const checked = checkPackage(dir);
    if (!checked.ok) return { ok: false, problems: checked.problems };
    const result = validateModManifest(JSON.parse(readFileSync(join(dir, "mod.json"), "utf8")), modDefinitions());
    if (!result.ok) return { ok: false, problems: result.errors };
    const m = result.manifest;
    const personal = personalUseParts(m);
    if (personal.length) {
      return { ok: false, problems: personal.map((what) => `${what}: marked "${PERSONAL_USE_NOTE}"; a catalogue lists only packages that may be shared`) };
    }
    const entry = {
      id: m.id,
      name: m.name,
      version: m.version,
      description: m.description,
      author: m.credit.author,
      license: m.credit.license,
      licenseUrl: m.credit.licenseUrl,
      url: `${link}${encodeURIComponent(basename(file))}`,
      bytes,
      sha256: await sha256File(file),
      hash: await hashFolder(dir, checked.files),
      circuits: m.tracks?.length || void 0,
      cars: m.cars?.length || void 0,
      liveries: m.skins?.length || void 0
    };
    return { ok: true, entry: JSON.parse(JSON.stringify(entry)) };
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}
async function buildCatalogue(folder, baseUrl, onZip) {
  const link = linkBase(baseUrl);
  const names = readdirSync(folder).sort();
  const zips = names.filter((n) => extname(n).toLowerCase() === ".zip" && statSync(join(folder, n)).isFile());
  if (!zips.length) throw new Error(`no .zip files in ${folder}: pack each package with npm run mod -- pack`);
  const packages = [];
  const failures = [];
  const byId = /* @__PURE__ */ new Map();
  for (const file of zips) {
    const result = await packedEntry(join(folder, file), link);
    if (result.ok) {
      const other = byId.get(result.entry.id);
      if (other) {
        const twice = { ok: false, problems: [`holds ${result.entry.id}, which ${other} holds too: a catalogue lists each package once`] };
        onZip?.(file, twice);
        failures.push({ file, problems: twice.problems });
        continue;
      }
      byId.set(result.entry.id, file);
      const stem = file.slice(0, -extname(file).length);
      const preview = names.find((n) => PREVIEW_TYPES.some((t) => n === `${stem}${t}`));
      if (preview) result.entry.preview = `${link}${encodeURIComponent(preview)}`;
      packages.push(result.entry);
    } else failures.push({ file, problems: result.problems });
    onZip?.(file, result);
  }
  packages.sort((a, b) => a.name.localeCompare(b.name, "en") || a.id.localeCompare(b.id));
  if (packages.length > CATALOGUE_MAX_PACKAGES) failures.push({ file: folder, problems: [`more than ${CATALOGUE_MAX_PACKAGES} packages: the game reads only the first ${CATALOGUE_MAX_PACKAGES}`] });
  const catalogue = { format: CATALOGUE_FORMAT, packages };
  if (catalogueBytes(catalogue) > CATALOGUE_MAX_BYTES) failures.push({ file: folder, problems: [`the catalogue would be larger than ${CATALOGUE_MAX_BYTES} bytes, more than the game reads`] });
  const origin = link.startsWith("http://") ? new URL(link).origin : "https://catalogue.invalid";
  const read = parseCatalogue(JSON.parse(catalogueJson(catalogue)), `${origin}/mods/_catalogue/catalogue.json`, origin);
  if (read.problems.length) failures.push({ file: folder, problems: read.problems.map((p) => `the game would drop ${p}`) });
  return { catalogue, failures };
}
var catalogueJson = (catalogue) => `${JSON.stringify(catalogue, null, 2)}
`;
var catalogueBytes = (catalogue) => Buffer.byteLength(catalogueJson(catalogue), "utf8");

// scripts/mods/mod-tool.ts
import { pathToFileURL } from "node:url";

// scripts/mods/lib/mods-index.ts
import { mkdirSync as mkdirSync2, readdirSync as readdirSync2, writeFileSync as writeFileSync2 } from "node:fs";
import { join as join2, resolve } from "node:path";
async function writeModsIndex(modsDir, quiet = false) {
  const dir = resolve(modsDir);
  mkdirSync2(dir, { recursive: true });
  const packages = [];
  for (const e of readdirSync2(dir, { withFileTypes: true })) {
    if (!e.isDirectory() || e.name.startsWith("_") || e.name.startsWith(".")) continue;
    const folder = join2(dir, e.name);
    if (!isModPackageId(e.name)) {
      console.log(`SKIP  ${e.name}: a package folder is named by its id ("author.name")`);
      continue;
    }
    const c = checkPackage(folder);
    if (!quiet || !c.ok) report(folder, c);
    if (!c.ok) continue;
    if (c.id !== e.name) {
      console.log(`      its mod.json names "${c.id}": rename the folder to match`);
      continue;
    }
    packages.push({ id: e.name, hash: await hashFolder(folder, c.files) });
  }
  writeFileSync2(join2(dir, "_index.json"), `${JSON.stringify({ format: 1, packages }, null, 2)}
`);
  console.log(`wrote ${join2(dir, "_index.json")}: ${packages.length} package(s)`);
  return packages;
}

// scripts/mods/lib/zip-writer.ts
import { readFileSync as readFileSync2 } from "node:fs";
import { join as join3 } from "node:path";
import { deflateRawSync } from "node:zlib";
function zipPackage(folder, files) {
  const locals = [];
  const centrals = [];
  let offset = 0;
  for (const p of files) {
    const data = readFileSync2(join3(folder, p));
    const deflated = deflateRawSync(data, { level: 9 });
    const store = deflated.length >= data.length;
    const body = store ? data : deflated;
    const name = Buffer.from(p, "utf8");
    const crc = crc32(data);
    const local = Buffer.alloc(30);
    local.writeUInt32LE(67324752, 0);
    local.writeUInt16LE(20, 4);
    local.writeUInt16LE(2048, 6);
    local.writeUInt16LE(store ? 0 : 8, 8);
    local.writeUInt32LE(crc, 14);
    local.writeUInt32LE(body.length, 18);
    local.writeUInt32LE(data.length, 22);
    local.writeUInt16LE(name.length, 26);
    const central = Buffer.alloc(46);
    central.writeUInt32LE(33639248, 0);
    central.writeUInt16LE(20, 4);
    central.writeUInt16LE(20, 6);
    central.writeUInt16LE(2048, 8);
    central.writeUInt16LE(store ? 0 : 8, 10);
    central.writeUInt32LE(crc, 16);
    central.writeUInt32LE(body.length, 20);
    central.writeUInt32LE(data.length, 24);
    central.writeUInt16LE(name.length, 28);
    central.writeUInt32LE(offset, 42);
    locals.push(local, name, body);
    centrals.push(central, name);
    offset += local.length + name.length + body.length;
    if (offset > 4294967294) throw new Error("the package is over 4 GB zipped: split it in two");
  }
  const cd = Buffer.concat(centrals);
  const end2 = Buffer.alloc(22);
  end2.writeUInt32LE(101010256, 0);
  end2.writeUInt16LE(files.length, 8);
  end2.writeUInt16LE(files.length, 10);
  end2.writeUInt32LE(cd.length, 12);
  end2.writeUInt32LE(offset, 16);
  return Buffer.concat([...locals, cd, end2]);
}

// scripts/mods/mod-tool.ts
var __dirname = __lcJoin(__lcRoot, "scripts/mods");
var IMPORTERS_DIR = join4(__dirname, "importers");
var importerFiles = () => new Map(
  readdirSync3(IMPORTERS_DIR).filter((f) => /\.(ts|mjs)$/.test(f) && !f.endsWith(".d.ts")).map((f) => [f.replace(/\.(ts|mjs)$/, ""), f]).sort(([a], [b]) => a.localeCompare(b))
);
var importerNames = () => [...importerFiles().keys()];
async function loadImporter(name) {
  const file = importerFiles().get(name);
  if (!file) throw new Error(`no importer "${name}"; the importers are: ${importerNames().join(", ")}`);
  const mod = await import(pathToFileURL(join4(IMPORTERS_DIR, file)).href);
  return mod.default;
}
async function reindex(packageDir) {
  if (resolve2(dirname2(packageDir)) === resolve2(DEFAULT_MODS_DIR)) await writeModsIndex(DEFAULT_MODS_DIR, true);
}
var USAGE = {
  check: "npm run mod -- check <folder>",
  test: `npm run mod -- test <folder>             (drives its cars on a flat pad and RISE, checks their sound's level against the
                                           game's cars, laps each circuit with the AI; changes nothing)`,
  pack: "npm run mod -- pack <folder> [out.zip]",
  inspect: `npm run mod -- inspect <folder> [--lap]   (an Assetto Corsa car or circuit folder: will it convert? Reads only;
                                           --lap: a car's two laps of RISE too, as the import drives them)`,
  index: "npm run mod -- index [mods folder, default public/mods]",
  catalogue: `npm run mod -- catalogue <folder of zips> [--base-url <url>] [--out <file>]
                                           (--base-url: where the zips are served, default beside the catalogue;
                                            --out: default catalogue.json in the folder)`,
  import: "npm run mod -- import [<name> \u2026]          (no name: list the importers; <name> --help: one's options)",
  "from-circuit": `npm run mod -- from-circuit <built id> [--id <circuit id>]
${PACKAGE_ONLY_USAGE}`,
  "from-car": "npm run mod -- from-car <spec.json>      (scripts/mods/lib/car-package.ts CarPackageOptions, paths relative to it)"
};
var usage = (command) => `Usage:
${(command && USAGE[command] ? [USAGE[command]] : Object.values(USAGE)).map((u) => `  ${u}`).join("\n")}`;
var asksHelp = (args) => {
  const end2 = args.indexOf("--");
  return (end2 < 0 ? args : args.slice(0, end2)).some((a) => a === "--help" || a === "-h");
};
var succeeded = (done) => ({ code: 0, done });
var failed = (reason) => ({ code: 1, failed: reason });
var count2 = (n, what) => `${n} ${what}${n === 1 ? "" : "s"}`;
function list(names) {
  const some = names.slice(0, 6);
  if (names.length > some.length) some.push(`${names.length - some.length} more`);
  return some.length > 1 ? `${some.slice(0, -1).join(", ")} and ${some[some.length - 1]}` : some[0] ?? "";
}
function circuitWords(tracks) {
  const layouts = /* @__PURE__ */ new Map();
  for (const t of tracks) {
    const of = layouts.get(t.name) ?? [];
    if (t.layout && t.layout !== t.name) of.push(t.layout);
    layouts.set(t.name, of);
  }
  const [[first, firstLayouts]] = [...layouts];
  if (layouts.size === 1 && tracks.length > 1 && firstLayouts.length === tracks.length) return `, the layouts of ${first}: ${list(firstLayouts)}`;
  return `: ${list([...layouts].map(([name, of]) => of.length > 1 ? `${name} (${count2(of.length, "layout")})` : of.length ? `${name} \u2014 ${of[0]}` : name))}`;
}
function packageSummary(packageDir) {
  try {
    const m = JSON.parse(readFileSync3(join4(packageDir, "mod.json"), "utf8"));
    const tracks = Array.isArray(m.tracks) ? m.tracks : [];
    const cars = Array.isArray(m.cars) ? m.cars : [];
    const parts = [];
    if (tracks.length) parts.push(`${count2(tracks.length, "circuit")}${circuitWords(tracks)}`);
    if (cars.length) parts.push(`${count2(cars.length, "car")}: ${list(cars.map((c) => c.title))}`);
    return `wrote ${m.name ?? basename2(packageDir)} (${m.id ?? basename2(packageDir)})${parts.length ? ` with ${parts.join("; ")}` : ""}`;
  } catch {
    return `wrote the package in ${packageDir}`;
  }
}
var checkFailure = (what, problems) => `${what} has ${count2(problems.length, "problem")}${problems[0] ? `, the first: ${problems[0]}` : ""}`;
async function main() {
  const [command, ...args] = process.argv.slice(2);
  if (!command || command === "--help" || command === "-h" || command === "help") {
    console.log(usage());
    return { code: 0 };
  }
  if (command !== "import" && asksHelp(args)) {
    console.log(usage(command));
    return { code: USAGE[command] ? 0 : 1 };
  }
  if (command === "check" && args[0]) {
    const folder = resolve2(args[0]);
    const c = checkPackage(folder);
    report(folder, c);
    if (!c.ok) return failed(checkFailure(basename2(folder), c.problems));
    console.log(`      content hash ${await hashFolder(folder, c.files)}`);
    return succeeded(`${c.id} is a package the game loads (${count2(c.files.length, "file")})`);
  }
  if (command === "test" && args[0] && !args[0].startsWith("-")) {
    const { testPackage } = await import("../_chunks/test-package-HVPBKFGD.mjs");
    const r = await testPackage(args);
    return r.ok ? succeeded(r.summary) : failed(r.summary);
  }
  if (command === "inspect" && args[0] && !args[0].startsWith("-")) {
    const { inspect } = await import("../_chunks/inspect-M4MJ72YE.mjs");
    const r = await inspect(args);
    return r.ok ? succeeded(r.summary) : failed(r.summary);
  }
  if (command === "pack" && args[0]) {
    const folder = resolve2(args[0]);
    const c = checkPackage(folder);
    report(folder, c);
    if (!c.ok) return failed(checkFailure(basename2(folder), c.problems));
    const out = resolve2(args[1] ?? `${c.id}.zip`);
    writeFileSync3(out, zipPackage(folder, c.files));
    const mb = (statSync2(out).size / 1024 / 1024).toFixed(1);
    console.log(`      wrote ${out} (${mb} MB), content hash ${await hashFolder(folder, c.files)}`);
    return succeeded(`packed ${c.id} into ${out} (${mb} MB)`);
  }
  if (command === "index") {
    const dir = args[0] ?? DEFAULT_MODS_DIR;
    const packages = await writeModsIndex(dir);
    return succeeded(`listed ${count2(packages.length, "package")} in ${resolve2(dir)}`);
  }
  if (command === "catalogue" && args[0] && !args[0].startsWith("-")) {
    const { values, positionals } = parseArgs({ args, allowPositionals: true, strict: true, options: { "base-url": { type: "string" }, out: { type: "string" } } });
    const folder = resolve2(positionals[0]);
    const out = resolve2(values.out ?? join4(folder, "catalogue.json"));
    const { catalogue, failures } = await buildCatalogue(folder, values["base-url"], (file, r) => {
      if (r.ok) console.log(`OK    ${r.entry.id} ${r.entry.version} (${file}, ${(r.entry.bytes / 1024 / 1024).toFixed(1)} MB) content hash ${r.entry.hash}`);
      else {
        console.log(`FAIL  ${file}`);
        for (const p of r.problems) console.log(`      ${p}`);
      }
    });
    for (const f of failures.filter((f2) => f2.file === folder)) for (const p of f.problems) console.log(`FAIL  ${p}`);
    if (failures.length) {
      console.log(`nothing written: ${failures.length} problem(s) above. A catalogue is written only when every zip passes`);
      return failed(`nothing written: ${count2(failures.length, "problem")} above, and a catalogue is written only when every zip passes`);
    }
    writeFileSync3(out, catalogueJson(catalogue));
    console.log(`wrote ${out}: ${catalogue.packages.length} package(s)`);
    return succeeded(`wrote ${out} with ${count2(catalogue.packages.length, "package")}`);
  }
  if (command === "import") {
    const [name, ...rest] = args;
    if (!name || name === "--help" || name === "-h") {
      console.log("Importers (npm run mod -- import <name> --help for one's options):\n");
      for (const n of importerNames()) console.log(`  ${n.padEnd(16)} ${(await loadImporter(n)).summary}`);
      return { code: 0 };
    }
    const importer = await loadImporter(name);
    if (asksHelp(rest)) {
      console.log(`npm run mod -- import ${name} ${importer.usage}`);
      return { code: 0 };
    }
    const packageDir = await importer.run(rest);
    await reindex(packageDir);
    return succeeded(packageSummary(packageDir));
  }
  if (command === "from-circuit" && args[0] && !args[0].startsWith("-")) {
    const [builtId, ...rest] = args;
    const { values } = parsePackageArgs(rest, { id: { type: "string" } });
    const entry = readCircuitEntry(join4(BUILT_TRACKS_DIR, builtId), builtId);
    const credit = packageCredit(entry.credit ?? {});
    const localId = localIdFrom(values.id ?? builtId);
    const { info, packageDir } = importTarget(values, { author: credit.author, name: entry.name, credit });
    const out = packageCircuit({ builtId, packageDir, info, localId, removeBuild: false });
    report(packageDir, out.checked);
    if (out.skipped.length) console.log(`      left out (the track data doesn't name them): ${out.skipped.join(", ")}`);
    await reindex(packageDir);
    return out.checked.ok ? succeeded(packageSummary(packageDir)) : failed(checkFailure(info.id, out.checked.problems));
  }
  if (command === "from-car" && args[0]) {
    const specPath = resolve2(args[0]);
    const spec = JSON.parse(readFileSync3(specPath, "utf8"));
    const at = (p) => resolve2(dirname2(specPath), p);
    const packageDir = resolve2(spec.packageDir ? at(spec.packageDir) : join4(DEFAULT_MODS_DIR, spec.info.id));
    const out = packageCar({
      ...spec,
      packageDir,
      model: at(spec.model),
      thumb: spec.thumb && at(spec.thumb),
      skins: spec.skins?.map((s) => ({ ...s, dir: at(s.dir) })),
      sound: "dir" in spec.sound ? { ...spec.sound, dir: at(spec.sound.dir) } : spec.sound,
      extraFiles: spec.extraFiles?.map((f) => ({ ...f, from: at(f.from) }))
    });
    report(basename2(specPath), out.checked);
    if (out.skipped.length) console.log(`      left out: ${out.skipped.join(", ")}`);
    await reindex(packageDir);
    return out.checked.ok ? succeeded(packageSummary(packageDir)) : failed(checkFailure(spec.info.id, out.checked.problems));
  }
  console.log(usage(USAGE[command] ? command : void 0));
  return failed(USAGE[command] ? `${command} needs more than that: its usage is above` : `there is no command "${command}": the commands are above`);
}
function end({ code, done, failed: reason }) {
  if (done) console.log(`done: ${done}`);
  if (reason) console.error(`failed: ${reason}`);
  process.exitCode = code;
  process.stdout.write("", () => process.stderr.write("", () => process.exit(code)));
}
function reasonOf(message) {
  const [first, ...rest] = message.split("\n").map((l) => l.trim()).filter(Boolean);
  if (!first) return "the converter stopped with an error";
  const details = rest.filter((l) => !/^\(.*\)$/.test(l));
  if (!first.endsWith(":") || details.length === 0) return first;
  return details.length === 1 ? `${first} ${details[0]}` : `${first.slice(0, -1)}: the details say why`;
}
void main().then(end, (err) => {
  const message = err instanceof Error ? err.message : String(err);
  console.error(message);
  end(failed(reasonOf(message)));
});
