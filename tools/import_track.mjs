#!/usr/bin/env node
// Imports a circuit you own into your local Monzaire install, for personal use only: a LibreCorsa-format circuit
// (track_data.json beside its GLB, as LibreCorsa's mod converter writes them). The files go to your user data folder,
// never into the repository: they are not Monzaire's to distribute.
//
//   node tools/import_track.mjs --id <id> --data <track_data.json> [--glb <track.glb>] [--lib <folder with node_modules>]
//
// The GLB (default: the one track_data.json's metadata.mesh.url names) is decoded (meshopt) and de-quantized, so the
// game's glTF loader reads it; its WebP textures stay WebP. The physics reads the same GLB's Track_Collider_* meshes.
import { createRequire } from 'node:module';
import fs from 'node:fs';
import { execFileSync } from 'node:child_process';
import os from 'node:os';
import path from 'node:path';

const args = Object.fromEntries(process.argv.slice(2).reduce((acc, a, i, all) => (a.startsWith('--') ? [...acc, [a.slice(2), all[i + 1]]] : acc), []));
if (!args.id || !args.data) {
  console.error('usage: node tools/import_track.mjs --id <id> --data <track_data.json> [--glb <track.glb>] [--lib <folder with node_modules>]');
  process.exit(1);
}
const lib = path.resolve(args.lib ?? path.join(os.homedir(), 'LibreCorsa/librecorsa'));
const req = createRequire(path.join(lib, 'package.json'));
const { NodeIO } = await import(req.resolve('@gltf-transform/core'));
const { ALL_EXTENSIONS } = await import(req.resolve('@gltf-transform/extensions'));
const { dequantize } = await import(req.resolve('@gltf-transform/functions'));
const { MeshoptDecoder } = await import(req.resolve('meshoptimizer'));
await MeshoptDecoder.ready;

const dataPath = path.resolve(args.data);
const raw = JSON.parse(fs.readFileSync(dataPath, 'utf8'));
const meshUrl = raw.metadata?.mesh?.url;
const glbPath = path.resolve(args.glb ?? path.join(path.dirname(dataPath), path.basename(meshUrl ?? '')));
if (!fs.existsSync(glbPath)) throw new Error(`no GLB at ${glbPath}: pass --glb`);

const out = path.join(os.homedir(), 'Library/Application Support/Monzaire/tracks', args.id);
fs.mkdirSync(out, { recursive: true });

const io = new NodeIO().registerExtensions(ALL_EXTENSIONS).registerDependencies({ 'meshopt.decoder': MeshoptDecoder });
const doc = await io.read(glbPath);
for (const ext of doc.getRoot().listExtensionsUsed()) {
  if (ext.extensionName === 'EXT_meshopt_compression' || ext.extensionName === 'KHR_mesh_quantization') ext.dispose();
}
await doc.transform(dequantize());
const names = new Set(doc.getRoot().listNodes().map((n) => n.getName()));
if (!names.has('Track_Collider_Road')) console.warn('warning: no Track_Collider_Road: the physics will drive on the track samples');
await io.write(path.join(out, 'track.glb'), doc);
// Bevy's glTF loader reads WebP images but not the EXT_texture_webp extension: textures point at them directly
execFileSync(process.execPath, [path.join(path.dirname(new URL(import.meta.url).pathname), 'glb_webp_plain.mjs'), path.join(out, 'track.glb')], { stdio: 'inherit' });
// The data, pointing at the copied GLB
raw.metadata.mesh = { ...(raw.metadata.mesh ?? {}), url: 'track.glb' };
fs.writeFileSync(path.join(out, 'track_data.json'), JSON.stringify(raw));
fs.writeFileSync(path.join(out, 'track.json'), JSON.stringify({ id: args.id, name: raw.metadata?.name, source: dataPath, personalUseOnly: true }, null, 2));
console.log(`imported ${args.id} (${raw.metadata?.name}) to ${out}`);
