#!/usr/bin/env node
// Pure-Node glTF 2.0 (.glb) sculpted 3D car generator for Monzaire's built-in cars:
//   node tools/gen_car_glbs.mjs
//
// Generates smooth, lofted, curved PBR 3D car models following Monzaire's exact CAR rig (`game/src/car_model.rs`):
//   CAR (extras: wheelCentres, tyreRadius, tyreHalfWidth)
//     ├── BODY
//     ├── STEER_BASE
//     └── WHEEL_{LF,RF,LR,RR}
//           ├── WHEEL_{xx}_RIM   (concave 10-spoke Y forged rim + barrel + brake disc)
//           └── WHEEL_{xx}_TYRE  (rounded toroidal tyre, auto-swapped on track by tyre_visual)
//
// Frame: metres, +X left, +Y up, +Z forward, lowest tyre contact at y = 0.
// Zero external dependencies. 100% original redistributable geometry.

import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');

// -----------------------------------------------------------------------------------------------------------------
// Minimal geometry builder with smooth/weighted vertex normals
// -----------------------------------------------------------------------------------------------------------------

class MeshPart {
  constructor(name, material) {
    this.name = name;
    this.material = material;
    this.pos = [];
    this.nrm = [];
    this.uv = [];
    this.idx = [];
  }

  addVert(x, y, z, nx = 0, ny = 1, nz = 0, u = 0, v = 0) {
    const i = this.pos.length / 3;
    this.pos.push(x, y, z);
    this.nrm.push(nx, ny, nz);
    this.uv.push(u, v);
    return i;
  }

  addTri(a, b, c) {
    this.idx.push(a, b, c);
  }

  addQuad(a, b, c, d) {
    this.idx.push(a, b, c, a, c, d);
  }

  /** Recompute smooth area-weighted vertex normals across indexed triangles. */
  computeSmoothNormals() {
    const n = this.pos.length;
    const acc = new Float32Array(n);
    const p = this.pos;
    for (let t = 0; t < this.idx.length; t += 3) {
      const ia = this.idx[t] * 3, ib = this.idx[t + 1] * 3, ic = this.idx[t + 2] * 3;
      const ux = p[ib] - p[ia], uy = p[ib + 1] - p[ia + 1], uz = p[ib + 2] - p[ia + 2];
      const vx = p[ic] - p[ia], vy = p[ic + 1] - p[ia + 1], vz = p[ic + 2] - p[ia + 2];
      const nx = uy * vz - uz * vy;
      const ny = uz * vx - ux * vz;
      const nz = ux * vy - uy * vx;
      acc[ia] += nx; acc[ia + 1] += ny; acc[ia + 2] += nz;
      acc[ib] += nx; acc[ib + 1] += ny; acc[ib + 2] += nz;
      acc[ic] += nx; acc[ic + 1] += ny; acc[ic + 2] += nz;
    }
    this.nrm = new Array(n);
    for (let i = 0; i < n; i += 3) {
      const len = Math.hypot(acc[i], acc[i + 1], acc[i + 2]) || 1;
      this.nrm[i] = acc[i] / len;
      this.nrm[i + 1] = acc[i + 1] / len;
      this.nrm[i + 2] = acc[i + 2] / len;
    }
  }
}

/** Add a closed lofted shell across longitudinal rings (`rings[s]` = array of `[x, y, z]`), with optional caps. */
function addLoft(part, rings, { capFront = true, capBack = true, closedRing = true, smooth = true, invert = false } = {}) {
  const S = rings.length;
  const R = rings[0].length;
  const base = part.pos.length / 3;
  for (let s = 0; s < S; s++) {
    const v = s / Math.max(1, S - 1);
    for (let r = 0; r < R; r++) {
      const [x, y, z] = rings[s][r];
      part.addVert(x, y, z, 0, 1, 0, r / Math.max(1, R - 1), v);
    }
  }
  const rMax = closedRing ? R : R - 1;
  for (let s = 0; s < S - 1; s++) {
    for (let r = 0; r < rMax; r++) {
      const rn = (r + 1) % R;
      const a = base + s * R + r;
      const b = base + s * R + rn;
      const c = base + (s + 1) * R + rn;
      const d = base + (s + 1) * R + r;
      if (invert) part.addQuad(a, d, c, b);
      else part.addQuad(a, b, c, d);
    }
  }
  if (capBack && closedRing) {
    const ring = rings[0];
    let cx = 0, cy = 0, cz = 0;
    for (const [x, y, z] of ring) { cx += x; cy += y; cz += z; }
    cx /= R; cy /= R; cz /= R;
    const ci = part.addVert(cx, cy, cz, 0, 0, -1, 0.5, 0.5);
    for (let r = 0; r < R; r++) {
      const rn = (r + 1) % R;
      const a = base + r, b = base + rn;
      if (invert) part.addTri(ci, a, b);
      else part.addTri(ci, b, a);
    }
  }
  if (capFront && closedRing) {
    const ring = rings[S - 1];
    let cx = 0, cy = 0, cz = 0;
    for (const [x, y, z] of ring) { cx += x; cy += y; cz += z; }
    cx /= R; cy /= R; cz /= R;
    const ci = part.addVert(cx, cy, cz, 0, 0, 1, 0.5, 0.5);
    const last = base + (S - 1) * R;
    for (let r = 0; r < R; r++) {
      const rn = (r + 1) % R;
      const a = last + r, b = last + rn;
      if (invert) part.addTri(ci, b, a);
      else part.addTri(ci, a, b);
    }
  }
  if (smooth) part.computeSmoothNormals();
}

