import { createRequire as __lcCreateRequire } from "node:module";
import { existsSync as __lcExists } from "node:fs";
import { fileURLToPath as __lcFileURLToPath, pathToFileURL as __lcPathToFileURL } from "node:url";
import { dirname as __lcDirname, join as __lcJoin } from "node:path";
const require = __lcCreateRequire(import.meta.url);
const __lcRoot = (() => { let d = __lcDirname(__lcFileURLToPath(import.meta.url)); while (!__lcExists(__lcJoin(d, "converter.json")) && __lcDirname(d) !== d) d = __lcDirname(d); return d; })();
const __lcUrlOf = (rel) => __lcPathToFileURL(__lcJoin(__lcRoot, rel)).href;
import {
  assertLocalId,
  isInside,
  packageCredit,
  packageTarget,
  readOrStartManifest,
  sourceFile,
  withTrack,
  writeManifest
} from "./chunk-DKAFSABB.mjs";
import {
  BUILT_TRACKS_DIR,
  PACKAGE_FILE,
  checkPackage,
  isSafeModPath,
  relPath,
  walk
} from "./chunk-MLVZYGDU.mjs";

// scripts/mods/lib/circuit-package.ts
import { copyFileSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, resolve, sep } from "node:path";
var CIRCUIT_TYPES = ["permanent", "street", "oval", "hillclimb"];
function listedDirection(direction, samples) {
  if (direction === "clockwise" || direction === "anticlockwise") return direction;
  const pts = (Array.isArray(samples) ? samples : []).map((s) => s.p).filter((p) => Array.isArray(p) && p.length >= 3);
  let area = 0;
  for (let i = 0; i < pts.length; i++) {
    const a = pts[i];
    const b = pts[(i + 1) % pts.length];
    area += a[0] * b[2] - b[0] * a[2];
  }
  return area > 0 ? "clockwise" : "anticlockwise";
}
function readCircuitEntry(buildDir, builtId) {
  const own = join(buildDir, "circuit.json");
  if (existsSync(own)) return JSON.parse(readFileSync(own, "utf8"));
  const index = join(BUILT_TRACKS_DIR, "index.json");
  const listed = existsSync(index) ? JSON.parse(readFileSync(index, "utf8")).find((e) => e.id === builtId) : void 0;
  if (!listed) throw new Error(`${buildDir}: no circuit.json (build it with --no-register) and ${builtId} is not in public/tracks/index.json`);
  return listed;
}
var gameListsCircuit = (builtId) => {
  const index = join(BUILT_TRACKS_DIR, "index.json");
  return existsSync(index) && JSON.parse(readFileSync(index, "utf8")).some((e) => e.id === builtId);
};
function packagePath(value, builtId, buildDir, what) {
  const prefix = `/tracks/${builtId}/`;
  if (typeof value !== "string" || !value.startsWith(prefix)) {
    throw new Error(`${what}: ${JSON.stringify(value)} is not one of the circuit's own files (${prefix}\u2026); a package carries only its own`);
  }
  const rel = value.slice(prefix.length);
  if (!isSafeModPath(rel) || !isInside(buildDir, resolve(buildDir, rel))) throw new Error(`${what}: ${JSON.stringify(value)} is not a path a package may use`);
  return rel;
}
function packageCircuit(opts) {
  const localId = assertLocalId(opts.localId, "the circuit's id in the package");
  if (!opts.buildDir && !/^[A-Za-z0-9_-]+$/.test(opts.builtId)) throw new Error(`${JSON.stringify(opts.builtId)} is not a built circuit's id (its folder in public/tracks/)`);
  const buildDir = resolve(opts.buildDir ?? join(BUILT_TRACKS_DIR, opts.builtId));
  const dataPath = join(buildDir, "track_data.json");
  if (!existsSync(dataPath)) throw new Error(`${buildDir}: no track_data.json (has the circuit been built?)`);
  const entry = readCircuitEntry(buildDir, opts.builtId);
  const target = packageTarget(opts.packageDir, localId, "the circuit's folder");
  const text = readFileSync(dataPath, "utf8");
  const data = JSON.parse(text);
  const mesh = data.metadata?.mesh;
  const named = [];
  const rename = (value, what) => {
    const rel = packagePath(value, opts.builtId, buildDir, what);
    named.push(rel);
    return `${localId}/${rel}`;
  };
  if (mesh) {
    if (mesh.url !== void 0) mesh.url = rename(mesh.url, "metadata.mesh.url");
    if (Array.isArray(mesh.scenery)) mesh.scenery = mesh.scenery.map((s, i) => rename(s, `metadata.mesh.scenery[${i}]`));
  }
  const copies = named.map((rel) => {
    const from = join(buildDir, rel);
    if (!existsSync(from)) throw new Error(`${dataPath} names ${rel}, which the build hasn't got`);
    if (!PACKAGE_FILE.test(rel)) throw new Error(`${rel}: not a file type a package may carry`);
    return { from: sourceFile(from, `${dataPath} names ${rel}`, buildDir), to: packageTarget(opts.packageDir, `${localId}/${rel}`, rel) };
  });
  const extras = (opts.extraFiles ?? []).map((f) => ({ from: sourceFile(f.from, `extraFiles ${f.to}`), to: packageTarget(opts.packageDir, f.to, "extraFiles") }));
  const own = opts.credit ?? (entry.credit?.author ? packageCredit(entry.credit) : void 0);
  const credit = own && JSON.stringify(own) !== JSON.stringify(opts.info.credit) ? own : void 0;
  if (data.metadata) {
    const said = own ?? opts.info.credit;
    data.metadata.credit = said;
    data.metadata.author = `${said.author} (${said.license})`;
  }
  const manifest = readOrStartManifest(opts.packageDir, opts.info);
  rmSync(target, { recursive: true, force: true });
  for (const c of [...copies, ...extras]) {
    mkdirSync(dirname(c.to), { recursive: true });
    copyFileSync(c.from, c.to);
  }
  const skipped = walk(buildDir).files.map((f) => relPath(buildDir, f)).filter((rel) => rel !== "circuit.json" && rel !== "track_data.json" && !named.includes(rel));
  mkdirSync(target, { recursive: true });
  writeFileSync(join(target, "track_data.json"), text.includes("\n  ") ? `${JSON.stringify(data, null, 2)}
` : JSON.stringify(data));
  const type = opts.listing?.type ?? (CIRCUIT_TYPES.includes(entry.type) ? entry.type : void 0);
  const track = {
    id: localId,
    name: opts.listing?.name ?? entry.name,
    layout: opts.listing?.layout ?? entry.layout,
    country: opts.listing?.country ?? entry.country,
    city: opts.listing?.city ?? entry.city,
    lengthM: Math.round(entry.lengthM),
    turns: entry.turns,
    direction: listedDirection(entry.direction, data.samples),
    data: `${localId}/track_data.json`,
    ...type ? { type } : {},
    ...opts.listing?.defaultTimeOfDay ?? entry.defaultTimeOfDay ? { defaultTimeOfDay: opts.listing?.defaultTimeOfDay ?? entry.defaultTimeOfDay } : {},
    ...credit ? { credit } : {}
  };
  writeManifest(opts.packageDir, withTrack(manifest, track), opts.info.importedFrom);
  if (opts.removeBuild && !gameListsCircuit(opts.builtId) && buildDir.startsWith(BUILT_TRACKS_DIR + sep) && isInside(BUILT_TRACKS_DIR, buildDir)) {
    rmSync(buildDir, { recursive: true, force: true });
  }
  return { contentId: `mod:${opts.info.id}/${localId}`, checked: checkPackage(opts.packageDir), skipped };
}

export {
  readCircuitEntry,
  packageCircuit
};
