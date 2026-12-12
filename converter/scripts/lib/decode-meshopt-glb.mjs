import { createRequire as __lcCreateRequire } from "node:module";
import { existsSync as __lcExists } from "node:fs";
import { fileURLToPath as __lcFileURLToPath, pathToFileURL as __lcPathToFileURL } from "node:url";
import { dirname as __lcDirname, join as __lcJoin } from "node:path";
const require = __lcCreateRequire(import.meta.url);
const __lcRoot = (() => { let d = __lcDirname(__lcFileURLToPath(import.meta.url)); while (!__lcExists(__lcJoin(d, "converter.json")) && __lcDirname(d) !== d) d = __lcDirname(d); return d; })();
const __lcUrlOf = (rel) => __lcPathToFileURL(__lcJoin(__lcRoot, rel)).href;
import {
  MeshoptDecoder,
  MeshoptEncoder
} from "../_chunks/chunk-YRUJKMAN.mjs";
import "../_chunks/chunk-P7V2EJ4H.mjs";

// scripts/lib/decode-meshopt-glb.mjs
import { writeFileSync } from "node:fs";

// scripts/lib/glb-raw.mjs
import { readFileSync } from "node:fs";
var GLB_MAGIC = 1179937895;
var CHUNK_JSON = 1313821514;
var CHUNK_BIN = 5130562;
var MESHOPT = "EXT_meshopt_compression";
var ready = Promise.all([MeshoptDecoder.ready, MeshoptEncoder.ready]);
function readGlb(path) {
  const buf = readFileSync(path);
  return parseGlb(buf, path);
}
function parseGlb(buf, label = "GLB") {
  if (buf.readUInt32LE(0) !== GLB_MAGIC) throw new Error(`${label}: not a GLB`);
  let offset = 12;
  let json2;
  let bin2 = Buffer.alloc(0);
  while (offset < buf.length) {
    const len = buf.readUInt32LE(offset);
    const type = buf.readUInt32LE(offset + 4);
    const data2 = buf.subarray(offset + 8, offset + 8 + len);
    if (type === CHUNK_JSON) json2 = JSON.parse(data2.toString("utf8"));
    else if (type === CHUNK_BIN) bin2 = data2;
    offset += 8 + len;
  }
  if (!json2) throw new Error(`${label}: no JSON chunk`);
  return { json: json2, bin: bin2, bytes: buf };
}
var meshoptOf = (bv) => bv.extensions?.[MESHOPT];
function viewBytes(glb2, bvIndex, { filter = true } = {}) {
  const bv = glb2.json.bufferViews[bvIndex];
  const ext = meshoptOf(bv);
  if (!ext) {
    if (bv.buffer !== 0) throw new Error(`buffer view ${bvIndex}: data outside the GLB's binary chunk`);
    return glb2.bin.subarray(bv.byteOffset ?? 0, (bv.byteOffset ?? 0) + bv.byteLength);
  }
  if (ext.buffer !== 0) throw new Error(`buffer view ${bvIndex}: compressed data outside the GLB's binary chunk`);
  const source = glb2.bin.subarray(ext.byteOffset ?? 0, (ext.byteOffset ?? 0) + ext.byteLength);
  const target = new Uint8Array(ext.count * ext.byteStride);
  MeshoptDecoder.decodeGltfBuffer(target, ext.count, ext.byteStride, source, ext.mode, filter ? ext.filter : void 0);
  return Buffer.from(target.buffer, target.byteOffset, target.byteLength);
}
var pad4 = (n) => n + 3 & ~3;
function writeGlbBytes(json2, bin2) {
  const jsonBuf = Buffer.from(JSON.stringify(json2), "utf8");
  const jsonLen = pad4(jsonBuf.length);
  const binLen = pad4(bin2.length);
  const total = 12 + 8 + jsonLen + (bin2.length ? 8 + binLen : 0);
  const out = Buffer.alloc(total);
  out.writeUInt32LE(GLB_MAGIC, 0);
  out.writeUInt32LE(2, 4);
  out.writeUInt32LE(total, 8);
  out.writeUInt32LE(jsonLen, 12);
  out.writeUInt32LE(CHUNK_JSON, 16);
  jsonBuf.copy(out, 20);
  out.fill(32, 20 + jsonBuf.length, 20 + jsonLen);
  if (bin2.length) {
    const o = 20 + jsonLen;
    out.writeUInt32LE(binLen, o);
    out.writeUInt32LE(CHUNK_BIN, o + 4);
    bin2.copy(out, o + 8);
  }
  return out;
}
var BinWriter = class {
  constructor() {
    this.parts = [];
    this.length = 0;
    this.fallbackLength = 0;
  }
  /** Appends bytes on a 4-byte boundary; returns their offset */
  add(bytes) {
    const at = pad4(this.length);
    if (at > this.length) this.parts.push(Buffer.alloc(at - this.length));
    this.parts.push(Buffer.from(bytes.buffer, bytes.byteOffset, bytes.byteLength));
    this.length = at + bytes.byteLength;
    return at;
  }
  /** Reserves decoded space in the fallback buffer; returns its offset */
  reserveFallback(byteLength) {
    const at = pad4(this.fallbackLength);
    this.fallbackLength = at + byteLength;
    return at;
  }
  bin() {
    return Buffer.concat(this.parts, this.length);
  }
};

// scripts/lib/decode-meshopt-glb.mjs
var [input, output] = process.argv.slice(2);
if (!input || !output) {
  console.error("usage: node scripts/lib/decode-meshopt-glb.mjs <in.glb> <out.glb>");
  process.exit(1);
}
await ready;
var glb = readGlb(input);
var json = structuredClone(glb.json);
var bin = new BinWriter();
json.bufferViews = glb.json.bufferViews.map((bv, i) => {
  const data2 = viewBytes(glb, i);
  const { extensions, ...rest } = bv;
  const out = { ...rest, buffer: 0, byteOffset: bin.add(data2), byteLength: data2.length };
  if (meshoptOf(bv)) {
    const others = { ...extensions };
    delete others[MESHOPT];
    if (Object.keys(others).length) out.extensions = others;
  } else if (extensions) out.extensions = extensions;
  return out;
});
var data = bin.bin();
json.buffers = [{ byteLength: data.length }];
for (const key of ["extensionsUsed", "extensionsRequired"]) {
  if (!json[key]) continue;
  json[key] = json[key].filter((e) => e !== MESHOPT);
  if (!json[key].length) delete json[key];
}
writeFileSync(output, writeGlbBytes(json, data));