/** Add a cylinder/tube aligned along any axis (`p0 -> p1`). */
function addTube(part, p0, p1, r0, r1 = r0, segs = 20, cap0 = true, cap1 = true) {
  const dx = p1[0] - p0[0], dy = p1[1] - p0[1], dz = p1[2] - p0[2];
  const len = Math.hypot(dx, dy, dz) || 1;
  const tx = dx / len, ty = dy / len, tz = dz / len;
  // Build orthonormal frame
  let ux = 0, uy = 1, uz = 0;
  if (Math.abs(ty) > 0.9) { ux = 1; uy = 0; uz = 0; }
  let bx = ty * uz - tz * uy, by = tz * ux - tx * uz, bz = tx * uy - ty * ux;
  const bl = Math.hypot(bx, by, bz) || 1;
  bx /= bl; by /= bl; bz /= bl;
  const nx = by * tz - bz * ty, ny = bz * tx - bx * tz, nz = bx * ty - by * tx;
  const rings = [[], []];
  for (let i = 0; i < segs; i++) {
    const a = (i / segs) * Math.PI * 2;
    const ca = Math.cos(a), sa = Math.sin(a);
    rings[0].push([p0[0] + (bx * ca + nx * sa) * r0, p0[1] + (by * ca + ny * sa) * r0, p0[2] + (bz * ca + nz * sa) * r0]);
    rings[1].push([p1[0] + (bx * ca + nx * sa) * r1, p1[1] + (by * ca + ny * sa) * r1, p1[2] + (bz * ca + nz * sa) * r1]);
  }
  addLoft(part, rings, { capBack: cap0, capFront: cap1, smooth: false });
  part.computeSmoothNormals();
}

/** Add a rounded chamfered box (avoids sharp Minecraft edges!) centered at (cx, cy, cz). */
function addRoundedBox(part, cx, cy, cz, sx, sy, sz, bevel = 0.04, rotX = 0, rotY = 0) {
  const b = Math.min(bevel, sx * 0.35, sy * 0.35, sz * 0.35);
  const hx = sx * 0.5, hy = sy * 0.5, hz = sz * 0.5;
  const makeRect = (w, h, zLocal) => {
    const pts = [];
    const corners = [[w - b, h - b, 0], [-(w - b), h - b, Math.PI * 0.5], [-(w - b), -(h - b), Math.PI], [w - b, -(h - b), Math.PI * 1.5]];
    for (const [ox, oy, a0] of corners) {
      for (let k = 0; k <= 3; k++) {
        const a = a0 + (k / 3) * (Math.PI * 0.5);
        pts.push([ox + Math.cos(a) * b, oy + Math.sin(a) * b, zLocal]);
      }
    }
    return pts;
  };
  const crx = Math.cos(rotX), srx = Math.sin(rotX);
  const cry = Math.cos(rotY), sry = Math.sin(rotY);
  const xf = ([x, y, z]) => {
    const y1 = y * crx - z * srx, z1 = y * srx + z * crx;
    const x2 = x * cry + z1 * sry, z2 = -x * sry + z1 * cry;
    return [x2 + cx, y1 + cy, z2 + cz];
  };
  const rings = [
    makeRect(hx - b * 0.35, hy - b * 0.35, -hz).map(xf),
    makeRect(hx, hy, -hz + b).map(xf),
    makeRect(hx, hy, hz - b).map(xf),
    makeRect(hx - b * 0.35, hy - b * 0.35, hz).map(xf),
  ];
  addLoft(part, rings, { capBack: true, capFront: true, smooth: true });
}

/** Smooth airfoil wing loft across span [-halfW, +halfW] along X. */
function addAirfoilWing(part, halfW, yCenter, zCenter, chord, thickness, angleRad = 0.16, sweep = 0, spanSegs = 12, profSegs = 14) {
  const ca = Math.cos(angleRad), sa = Math.sin(angleRad);
  const rings = [];
  for (let s = 0; s <= spanSegs; s++) {
    const u = s / spanSegs;
    const x = -halfW + u * (halfW * 2);
    const zOff = sweep * (1 - Math.abs(u * 2 - 1));
    const ring = [];
    for (let k = 0; k < profSegs; k++) {
      const th = (k / profSegs) * Math.PI * 2;
      const px = 0.5 * (1 - Math.cos(th)); // 0 LE -> 1 TE
      const yt = 5 * thickness * (0.2969 * Math.sqrt(Math.max(0, px)) - 0.126 * px - 0.3516 * px * px + 0.2843 * px ** 3 - 0.1015 * px ** 4);
      const camber = 0.045 * Math.sin(px * Math.PI);
      const py = (th <= Math.PI ? yt : -yt) + camber;
      const lz = (0.5 - px) * chord;
      const ly = py * chord;
      const rz = lz * ca - ly * sa;
      const ry = lz * sa + ly * ca;
      ring.push([x, yCenter + ry, zCenter + zOff + rz]);
    }
    rings.push(ring);
  }
  addLoft(part, rings, { capBack: true, capFront: true, smooth: true });
}

/** Build a smooth superellipse-ish cross section ring around the car centerline (CCW from +Y top). */
function carRing(z, hw, yBot, yTop, { crown = 0.04, sideBulge = 0.06, tumble = 0.08, archCut = 0, n = 28 } = {}) {
  const pts = [];
  const yMid = (yBot + yTop) * 0.5;
  const hh = Math.max(0.02, (yTop - yBot) * 0.5);
  for (let i = 0; i < n; i++) {
    const a = (i / n) * Math.PI * 2; // 0 = top (+Y), PI/2 = left (+X)
    const sx = Math.sin(a);
    const cy = Math.cos(a);
    // Superellipse shaping for crisp automotive shoulders + smooth curved sides
    const px = Math.sign(sx) * Math.pow(Math.abs(sx), 0.72);
    const py = Math.sign(cy) * Math.pow(Math.abs(cy), 0.76);
    const topBlend = Math.max(0, cy);
    const wScale = 1.0 - tumble * Math.pow(topBlend, 1.8) + sideBulge * Math.exp(-((cy - 0.1) ** 2) * 5.0);
    let x = px * hw * wScale;
    let y = yMid + py * hh;
    if (cy > 0) y += crown * (1 - px * px);
    // Lift lower rocker slightly over wheel arches
    if (archCut > 0 && cy < 0.25 && Math.abs(px) > 0.55) {
      const k = Math.min(1, (Math.abs(px) - 0.55) / 0.45);
      y = Math.max(y, yBot + archCut * k * Math.max(0, 1 - Math.max(0, cy) * 4));
    }
    pts.push([x, y, z]);
  }
  return pts;
}

