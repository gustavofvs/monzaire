import { createRequire as __lcCreateRequire } from "node:module";
import { existsSync as __lcExists } from "node:fs";
import { fileURLToPath as __lcFileURLToPath, pathToFileURL as __lcPathToFileURL } from "node:url";
import { dirname as __lcDirname, join as __lcJoin } from "node:path";
const require = __lcCreateRequire(import.meta.url);
const __lcRoot = (() => { let d = __lcDirname(__lcFileURLToPath(import.meta.url)); while (!__lcExists(__lcJoin(d, "converter.json")) && __lcDirname(d) !== d) d = __lcDirname(d); return d; })();
const __lcUrlOf = (rel) => __lcPathToFileURL(__lcJoin(__lcRoot, rel)).href;
import {
  quantize,
  reorder
} from "../_chunks/chunk-6PGGIJHU.mjs";
import {
  ALL_EXTENSIONS,
  EXTMeshoptCompression,
  NodeIO
} from "../_chunks/chunk-YBDK2U6F.mjs";
import {
  MeshoptDecoder,
  MeshoptEncoder
} from "../_chunks/chunk-YRUJKMAN.mjs";
import "../_chunks/chunk-P7V2EJ4H.mjs";

// scripts/cars/compress-car-glb.mjs
import { existsSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
var ROOT = path.resolve(path.dirname(fileURLToPath(__lcUrlOf("scripts/cars/compress-car-glb.mjs"))), "../..");
function carFiles(args) {
  if (!args.includes("--all")) return args;
  const out = [];
  const walk = (dir) => {
    for (const e of readdirSync(dir, { withFileTypes: true })) {
      const p = path.join(dir, e.name);
      if (e.isDirectory()) {
        if (p !== path.join(ROOT, "public/tracks")) walk(p);
      } else if (e.name.endsWith(".glb")) out.push(p);
    }
  };
  walk(path.join(ROOT, "public"));
  return out.filter((f) => existsSync(f));
}
function gltfJson(buf) {
  return JSON.parse(buf.subarray(20, 20 + buf.readUInt32LE(12)).toString("utf8"));
}
function restoreTextureTable(glb, json0) {
  const json = gltfJson(glb);
  const images0 = json0.images ?? [];
  const images1 = json.images ?? [];
  if (images0.length !== images1.length || (json0.textures ?? []).length === (json.textures ?? []).length) return glb;
  const sameOrder = images0.every((im, i) => (im.name ?? "") === (images1[i].name ?? "") && im.mimeType === images1[i].mimeType);
  if (!sameOrder) return glb;
  const sampler0 = (json0.samplers ?? []).map((x) => JSON.stringify(x));
  const remap = (json.textures ?? []).map((t) => {
    const want = JSON.stringify((json.samplers ?? [])[t.sampler] ?? null);
    const idx = (json0.textures ?? []).findIndex((o) => o.source === t.source && JSON.stringify(sampler0[o.sampler] ?? null) === JSON.stringify(want));
    return idx >= 0 ? idx : (json0.textures ?? []).findIndex((o) => o.source === t.source);
  });
  if (remap.some((i) => i < 0)) return glb;
  const fix = (o) => {
    if (Array.isArray(o)) o.forEach(fix);
    else if (o && typeof o === "object") {
      for (const [k, v] of Object.entries(o)) {
        if (k.endsWith("Texture") && v && typeof v.index === "number") v.index = remap[v.index];
        else fix(v);
      }
    }
  };
  fix(json.materials ?? []);
  json.textures = json0.textures;
  json.samplers = json0.samplers;
  const oldLen = glb.readUInt32LE(12);
  const bin = glb.subarray(20 + oldLen);
  let text = Buffer.from(JSON.stringify(json), "utf8");
  const pad = (4 - text.length % 4) % 4;
  text = Buffer.concat([text, Buffer.alloc(pad, 32)]);
  const header = Buffer.alloc(20);
  header.writeUInt32LE(1179937895, 0);
  header.writeUInt32LE(2, 4);
  header.writeUInt32LE(20 + text.length + bin.length, 8);
  header.writeUInt32LE(text.length, 12);
  header.writeUInt32LE(1313821514, 16);
  return Buffer.concat([header, text, bin]);
}
var argv = process.argv.slice(2);
var files = carFiles(argv);
if (files.length === 0 && argv.includes("--all")) {
  console.log("No car or cockpit GLB under public/: nothing to compress");
  process.exit(0);
}
if (files.length === 0) {
  console.error("usage: node scripts/cars/compress-car-glb.mjs <file.glb ...> | --all");
  process.exit(1);
}
await MeshoptDecoder.ready;
await MeshoptEncoder.ready;
var io = new NodeIO().registerExtensions(ALL_EXTENSIONS).registerDependencies({ "meshopt.decoder": MeshoptDecoder, "meshopt.encoder": MeshoptEncoder });
var quiet = { debug() {
}, info() {
}, warn() {
}, error: console.error };
var before = 0;
var after = 0;
for (const file of files) {
  const raw = readFileSync(file);
  const json0 = gltfJson(raw);
  if ((json0.extensionsUsed ?? []).includes("EXT_meshopt_compression")) {
    console.log(`${path.relative(ROOT, file)}: already compressed`);
    continue;
  }
  const doc = await io.read(file);
  doc.setLogger(quiet);
  await doc.transform(
    reorder({ encoder: MeshoptEncoder, target: "size" }),
    quantize({
      pattern: /^(?!POSITION$)/,
      quantizeNormal: 8,
      quantizeTexcoord: 12,
      quantizeColor: 8,
      quantizeWeight: 8,
      quantizeGeneric: 12
    })
  );
  doc.createExtension(EXTMeshoptCompression).setRequired(true).setEncoderOptions({ method: EXTMeshoptCompression.EncoderMethod.FILTER });
  let glb = Buffer.from(await io.writeBinary(doc));
  glb = restoreTextureTable(glb, json0);
  const json1 = gltfJson(glb);
  const sameTextures = (json1.textures ?? []).length === (json0.textures ?? []).length && (json1.images ?? []).length === (json0.images ?? []).length && (json1.nodes ?? []).filter((n) => n.extras).length >= (json0.nodes ?? []).filter((n) => n.extras).length;
  if (!sameTextures) {
    console.error(`${path.relative(ROOT, file)}: textures or node extras changed; file left untouched`);
    process.exitCode = 1;
    continue;
  }
  writeFileSync(file, glb);
  const size0 = raw.length;
  const size1 = statSync(file).size;
  before += size0;
  after += size1;
  console.log(`${path.relative(ROOT, file)}: ${(size0 / 1e6).toFixed(1)} MB -> ${(size1 / 1e6).toFixed(1)} MB`);
}
if (before > 0) console.log(`total: ${(before / 1e6).toFixed(1)} MB -> ${(after / 1e6).toFixed(1)} MB`);
