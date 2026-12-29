#!/usr/bin/env node
// A procedural highway for the Rodovia mode:
//   node tools/make_highway.mjs [--out <dir>] [id]   (default id: rodovia-anel)
//
// A long closed loop (two 4 km straights joined by 1 km-radius bends), slightly undulating and raised on pillars.
// The physics drives on the samples (there is no track.glb): four lanes in the player's direction between two walls.
// Past the left wall, the oncoming carriageway: three lanes that only the traffic uses.
//
// The lanes go in `lanes.json` (and `metadata.lanes`): `offset` is metres from the centre line, + right looking along
// increasing s (the same side as the samples' `r` / racing-line offset), `dir` +1 along s, −1 against it.
import fs from 'node:fs';
import path from 'node:path';
import os from 'node:os';

function defaultTracksDir() {
  if (process.platform === 'darwin') return path.join(os.homedir(), 'Library/Application Support/Monzaire/tracks');
  if (process.platform === 'win32') return path.join(process.env.APPDATA || path.join(os.homedir(), 'AppData/Roaming'), 'Monzaire/tracks');
  return path.join(process.env.XDG_DATA_HOME || path.join(os.homedir(), '.local/share'), 'monzaire/tracks');
}

const args = process.argv.slice(2);
let outDir = null;
let id = 'rodovia-anel';
for (let i = 0; i < args.length; i++) {
  if (args[i] === '--out' && args[i + 1]) {
    outDir = path.resolve(args[++i]);
  } else {
    id = args[i];
  }
}
const dir = outDir ?? path.join(defaultTracksDir(), id);
fs.mkdirSync(dir, { recursive: true });

const LANE = 3.6;
const STRAIGHT = 4000;
const RADIUS = 1000;
const DS = 5;
const HALF_ROAD = 2 * LANE + 0.8; // four lanes and a shoulder each side
const WALL = HALF_ROAD + 0.4;
const lanes = [
  { offset: -1.5 * LANE, dir: 1 },
  { offset: -0.5 * LANE, dir: 1 },
  { offset: 0.5 * LANE, dir: 1 },
  { offset: 1.5 * LANE, dir: 1 },
  // the oncoming carriageway, past a 3 m median, on the left
  ...[0, 1, 2].map((k) => ({ offset: -(WALL + 3 + 1.2 + LANE * (k + 0.5)), dir: -1 })),
];

// The centre line: straight along +x, a left-hand bend, straight back along −x, a left-hand bend
const len = 2 * STRAIGHT + 2 * Math.PI * RADIUS;
function at(s) {
  s = ((s % len) + len) % len;
  const arc = Math.PI * RADIUS;
  if (s < STRAIGHT) return { x: s, z: 0, h: 0 };
  s -= STRAIGHT;
  if (s < arc) {
    const a = s / RADIUS;
    return { x: STRAIGHT + RADIUS * Math.sin(a), z: -RADIUS + RADIUS * Math.cos(a) - 0, h: a, turn: 1 };
  }
  s -= arc;
  if (s < STRAIGHT) return { x: STRAIGHT - s, z: -2 * RADIUS, h: Math.PI };
  s -= STRAIGHT;
  const a = s / RADIUS;
  return { x: -RADIUS * Math.sin(a), z: -RADIUS - RADIUS * Math.cos(a), h: Math.PI + a, turn: 2 };
}
const height = (s) => 10 + 2.5 * Math.sin((2 * Math.PI * s) / len * 3) + 1.2 * Math.sin((2 * Math.PI * s) / len * 7);
const r3 = (v) => Math.round(v * 1000) / 1000;

const n = Math.round(len / DS);
const ds = len / n;
const samples = [];
for (let i = 0; i < n; i++) {
  const s = i * ds;
  const c = at(s);
  const y = height(s);
  const dy = (height(s + 1) - height(s - 1)) / 2;
  // heading h: 0 = +x; a left bend turns the heading towards −z
  const tx = Math.cos(c.h), tz = -Math.sin(c.h);
  const norm = Math.hypot(tx, dy, tz);
  const t = [tx / norm, dy / norm, tz / norm];
  // right = t × up
  const rx = -tz, rz = tx;
  const third = len / 3;
  samples.push({
    s: r3(s),
    p: [r3(c.x), r3(y), r3(c.z)],
    r: [r3(c.x + rx * LANE * 0.5), r3(y), r3(c.z + rz * LANE * 0.5)],
    t: t.map(r3),
    yProf: [-12, -8, -5, -2.5, 0, 2.5, 5, 8, 12].map(() => r3(y)),
    ro: LANE * 0.5,
    w: 2 * HALF_ROAD,
    b: 0,
    g: 1,
    v: 260,
    gas: 1,
    brk: 0,
    sec: Math.min(3, 1 + Math.floor(s / third)),
    turn: c.turn ?? 0,
    zone: 'street',
    kL: 0, kR: 0,
    rL: 0.4, rR: 0.4,
    gL: 0, gR: 0,
    wL: WALL, wR: WALL,
    roGt3: LANE * 0.5,
  });
}