/** Smooth toroidal tyre centered at origin (axle along X). */
function buildTyreMesh(radius, halfW, rimR, mat) {
  const part = new MeshPart('tyre', mat);
  const segU = 36;
  const segV = 18;
  const ring = [];
  // Profile around tyre cross section in (x, r)
  const prof = [];
  for (let j = 0; j < segV; j++) {
    const th = (j / segV) * Math.PI * 2;
    const u = Math.cos(th); // -1..1 across tread width
    const v = Math.sin(th); // -1..1 radially
    const flatTread = v > 0 ? Math.sign(u) * Math.pow(Math.abs(u), 0.55) : u * 0.92;
    const x = flatTread * halfW;
    const rm = (radius + rimR) * 0.5;
    const rh = (radius - rimR) * 0.5;
    const bulge = v > 0 ? Math.pow(Math.abs(v), 0.72) : -Math.pow(Math.abs(v), 0.85);
    const r = rm + bulge * rh;
    prof.push([x, r]);
  }
  for (let i = 0; i < segU; i++) {
    const a = (i / segU) * Math.PI * 2;
    const ca = Math.cos(a), sa = Math.sin(a);
    const row = prof.map(([x, r]) => [x, ca * r, sa * r]);
    ring.push(row);
  }
  // Connect ring seamlessly
  const base = 0;
  for (let i = 0; i < segU; i++) {
    for (let j = 0; j < segV; j++) {
      part.addVert(ring[i][j][0], ring[i][j][1], ring[i][j][2], 0, 1, 0, i / segU, j / segV);
    }
  }
  for (let i = 0; i < segU; i++) {
    const inx = (i + 1) % segU;
    for (let j = 0; j < segV; j++) {
      const jnx = (j + 1) % segV;
      part.addQuad(base + i * segV + j, base + inx * segV + j, base + inx * segV + jnx, base + i * segV + jnx);
    }
  }
  part.computeSmoothNormals();
  return part;
}

/** Concave 10-spoke Y-forged rim + outer barrel + brake rotor (left side = +X outer face). */
function buildRimMesh(radius, halfW, rimR, isLeft, rimMat, rotorMat, calMat) {
  const s = isLeft ? 1 : -1;
  const rim = new MeshPart('rim', rimMat);
  // Outer rim barrel
  const seg = 32;
  const rings = [];
  for (const [xOff, r] of [[-halfW * 0.84, rimR * 0.99], [-halfW * 0.80, rimR * 1.03], [halfW * 0.82, rimR * 1.03], [halfW * 0.86, rimR * 0.95]]) {
    const row = [];
    for (let i = 0; i < seg; i++) {
      const a = (i / seg) * Math.PI * 2;
      row.push([s * xOff, Math.cos(a) * r, Math.sin(a) * r]);
    }
    rings.push(row);
  }
  addLoft(rim, rings, { capBack: false, capFront: false, smooth: true, invert: !isLeft });
  // Central hub cap
  addTube(rim, [s * (halfW * 0.25), 0, 0], [s * (halfW * 0.64), 0, 0], rimR * 0.24, rimR * 0.19, 18);
  // 5 twin Y-spokes (10 total spokes fanning gracefully from hub to barrel)
  for (let k = 0; k < 5; k++) {
    const a0 = (k / 5) * Math.PI * 2;
    for (const spread of [-0.19, 0.19]) {
      const a1 = a0 + spread;
      const pHub = [s * (halfW * 0.50), Math.cos(a0) * rimR * 0.16, Math.sin(a0) * rimR * 0.16];
      const pOut = [s * (halfW * 0.78), Math.cos(a1) * rimR * 0.95, Math.sin(a1) * rimR * 0.95];
      addTube(rim, pHub, pOut, rimR * 0.055, rimR * 0.042, 8);
    }
  }
  // Brake disc rotor inside barrel
  const rotor = new MeshPart('rotor', rotorMat);
  addTube(rotor, [-s * halfW * 0.10, 0, 0], [s * halfW * 0.08, 0, 0], rimR * 0.76, rimR * 0.76, 28);
  // Calliper
  const cal = new MeshPart('calliper', calMat);
  addRoundedBox(cal, s * halfW * 0.10, rimR * 0.12, -rimR * 0.58, halfW * 0.42, rimR * 0.48, rimR * 0.26, 0.02);
  return [rim, rotor, cal];
}

// -----------------------------------------------------------------------------------------------------------------
// Smooth curved automotive car builders
// -----------------------------------------------------------------------------------------------------------------

const smoothstep = (a, b, x) => {
  const t = Math.max(0, Math.min(1, (x - a) / (b - a)));
  return t * t * (3 - 2 * t);
};
const bump = (center, width, x) => {
  const d = (x - center) / width;
  return Math.abs(d) >= 1 ? 0 : Math.cos(d * Math.PI * 0.5) ** 2;
};

