import { createRequire as __lcCreateRequire } from "node:module";
import { existsSync as __lcExists } from "node:fs";
import { fileURLToPath as __lcFileURLToPath, pathToFileURL as __lcPathToFileURL } from "node:url";
import { dirname as __lcDirname, join as __lcJoin } from "node:path";
const require = __lcCreateRequire(import.meta.url);
const __lcRoot = (() => { let d = __lcDirname(__lcFileURLToPath(import.meta.url)); while (!__lcExists(__lcJoin(d, "converter.json")) && __lcDirname(d) !== d) d = __lcDirname(d); return d; })();
const __lcUrlOf = (rel) => __lcPathToFileURL(__lcJoin(__lcRoot, rel)).href;
import "../_chunks/chunk-P7V2EJ4H.mjs";

// scripts/tracks/graft-track-extras.mjs
import { readFileSync, writeFileSync } from "node:fs";
import path from "node:path";

// scripts/lib/graft-glb.mjs
import { createHash } from "node:crypto";

// scripts/lib/ktx2-textures.mjs
var GLB_MAGIC = 1179937895;
var CHUNK_JSON = 1313821514;
var CHUNK_BIN = 5130562;
var pad4 = (n) => n + 3 & ~3;
function parseGlb(buf, label2 = "GLB") {
  if (buf.readUInt32LE(0) !== GLB_MAGIC) throw new Error(`${label2}: not a GLB`);
  let offset = 12;
  let json;
  let bin = Buffer.alloc(0);
  while (offset < buf.length) {
    const len = buf.readUInt32LE(offset);
    const type = buf.readUInt32LE(offset + 4);
    const data = buf.subarray(offset + 8, offset + 8 + len);
    if (type === CHUNK_JSON) json = JSON.parse(data.toString("utf8"));
    else if (type === CHUNK_BIN) bin = data;
    offset += 8 + len;
  }
  if (!json) throw new Error(`${label2}: no JSON chunk`);
  return { json, bin };
}
function writeGlb(json, bin) {
  const jsonBuf = Buffer.from(JSON.stringify(json), "utf8");
  const jsonLen = pad4(jsonBuf.length);
  const binLen = pad4(bin.length);
  const total = 12 + 8 + jsonLen + (bin.length ? 8 + binLen : 0);
  const out2 = Buffer.alloc(total);
  out2.writeUInt32LE(GLB_MAGIC, 0);
  out2.writeUInt32LE(2, 4);
  out2.writeUInt32LE(total, 8);
  out2.writeUInt32LE(jsonLen, 12);
  out2.writeUInt32LE(CHUNK_JSON, 16);
  jsonBuf.copy(out2, 20);
  out2.fill(32, 20 + jsonBuf.length, 20 + jsonLen);
  if (bin.length) {
    const o = 20 + jsonLen;
    out2.writeUInt32LE(binLen, o);
    out2.writeUInt32LE(CHUNK_BIN, o + 4);
    bin.copy(out2, o + 8);
  }
  return out2;
}

