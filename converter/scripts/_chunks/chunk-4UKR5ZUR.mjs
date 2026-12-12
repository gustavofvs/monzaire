import { createRequire as __lcCreateRequire } from "node:module";
import { existsSync as __lcExists } from "node:fs";
import { fileURLToPath as __lcFileURLToPath, pathToFileURL as __lcPathToFileURL } from "node:url";
import { dirname as __lcDirname, join as __lcJoin } from "node:path";
const require = __lcCreateRequire(import.meta.url);
const __lcRoot = (() => { let d = __lcDirname(__lcFileURLToPath(import.meta.url)); while (!__lcExists(__lcJoin(d, "converter.json")) && __lcDirname(d) !== d) d = __lcDirname(d); return d; })();
const __lcUrlOf = (rel) => __lcPathToFileURL(__lcJoin(__lcRoot, rel)).href;
import {
  BufferAttribute,
  BufferGeometry,
  Group,
  Matrix4,
  Mesh,
  Object3D
} from "./chunk-5HIUSGH6.mjs";

// scripts/lib/glb-geometry.ts
import { execFileSync } from "node:child_process";
import { existsSync, readFileSync, renameSync, statSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, join } from "node:path";

// src/lib/venue-models.ts
var VENUE_MODELS = [
  { venue: "vir", build: "1de325a9", ktx2Build: "51a1b875", layouts: ["vir", "vir_grand_east", "vir_grand_west", "vir_north", "vir_patriot", "vir_patriot_reverse", "vir_south"] },
  { venue: "spielberg", build: "1502e47b", ktx2Build: "7fcf6371", layouts: ["spielberg", "spielberg_inner", "spielberg_south"] },
  { venue: "sachsenring", build: "3a03dbca", ktx2Build: "ca5b2625", layouts: ["sachsenring", "sachsenring_short"] },
  { venue: "okayama", build: "7c5a1d41", ktx2Build: "52e7ecf3", layouts: ["okayama", "okayama_drift", "okayama_piper"] },
  { venue: "riverside", build: "cdc4c50d", ktx2Build: "9214d4ba", layouts: ["riverside", "riverside_short", "riverside_nascar"] },
  { venue: "watkins_glen", build: "8bfec9ed", ktx2Build: "9e90c846", layouts: ["watkins_glen", "watkins_glen_short"] },
  { venue: "road_america", build: "d483bf19", ktx2Build: "1921e825", layouts: ["road_america", "road_america_moto"] }
];
var pair = (venue, layout, build) => ({
  build,
  layoutUrl: `/tracks/${layout}/${layout}.layout.${build}.glb`,
  sharedUrl: `/tracks/${venue}/${venue}.shared.${build}.glb`
});
function venueModelFiles(trackId) {
  if (!trackId) return void 0;
  const v = VENUE_MODELS.find((m) => m.layouts.includes(trackId));
  if (!v) return void 0;
  return { venue: v.venue, ...pair(v.venue, trackId, v.build), ...v.ktx2Build ? { ktx2: pair(v.venue, trackId, v.ktx2Build) } : {} };
}