function buildM3G80() {
  const mats = [
    { name: 'paint_m3_green', pbrMetallicRoughness: { baseColorFactor: [0.02, 0.34, 0.22, 1], metallicFactor: 0.42, roughnessFactor: 0.22 } },
    { name: 'carbon_m3', pbrMetallicRoughness: { baseColorFactor: [0.045, 0.048, 0.055, 1], metallicFactor: 0.15, roughnessFactor: 0.34 } },
    { name: 'glass_m3', pbrMetallicRoughness: { baseColorFactor: [0.04, 0.06, 0.10, 1.0], metallicFactor: 0.28, roughnessFactor: 0.05 } },
    { name: 'metal_m3', pbrMetallicRoughness: { baseColorFactor: [0.76, 0.78, 0.82, 1], metallicFactor: 0.94, roughnessFactor: 0.18 } },
    { name: 'rim_m3', pbrMetallicRoughness: { baseColorFactor: [0.16, 0.17, 0.20, 1], metallicFactor: 0.9, roughnessFactor: 0.22 } },
    { name: 'rotor_m3', pbrMetallicRoughness: { baseColorFactor: [0.46, 0.47, 0.50, 1], metallicFactor: 0.88, roughnessFactor: 0.36 } },
    { name: 'cal_gold', pbrMetallicRoughness: { baseColorFactor: [0.92, 0.66, 0.08, 1], metallicFactor: 0.5, roughnessFactor: 0.28 } },
    { name: 'tyre_m3', pbrMetallicRoughness: { baseColorFactor: [0.045, 0.045, 0.05, 1], metallicFactor: 0.0, roughnessFactor: 0.82 } },
    { name: 'drl_m3', emissiveFactor: [1.0, 0.98, 0.92], pbrMetallicRoughness: { baseColorFactor: [1, 1, 1, 1], roughnessFactor: 0.2 } },
    { name: 'tail_m3', emissiveFactor: [1.0, 0.06, 0.06], pbrMetallicRoughness: { baseColorFactor: [0.95, 0.05, 0.05, 1], roughnessFactor: 0.2 } },
    { name: 'grille_m3', pbrMetallicRoughness: { baseColorFactor: [0.02, 0.02, 0.025, 1], metallicFactor: 0.1, roughnessFactor: 0.55 } },
  ];

  // Wheel dimensions matching sim-js/src/monzaire/cars/m3-g80.ts
  const rF = 0.3386, rR = 0.3411;
  const hwF = 0.1375, hwR = 0.1425;
  const zF = 1.4285, zR = -1.4285;
  const xF = 0.8085, xR = 0.8025;

  const body = new MeshPart('body', 0);
  const stations = [];
  const N = 42;
  for (let i = 0; i <= N; i++) {
    const t = i / N;
    const z = -2.40 + t * 4.79; // 4.79 m G80 sedan length
    // Smooth tapered plan width (wider over muscular M3 haunches!)
    const endTaper = (1 - 0.18 * (1 - smoothstep(-2.40, -1.92, z))) * (1 - 0.22 * smoothstep(1.90, 2.39, z));
    const rearHaunch = 0.075 * bump(zR, 0.62, z);
    const frontFlare = 0.06 * bump(zF, 0.58, z);
    const hw = 0.905 * endTaper + rearHaunch + frontFlare;
    // Beltline & sculpted hood slope + rear trunk deck
    let yTop = 0.88 - 0.04 * smoothstep(0.6, 2.2, z) - 0.14 * smoothstep(1.85, 2.39, z);
    if (z < -1.95) yTop -= 0.06 * smoothstep(-1.95, -2.40, z);
    // Subtle M power dome on hood
    const crown = 0.045 + 0.038 * bump(1.42, 0.72, z);
    const yBot = 0.15 + 0.05 * smoothstep(2.0, 2.39, z) + 0.06 * (1 - smoothstep(-2.40, -2.05, z));
    const archCut = 0.26 * Math.max(bump(zF, 0.43, z), bump(zR, 0.43, z));
    stations.push(carRing(z, hw, yBot, yTop, { crown, sideBulge: 0.07, tumble: 0.12, archCut, n: 32 }));
  }
  addLoft(body, stations, { capBack: true, capFront: true, smooth: true });

  // Sculpted fastback-ish sedan greenhouse / glass cabin (dark smoked tint)
  const glass = new MeshPart('glass', 2);
  const gStations = [];
  for (let i = 0; i <= 24; i++) {
    const t = i / 24;
    const z = -1.62 + t * 2.52; // rear deck to cowl
    const riseFront = 1 - smoothstep(0.32, 0.90, z);
    const riseRear = smoothstep(-1.62, -0.92, z);
    const roofH = Math.min(riseFront, riseRear);
    const yBot = 0.78;
    const yTop = 0.88 + 0.49 * Math.pow(roofH, 0.76);
    const hw = 0.74 - 0.11 * Math.pow(roofH, 0.78);
    gStations.push(carRing(z, hw, yBot, yTop, { crown: 0.035, sideBulge: 0.03, tumble: 0.17, n: 28 }));
  }
  addLoft(glass, gStations, { capBack: true, capFront: true, smooth: true });

  // Carbon roof panel flush onto the greenhouse, splitter, side skirts, diffuser, lip spoiler, mirrors
  const carbon = new MeshPart('carbon', 1);
  const roofStations = [];
  for (let i = 0; i <= 14; i++) {
    const z = -0.94 + (i / 14) * 1.30;
    const dome = 0.022 * Math.sin((i / 14) * Math.PI);
    roofStations.push(carRing(z, 0.615, 1.24 + dome * 0.25, 1.385 + dome, { crown: 0.028, tumble: 0.14, n: 22 }));
  }
  addLoft(carbon, roofStations, { capBack: true, capFront: true, smooth: true });
  addRoundedBox(carbon, 0, 0.16, 2.29, 1.76, 0.05, 0.30, 0.02);
  addRoundedBox(carbon, 0, 0.24, -2.29, 1.54, 0.19, 0.24, 0.03);
  addRoundedBox(carbon, 0, 0.92, -2.29, 1.42, 0.06, 0.16, 0.025, -0.22);
  for (const s of [-1, 1]) {
    addRoundedBox(carbon, s * 0.90, 0.18, 0.0, 0.09, 0.06, 1.98, 0.02);
    // M winged mirrors
    addRoundedBox(carbon, s * 0.93, 0.94, 0.56, 0.22, 0.10, 0.15, 0.035);
    addTube(carbon, [s * 0.77, 0.90, 0.58], [s * 0.87, 0.93, 0.57], 0.028, 0.022, 10);
  }

  // Iconic G80 vertical double-kidney grille + side intakes
  const grille = new MeshPart('grille', 10);
  for (const s of [-1, 1]) {
    addRoundedBox(grille, s * 0.175, 0.47, 2.34, 0.26, 0.46, 0.09, 0.04);
    addRoundedBox(grille, s * 0.62, 0.34, 2.24, 0.32, 0.24, 0.10, 0.03, 0, -s * 0.18);
  }

  // Quad M chrome exhaust tips
  const metal = new MeshPart('metal', 3);
  for (const x of [-0.50, -0.35, 0.35, 0.50]) {
    addTube(metal, [x, 0.24, -2.20], [x, 0.24, -2.44], 0.052, 0.054, 18);
  }

  // LED headlights (DRL) + L-shaped LED tail lights
  const drl = new MeshPart('drl', 8);
  const tail = new MeshPart('tail', 9);
  for (const s of [-1, 1]) {
    addRoundedBox(drl, s * 0.60, 0.64, 2.24, 0.36, 0.09, 0.11, 0.025, 0, -s * 0.18);
    addRoundedBox(tail, s * 0.60, 0.72, -2.31, 0.44, 0.08, 0.08, 0.02, 0, s * 0.10);
    addRoundedBox(tail, s * 0.76, 0.77, -2.28, 0.14, 0.05, 0.08, 0.015);
  }

  // Steering wheel
  const steer = new MeshPart('steer', 1);
  addTube(steer, [-0.14, 0.0, 0.0], [0.14, 0.0, 0.0], 0.02, 0.02, 10);
  const rimPts = [];
  for (let i = 0; i < 20; i++) {
    const a = (i / 20) * Math.PI * 2;
    const row = [];
    for (let j = 0; j < 8; j++) {
      const b = (j / 8) * Math.PI * 2;
      const r = 0.175 + Math.cos(b) * 0.019;
      row.push([Math.cos(a) * r, Math.sin(a) * r, Math.sin(b) * 0.019]);
    }
    rimPts.push(row);
  }
  addLoft(steer, rimPts, { capBack: false, capFront: false, smooth: true });

  return {
    id: 'm3-g80',
    materials: mats,
    bodyParts: [body, glass, carbon, grille, metal, drl, tail],
    steerParts: [steer],
    steerPos: [0.35, 0.91, 0.48],
    wheels: {
      LF: { pos: [xF, rF, zF], r: rF, hw: hwF, rimR: 0.2286 },
      RF: { pos: [-xF, rF, zF], r: rF, hw: hwF, rimR: 0.2286 },
      LR: { pos: [xR, rR, zR], r: rR, hw: hwR, rimR: 0.2413 },
      RR: { pos: [-xR, rR, zR], r: rR, hw: hwR, rimR: 0.2413 },
    },
    matIdx: { rim: 4, rotor: 5, cal: 6, tyre: 7 },
    meta: {
      id: 'm3-g80',
      name: 'M3 Competition (G80)',
      class: 'Sedã esportivo',
      model: 'car.glb',
      sound: 'audio/manifest.json',
      root: 'CAR',
      procedural: true,
      credit: { title: 'Monzaire M3 G80 Sculpted Model', author: 'Monzaire', license: 'AGPL-3.0' },
      finish: { paint: ['paint_m3_green'], carbon: ['carbon_m3'], metal: ['metal_m3', 'rim_m3', 'rotor_m3'] },
      cameras: {
        cockpit: { pos: [0.35, 1.12, -0.05], pitchDeg: -4.0, yawDeg: 0.0, fov: 60.0 },
        dash: { pos: [0.35, 1.06, 0.28], pitchDeg: -4.0, yawDeg: 0.0, fov: 58.0 },
        tcam: { pos: [0.0, 1.54, -0.35], pitchDeg: -5.0, yawDeg: 0.0, fov: 58.0 },
        bumper: { pos: [0.0, 0.54, 2.28], pitchDeg: -1.0, yawDeg: 0.0, fov: 64.0 },
        tyre: { pos: [1.06, 0.58, 0.72], pitchDeg: -5.0, yawDeg: -2.0, fov: 62.0 },
        shoulder: { pos: [0.12, 1.18, -0.22], pitchDeg: -5.0, yawDeg: 2.0, fov: 62.0 },
      },
    },
  };
}

