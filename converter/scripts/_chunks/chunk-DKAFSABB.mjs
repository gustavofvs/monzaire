import { createRequire as __lcCreateRequire } from "node:module";
import { existsSync as __lcExists } from "node:fs";
import { fileURLToPath as __lcFileURLToPath, pathToFileURL as __lcPathToFileURL } from "node:url";
import { dirname as __lcDirname, join as __lcJoin } from "node:path";
const require = __lcCreateRequire(import.meta.url);
const __lcRoot = (() => { let d = __lcDirname(__lcFileURLToPath(import.meta.url)); while (!__lcExists(__lcJoin(d, "converter.json")) && __lcDirname(d) !== d) d = __lcDirname(d); return d; })();
const __lcUrlOf = (rel) => __lcPathToFileURL(__lcJoin(__lcRoot, rel)).href;
import {
  DEFAULT_MODS_DIR,
  isModPackageId,
  isSafeModPath,
  modContentId,
  parseModContentId
} from "./chunk-MLVZYGDU.mjs";

// scripts/mods/lib/manifest-file.ts
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
var IMPORTED_FROM = "imported-from.txt";
var https = (v) => {
  if (!v) return void 0;
  try {
    return new URL(v).protocol === "https:" ? v : void 0;
  } catch {
    return void 0;
  }
};
function packageCredit(c, fallback) {
  const credit = {
    author: (c.author ?? fallback?.author ?? "").trim() || "Unknown",
    license: (c.license ?? fallback?.license ?? "").trim() || "All rights reserved"
  };
  const url = https(c.url) ?? https(fallback?.url);
  const authorUrl = https(c.authorUrl) ?? https(fallback?.authorUrl);
  const licenseUrl = https(c.licenseUrl) ?? https(fallback?.licenseUrl);
  const note = c.note ?? fallback?.note;
  if (url) credit.url = url;
  if (authorUrl) credit.authorUrl = authorUrl;
  if (licenseUrl) credit.licenseUrl = licenseUrl;
  if (note) credit.note = note.slice(0, 500);
  return credit;
}
function localIdFrom(name) {
  const id = name.toLowerCase().replace(/[^a-z0-9_-]+/g, "-").replace(/^[-_]+|[-_]+$/g, "").slice(0, 16).replace(/[-_]+$/, "");
  return id || "item";
}
function packageIdFrom(author, name) {
  const part = (s, max) => s.toLowerCase().replace(/[^a-z0-9_-]+/g, "-").replace(/^[-_]+|[-_]+$/g, "").slice(0, max).replace(/[-_]+$/, "") || "x";
  const id = `${part(author, 16)}.${part(name, 24)}`;
  if (!isModPackageId(id)) throw new Error(`can't make a package id from "${author}" and "${name}"`);
  return id;
}
function readOrStartManifest(packageDir, info) {
  if (!isModPackageId(info.id)) throw new Error(`"${info.id}" is not a package id ("author.name", lowercase)`);
  const path = join(packageDir, "mod.json");
  const existing = existsSync(path) ? JSON.parse(readFileSync(path, "utf8")) : null;
  if (existing && existing.id !== info.id) {
    throw new Error(`${path} is package "${existing.id}", not "${info.id}": pick another folder or the same id`);
  }
  const creditChanged = existing !== null && JSON.stringify(existing.credit) !== JSON.stringify(info.credit);
  const tracks = creditChanged && existing.tracks ? existing.tracks.map((t) => t.credit ? t : { ...t, credit: existing.credit }) : existing?.tracks;
  const cars = creditChanged && existing.cars ? existing.cars.map((c) => c.credit ? c : { ...c, credit: existing.credit }) : existing?.cars;
  return {
    ...existing ?? {},
    ...tracks ? { tracks } : {},
    ...cars ? { cars } : {},
    format: 1,
    id: info.id,
    name: info.name,
    version: info.version,
    ...info.description ? { description: info.description } : existing?.description ? { description: existing.description } : {},
    credit: info.credit
  };
}
var upsert = (list, item) => [...(list ?? []).filter((x) => x.id !== item.id), item];
var withTrack = (m, t) => ({ ...m, tracks: upsert(m.tracks, t) });
var withCar = (m, c) => ({ ...m, cars: upsert(m.cars, c) });
function writeManifest(packageDir, m, importedFrom) {
  mkdirSync(packageDir, { recursive: true });
  if (importedFrom) writeFileSync(join(packageDir, IMPORTED_FROM), `${importedFrom}
`);
  const ordered = {
    format: m.format,
    id: m.id,
    name: m.name,
    version: m.version,
    ...m.description ? { description: m.description } : {},
    credit: m.credit,
    ...m.tracks?.length ? { tracks: m.tracks } : {},
    ...m.skins?.length ? { skins: m.skins } : {},
    ...m.cars?.length ? { cars: m.cars } : {}
  };
  writeFileSync(join(packageDir, "mod.json"), `${JSON.stringify(ordered, null, 2)}
`);
}

// scripts/mods/lib/importer.ts
import { existsSync as existsSync2, readFileSync as readFileSync2 } from "node:fs";
import { basename, join as join2, resolve } from "node:path";
import { parseArgs } from "node:util";
var PACKAGE_OPTIONS = {
  package: { type: "string" },
  name: { type: "string" },
  version: { type: "string" },
  out: { type: "string" }
};
var PACKAGE_ONLY_USAGE = `  --package <author.name>  the package's id (default: made from the source's author and name)
  --name <text>            the package's name, as players see it
  --version <text>         its version (default 1.0.0)
  --out <folder>           the mods folder to write it into (default public/mods, which the dev server and the launcher serve)`;