// scripts/lib/glb-geometry.ts
var __dirname = __lcJoin(__lcRoot, "scripts/lib");
var VENUE_EXTENSION = "LC_venue_shared";
var sharedMaterialOf = /* @__PURE__ */ new WeakMap();
var parseJson = (buf) => JSON.parse(buf.subarray(20, 20 + buf.readUInt32LE(12)).toString("utf8"));
function readGlb(path) {
  const buf = readFileSync(path);
  if (!parseJson(buf).extensionsUsed?.includes("EXT_meshopt_compression")) return buf;
  const { mtimeMs, size } = statSync(path);
  const decoded = join(tmpdir(), `glb-geometry-${basename(path, ".glb")}-${Math.round(mtimeMs)}-${size}.glb`);
  if (!existsSync(decoded)) {
    const partial = `${decoded}.${process.pid}.partial`;
    execFileSync(process.execPath, [join(__dirname, "decode-meshopt-glb.mjs"), path, partial], { stdio: "inherit" });
    renameSync(partial, decoded);
  }
  return readFileSync(decoded);
}
var COMPONENTS = {
  5120: { size: 1, read: (b, o) => b.readInt8(o), norm: 127 },
  5121: { size: 1, read: (b, o) => b.readUInt8(o), norm: 255 },
  5122: { size: 2, read: (b, o) => b.readInt16LE(o), norm: 32767 },
  5123: { size: 2, read: (b, o) => b.readUInt16LE(o), norm: 65535 },
  5125: { size: 4, read: (b, o) => b.readUInt32LE(o), norm: 1 },
  5126: { size: 4, read: (b, o) => b.readFloatLE(o), norm: 1 }
};
function loadGlbGeometry(path, sharedPath) {
  const layout = buildGlbGeometry(path);
  if (sharedPath) {
    const order = layout.json.extras?.lcVenueLayout?.order;
    if (!order) throw new Error(`${path}: not a venue layout file`);
    const shared = buildGlbGeometry(sharedPath);
    const tm = layout.root.children.find((o) => o.name === "Track_Model");
    const sharedTm = shared.root.children.find((o) => o.name === "Track_Model");
    if (!tm || !sharedTm) throw new Error(`${path}: Track_Model missing`);
    const own = [...tm.children];
    const common = [...sharedTm.children];
    for (const k of order) {
      const child = k >= 0 ? common[k] : own[~k];
      if (!child) throw new Error(`${path}: its order does not fit ${sharedPath}`);
      tm.add(child);
    }
    if (tm.children.length !== own.length + common.length) throw new Error(`${path}: its order leaves children out`);
    layout.root.traverse((o) => {
      const ref = sharedMaterialOf.get(o);
      if (ref !== void 0) o.userData.alphaMode = shared.json.materials?.[ref]?.alphaMode ?? "OPAQUE";
    });
    layout.root.updateMatrixWorld(true);
  }
  return layout.root;
}
function trackModelFiles(track) {
  const split = venueModelFiles(track.id);
  if (split && existsSync(`public${split.layoutUrl}`) && existsSync(`public${split.sharedUrl}`)) {
    return { path: `public${split.layoutUrl}`, shared: `public${split.sharedUrl}` };
  }
  if (!track.meshUrl) throw new Error(`circuit ${track.id ?? "?"} has no mesh url`);
  return { path: `public${track.meshUrl}` };
}
function loadTrackGeometry(track) {
  const files = trackModelFiles(track);
  return loadGlbGeometry(files.path, files.shared);
}
function readTrackGltfJson(path, sharedPath) {
  const json = parseJson(readFileSync(path));
  if (!sharedPath) return json;
  const shared = parseJson(readFileSync(sharedPath));
  const order = json.extras?.lcVenueLayout?.order;
  if (!order) throw new Error(`${path}: not a venue layout file`);
  const nodeBase = json.nodes.length;
  const meshBase = json.meshes.length;
  const ownMaterials = json.materials ?? [];
  const sharedMaterials = shared.materials ?? [];
  const materials = [
    ...ownMaterials.map((m) => {
      const ref = m.extensions?.[VENUE_EXTENSION]?.material;
      return ref === void 0 ? m : sharedMaterials[ref];
    }),
    ...sharedMaterials
  ];
  const meshes = [
    ...json.meshes,
    ...shared.meshes.map((m) => ({ ...m, primitives: m.primitives.map((p) => ({ ...p, ...p.material !== void 0 ? { material: p.material + ownMaterials.length } : {} })) }))
  ];
  const nodes = [
    ...json.nodes.map((n) => ({ ...n })),
    ...shared.nodes.map((n) => ({ ...n, ...n.mesh !== void 0 ? { mesh: n.mesh + meshBase } : {}, ...n.children ? { children: n.children.map((c) => c + nodeBase) } : {} }))
  ];
  const tm = json.nodes.findIndex((n) => n.name === "Track_Model");
  const sharedTm = shared.scenes[0].nodes[0];
  const sharedKids = (shared.nodes[sharedTm].children ?? []).map((c) => c + nodeBase);
  const ownKids = json.nodes[tm].children ?? [];
  nodes[tm].children = order.map((k) => k >= 0 ? sharedKids[k] : ownKids[~k]);
  return { scenes: json.scenes, nodes, meshes, materials };
}
function buildGlbGeometry(path) {
  const buf = readGlb(path);
  const jsonLen = buf.readUInt32LE(12);
  const gltf = parseJson(buf);
  const binStart = 20 + jsonLen + 8;
  const bin = buf.subarray(binStart);
  const readAccessor = (idx, asFloat) => {
    const acc = gltf.accessors[idx];
    const view = gltf.bufferViews[acc.bufferView];
    const comps = acc.type === "VEC3" ? 3 : acc.type === "VEC2" ? 2 : 1;
    const comp = COMPONENTS[acc.componentType];
    const stride = view.byteStride ?? comps * comp.size;
    const base = (view.byteOffset ?? 0) + (acc.byteOffset ?? 0);
    const out = asFloat ? new Float32Array(acc.count * comps) : new Uint32Array(acc.count * comps);
    const norm = acc.normalized ? comp.norm : 1;
    for (let i = 0; i < acc.count; i++) {
      for (let c = 0; c < comps; c++) {
        const v = comp.read(bin, base + i * stride + c * comp.size);
        out[i * comps + c] = norm === 1 ? v : Math.max(v / norm, -1);
      }
    }
    return out;
  };
  const build = (ni) => {
    const n = gltf.nodes[ni];
    let obj;
    if (n.mesh !== void 0) {
      const prims = gltf.meshes[n.mesh].primitives.map((p) => {
        const g = new BufferGeometry();
        g.setAttribute("position", new BufferAttribute(readAccessor(p.attributes.POSITION, true), 3));
        if (p.attributes.TEXCOORD_0 !== void 0) g.setAttribute("uv", new BufferAttribute(readAccessor(p.attributes.TEXCOORD_0, true), 2));
        if (p.indices !== void 0) g.setIndex(new BufferAttribute(readAccessor(p.indices, false), 1));
        const mesh = new Mesh(g);
        if (p.material !== void 0) {
          const mat = gltf.materials?.[p.material];
          mesh.userData.materialName = mat?.name ?? "";
          mesh.userData.alphaMode = mat?.alphaMode ?? "OPAQUE";
          const shared = mat?.extensions?.[VENUE_EXTENSION]?.material;
          if (shared !== void 0) sharedMaterialOf.set(mesh, shared);
        }
        return mesh;
      });
      if (prims.length === 1) obj = prims[0];
      else {
        obj = new Group();
        for (const m of prims) obj.add(m);
      }
    } else obj = new Object3D();
    obj.name = n.name ?? "";
    obj.userData = { ...obj.userData, ...n.extras ?? {} };
    if (n.translation) obj.position.fromArray(n.translation);
    if (n.rotation) obj.quaternion.fromArray(n.rotation);
    if (n.scale) obj.scale.fromArray(n.scale);
    if (n.matrix) new Matrix4().fromArray(n.matrix).decompose(obj.position, obj.quaternion, obj.scale);
    for (const c of n.children ?? []) obj.add(build(c));
    return obj;
  };
  const root = new Group();
  for (const ni of gltf.scenes[0].nodes) root.add(build(ni));
  root.updateMatrixWorld(true);
  return { root, json: gltf };
}

export {
  loadGlbGeometry,
  trackModelFiles,
  loadTrackGeometry,
  readTrackGltfJson
};
