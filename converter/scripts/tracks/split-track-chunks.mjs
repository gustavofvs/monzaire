import { createRequire as __lcCreateRequire } from "node:module";
import { existsSync as __lcExists } from "node:fs";
import { fileURLToPath as __lcFileURLToPath, pathToFileURL as __lcPathToFileURL } from "node:url";
import { dirname as __lcDirname, join as __lcJoin } from "node:path";
const require = __lcCreateRequire(import.meta.url);
const __lcRoot = (() => { let d = __lcDirname(__lcFileURLToPath(import.meta.url)); while (!__lcExists(__lcJoin(d, "converter.json")) && __lcDirname(d) !== d) d = __lcDirname(d); return d; })();
const __lcUrlOf = (rel) => __lcPathToFileURL(__lcJoin(__lcRoot, rel)).href;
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

// scripts/tracks/split-track-chunks.mjs
import { readFileSync, statSync, writeFileSync } from "node:fs";
import path from "node:path";
var args = process.argv.slice(2);
var flag = (name, fallback) => {
  const i = args.indexOf(name);
  if (i < 0) return fallback;
  const v = args[i + 1];
  args.splice(i, 2);
  return v;
};
var CELL_M = Number(flag("--cell", "500"));
var MIN_CHUNK_TRIS = Number(flag("--min-chunk-tris", "5000"));
var MIN_PIECE_TRIS = Number(flag("--min-piece-tris", "1000"));
var [inPath, outPath] = args;
if (!inPath || !outPath || !(CELL_M > 0) || !(MIN_CHUNK_TRIS >= 0) || !(MIN_PIECE_TRIS >= 0)) {
  console.error("usage: node scripts/tracks/split-track-chunks.mjs <in.glb> <out.glb> [--cell 500] [--min-chunk-tris 5000] [--min-piece-tris 1000]");
  process.exit(2);
}
var MIN_SPAN_M = CELL_M * 1.25;
var CHUNK_NAME = /^(.*)_chunk(\d+)$/;
await Promise.all([MeshoptDecoder.ready, MeshoptEncoder.ready]);
var io = new NodeIO().registerExtensions(ALL_EXTENSIONS).registerDependencies({ "meshopt.decoder": MeshoptDecoder, "meshopt.encoder": MeshoptEncoder });
function isCompressed(file) {
  const buf = readFileSync(file);
  const json = JSON.parse(buf.subarray(20, 20 + buf.readUInt32LE(12)).toString("utf8"));
  return (json.extensionsUsed ?? []).includes("EXT_meshopt_compression");
}
var isPhysicsNode = (node) => {
  const extras = node.getExtras() ?? {};
  return /^Track_(Collider|Surface)_/.test(node.getName()) || Boolean(extras.collider || extras.hidden || extras.keepShape);
};
var trackModel = (doc2) => doc2.getRoot().listNodes().find((n) => n.getName() === "Track_Model") ?? null;
var transformPoint = (m, x, y, z) => [
  m[0] * x + m[4] * y + m[8] * z + m[12],
  m[1] * x + m[5] * y + m[9] * z + m[13],
  m[2] * x + m[6] * y + m[10] * z + m[14]
];
function cellGroups(prim, world) {
  const pos = prim.getAttribute("POSITION");
  const idx = prim.getIndices().getArray();
  const nv = pos.getCount();
  if (idx.length / 3 < MIN_CHUNK_TRIS) return null;
  const wx = new Float64Array(nv);
  const wz = new Float64Array(nv);
  const el = [0, 0, 0];
  for (let i = 0; i < nv; i++) {
    pos.getElement(i, el);
    const w = transformPoint(world, el[0], el[1], el[2]);
    wx[i] = w[0];
    wz[i] = w[2];
  }
  let minX = Infinity, maxX = -Infinity, minZ = Infinity, maxZ = -Infinity;
  for (let k = 0; k < idx.length; k++) {
    const i = idx[k];
    if (wx[i] < minX) minX = wx[i];
    if (wx[i] > maxX) maxX = wx[i];
    if (wz[i] < minZ) minZ = wz[i];
    if (wz[i] > maxZ) maxZ = wz[i];
  }
  if (Math.max(maxX - minX, maxZ - minZ) < MIN_SPAN_M) return null;
  const parent = new Int32Array(nv);
  for (let i = 0; i < nv; i++) parent[i] = i;
  const find = (x) => {
    while (parent[x] !== x) {
      parent[x] = parent[parent[x]];
      x = parent[x];
    }
    return x;
  };
  const union = (a, b) => {
    const ra = find(a), rb = find(b);
    if (ra !== rb) parent[ra] = rb;
  };
  for (let t = 0; t < idx.length; t += 3) {
    union(idx[t], idx[t + 1]);
    union(idx[t + 1], idx[t + 2]);
  }
  const box = /* @__PURE__ */ new Map();
  for (let k = 0; k < idx.length; k++) {
    const i = idx[k];
    const r = find(i);
    let b = box.get(r);
    if (!b) box.set(r, b = [Infinity, -Infinity, Infinity, -Infinity]);
    if (wx[i] < b[0]) b[0] = wx[i];
    if (wx[i] > b[1]) b[1] = wx[i];
    if (wz[i] < b[2]) b[2] = wz[i];
    if (wz[i] > b[3]) b[3] = wz[i];
  }
  const groups = /* @__PURE__ */ new Map();
  for (let t = 0; t < idx.length; t += 3) {
    const b = box.get(find(idx[t]));
    const key = `${Math.floor((b[0] + b[1]) / 2 / CELL_M)},${Math.floor((b[2] + b[3]) / 2 / CELL_M)}`;
    let g = groups.get(key);
    if (!g) groups.set(key, g = []);
    g.push(t);
  }
  const cell = (key) => key.split(",").map(Number);
  const keys = [...groups.keys()].sort();
  const big = keys.filter((k) => groups.get(k).length >= MIN_PIECE_TRIS);
  if (big.length < 2) return null;
  for (const k of keys) {
    if (groups.get(k).length >= MIN_PIECE_TRIS) continue;
    const [x, z] = cell(k);
    let near = big[0];
    let best = Infinity;
    for (const b of big) {
      const [bx, bz] = cell(b);
      const d = (bx - x) ** 2 + (bz - z) ** 2;
      if (d < best) {
        best = d;
        near = b;
      }
    }
    const into = groups.get(near);
    for (const t of groups.get(k)) into.push(t);
    groups.delete(k);
  }
  return [...groups.entries()].sort((a, b) => b[1].length - a[1].length || (a[0] < b[0] ? -1 : 1)).map(([, tris]) => tris);
}
function subPrimitive(doc2, prim, tris) {
  const idx = prim.getIndices().getArray();
  const used = /* @__PURE__ */ new Set();
  for (const t of tris) {
    used.add(idx[t]);
    used.add(idx[t + 1]);
    used.add(idx[t + 2]);
  }
  const order = [...used].sort((a, b) => a - b);
  const remap = new Map(order.map((v, i) => [v, i]));
  const buffer = doc2.getRoot().listBuffers()[0];
  const out = doc2.createPrimitive().setMode(prim.getMode()).setMaterial(prim.getMaterial()).setExtras({ ...prim.getExtras() });
  for (const semantic of prim.listSemantics()) {
    const src = prim.getAttribute(semantic);
    const size = src.getElementSize();
    const arr = src.getArray();
    const dst = new arr.constructor(order.length * size);
    order.forEach((v, i) => dst.set(arr.subarray(v * size, v * size + size), i * size));
    out.setAttribute(
      semantic,
      doc2.createAccessor().setType(src.getType()).setArray(dst).setNormalized(src.getNormalized()).setBuffer(buffer)
    );
  }
  const IndexArray = order.length <= 65535 ? Uint16Array : Uint32Array;
  const newIdx = new IndexArray(tris.length * 3);
  tris.forEach((t, k) => {
    newIdx[k * 3] = remap.get(idx[t]);
    newIdx[k * 3 + 1] = remap.get(idx[t + 1]);
    newIdx[k * 3 + 2] = remap.get(idx[t + 2]);
  });
  out.setIndices(doc2.createAccessor().setType("SCALAR").setArray(newIdx).setBuffer(buffer));
  return out;
}
function hash2(str) {
  let a = 2166136261;
  let b = 16777619 ^ 1540483477;
  for (let i = 0; i < str.length; i++) {
    const c = str.charCodeAt(i);
    a = Math.imul(a ^ c, 16777619);
    b = Math.imul(b ^ c, 1540483477) ^ b >>> 15;
  }
  return [a >>> 0, b >>> 0];
}
function fingerprint(doc2) {
  const visual = /* @__PURE__ */ new Map();
  const physics = [];
  const model2 = trackModel(doc2);
  const el = [];
  for (const node of doc2.getRoot().listNodes()) {
    const mesh = node.getMesh();
    if (!mesh) continue;
    let inModel = false;
    let phys = false;
    for (let n = node; n; n = n.getParentNode()) {
      if (n === model2) inModel = true;
      if (isPhysicsNode(n)) phys = true;
    }
    const world = node.getWorldMatrix();
    if (phys || !inModel) {
      const verts = [];
      for (const prim of mesh.listPrimitives()) {
        const pos = prim.getAttribute("POSITION");
        for (let i = 0; i < pos.getCount(); i++) verts.push(transformPoint(world, ...pos.getElement(i, el)).join(","));
      }
      physics.push(`${node.getName()}:${verts.sort().join(";")}`);
      continue;
    }
    for (const prim of mesh.listPrimitives()) {
      const key = prim.getMaterial()?.getName() ?? "";
      let acc = visual.get(key);
      if (!acc) visual.set(key, acc = { n: 0, a: 0, b: 0 });
      const pos = prim.getAttribute("POSITION");
      const others = prim.listSemantics().filter((s) => s !== "POSITION").sort().map((s) => prim.getAttribute(s));
      const corner = (i) => transformPoint(world, ...pos.getElement(i, el)).join(",") + "|" + others.map((o) => o.getElement(i, el).join(",")).join("|");
      const ix = prim.getIndices()?.getArray();
      const n = ix ? ix.length : pos.getCount();
      for (let t = 0; t < n; t += 3) {
        const c = [corner(ix ? ix[t] : t), corner(ix ? ix[t + 1] : t + 1), corner(ix ? ix[t + 2] : t + 2)];
        const r = c[0] <= c[1] && c[0] <= c[2] ? 0 : c[1] <= c[2] ? 1 : 2;
        const [ha, hb] = hash2(`${c[r]}/${c[(r + 1) % 3]}/${c[(r + 2) % 3]}`);
        acc.n++;
        acc.a = acc.a + ha >>> 0;
        acc.b = acc.b + hb >>> 0;
      }
    }
  }
  return { visual, physics: physics.sort() };
}
function sameFingerprint(a, b) {
  if (a.physics.length !== b.physics.length) return "physics node count differs";
  for (let i = 0; i < a.physics.length; i++) if (a.physics[i] !== b.physics[i]) return "a physics mesh's vertices changed";
  if (a.visual.size !== b.visual.size) return "material count differs";
  for (const [mat, x] of a.visual) {
    const y = b.visual.get(mat);
    if (!y || x.n !== y.n) return `material ${mat}: ${x.n} triangles in, ${y?.n ?? 0} out`;
    if (x.a !== y.a || x.b !== y.b) return `material ${mat}: a triangle changed`;
  }
  return null;
}
var compressed = isCompressed(inPath);
var doc = await io.read(inPath);
var before = fingerprint(doc);
var model = trackModel(doc);
if (!model) {
  console.error(`${path.basename(inPath)}: no Track_Model node`);
  process.exit(1);
}
var nextChunk = /* @__PURE__ */ new Map();
for (const child of model.listChildren()) {
  const m = CHUNK_NAME.exec(child.getName());
  if (m) nextChunk.set(m[1], Math.max(nextChunk.get(m[1]) ?? 0, Number(m[2]) + 1));
}
var split = 0;
var pieces = 0;
for (const node of [...model.listChildren()]) {
  const m = CHUNK_NAME.exec(node.getName());
  const mesh = node.getMesh();
  if (!m || !mesh || isPhysicsNode(node) || node.listChildren().length > 0) continue;
  const prims = mesh.listPrimitives();
  if (prims.length !== 1 || !prims[0].getIndices() || prims[0].getMode() !== 4) continue;
  const prim = prims[0];
  const groups = cellGroups(prim, node.getWorldMatrix());
  if (!groups) continue;
  split++;
  pieces += groups.length;
  groups.forEach((tris, k) => {
    const sub = subPrimitive(doc, prim, tris);
    if (k === 0) {
      mesh.removePrimitive(prim);
      mesh.addPrimitive(sub);
      return;
    }
    const name = `${m[1]}_chunk${nextChunk.get(m[1])}`;
    nextChunk.set(m[1], nextChunk.get(m[1]) + 1);
    const piece = doc.createMesh(name).addPrimitive(sub).setExtras({ ...mesh.getExtras() });
    model.addChild(
      doc.createNode(name).setMesh(piece).setMatrix(node.getMatrix()).setExtras({ ...node.getExtras() })
    );
  });
  prim.dispose();
}
for (const acc of doc.getRoot().listAccessors()) if (acc.listParents().length <= 1) acc.dispose();
if (compressed) {
  doc.createExtension(EXTMeshoptCompression).setRequired(true).setEncoderOptions({ method: EXTMeshoptCompression.EncoderMethod.QUANTIZE });
} else {
  for (const ext of doc.getRoot().listExtensionsUsed()) if (ext.extensionName === "EXT_meshopt_compression") ext.dispose();
}
var glb = await io.writeBinary(doc);
var problem = sameFingerprint(before, fingerprint(await io.readBinary(glb)));
if (problem) {
  console.error(`${path.basename(inPath)}: the split changed the model (${problem}); nothing written`);
  process.exit(1);
}
writeFileSync(outPath, glb);
console.log(
  `${path.basename(inPath)}: ${split} chunks wider than ${MIN_SPAN_M} m (of ${MIN_CHUNK_TRIS}+ triangles) split into ${pieces} pieces of ${CELL_M} m cells (${MIN_PIECE_TRIS}+ triangles) (${model.listChildren().length} meshes); ${(statSync(inPath).size / 1e6).toFixed(1)} MB -> ${(glb.length / 1e6).toFixed(1)} MB, every triangle and physics vertex checked`
);