// scripts/lib/graft-glb.mjs
var MESHOPT = "EXT_meshopt_compression";
var pad42 = (n) => n + 3 & ~3;
function buffers(json, label2) {
  const bin = json.buffers.findIndex((b) => !b.uri && !b.extensions?.[MESHOPT]?.fallback);
  const fallback = json.buffers.findIndex((b) => b.extensions?.[MESHOPT]?.fallback);
  if (bin < 0 || fallback < 0 || json.buffers.length !== 2) throw new Error(`${label2}: expected a binary chunk and a meshopt fallback buffer`);
  return { bin, fallback };
}
function shiftTextureRefs(obj, shift) {
  if (!obj || typeof obj !== "object") return;
  for (const [key, value] of Object.entries(obj)) {
    if (key.endsWith("Texture") && value && typeof value.index === "number") value.index += shift;
    else shiftTextureRefs(value, shift);
  }
}
function graftParsed(base, addon, label2) {
  const j = base.json;
  const a = structuredClone(addon.json);
  for (const doc of [j, a]) {
    if (!(doc.extensionsUsed ?? []).includes(MESHOPT)) throw new Error(`${label2}: both files must be meshopt-compressed`);
  }
  if (j.nodes.some((n) => n.extras?.fromModel || n.extras?.drift)) {
    throw new Error(`${label2}: already has grafted nodes; graft onto the file as built`);
  }
  for (const doc of [j, a]) {
    for (const acc of doc.accessors ?? []) if (acc.sparse) throw new Error(`${label2}: sparse accessors are not handled`);
  }
  if ((a.animations ?? []).length) throw new Error(`${label2}: add-on animations are not handled`);
  for (const n of a.nodes) {
    const ext = Object.keys(n.extensions ?? {});
    if (ext.length) throw new Error(`${label2}: add-on node "${n.name ?? ""}" has extensions (${ext.join(", ")}), which are not handled`);
  }
  const tmBase = j.nodes.findIndex((n) => n.name === "Track_Model");
  const tmAddon = a.nodes.findIndex((n) => n.name === "Track_Model");
  if (tmBase < 0 || tmAddon < 0) throw new Error(`${label2}: both files need a Track_Model node`);
  const place = (n) => JSON.stringify([n.translation ?? [0, 0, 0], n.rotation ?? [0, 0, 0, 1], n.scale ?? [1, 1, 1], n.matrix ?? null]);
  if (place(j.nodes[tmBase]) !== place(a.nodes[tmAddon])) {
    throw new Error(`${label2}: the add-on's Track_Model is placed differently (${place(a.nodes[tmAddon])} vs ${place(j.nodes[tmBase])})`);
  }
  const bb = buffers(j, "circuit");
  const ab = buffers(a, "add-on");
  const binShift = pad42(base.bin.length);
  const fallbackShift = pad42(j.buffers[bb.fallback].byteLength);
  const shift = {
    view: j.bufferViews.length,
    accessor: (j.accessors ?? []).length,
    image: (j.images ?? []).length,
    texture: (j.textures ?? []).length,
    material: (j.materials ?? []).length,
    mesh: (j.meshes ?? []).length
  };
  for (const bv of a.bufferViews) {
    if (bv.buffer === ab.bin) {
      bv.buffer = bb.bin;
      bv.byteOffset = (bv.byteOffset ?? 0) + binShift;
    } else if (bv.buffer === ab.fallback) {
      bv.buffer = bb.fallback;
      bv.byteOffset = (bv.byteOffset ?? 0) + fallbackShift;
    } else throw new Error(`${label2}: add-on buffer view on an unknown buffer`);
    const ext = bv.extensions?.[MESHOPT];
    if (ext) {
      if (ext.buffer !== ab.bin) throw new Error(`${label2}: add-on compressed data outside its binary chunk`);
      ext.buffer = bb.bin;
      ext.byteOffset = (ext.byteOffset ?? 0) + binShift;
    }
  }
  for (const acc of a.accessors ?? []) if (acc.bufferView !== void 0) acc.bufferView += shift.view;
  const imageBytes = (doc, bin2, im) => {
    const v = doc.bufferViews[im.bufferView];
    return v && !v.extensions?.[MESHOPT] ? bin2.subarray(v.byteOffset ?? 0, (v.byteOffset ?? 0) + v.byteLength) : null;
  };
  const baseImages = /* @__PURE__ */ new Map();
  (j.images ?? []).forEach((im, i) => {
    const bytes = im.bufferView !== void 0 ? imageBytes(j, base.bin, im) : null;
    if (bytes) baseImages.set(createHash("sha256").update(bytes).digest("hex"), i);
  });
  const imageMap = [];
  const newImages = [];
  for (const im of addon.json.images ?? []) {
    const bytes = im.bufferView !== void 0 ? imageBytes(addon.json, addon.bin, im) : null;
    const same = bytes ? baseImages.get(createHash("sha256").update(bytes).digest("hex")) : void 0;
    if (same !== void 0) imageMap.push(same);
    else {
      imageMap.push(shift.image + newImages.length);
      newImages.push({ ...im, bufferView: im.bufferView !== void 0 ? im.bufferView + shift.view : void 0 });
    }
  }
  a.images = newImages;
  j.samplers ??= [];
  const samplerMap = (a.samplers ?? []).map((s) => {
    const same = j.samplers.findIndex((t) => JSON.stringify(t) === JSON.stringify(s));
    if (same >= 0) return same;
    j.samplers.push(s);
    return j.samplers.length - 1;
  });
  for (const tex of a.textures ?? []) {
    if (tex.sampler !== void 0) tex.sampler = samplerMap[tex.sampler];
    if (tex.source !== void 0) tex.source = imageMap[tex.source];
    for (const ext of Object.values(tex.extensions ?? {})) if (typeof ext.source === "number") ext.source = imageMap[ext.source];
  }
  for (const mat of a.materials ?? []) shiftTextureRefs(mat, shift.texture);
  for (const mesh of a.meshes ?? []) {
    for (const prim of mesh.primitives) {
      for (const k of Object.keys(prim.attributes)) prim.attributes[k] += shift.accessor;
      if (prim.indices !== void 0) prim.indices += shift.accessor;
      if (prim.material !== void 0) prim.material += shift.material;
      if (prim.targets) throw new Error(`${label2}: morph targets are not handled`);
    }
  }
  const keep = a.nodes.map((_, i) => i).filter((i) => i !== tmAddon);
  const nodeMap = new Map(keep.map((i, k) => [i, j.nodes.length + k]));
  const added = keep.map((i) => {
    const n = a.nodes[i];
    if (n.mesh !== void 0) n.mesh += shift.mesh;
    if (n.children) n.children = n.children.map((c) => nodeMap.get(c));
    if (n.skin !== void 0 || n.camera !== void 0) throw new Error(`${label2}: skins and cameras are not handled`);
    return n;
  });
  const children = (a.nodes[tmAddon].children ?? []).map((c) => nodeMap.get(c));
  const roots = (a.scenes?.[a.scene ?? 0]?.nodes ?? []).filter((i) => i !== tmAddon).map((i) => nodeMap.get(i));
  j.bufferViews.push(...a.bufferViews);
  (j.accessors ??= []).push(...a.accessors ?? []);
  (j.images ??= []).push(...a.images ?? []);
  (j.textures ??= []).push(...a.textures ?? []);
  (j.materials ??= []).push(...a.materials ?? []);
  (j.meshes ??= []).push(...a.meshes ?? []);
  j.nodes.push(...added);
  j.nodes[tmBase].children = [...j.nodes[tmBase].children ?? [], ...children];
  j.scenes[j.scene ?? 0].nodes.push(...roots);
  for (const key of ["extensionsUsed", "extensionsRequired"]) {
    const all = /* @__PURE__ */ new Set([...j[key] ?? [], ...a[key] ?? []]);
    if (all.size) j[key] = [...all];
  }
  j.buffers[bb.fallback].byteLength = fallbackShift + a.buffers[ab.fallback].byteLength;
  const bin = Buffer.concat([base.bin, Buffer.alloc(binShift - base.bin.length), addon.bin]);
  j.buffers[bb.bin].byteLength = bin.length;
  const shared = (addon.json.images ?? []).length - newImages.length;
  return { json: j, bin, nodes: added.length, meshes: (a.meshes ?? []).length, images: newImages.length, shared };
}
function graftGlb(circuitBytes, addonBytes, label2 = "GLB") {
  const base = parseGlb(circuitBytes, label2);
  const out2 = graftParsed(base, parseGlb(addonBytes, `${label2} add-on`), label2);
  const glb = writeGlb(out2.json, out2.bin);
  if (!parseGlb(glb, label2).bin.subarray(0, base.bin.length).equals(base.bin)) throw new Error(`${label2}: the circuit's own bytes changed`);
  return { glb, meshes: out2.meshes, nodes: out2.nodes, images: out2.images, shared: out2.shared };
}

// scripts/tracks/graft-track-extras.mjs
var [circuitPath, addonPath] = process.argv.slice(2);
if (!circuitPath || !addonPath) {
  console.error("usage: node scripts/tracks/graft-track-extras.mjs <circuit.glb> <add-on.glb>");
  process.exit(1);
}
var label = path.basename(circuitPath);
var before = readFileSync(circuitPath);
var out = graftGlb(before, readFileSync(addonPath), label);
writeFileSync(circuitPath, out.glb);
console.log(
  `${label}: grafted ${out.meshes} meshes, ${out.nodes} nodes and ${out.images} images (${out.shared} more were the circuit's own) (${(before.length / 1e6).toFixed(2)} MB -> ${(out.glb.length / 1e6).toFixed(2)} MB)`
);
