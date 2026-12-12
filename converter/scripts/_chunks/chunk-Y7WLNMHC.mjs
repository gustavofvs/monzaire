import { createRequire as __lcCreateRequire } from "node:module";
import { existsSync as __lcExists } from "node:fs";
import { fileURLToPath as __lcFileURLToPath, pathToFileURL as __lcPathToFileURL } from "node:url";
import { dirname as __lcDirname, join as __lcJoin } from "node:path";
const require = __lcCreateRequire(import.meta.url);
const __lcRoot = (() => { let d = __lcDirname(__lcFileURLToPath(import.meta.url)); while (!__lcExists(__lcJoin(d, "converter.json")) && __lcDirname(d) !== d) d = __lcDirname(d); return d; })();
const __lcUrlOf = (rel) => __lcPathToFileURL(__lcJoin(__lcRoot, rel)).href;
import {
  assertLocalId,
  packageTarget,
  readOrStartManifest,
  sourceFile,
  withCar,
  writeManifest
} from "./chunk-DKAFSABB.mjs";
import {
  MOD_PHYSICS_FORMAT,
  PACKAGE_FILE,
  checkPackage,
  isSafeModPath,
  relPath,
  walk
} from "./chunk-MLVZYGDU.mjs";

// scripts/mods/lib/car-package.ts
import { copyFileSync, existsSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname, extname, join } from "node:path";
var SKIN_FILE = /\.(png|jpe?g|webp|ktx2)$/i;
function folderCopies(from, packageDir, to, accept, skipped, what) {
  if (!existsSync(from)) throw new Error(`${what}: ${from} doesn't exist`);
  const { files, links } = walk(from);
  if (links.length) throw new Error(`${what}: ${links[0]} is a symbolic link, which is never copied into a package`);
  const out = [];
  for (const file of files) {
    const rel = relPath(from, file);
    if (!accept.test(rel) || !isSafeModPath(rel)) {
      skipped.push(`${from}/${rel}`);
      continue;
    }
    out.push({ from: sourceFile(file, what, from), to: packageTarget(packageDir, `${to}/${rel}`, what) });
  }
  return out;
}
function packageCar(opts) {
  const { car } = opts;
  const localId = assertLocalId(car.localId, "the car's id in the package");
  assertLocalId(opts.paint.id, "the car's paint");
  const skinIds = /* @__PURE__ */ new Set([opts.paint.id]);
  for (const s of opts.skins ?? []) {
    assertLocalId(s.id, `livery ${s.name}`);
    if (skinIds.has(s.id)) throw new Error(`livery ${s.name}: the id ${s.id} is the car's twice`);
    skinIds.add(s.id);
  }
  const folder = `cars/${localId}`;
  const target = packageTarget(opts.packageDir, folder, "the car's folder");
  const skipped = [];
  const copies = [{ from: sourceFile(opts.model, "the model"), to: packageTarget(opts.packageDir, `${folder}/${localId}.glb`, "the model") }];
  if (opts.thumb) {
    if (extname(opts.thumb).toLowerCase() === ".webp") copies.push({ from: sourceFile(opts.thumb, "the picture"), to: packageTarget(opts.packageDir, `${folder}/thumb.webp`, "the picture") });
    else skipped.push(`${opts.thumb} (the car browser's picture is a thumb.webp)`);
  }
  const skins = [{ id: opts.paint.id, name: opts.paint.name, swatch: opts.paint.swatch }];
  for (const s of opts.skins ?? []) {
    copies.push(...folderCopies(s.dir, opts.packageDir, `${folder}/skins/${s.id}`, SKIN_FILE, skipped, `livery ${s.id}`));
    skins.push({ id: s.id, name: s.name, swatch: s.swatch, ...s.files ? { files: s.files } : {}, ...s.variant ? { variant: s.variant } : {} });
  }
  let sound;
  if ("dir" in opts.sound) {
    copies.push(...folderCopies(opts.sound.dir, opts.packageDir, `${folder}/audio`, PACKAGE_FILE, skipped, "the sound bank"));
    sound = { dir: `${folder}/audio`, limiterRpm: Math.round(opts.sound.limiterRpm) };
  } else sound = { car: opts.sound.car };
  for (const f of opts.extraFiles ?? []) copies.push({ from: sourceFile(f.from, `extraFiles ${f.to}`), to: packageTarget(opts.packageDir, f.to, "extraFiles") });
  const manifest = readOrStartManifest(opts.packageDir, opts.info);
  rmSync(target, { recursive: true, force: true });
  mkdirSync(target, { recursive: true });
  for (const c of copies) {
    mkdirSync(dirname(c.to), { recursive: true });
    copyFileSync(c.from, c.to);
  }
  let physics = car.base;
  if (car.physicsPatch && Object.keys(car.physicsPatch).length) {
    writeFileSync(join(target, "physics.json"), `${JSON.stringify({ format: MOD_PHYSICS_FORMAT, profile: car.physicsPatch }, null, 2)}
`);
    physics = { base: car.base, file: `${folder}/physics.json` };
  }
  const entry = {
    id: localId,
    title: car.title,
    sub: car.sub,
    badge: car.badge,
    classId: car.classId,
    year: car.year,
    physics,
    model: `${folder}/${localId}.glb`,
    ...car.bodyPlan ? { bodyPlan: car.bodyPlan } : {},
    skins,
    sound,
    ...car.credit ? { credit: car.credit } : {}
  };
  writeManifest(opts.packageDir, withCar(manifest, entry), opts.info.importedFrom);
  return { contentId: `mod:${opts.info.id}/${localId}`, checked: checkPackage(opts.packageDir), skipped };
}

export {
  packageCar
};