var PACKAGE_USAGE = `${PACKAGE_ONLY_USAGE}
  --keep-build             keep the converter's working files, for debugging (a circuit's build in public/tracks/, a
                           car's working folder)`;
var LINE_OPTIONS = {
  "best-lines": { type: "boolean" },
  "no-line-opt": { type: "boolean" },
  "no-ai-check": { type: "boolean" }
};
var LINE_USAGE = `  --best-lines             the full racing-line optimiser, as the game's own circuits get: the AI a second or two a lap
                           quicker, the import about three times as long (half an hour or more for a long circuit)
  --no-line-opt            no racing-line optimiser: the AI drives the minimum-curvature line, clearly slower
  --no-ai-check            don't check the AI's drive plans with a flying lap per car (about a minute a layout): every
                           car then drives its own careful way round`;
var lineArgs = (values) => values["no-line-opt"] ? ["--no-line-opt"] : values["best-lines"] ? [] : ["--light-lines"];
function parsePackageArgs(argv, own) {
  return parseArgs({ args: argv, options: { ...PACKAGE_OPTIONS, ...own }, allowPositionals: true, strict: true });
}
function parseImportArgs(argv, own) {
  return parsePackageArgs(argv, { "keep-build": { type: "boolean" }, ...own });
}
function importTarget(values, source) {
  const out = values.out ?? DEFAULT_MODS_DIR;
  const from = source.folder ? basename(resolve(source.folder)) : void 0;
  const id = values.package ?? (from ? packageIdFor(out, source.author, source.name, from) : packageIdFrom(source.author, source.name));
  const info = {
    id,
    name: values.name ?? source.name,
    version: values.version ?? "1.0.0",
    credit: source.credit,
    ...source.description ? { description: source.description } : {},
    ...from ? { importedFrom: from } : {}
  };
  return { info, packageDir: resolve(out, id) };
}
function packageIdFor(out, author, name, from) {
  const ours = (id) => {
    const record = join2(resolve(out, id), IMPORTED_FROM);
    if (!existsSync2(record)) return true;
    return readFileSync2(record, "utf8").trim().toLowerCase() === from.toLowerCase();
  };
  const byName = packageIdFrom(author, name);
  if (ours(byName)) return byName;
  const byFolder = packageIdFrom(author, from);
  if (byFolder !== byName && ours(byFolder)) return byFolder;
  const [who, what] = byFolder.split(".");
  for (let k = 2; ; k++) {
    const id = `${who}.${what.slice(0, 24 - `-${k}`.length).replace(/[-_]+$/, "")}-${k}`;
    if (ours(id)) return id;
  }
}
var workingTrackId = (packageId, localId) => `modimport_${`${packageId}_${localId}`.replace(/[^a-z0-9]+/g, "_")}`;

// scripts/mods/lib/package-paths.ts
import { existsSync as existsSync3, lstatSync, realpathSync } from "node:fs";
import { isAbsolute, join as join3, relative, resolve as resolve2, sep } from "node:path";
function isInside(parent, child) {
  const r = relative(resolve2(parent), resolve2(child));
  return r !== "" && !isAbsolute(r) && r.split(sep)[0] !== "..";
}
function assertLocalId(id, what) {
  if (typeof id !== "string" || !parseModContentId(modContentId("tool.check", id))) {
    throw new Error(`${what}: ${JSON.stringify(id)} is not an id a package may use (a-z, 0-9, - and _, at most 16, starting with a letter or digit)`);
  }
  return id;
}
var isLink = (path) => {
  try {
    return lstatSync(path).isSymbolicLink();
  } catch {
    return false;
  }
};
function packageTarget(packageDir, rel, what) {
  if (!isSafeModPath(rel)) throw new Error(`${what}: ${JSON.stringify(rel)} is not a path a package may use`);
  const root = resolve2(packageDir);
  const target = resolve2(root, rel);
  if (!isInside(root, target)) throw new Error(`${what}: ${rel} is outside the package`);
  if (isLink(root)) throw new Error(`${packageDir}: the package folder is a symbolic link`);
  let at = root;
  for (const part of rel.split("/")) {
    at = join3(at, part);
    if (isLink(at)) throw new Error(`${what}: ${relative(root, at)} in the package is a symbolic link`);
  }
  return target;
}
function sourceFile(path, what, root) {
  if (!existsSync3(path) && !isLink(path)) throw new Error(`${what}: ${path} doesn't exist`);
  const st = lstatSync(path);
  if (st.isSymbolicLink()) throw new Error(`${what}: ${path} is a symbolic link, which is never copied into a package`);
  if (!st.isFile()) throw new Error(`${what}: ${path} is not a file`);
  if (root && !isInside(realpathSync(root), realpathSync(path))) throw new Error(`${what}: ${path} is outside ${root}`);
  return path;
}

export {
  packageCredit,
  localIdFrom,
  packageIdFrom,
  readOrStartManifest,
  withTrack,
  withCar,
  writeManifest,
  isInside,
  assertLocalId,
  packageTarget,
  sourceFile,
  PACKAGE_ONLY_USAGE,
  PACKAGE_USAGE,
  LINE_OPTIONS,
  LINE_USAGE,
  lineArgs,
  parsePackageArgs,
  parseImportArgs,
  importTarget,
  workingTrackId
};