function buildLMH499() {
  const mats = [
    { name: 'paint_lmh_red', pbrMetallicRoughness: { baseColorFactor: [0.76, 0.04, 0.06, 1], metallicFactor: 0.35, roughnessFactor: 0.22 } },
    { name: 'paint_lmh_yellow', pbrMetallicRoughness: { baseColorFactor: [0.96, 0.80, 0.08, 1], metallicFactor: 0.2, roughnessFactor: 0.28 } },
    { name: 'carbon_lmh', pbrMetallicRoughness: { baseColorFactor: [0.04, 0.044, 0.05, 1], metallicFactor: 0.15, roughnessFactor: 0.34 } },
    { name: 'glass_lmh', pbrMetallicRoughness: { baseColorFactor: [0.04, 0.06, 0.10, 0.94], metallicFactor: 0.25, roughnessFactor: 0.05 } },
    { name: 'rim_lmh', pbrMetallicRoughness: { baseColorFactor: [0.14, 0.14, 0.16, 1], metallicFactor: 0.9, roughnessFactor: 0.25 } },
    { name: 'rotor_lmh', pbrMetallicRoughness: { baseColorFactor: [0.35, 0.36, 0.38, 1], metallicFactor: 0.85, roughnessFactor: 0.38 } },
    { name: 'cal_red', pbrMetallicRoughness: { baseColorFactor: [0.92, 0.10, 0.10, 1], metallicFactor: 0.4, roughnessFactor: 0.28 } },
    { name: 'tyre_lmh', pbrMetallicRoughness: { baseColorFactor: [0.045, 0.045, 0.05, 1], metallicFactor: 0.0, roughnessFactor: 0.84 } },
    { name: 'drl_lmh', emissiveFactor: [1.0, 0.96, 0.82], pbrMetallicRoughness: { baseColorFactor: [1, 1, 1, 1], roughnessFactor: 0.2 } },
    { name: 'tail_lmh', emissiveFactor: [1.0, 0.05, 0.05], pbrMetallicRoughness: { baseColorFactor: [1, 0.05, 0.05, 1], roughnessFactor: 0.2 } },
  ];

  const rF = 0.345, rR = 0.355, hwF = 0.155, hwR = 0.175, zF = 1.55, zR = -1.55, xF = 0.84, xR = 0.84;

  // Wide, low sculpted hypercar body
  const body = new MeshPart('body', 0);
  const stations = [];
  for (let i = 0; i <= 40; i++) {
    const z = -2.42 + (i / 40) * 4.86;
    const hw = 0.985 * (1 - 0.18 * smoothstep(1.9, 2.44, z)) * (1 - 0.08 * (1 - smoothstep(-2.42, -1.9, z)))
      + 0.04 * Math.max(bump(zF, 0.65, z), bump(zR, 0.72, z));
    const yTop = 0.62 - 0.16 * smoothstep(1.8, 2.44, z) + 0.16 * bump(zF, 0.68, z) + 0.18 * bump(zR, 0.76, z);
    const yBot = 0.10 + 0.05 * smoothstep(2.0, 2.44, z);
    const archCut = 0.22 * Math.max(bump(zF, 0.45, z), bump(zR, 0.46, z));
    stations.push(carRing(z, hw, yBot, yTop, { crown: 0.02, sideBulge: 0.08, tumble: 0.18, archCut, n: 32 }));
  }
  addLoft(body, stations, { capBack: true, capFront: true, smooth: true });

  // Teardrop closed cockpit canopy
  const glass = new MeshPart('glass', 3);
  const gS = [];
  for (let i = 0; i <= 26; i++) {
    const z = -1.25 + (i / 26) * 2.38;
    const prof = Math.sin(Math.pow(i / 26, 0.82) * Math.PI);
    const yTop = 0.64 + 0.46 * Math.pow(Math.max(0, prof), 0.72);
    const hw = 0.56 * (0.45 + 0.55 * Math.pow(Math.max(0, prof), 0.55));
    gS.push(carRing(z, hw, 0.52, yTop, { crown: 0.04, sideBulge: 0.04, tumble: 0.22, n: 26 }));
  }
  addLoft(glass, gS, { capBack: true, capFront: true, smooth: true });

  // Sculpted dorsal shark fin & yellow wing accents
  const yellow = new MeshPart('yellow', 1);
  addRoundedBox(yellow, 0, 0.88, -1.22, 0.045, 0.40, 1.56, 0.015, -0.05);
  addRoundedBox(yellow, 0, 0.98, 0.05, 0.30, 0.14, 0.90, 0.04);

  // Carbon floor, splitter, rear diffuser, curved airfoil rear wing & endplates
  const carbon = new MeshPart('carbon', 2);
  addRoundedBox(carbon, 0, 0.09, 0.0, 1.98, 0.045, 4.78, 0.015);
  addRoundedBox(carbon, 0, 0.16, -2.30, 1.68, 0.20, 0.32, 0.03);
  addAirfoilWing(carbon, 0.96, 0.90, -2.18, 0.36, 0.13, 0.14, -0.04);
  for (const s of [-1, 1]) {
    addRoundedBox(carbon, s * 0.96, 0.66, -2.18, 0.04, 0.56, 0.72, 0.015);
    addRoundedBox(carbon, s * 0.34, 0.68, -2.12, 0.04, 0.42, 0.22, 0.01);
  }

  // LED lights
  const drl = new MeshPart('drl', 8);
  const tail = new MeshPart('tail', 9);
  for (const s of [-1, 1]) addRoundedBox(drl, s * 0.68, 0.56, 2.30, 0.34, 0.07, 0.08, 0.02, 0, -s * 0.18);
  addRoundedBox(tail, 0, 0.56, -2.41, 1.74, 0.055, 0.07, 0.02);

  const steer = new MeshPart('steer', 2);
  addRoundedBox(steer, 0, 0, 0, 0.27, 0.15, 0.035, 0.02);

  return {
    id: 'lmh-499',
    materials: mats,
    bodyParts: [body, glass, yellow, carbon, drl, tail],
    steerParts: [steer],
    steerPos: [0.15, 0.73, 0.45],
    wheels: {
      LF: { pos: [xF, rF, zF], r: rF, hw: hwF, rimR: 0.23 },
      RF: { pos: [-xF, rF, zF], r: rF, hw: hwF, rimR: 0.23 },
      LR: { pos: [xR, rR, zR], r: rR, hw: hwR, rimR: 0.23 },
      RR: { pos: [-xR, rR, zR], r: rR, hw: hwR, rimR: 0.23 },
    },
    matIdx: { rim: 4, rotor: 5, cal: 6, tyre: 7 },
    meta: {
      id: 'lmh-499',
      name: 'Hypercar 499',
      class: 'Le Mans Hypercar',
      model: 'car.glb',
      sound: 'audio/manifest.json',
      root: 'CAR',
      procedural: true,
      credit: { title: 'Monzaire Hypercar 499 Sculpted Model', author: 'Monzaire', license: 'AGPL-3.0' },
      finish: { paint: ['paint_lmh_red', 'paint_lmh_yellow'], carbon: ['carbon_lmh'], metal: ['rim_lmh', 'rotor_lmh'] },
      cameras: {
        cockpit: { pos: [0.153, 0.87, 0.15], pitchDeg: -5.0, yawDeg: 0.0, fov: 60.0 },
        dash: { pos: [0.153, 0.80, 0.30], pitchDeg: -6.0, yawDeg: 0.0, fov: 58.0 },
        tcam: { pos: [0.0, 1.30, -0.25], pitchDeg: -6.0, yawDeg: 0.0, fov: 58.0 },
        bumper: { pos: [0.0, 0.69, 1.95], pitchDeg: -1.0, yawDeg: 0.0, fov: 62.0 },
        tyre: { pos: [1.03, 0.55, 0.80], pitchDeg: -4.0, yawDeg: -2.0, fov: 62.0 },
        shoulder: { pos: [-0.05, 0.93, 0.03], pitchDeg: -6.0, yawDeg: 4.0, fov: 62.0 },
      },
    },
  };
}