function gate(s) {
  const i = Math.round(s / ds) % n;
  const smp = samples[i];
  const [tx, , tz] = smp.t;
  const rx = -tz, rz = tx;
  return {
    s: r3(smp.s),
    left: [r3(smp.p[0] - rx * HALF_ROAD), smp.p[1], r3(smp.p[2] - rz * HALF_ROAD)],
    right: [r3(smp.p[0] + rx * HALF_ROAD), smp.p[1], r3(smp.p[2] + rz * HALF_ROAD)],
    normal: smp.t,
  };
}
const sectors = [0, 1, 2].map((k) => ({ id: k + 1, startS: r3((k * len) / 3), endS: r3(((k + 1) * len) / 3), gate: gate((k * len) / 3) }));
const checkpoints = Array.from({ length: 24 }, (_, k) => ({ ...gate((k * len) / 24), id: k }));
const spawnGrid = Array.from({ length: 8 }, (_, k) => {
  const s = 40 + 10 * (8 - k);
  const smp = samples[Math.round(s / ds)];
  const [tx, , tz] = smp.t;
  const lat = lanes[1 + (k % 2)].offset;
  return {
    slot: k + 1,
    s: r3(s),
    lateral: lat,
    position: [r3(smp.p[0] - tz * lat), smp.p[1], r3(smp.p[2] + tx * lat)],
    yawRad: r3(Math.atan2(tx, tz)),
    forward: smp.t,
  };
});
const every = (k) => samples.filter((_, i) => i % 2 === 0).map((smp) => {
  const [tx, , tz] = smp.t;
  return [r3(smp.p[0] - tz * k), smp.p[1], r3(smp.p[2] + tx * k)];
});

const data = {
  metadata: {
    id,
    name: 'Anel Expresso — rodovia procedural',
    shortName: 'Anel Expresso',
    description: 'Rodovia elevada procedural do modo Rodovia: duas retas de 4 km ligadas por curvas de raio 1 km.',
    country: '—',
    city: '—',
    lengthMeters: r3(len),
    widthMeters: `${2 * HALF_ROAD}m`,
    pitboxes: 0,
    direction: 'anticlockwise',
    geotags: [],
    author: 'Monzaire (procedural)',
    originOffset: [0, 0, 0],
    modelScale: 1,
    baseAltitudeM: 50,
    latProfileOffsets: [-12, -8, -5, -2.5, 0, 2.5, 5, 8, 12],
    sampleSpacingM: r3(ds),
    elevationRangeM: [6, 14],
    surfaces: { roadGrip: 1, tarmacGrip: 1, kerbGrip: 0.9 },
    lanes: { laneWidth: LANE, lanes },
    highway: true,
  },
  drsZones: [],
  cameras: [],
  turns: [
    { number: 1, name: 'Curva Leste', complexName: 'Curva Leste', sector: 1, elevationM: 10, bankingDeg: 0, apexSpeedKmh: 300, gear: 7, direction: 'left', radiusM: RADIUS, angleDeg: 180, description: 'Curva longa à esquerda.', sApprox: STRAIGHT + Math.PI * RADIUS / 2 },
    { number: 2, name: 'Curva Oeste', complexName: 'Curva Oeste', sector: 3, elevationM: 10, bankingDeg: 0, apexSpeedKmh: 300, gear: 7, direction: 'left', radiusM: RADIUS, angleDeg: 180, description: 'Curva longa à esquerda.', sApprox: len - Math.PI * RADIUS / 2 },
  ],
  sectors,
  checkpoints,
  spawnGrid,
  boundaries: { spacingM: r3(2 * ds), left: every(-HALF_ROAD), right: every(HALF_ROAD) },
  samples,
};
fs.writeFileSync(path.join(dir, 'track_data.json'), JSON.stringify(data));
fs.writeFileSync(path.join(dir, 'lanes.json'), JSON.stringify({ laneWidth: LANE, lanes }, null, 2));
fs.writeFileSync(path.join(dir, 'track.json'), JSON.stringify({ id, name: 'Anel Expresso', procedural: true, highway: true }, null, 2));
console.log(`${id}: ${(len / 1000).toFixed(2)} km, ${n} samples, ${lanes.length} lanes -> ${dir}`);
