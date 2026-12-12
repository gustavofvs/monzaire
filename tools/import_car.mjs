#!/usr/bin/env node
// Imports a car you own into your local Monzaire install, for personal use only: a rigged GLB (the CAR / BODY /
// STEER_BASE / WHEEL_xx / WHEEL_xx_RIM / WHEEL_xx_TYRE layout) and, optionally, a sound folder of engine loops anchored
// at RPMs with a manifest.json. The files go to your user data folder, never into the repository: they are not
// Monzaire's to distribute.
//
//   node tools/import_car.mjs --id <id> --glb <car.glb> [--audio <folder>] [--lib <folder with node_modules>]
//
// The GLB is decoded (meshopt) and written plain, so the game's glTF loader reads it.
import { createRequire } from 'node:module';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';

const args = Object.fromEntries(process.argv.slice(2).reduce((acc, a, i, all) => (a.startsWith('--') ? [...acc, [a.slice(2), all[i + 1]]] : acc), []));
if (!args.id || !args.glb) {
  console.error('usage: node tools/import_car.mjs --id <id> --glb <car.glb> [--audio <folder>] [--lib <folder with node_modules>]');
  process.exit(1);
}
const lib = path.resolve(args.lib ?? path.join(os.homedir(), 'LibreCorsa/librecorsa'));
const req = createRequire(path.join(lib, 'package.json'));
const { NodeIO } = await import(req.resolve('@gltf-transform/core'));
const { ALL_EXTENSIONS } = await import(req.resolve('@gltf-transform/extensions'));
const { MeshoptDecoder } = await import(req.resolve('meshoptimizer'));
await MeshoptDecoder.ready;

const out = path.join(os.homedir(), 'Library/Application Support/Monzaire/cars', args.id);
fs.mkdirSync(out, { recursive: true });

const io = new NodeIO().registerExtensions(ALL_EXTENSIONS).registerDependencies({ 'meshopt.decoder': MeshoptDecoder });
const doc = await io.read(path.resolve(args.glb));
for (const ext of doc.getRoot().listExtensionsUsed()) {
  if (ext.extensionName === 'EXT_meshopt_compression') ext.dispose();
}
const root = doc.getRoot().listNodes().find((n) => n.getExtras()?.wheelCentres);
if (!root) throw new Error('no node with wheelCentres extras: not a rigged car');
for (const w of ['WHEEL_RF', 'WHEEL_LF', 'WHEEL_RR', 'WHEEL_LR']) {
  for (const part of [`${w}_RIM`, `${w}_TYRE`]) {
    if (!doc.getRoot().listNodes().some((n) => n.getName() === part)) throw new Error(`missing node ${part}`);
  }
}
await io.write(path.join(out, 'car.glb'), doc);

let sound = null;
if (args.audio) {
  const dir = path.resolve(args.audio);
  fs.mkdirSync(path.join(out, 'audio'), { recursive: true });
  for (const f of fs.readdirSync(dir)) {
    if (f.endsWith('.ogg') || f === 'manifest.json') fs.copyFileSync(path.join(dir, f), path.join(out, 'audio', f));
  }
  sound = 'audio/manifest.json';
}
fs.writeFileSync(
  path.join(out, 'car.json'),
  JSON.stringify({ id: args.id, model: 'car.glb', sound, root: root.getName(), source: path.resolve(args.glb), personalUseOnly: true }, null, 2),
);
console.log(`imported ${args.id} to ${out}`);
