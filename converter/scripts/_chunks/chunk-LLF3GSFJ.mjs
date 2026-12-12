import { createRequire as __lcCreateRequire } from "node:module";
import { existsSync as __lcExists } from "node:fs";
import { fileURLToPath as __lcFileURLToPath, pathToFileURL as __lcPathToFileURL } from "node:url";
import { dirname as __lcDirname, join as __lcJoin } from "node:path";
const require = __lcCreateRequire(import.meta.url);
const __lcRoot = (() => { let d = __lcDirname(__lcFileURLToPath(import.meta.url)); while (!__lcExists(__lcJoin(d, "converter.json")) && __lcDirname(d) !== d) d = __lcDirname(d); return d; })();
const __lcUrlOf = (rel) => __lcPathToFileURL(__lcJoin(__lcRoot, rel)).href;

// scripts/ai/lib/references.ts
import { existsSync, readFileSync } from "node:fs";
import { homedir } from "node:os";
import { join, resolve } from "node:path";
var HOME = homedir();
var REALISM_REF = process.env.REALISM_REF ?? resolve(process.cwd(), "../_realism-ref");
var DOWNLOADS = process.env.AC_TRACKS_DIR ?? join(HOME, "Downloads");
var FAST_LANE = {
  chang: "chang/circuit_gp",
  okayama: "okayama/circuit_gp",
  okayama_piper: "okayama/circuit_piper",
  okayama_drift: "okayama/circuit_piper_drift",
  monaco: "monaco/monaco_v101",
  spielberg: "spielberg/spielberg_ver2/circuit_full",
  spielberg_south: "spielberg/spielberg_ver2/circuit_south",
  spielberg_inner: "spielberg/spielberg_ver2/circuit_inner",
  dunsfold: "librecorsa-src/topgear/topgear",
  istanbul_park: "librecorsa-src/istanbul_park/1",
  grobnik: "librecorsa-src/grobnik/grobnik",
  oschersleben: "librecorsa-src/oschersleben/oschersleben",
  barbagallo: "librecorsa-src/barbagallo/barbagallo",
  vir: "librecorsa-src/vir/vir/full course",
  vir_north: "librecorsa-src/vir/vir/north course",
  vir_south: "librecorsa-src/vir/vir/south course",
  vir_grand_east: "librecorsa-src/vir/vir/grand east course",
  vir_grand_west: "librecorsa-src/vir/vir/grand west course",
  vir_patriot: "librecorsa-src/vir/vir/patriot course",
  vir_patriot_reverse: "librecorsa-src/vir/vir/patriot reverse course",
  sachsenring: "librecorsa-src/sachsenring/content/tracks/g333_sachsenring_2022/event",
  sachsenring_short: "librecorsa-src/sachsenring/content/tracks/g333_sachsenring_2022/trackday_short",
  norisring: "librecorsa-src/norisring/Norisring2009_v3.23/content/tracks/norisring",
  le_mans_82: "librecorsa-src/le_mans_82/content/tracks/le_mans_82/regular",
  bridgehampton: "librecorsa-src/bridgehampton/bridgehampton",
  watkins_glen: "librecorsa-src/watkins_glen/lilski_watkins_glen/boot",
  watkins_glen_short: "librecorsa-src/watkins_glen/lilski_watkins_glen/short",
  riverside: "librecorsa-src/riverside/riverside/long",
  riverside_short: "librecorsa-src/riverside/riverside/short",
  riverside_nascar: "librecorsa-src/riverside/riverside/nascar",
  road_america: "lilski_road_america",
  road_america_moto: "lilski_road_america/moto",
  sebring: "librecorsa-src/circuit_sebring2021",
  speedvegas: "assettocorsa/content/tracks/speedvegas",
  willow_springs: "librecorsa-src/willow_springs/assettocorsa/content/tracks/willow_springs/big_willow_real"
};
function fastLanePath(trackId) {
  const rel = FAST_LANE[trackId];
  if (!rel) return null;
  const p = join(DOWNLOADS, rel, "ai", "fast_lane.ai");
  return existsSync(p) ? p : null;
}
var wrap = (s, L) => (s % L + L) % L;
function toGrid(points, L, ds, maxGapM = 30) {
  const N = Math.round(L / ds);
  const pts = points.map((p) => ({ ...p, s: wrap(p.s, L) })).sort((a, b) => a.s - b.s);
  const n = new Float64Array(N).fill(NaN);
  const v = new Float64Array(N).fill(NaN);
  if (pts.length < 2) return { n, v };
  let j = 0;
  for (let i = 0; i < N; i++) {
    const s = i * ds;
    while (j < pts.length && pts[j].s < s) j++;
    const hi = pts[j % pts.length];
    const lo = pts[(j - 1 + pts.length) % pts.length];
    const sHi = j >= pts.length ? hi.s + L : hi.s;
    const sLo = j === 0 ? lo.s - L : lo.s;
    const gap = sHi - sLo;
    if (!(gap > 0) || gap > maxGapM) continue;
    const t = (s - sLo) / gap;
    n[i] = lo.n + (hi.n - lo.n) * t;
    v[i] = lo.v + (hi.v - lo.v) * t;
  }
  return { n, v };
}
function loadFastLane(track, trackId, modelOffset, ds = 2) {
  const path = fastLanePath(trackId);
  if (!path) return null;
  const buf = readFileSync(path);
  const dv = new DataView(buf.buffer, buf.byteOffset, buf.byteLength);
  const count = dv.getInt32(4, true);
  const exOff = 20 + count * 20;
  const hasExtra = buf.byteLength >= exOff + count * 18 * 4;
  const pts = [];
  let hint = 0;
  for (let i = 0; i < count; i++) {
    const o = 16 + i * 20;
    const x = dv.getFloat32(o, true) + modelOffset[0];
    const z = dv.getFloat32(o + 8, true) + modelOffset[2];
    const v = hasExtra ? dv.getFloat32(exOff + i * 72, true) : NaN;
    const p = track.projectWorldToTrack(x, z, hint);
    hint = p.s;
    pts.push({ s: p.s, n: p.lateralOffset, v });
  }
  const g = toGrid(pts, track.totalLengthM, ds);
  return { source: "fast_lane.ai", ds, ...g };
}

export {
  REALISM_REF,
  loadFastLane
};