function buildSR3XXR() {
  const mats = [
    { name: 'paint_sr3_orange', pbrMetallicRoughness: { baseColorFactor: [0.95, 0.34, 0.04, 1], metallicFactor: 0.28, roughnessFactor: 0.24 } },
    { name: 'paint_sr3_white', pbrMetallicRoughness: { baseColorFactor: [0.94, 0.95, 0.97, 1], metallicFactor: 0.1, roughnessFactor: 0.30 } },
    { name: 'carbon_sr3', pbrMetallicRoughness: { baseColorFactor: [0.045, 0.048, 0.055, 1], metallicFactor: 0.15, roughnessFactor: 0.36 } },
    { name: 'metal_sr3', pbrMetallicRoughness: { baseColorFactor: [0.76, 0.78, 0.82, 1], metallicFactor: 0.94, roughnessFactor: 0.20 } },
    { name: 'rim_sr3', pbrMetallicRoughness: { baseColorFactor: [0.16, 0.16, 0.18, 1], metallicFactor: 0.9, roughnessFactor: 0.25 } },
    { name: 'rotor_sr3', pbrMetallicRoughness: { baseColorFactor: [0.42, 0.43, 0.46, 1], metallicFactor: 0.85, roughnessFactor: 0.38 } },
    { name: 'cal_red', pbrMetallicRoughness: { baseColorFactor: [0.92, 0.10, 0.10, 1], metallicFactor: 0.35, roughnessFactor: 0.3 } },
    { name: 'tyre_sr3', pbrMetallicRoughness: { baseColorFactor: [0.045, 0.045, 0.05, 1], metallicFactor: 0.0, roughnessFactor: 0.84 } },
    { name: 'drl_sr3', emissiveFactor: [1.0, 0.97, 0.9], pbrMetallicRoughness: { baseColorFactor: [1, 1, 1, 1], roughnessFactor: 0.2 } },
    { name: 'tail_sr3', emissiveFactor: [1.0, 0.06, 0.06], pbrMetallicRoughness: { baseColorFactor: [1, 0.05, 0.05, 1], roughnessFactor: 0.2 } },
  ];

  const rF = 0.295, rR = 0.305, hwF = 0.105, hwR = 0.125, zF = 1.18, zR = -1.18, xF = 0.72, xR = 0.72;

  const body = new MeshPart('body', 0);
  const stations = [];
  for (let i = 0; i <= 34; i++) {
    const z = -1.96 + (i / 34) * 3.96;
    const hw = 0.88 * (1 - 0.16 * smoothstep(1.5, 2.0, z)) + 0.05 * Math.max(bump(zF, 0.56, z), bump(zR, 0.60, z));
    const yTop = 0.52 - 0.14 * smoothstep(1.4, 2.0, z) + 0.16 * bump(zF, 0.58, z) + 0.18 * bump(zR, 0.62, z);
    const yBot = 0.09 + 0.04 * smoothstep(1.6, 2.0, z);
    const archCut = 0.20 * Math.max(bump(zF, 0.38, z), bump(zR, 0.39, z));
    stations.push(carRing(z, hw, yBot, yTop, { crown: 0.03, sideBulge: 0.07, tumble: 0.16, archCut, n: 28 }));
  }
  addLoft(body, stations, { capBack: true, capFront: true, smooth: true });

  // Open cockpit surround & tubular roll hoop
  const carbon = new MeshPart('carbon', 2);
  addRoundedBox(carbon, 0, 0.09, 0.02, 1.80, 0.04, 4.02, 0.015);
  addRoundedBox(carbon, 0, 0.50, 0.10, 0.84, 0.16, 0.96, 0.04);
  addAirfoilWing(carbon, 0.88, 0.88, -1.86, 0.32, 0.12, 0.16, -0.02);
  for (const s of [-1, 1]) addRoundedBox(carbon, s * 0.34, 0.68, -1.80, 0.035, 0.42, 0.14, 0.01);

  const white = new MeshPart('white', 1);
  for (const s of [-1, 1]) addRoundedBox(white, s * 0.88, 0.72, -1.86, 0.035, 0.40, 0.50, 0.012);
  addRoundedBox(white, 0, 0.60, -0.92, 0.22, 0.22, 0.85, 0.05);

  const metal = new MeshPart('metal', 3);
  addTube(metal, [-0.30, 0.50, -0.45], [-0.26, 0.94, -0.45], 0.028, 0.028, 12);
  addTube(metal, [0.30, 0.50, -0.45], [0.26, 0.94, -0.45], 0.028, 0.028, 12);
  addTube(metal, [-0.26, 0.94, -0.45], [0.26, 0.94, -0.45], 0.028, 0.028, 12);

  const drl = new MeshPart('drl', 8);
  const tail = new MeshPart('tail', 9);
  for (const s of [-1, 1]) {
    addRoundedBox(drl, s * 0.62, 0.48, 1.94, 0.24, 0.065, 0.08, 0.02, 0, -s * 0.2);
    addRoundedBox(tail, s * 0.58, 0.50, -1.94, 0.26, 0.06, 0.07, 0.02);
  }

  const steer = new MeshPart('steer', 2);
  addRoundedBox(steer, 0, 0, 0, 0.25, 0.14, 0.03, 0.018);

  return {
    id: 'sr3-xxr',
    materials: mats,
    bodyParts: [body, carbon, white, metal, drl, tail],
    steerParts: [steer],
    steerPos: [0.20, 0.62, 0.34],
    wheels: {
      LF: { pos: [xF, rF, zF], r: rF, hw: hwF, rimR: 0.205 },
      RF: { pos: [-xF, rF, zF], r: rF, hw: hwF, rimR: 0.205 },
      LR: { pos: [xR, rR, zR], r: rR, hw: hwR, rimR: 0.205 },
      RR: { pos: [-xR, rR, zR], r: rR, hw: hwR, rimR: 0.205 },
    },
    matIdx: { rim: 4, rotor: 5, cal: 6, tyre: 7 },
    meta: {
      id: 'sr3-xxr',
      name: 'SR3 XXR',
      class: 'Protótipo de clube',
      model: 'car.glb',
      sound: 'audio/manifest.json',
      root: 'CAR',
      procedural: true,
      credit: { title: 'Monzaire SR3 XXR Sculpted Model', author: 'Monzaire', license: 'AGPL-3.0' },
      finish: { paint: ['paint_sr3_orange', 'paint_sr3_white'], carbon: ['carbon_sr3'], metal: ['metal_sr3', 'rim_sr3', 'rotor_sr3'] },
      cameras: {
        cockpit: { pos: [0.197, 0.85, 0.0], pitchDeg: -6.0, yawDeg: 0.0, fov: 60.0 },
        dash: { pos: [0.197, 0.82, 0.15], pitchDeg: -6.0, yawDeg: 0.0, fov: 58.0 },
        tcam: { pos: [0.0, 1.22, -0.40], pitchDeg: -5.0, yawDeg: 0.0, fov: 58.0 },
        bumper: { pos: [0.0, 0.48, 1.85], pitchDeg: -2.0, yawDeg: 0.0, fov: 62.0 },
        tyre: { pos: [0.58, 0.76, 0.65], pitchDeg: -8.0, yawDeg: 3.0, fov: 62.0 },
        shoulder: { pos: [0.0, 1.02, -0.30], pitchDeg: -7.0, yawDeg: -3.0, fov: 62.0 },
      },
    },
  };
}

// -----------------------------------------------------------------------------------------------------------------
// GLB 2.0 binary writer
// -----------------------------------------------------------------------------------------------------------------

function writeGlb(spec, outPath) {
  const chunks = [];
  let byteLen = 0;
  const bufferViews = [];
  const accessors = [];

  const pad4 = (buf) => {
    const rem = buf.length % 4;
    return rem === 0 ? buf : Buffer.concat([buf, Buffer.alloc(4 - rem)]);
  };

  const addBuffer = (raw, target) => {
    const buf = pad4(raw);
    const offset = byteLen;
    chunks.push(buf);
    byteLen += buf.length;
    const bv = bufferViews.length;
    bufferViews.push({ buffer: 0, byteOffset: offset, byteLength: raw.length, ...(target ? { target } : {}) });
    return bv;
  };

  const addFloatAccessor = (arr, type, count, calcMinMax = false) => {
    const f32 = new Float32Array(arr);
    const bv = addBuffer(Buffer.from(f32.buffer), 34962);
    const acc = { bufferView: bv, componentType: 5126, count, type };
    if (calcMinMax && type === 'VEC3') {
      const mn = [Infinity, Infinity, Infinity], mx = [-Infinity, -Infinity, -Infinity];
      for (let i = 0; i < arr.length; i += 3) {
        for (let k = 0; k < 3; k++) {
          if (arr[i + k] < mn[k]) mn[k] = arr[i + k];
          if (arr[i + k] > mx[k]) mx[k] = arr[i + k];
        }
      }
      acc.min = mn;
      acc.max = mx;
    }
    accessors.push(acc);
    return accessors.length - 1;
  };

  const addIndexAccessor = (arr) => {
    const u32 = new Uint32Array(arr);
    const bv = addBuffer(Buffer.from(u32.buffer), 34963);
    accessors.push({ bufferView: bv, componentType: 5125, count: arr.length, type: 'SCALAR' });
    return accessors.length - 1;
  };

  const meshes = [];
  const nodes = [];

  const addMeshFromParts = (name, parts) => {
    const primitives = parts.map((p) => ({
      attributes: {
        POSITION: addFloatAccessor(p.pos, 'VEC3', p.pos.length / 3, true),
        NORMAL: addFloatAccessor(p.nrm, 'VEC3', p.nrm.length / 3, false),
        TEXCOORD_0: addFloatAccessor(p.uv, 'VEC2', p.uv.length / 2, false),
      },
      indices: addIndexAccessor(p.idx),
      material: p.material,
      mode: 4,
    }));
    meshes.push({ name, primitives });
    return meshes.length - 1;
  };

  const bodyNodeIdx = nodes.length;
  nodes.push({ name: 'BODY', mesh: addMeshFromParts('BODY', spec.bodyParts) });

  const steerNodeIdx = nodes.length;
  nodes.push({ name: 'STEER_BASE', mesh: addMeshFromParts('STEER_BASE', spec.steerParts), translation: spec.steerPos });

  const wheelNodeIdxs = [];
  const wheelCentres = {};
  const tyreRadius = {};
  const tyreHalfWidth = {};

  for (const key of ['LF', 'RF', 'LR', 'RR']) {
    const w = spec.wheels[key];
    const isLeft = key.startsWith('L');
    const rimParts = buildRimMesh(w.r, w.hw, w.rimR, isLeft, spec.matIdx.rim, spec.matIdx.rotor, spec.matIdx.cal);
    const tyrePart = buildTyreMesh(w.r, w.hw, w.rimR, spec.matIdx.tyre);

    const rimIdx = nodes.length;
    nodes.push({ name: `WHEEL_${key}_RIM`, mesh: addMeshFromParts(`WHEEL_${key}_RIM`, rimParts) });
    const tyreIdx = nodes.length;
    nodes.push({ name: `WHEEL_${key}_TYRE`, mesh: addMeshFromParts(`WHEEL_${key}_TYRE`, [tyrePart]) });
    const wIdx = nodes.length;
    nodes.push({ name: `WHEEL_${key}`, translation: w.pos, children: [rimIdx, tyreIdx] });
    wheelNodeIdxs.push(wIdx);

    wheelCentres[`WHEEL_${key}`] = w.pos;
    tyreRadius[`WHEEL_${key}`] = w.r;
    tyreRadius[key] = w.r;
    tyreHalfWidth[key] = w.hw;
  }

  const rootIdx = nodes.length;
  nodes.push({
    name: 'CAR',
    children: [bodyNodeIdx, steerNodeIdx, ...wheelNodeIdxs],
    extras: { wheelCentres, tyreRadius, tyreHalfWidth },
  });

  const gltf = {
    asset: { version: '2.0', generator: 'Monzaire gen_car_glbs.mjs' },
    scene: 0,
    scenes: [{ name: spec.id, nodes: [rootIdx] }],
    nodes,
    meshes,
    materials: spec.materials,
    accessors,
    bufferViews,
    buffers: [{ byteLength: byteLen }],
  };

  let jsonBuf = Buffer.from(JSON.stringify(gltf), 'utf8');
  const jRem = jsonBuf.length % 4;
  if (jRem !== 0) jsonBuf = Buffer.concat([jsonBuf, Buffer.alloc(4 - jRem, 0x20)]);
  const binBuf = Buffer.concat(chunks);

  const totalLen = 12 + 8 + jsonBuf.length + 8 + binBuf.length;
  const header = Buffer.alloc(12);
  header.writeUInt32LE(0x46546c67, 0); // glTF
  header.writeUInt32LE(2, 4);
  header.writeUInt32LE(totalLen, 8);

  const jHdr = Buffer.alloc(8);
  jHdr.writeUInt32LE(jsonBuf.length, 0);
  jHdr.writeUInt32LE(0x4e4f534a, 4); // JSON

  const bHdr = Buffer.alloc(8);
  bHdr.writeUInt32LE(binBuf.length, 0);
  bHdr.writeUInt32LE(0x004e4942, 4); // BIN\0

  fs.mkdirSync(path.dirname(outPath), { recursive: true });
  fs.writeFileSync(outPath, Buffer.concat([header, jHdr, jsonBuf, bHdr, binBuf]));
  console.log(`${spec.id}: ${(totalLen / 1024).toFixed(1)} KB -> ${outPath}`);
}

for (const spec of [buildM3G80(), buildLMH499(), buildSR3XXR()]) {
  const dir = path.join(ROOT, 'data/cars', spec.id);
  writeGlb(spec, path.join(dir, 'car.glb'));
  fs.writeFileSync(path.join(dir, 'car.json'), JSON.stringify(spec.meta, null, 2));
}
