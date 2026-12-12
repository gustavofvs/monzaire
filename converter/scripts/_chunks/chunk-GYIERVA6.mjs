import { createRequire as __lcCreateRequire } from "node:module";
import { existsSync as __lcExists } from "node:fs";
import { fileURLToPath as __lcFileURLToPath, pathToFileURL as __lcPathToFileURL } from "node:url";
import { dirname as __lcDirname, join as __lcJoin } from "node:path";
const require = __lcCreateRequire(import.meta.url);
const __lcRoot = (() => { let d = __lcDirname(__lcFileURLToPath(import.meta.url)); while (!__lcExists(__lcJoin(d, "converter.json")) && __lcDirname(d) !== d) d = __lcDirname(d); return d; })();
const __lcUrlOf = (rel) => __lcPathToFileURL(__lcJoin(__lcRoot, rel)).href;
import {
  text
} from "./chunk-64VMYLPK.mjs";
import {
  CatmullRomCurve3,
  MathUtils,
  Vector2,
  Vector3
} from "./chunk-5HIUSGH6.mjs";

// src/lib/sim/pit/pit-lane.ts
var OFF_ROAD_M = 2;
var MIN_LANE_M = 100;
var STEP_M = 2;
var END_SLACK_M = 25;
var JOIN_OFF_ROAD_M = 0.5;
var STAY_OFF_ROAD_M = -1;
var EXIT_ROAD_KEEP_M = 3;
var EXIT_MERGE_PAST_M = 0.5;
var EXIT_ALONG_MAX_M = 120;
var ENTRY_SIDE_M = 60;
var LIMIT_INSET_M = 15;
var PIT_LIMIT_KMH_DEFAULT = 60;
var BOX_SPACING_M = 9;
var BOX_OFFSET_M = 3.2;
var MIN_RATE = 0.2;
var MAX_RATE = 3;
var LIMIT_LINE_MAX_DIST_M = 25;
var BOX_MARGIN_M = 30;
var STAY_PAST_BOX_M = 6;
var WATKINS_GLEN_BOX_STRIP = {
  // Painted pit-box ribbon (`pitburnouts_chunk0` / `linespit_chunk0`) runs along laneM 296..701 m,
  // 6.5 m wide between the fast-lane dividing line (+5.0..6.7 m) and the right pit wall (+11.5..13.1 m).
  startM: 304,
  endM: 694,
  offsetKnots: [
    [296, 8.25],
    [410, 8.4],
    [510, 8.95],
    [610, 9.85],
    [701, 8.2]
  ]
};
var okayamaBoxStrip = (startM, endM) => ({
  startM: startM + 4,
  endM: endM - 4,
  offsetKnots: [
    [startM, 7.4],
    [endM, 7.4]
  ]
});
var PIT_BOX_STRIP_OVERRIDES = {
  watkins_glen: WATKINS_GLEN_BOX_STRIP,
  watkins_glen_short: WATKINS_GLEN_BOX_STRIP,
  okayama: okayamaBoxStrip(444, 697),
  okayama_drift: okayamaBoxStrip(456, 708),
  okayama_piper: okayamaBoxStrip(440, 691)
};
var PIT_LIMIT_LINES = {
  barbagallo: { kmh: 40, start: [-358.9, 101.7], end: [-351.9, -128.1] },
  bridgehampton: { kmh: 60, start: [318, 181.1], end: [134.3, 335.1] },
  chang: { kmh: 80, start: [-615.1, 150], end: [-421.1, -211.9] },
  daytona: { kmh: 80, start: [-203.8, -422], end: [-474.2, -47.8] },
  daytona_oval: { kmh: 80, start: [-203.8, -422], end: [-474.2, -47.8] },
  grobnik: { kmh: 80, start: [201.7, -22.6], end: [-134.2, 15.5] },
  istanbul_park: { kmh: 80, start: [-437.4, 598.5], end: [-40.9, 507] },
  jeddah: { kmh: 80, start: [160.7, 833.6], end: [21.1, 423.2] },
  las_vegas: { kmh: 80, start: [300, 924.6], end: [541.3, 682.5] },
  le_mans_82: { kmh: 60, start: [-1364.2, -1299.6], end: [-1356.3, -1722.5] },
  monaco: { kmh: 60, start: [-204.9, 470.5], end: [-332.9, 201.4] },
  norisring: { kmh: 40, start: [-334.4, 64.8], end: [82, 72.4] },
  okayama: { kmh: 80, start: [441.8, 206.5], end: [136.7, 230.8] },
  okayama_drift: { kmh: 80, start: [203.3, 82], end: [-101.8, 106.3] },
  okayama_piper: { kmh: 80, start: [203.2, 81.9], end: [-101.9, 106.2] },
  oschersleben: { kmh: 50, start: [-299.1, -63.5], end: [25.9, -64.5] },
  qiddiya: { kmh: 80, start: [-161.7, -57.5], end: [469.2, 127.6] },
  riverside: { kmh: 60, start: [-325, 471.4], end: [-262.5, 176.3] },
  riverside_nascar: { kmh: 60, start: [-325, 471.3], end: [-262.4, 176.3] },
  riverside_short: { kmh: 60, start: [-182.5, 471.4], end: [-119.9, 176.4] },
  road_america: { kmh: 60, start: [510.4, -252.5], end: [513.2, 395.3] },
  road_america_moto: { kmh: 60, start: [535.1, -252.4], end: [537.9, 395.4] },
  rwanda_official: { kmh: 60, start: [616.8, 43.1], end: [226.7, -45.3] },
  rwanda_official_short: { kmh: 60, start: [616.8, 43.1], end: [226.7, -45.3] },
  sachsenring: { kmh: 80, start: [-279.7, 116], end: [-2, -64.6] },
  sachsenring_short: { kmh: 80, start: [-78.6, 110.9], end: [199.1, -69.7] },
  sebring: { kmh: 60, start: [-343.1, 295.6], end: [217.8, 293.5] },
  speedvegas: { kmh: 60, start: [151, -351.7], end: [48, -186.7] },
  spielberg: { kmh: 80, start: [377.6, 244.1], end: [95.7, 326] },
  spielberg_south: { kmh: 80, start: [214.8, 76.8], end: [-67.1, 158.7] },
  valencia: { kmh: 80, start: [-70.7, 216.1], end: [-184.7, 16.3] },
  vir: { kmh: 60, start: [-270.6, -770], end: [64.3, -916.9] },
  vir_grand_east: { kmh: 60, start: [-270.4, -770.1], end: [64.3, -916.8] },
  vir_grand_west: { kmh: 60, start: [-270.5, -770], end: [64.3, -916.8] },
  vir_north: { kmh: 60, start: [-270.6, -312.8], end: [64.3, -459.7] },
  vir_patriot: { kmh: 60, start: [128.7, -228.2], end: [22.4, -247.4] },
  vir_patriot_reverse: { kmh: 60, start: [21.4, -246.7], end: [131.2, -228.4] },
  vir_south: { kmh: 60, start: [78, 269.4], end: [-50.3, 62.3] },
  watkins_glen: { kmh: 60, start: [-335.5, -268], end: [-289.8, -759.6] },
  watkins_glen_short: { kmh: 60, start: [-335.5, -174.9], end: [-289.8, -666.4] },
  willow_springs: { kmh: 40, start: [-303.9, -302.2], end: [67.9, -45.3] }
};
function sampleKnotOffset(knots, m) {
  if (m <= knots[0][0]) return knots[0][1];
  for (let i = 1; i < knots.length; i++) {
    if (m <= knots[i][0]) {
      const [m0, o0] = knots[i - 1];
      const [m1, o1] = knots[i];
      const t = m1 > m0 ? (m - m0) / (m1 - m0) : 0;
      return o0 + (o1 - o0) * t;
    }
  }
  return knots[knots.length - 1][1];
}
var PitLaneModel = class _PitLaneModel {
  /** x, y, z per point, resampled to `STEP_M` (read-only outside: the verify script and the box visual) */
  px;
  py;
  pz;
  /** Distance along the lane at each point (m) */
  cum;
  /** Lap position at each point, unwrapped from the leave point (m) */
  lapS;
  n;
  lengthM;
  leaveM;
  rejoinM;
  limitStartM;
  limitEndM;
  limitKmh;
  boxes;
  /** Half-width of the corridor a car is in the lane within (m) */
  corridorM;
  /** ... and stays in it within, once in: out to the garages' walls (`STAY_PAST_BOX_M`) */
  stayCorridorM;
  /** Lap positions (wrapped) where the lane leaves the road and where it rejoins it */
  leaveTrackS;
  rejoinTrackS;
  /** +1 when the lane lies right of the track (its garages further right), -1 left */
  side;
  /** The side of the road a car turns off to come in: +1 right, -1 left (where the lane's first stretch leaves it) */
  entrySide;
  /** Real pit boxes from the data (else laid out here) */
  realBoxes;
  trackLen;
  constructor(args) {
    this.px = args.px;
    this.py = args.py;
    this.pz = args.pz;
    this.cum = args.cum;
    this.lapS = args.lapS;
    this.n = args.px.length;
    this.lengthM = args.cum[args.cum.length - 1];
    this.leaveM = args.leaveM;
    this.rejoinM = args.rejoinM;
    this.limitStartM = args.limitStartM;
    this.limitEndM = args.limitEndM;
    this.limitKmh = args.limitKmh;
    this.boxes = args.boxes;
    this.side = args.side;
    this.entrySide = args.entrySide;
    this.realBoxes = args.realBoxes;
    this.trackLen = args.trackLen;
    const maxBox = args.boxes.reduce((m, b) => Math.max(m, Math.abs(b.offsetM)), 0);
    this.corridorM = Math.max(5, maxBox + 2.5);
    this.stayCorridorM = Math.max(this.corridorM, maxBox + STAY_PAST_BOX_M);
    this.leaveTrackS = this.trackSAt(args.leaveM);
    this.rejoinTrackS = this.trackSAt(args.rejoinM);
  }
  /**
   * The model of a circuit's lane, or null where there is none. `track` is the built lap (its samples and projection);
   * `pitboxes` the circuit's box count (metadata) for a lane laid out here
   */
  static build(data, track, pitboxes, trackId) {
    if (!data || data.none || track.pointToPoint) return null;
    const raw = (data.centerline ?? []).filter((p) => Array.isArray(p) && p.length >= 3 && p.every(Number.isFinite));
    if (raw.length < 6) return null;
    const L = track.totalLengthM;
    const xs = [];
    const ys = [];
    const zs = [];
    xs.push(raw[0][0]);
    ys.push(raw[0][1]);
    zs.push(raw[0][2]);
    for (let i = 1; i < raw.length; i++) {
      const a = raw[i - 1];
      const b = raw[i];
      const d = Math.hypot(b[0] - a[0], b[2] - a[2]);
      if (d < 1e-6) continue;
      const k = Math.max(1, Math.ceil(d / STEP_M));
      for (let j = 1; j <= k; j++) {
        const t = j / k;
        xs.push(a[0] + (b[0] - a[0]) * t);
        ys.push(a[1] + (b[1] - a[1]) * t);
        zs.push(a[2] + (b[2] - a[2]) * t);
      }
    }
    const n = xs.length;
    if (n < 6) return null;
    const px = Float64Array.from(xs);
    const py = Float64Array.from(ys);
    const pz = Float64Array.from(zs);
    const cum = new Float64Array(n);
    for (let i = 1; i < n; i++) cum[i] = cum[i - 1] + Math.hypot(px[i] - px[i - 1], pz[i] - pz[i - 1]);
    const projS = new Float64Array(n);
    const past = new Float64Array(n);
    const lat = new Float64Array(n);
    let hintS = data.entryS;
    for (let i = 0; i < n; i++) {
      const p = track.projectWorldToTrack(px[i], pz[i], hintS);
      projS[i] = p.s;
      lat[i] = p.lateralOffset;
      past[i] = Math.abs(p.lateralOffset) - p.sample.width / 2;
      hintS = p.s;
    }
    let leaveM;
    let rejoinM;
    if (data.v === 2 && Number.isFinite(data.leaveM) && Number.isFinite(data.rejoinM)) {
      leaveM = Math.max(0, data.leaveM);
      rejoinM = Math.min(cum[n - 1], data.rejoinM);
    } else {
      let bestA = -1;
      let bestB = -1;
      let a = -1;
      for (let i = 0; i <= n; i++) {
        const off = i < n && past[i] > OFF_ROAD_M;
        if (off && a < 0) a = i;
        if (!off && a >= 0) {
          if (bestA < 0 || cum[i - 1] - cum[a] > cum[bestB] - cum[bestA]) {
            bestA = a;
            bestB = i - 1;
          }
          a = -1;
        }
      }
      if (bestA < 0) return null;
      leaveM = cum[bestA];
      rejoinM = cum[bestB];
    }
    {
      const iFrom = indexAt(cum, rejoinM);
      const iMax = indexAt(cum, Math.min(cum[n - 1], rejoinM + EXIT_ALONG_MAX_M));
      const sideAt = Math.sign(lat[iFrom]);
      let i = iFrom;
      while (i < iMax && past[i + 1] > EXIT_MERGE_PAST_M && Math.sign(lat[i + 1]) === sideAt) i++;
      if (i > iFrom) rejoinM = cum[i];
    }
    if (rejoinM - leaveM < MIN_LANE_M) return null;
    const iLeave = indexAt(cum, leaveM);
    const iRejoin = indexAt(cum, rejoinM);
    const ahead = wrapPos(projS[iRejoin] - projS[iLeave], L);
    if (ahead <= 0 || ahead > L * 0.5) return null;
    const lapS = new Float64Array(n);
    let prev = projS[iLeave];
    for (let i = iLeave; i < n; i++) {
      let s = projS[i];
      while (s < prev - L * 0.5) s += L;
      while (s > prev + L * 0.5) s -= L;
      if (s < prev) s = prev;
      lapS[i] = s;
      prev = s;
    }
    prev = projS[iLeave];
    for (let i = iLeave - 1; i >= 0; i--) {
      let s = projS[i];
      while (s < prev - L * 0.5) s += L;
      while (s > prev + L * 0.5) s -= L;
      if (s > prev) s = prev;
      lapS[i] = s;
      prev = s;
    }
    const good = new Uint8Array(n);
    for (let i = iLeave; i <= iRejoin; i++) {
      const j = Math.min(n - 1, i + 1);
      const dl = cum[j] - cum[i];
      const ds = lapS[j] - lapS[i];
      const own = Math.abs(wrapHalf(projS[i] - lapS[i], L)) < 0.5;
      good[i] = own && (j === i || ds >= MIN_RATE * dl && ds <= MAX_RATE * dl) ? 1 : 0;
    }
    good[iLeave] = 1;
    good[iRejoin] = 1;
    let last = iLeave;
    for (let i = iLeave + 1; i <= iRejoin; i++) {
      if (!good[i]) continue;
      if (i - last > 1) {
        for (let k = last + 1; k < i; k++) {
          const t = (cum[k] - cum[last]) / Math.max(1e-6, cum[i] - cum[last]);
          lapS[k] = lapS[last] + (lapS[i] - lapS[last]) * t;
        }
      }
      last = i;
    }
    let sideSum = 0;
    for (let i = iLeave; i <= iRejoin; i++) sideSum += Math.sign(lat[i]);
    const side = sideSum >= 0 ? 1 : -1;
    let entrySum = 0;
    for (let i = iLeave; i <= iRejoin && cum[i] - leaveM <= ENTRY_SIDE_M; i++) entrySum += Math.sign(lat[i]) * Math.max(0, past[i]);
    const entrySide = entrySum > 0 ? 1 : entrySum < 0 ? -1 : side;
    let limitStartM = data.v === 2 && Number.isFinite(data.limitStartM) ? Math.max(leaveM, data.limitStartM) : leaveM + LIMIT_INSET_M;
    let limitEndM = data.v === 2 && Number.isFinite(data.limitEndM) ? Math.min(rejoinM, data.limitEndM) : rejoinM - LIMIT_INSET_M;
    let limitKmh = Number.isFinite(data.limitKmh) && data.limitKmh >= 30 && data.limitKmh <= 120 ? data.limitKmh : PIT_LIMIT_KMH_DEFAULT;
    const shape = { px, py, pz, cum, n };
    const lines = trackId ? PIT_LIMIT_LINES[trackId] : void 0;
    if (lines?.start && lines.end) {
      const a = projectPolyline(shape, lines.start[0], lines.start[1], 0, n - 1);
      const b = projectPolyline(shape, lines.end[0], lines.end[1], 0, n - 1);
      const startM = Math.max(leaveM, a.laneM);
      const endM = Math.min(rejoinM, b.laneM);
      if (a.distM < LIMIT_LINE_MAX_DIST_M && b.distM < LIMIT_LINE_MAX_DIST_M && endM - startM >= MIN_LANE_M / 2) {
        limitStartM = startM;
        limitEndM = endM;
      }
    }
    if (lines && lines.kmh >= 30 && lines.kmh <= 120) limitKmh = lines.kmh;
    let boxes = [];
    const realBoxes = Array.isArray(data.boxes) && data.boxes.length > 0;
    if (realBoxes) {
      for (const b of data.boxes) {
        if (!Array.isArray(b) || b.length < 4 || !b.every(Number.isFinite)) continue;
        const pr = projectPolyline(shape, b[0], b[2], 0, n - 1);
        if (pr.laneM < limitStartM || pr.laneM > limitEndM) continue;
        boxes.push({ index: 0, x: b[0], y: b[1], z: b[2], yawRad: b[3], laneM: pr.laneM, offsetM: pr.offsetM });
      }
      boxes.sort((a, b) => a.laneM - b.laneM);
    }
    if (boxes.length < 4) {
      boxes = layOutBoxes(shape, limitStartM, limitEndM, side, pitboxes, trackId ? PIT_BOX_STRIP_OVERRIDES[trackId] : void 0);
    }
    boxes.forEach((b, i) => b.index = i);
    return new _PitLaneModel({
      px,
      py,
      pz,
      cum,
      lapS,
      leaveM,
      rejoinM,
      limitStartM,
      limitEndM,
      limitKmh,
      boxes,
      side,
      entrySide,
      realBoxes: realBoxes && boxes.length >= 4,
      trackLen: L
    });
  }
  /** Lap position (wrapped) at `laneM` along the lane */
  trackSAt(laneM) {
    const i = indexAt(this.cum, laneM);
    const j = Math.min(this.n - 1, i + 1);
    const span = this.cum[j] - this.cum[i];
    const t = span > 1e-6 ? (laneM - this.cum[i]) / span : 0;
    const s = this.lapS[i] + (this.lapS[j] - this.lapS[i]) * Math.max(0, Math.min(1, t));
    return wrapPos(s, this.trackLen);
  }
  /** The lane's centreline and direction at `laneM` */
  pointAt(laneM, out = { x: 0, y: 0, z: 0, tx: 0, tz: 1 }) {
    const m = Math.max(0, Math.min(this.lengthM, laneM));
    const i = Math.min(this.n - 2, indexAt(this.cum, m));
    const j = i + 1;
    const span = this.cum[j] - this.cum[i];
    const t = span > 1e-6 ? (m - this.cum[i]) / span : 0;
    out.x = this.px[i] + (this.px[j] - this.px[i]) * t;
    out.y = this.py[i] + (this.py[j] - this.py[i]) * t;
    out.z = this.pz[i] + (this.pz[j] - this.pz[i]) * t;
    const dx = this.px[j] - this.px[i];
    const dz = this.pz[j] - this.pz[i];
    const d = Math.hypot(dx, dz) || 1;
    out.tx = dx / d;
    out.tz = dz / d;
    return out;
  }
  /**
   * Where a car is in the lane, or null when it is not: on the road (`offRoadM` = how far past the road edge it is,
   * negative on the road; a car already in the lane, `staying`, is on the road only well inside its edge), outside the
   * lane's corridor, or before the leave / past the rejoin point
   */
  locate(x, z, offRoadM, staying = false) {
    const onRoad = offRoadM < (staying ? STAY_OFF_ROAD_M : JOIN_OFF_ROAD_M);
    if (onRoad && !staying) return null;
    const lo = indexAt(this.cum, Math.max(0, this.leaveM - END_SLACK_M - 60));
    const hi = indexAt(this.cum, Math.min(this.lengthM, this.rejoinM + END_SLACK_M + 60)) + 1;
    const pr = projectPolyline(this, x, z, lo, Math.min(this.n - 1, hi));
    if (onRoad && !(pr.laneM > this.limitEndM && pr.laneM <= this.rejoinM && Math.abs(pr.offsetM) <= EXIT_ROAD_KEEP_M)) return null;
    const corridor = staying ? this.stayCorridorM : this.corridorM;
    if (Math.abs(pr.offsetM) > corridor || pr.distM > corridor) return null;
    if (pr.laneM < this.leaveM - END_SLACK_M || pr.laneM > this.rejoinM + END_SLACK_M) return null;
    return {
      laneM: pr.laneM,
      offsetM: pr.offsetM,
      trackS: this.trackSAt(pr.laneM),
      inLimitZone: pr.laneM >= this.limitStartM && pr.laneM <= this.limitEndM
    };
  }
  /** The nearest point of the lane, up to `maxM` along it, to `x`/`z`: along it and sideways from it (m, + right) */
  nearestLaneM(x, z, maxM = this.lengthM) {
    const pr = projectPolyline(this, x, z, 0, Math.min(this.n - 1, indexAt(this.cum, maxM) + 1));
    return { laneM: pr.laneM, offsetM: pr.offsetM };
  }
  /** Whether the lap position `s` is in the stretch of the lap the lane runs beside (with a margin, m) */
  besideLap(s, marginM = 60) {
    const span = wrapPos(this.rejoinTrackS - this.leaveTrackS, this.trackLen);
    return wrapPos(s - this.leaveTrackS + marginM, this.trackLen) <= span + 2 * marginM;
  }
  /**
   * Metres along the lap from `s` to where the lane leaves the road: positive before it, negative past it (within half
   * a lap either way)
   */
  toEntryM(s) {
    return wrapHalf(this.leaveTrackS - s, this.trackLen);
  }
  /** Whether lap position `s` is where a car turns into the lane (from 60 m before the leave point to 150 m after it) */
  nearEntry(s) {
    const d = wrapPos(s - this.leaveTrackS + 60, this.trackLen);
    return d <= 210;
  }
  /**
   * Whether a car at `x`/`z` (lap position `lapS`, `lateralM` off the lap's centreline, + right) is on the way into the
   * lane but not yet in it: beside the lane's first stretch, from where the stored lane starts on the road to where a car
   * joins it, within its corridor, on its side of the road. The pit entry road there is the start of a pit visit
   */
  onEntryRoad(x, z, lapS, lateralM) {
    if (Math.sign(lateralM) !== this.side) return false;
    const endM = Math.min(this.leaveM + ENTRY_REGION_M, (this.leaveM + this.rejoinM) / 2);
    const pr = projectPolyline(this, x, z, 0, Math.min(this.n - 1, indexAt(this.cum, endM) + 1));
    if (pr.distM > this.corridorM || pr.laneM > endM) return false;
    const from = this.trackSAt(0);
    return wrapPos(lapS - from + 20, this.trackLen) <= wrapPos(this.trackSAt(endM) - from, this.trackLen) + 40;
  }
  /** Lap position (m, wrapped) where a car still on the road turns into the lane: the leave point less `beforeM` */
  entryTrackS(beforeM = 0) {
    return wrapPos(this.leaveTrackS - beforeM, this.trackLen);
  }
};
var ENTRY_REGION_M = 90;
var PitLaneTracker = class {
  constructor(lane) {
    this.lane = lane;
  }
  lane;
  spot = null;
  /**
   * `offRoadM`: how far past the road edge the car is (m, negative on the road); `lapS`: its lap position on the road's
   * projection. A car joins only where the lane leaves the road: Monaco's lane runs beside the lap twice more (behind the
   * barriers at the Swimming Pool), and a car off the road there is not in it
   */
  update(x, z, offRoadM, lapS, anywhere = false) {
    const at = this.lane.locate(x, z, offRoadM, this.spot !== null);
    if (!this.spot) {
      if (at && (anywhere || at.laneM <= this.lane.leaveM + ENTRY_REGION_M && this.lane.nearEntry(lapS))) this.spot = at;
      return this.spot;
    }
    this.spot = at;
    return at;
  }
  /** Put the car in the lane at `laneM` (an AI car driven down it) */
  place(laneM, offsetM) {
    const spot = {
      laneM,
      offsetM,
      trackS: this.lane.trackSAt(laneM),
      inLimitZone: laneM >= this.lane.limitStartM && laneM <= this.lane.limitEndM
    };
    this.spot = spot;
    return spot;
  }
  reset() {
    this.spot = null;
  }
};
function projectPolyline(shape, x, z, lo, hi) {
  let best = Infinity;
  let bestM = 0;
  let bestOff = 0;
  let bestI = lo;
  for (let i = Math.max(0, lo); i < Math.min(hi, shape.px.length - 1); i++) {
    const ax = shape.px[i];
    const az = shape.pz[i];
    const bx = shape.px[i + 1];
    const bz = shape.pz[i + 1];
    const abx = bx - ax;
    const abz = bz - az;
    const l2 = abx * abx + abz * abz;
    if (l2 < 1e-9) continue;
    const u = Math.max(0, Math.min(1, ((x - ax) * abx + (z - az) * abz) / l2));
    const cx = ax + abx * u;
    const cz = az + abz * u;
    const dx = x - cx;
    const dz = z - cz;
    const d2 = dx * dx + dz * dz;
    if (d2 < best) {
      best = d2;
      const l = Math.sqrt(l2);
      bestM = shape.cum[i] + u * l;
      bestOff = (dx * -abz + dz * abx) / l;
      bestI = i;
    }
  }
  return { laneM: bestM, offsetM: bestOff, distM: Math.sqrt(best), index: bestI };
}
function layOutBoxes(shape, limitStartM, limitEndM, side, pitboxes, override) {
  const a = override ? Math.max(limitStartM, override.startM) : limitStartM + BOX_MARGIN_M;
  const b = override ? Math.min(limitEndM, override.endM) : limitEndM - BOX_MARGIN_M;
  const span = Math.max(0, b - a);
  const want = Math.max(10, Math.min(40, Math.round(pitboxes ?? 20)));
  const count = Math.max(1, Math.min(want, Math.floor(span / BOX_SPACING_M) + 1));
  const step = count > 1 ? span / (count - 1) : 0;
  const mid = count > 1 ? a : (a + b) / 2;
  const out = [];
  for (let k = 0; k < count; k++) {
    const m = mid + step * k;
    const i = Math.min(shape.n - 2, indexAt(shape.cum, m));
    const j = i + 1;
    const segL = shape.cum[j] - shape.cum[i] || 1;
    const t = (m - shape.cum[i]) / segL;
    const tx = (shape.px[j] - shape.px[i]) / segL;
    const tz = (shape.pz[j] - shape.pz[i]) / segL;
    const rx = -tz;
    const rz = tx;
    const off = override ? sampleKnotOffset(override.offsetKnots, m) : BOX_OFFSET_M * side;
    out.push({
      index: k,
      x: shape.px[i] + (shape.px[j] - shape.px[i]) * t + rx * off,
      y: shape.py[i] + (shape.py[j] - shape.py[i]) * t,
      z: shape.pz[i] + (shape.pz[j] - shape.pz[i]) * t + rz * off,
      yawRad: Math.atan2(tx, tz),
      laneM: m,
      offsetM: off
    });
  }
  return out;
}
function indexAt(cum, m) {
  let lo = 0;
  let hi = cum.length - 1;
  if (m <= cum[0]) return 0;
  if (m >= cum[hi]) return hi;
  while (hi - lo > 1) {
    const mid = lo + hi >> 1;
    if (cum[mid] <= m) lo = mid;
    else hi = mid;
  }
  return lo;
}
function wrapPos(s, L) {
  return L > 0 ? (s % L + L) % L : s;
}
function wrapHalf(d, L) {
  const w = wrapPos(d, L);
  return w > L / 2 ? w - L : w;
}

// src/lib/sim/lut.ts
var Lut = class {
  xs;
  ys;
  slopes;
  constructor(points) {
    if (points.length === 0) {
      throw new Error("Lut requires at least one point");
    }
    const sorted = [...points].sort((a, b) => a[0] - b[0]);
    const n = sorted.length;
    this.xs = new Float64Array(n);
    this.ys = new Float64Array(n);
    this.slopes = new Float64Array(Math.max(1, n - 1));
    for (let i = 0; i < n; i++) {
      this.xs[i] = sorted[i][0];
      this.ys[i] = sorted[i][1];
    }
    for (let i = 0; i < n - 1; i++) {
      const dx = this.xs[i + 1] - this.xs[i];
      this.slopes[i] = dx !== 0 ? (this.ys[i + 1] - this.ys[i]) / dx : 0;
    }
  }
  get minX() {
    return this.xs[0];
  }
  get maxX() {
    return this.xs[this.xs.length - 1];
  }
  /** Maximum Y value in the table (e.g. peak of a torque curve). */
  get maxY() {
    let m = -Infinity;
    for (let i = 0; i < this.ys.length; i++) m = Math.max(m, this.ys[i]);
    return m;
  }
  evaluate(x) {
    const xs = this.xs;
    const ys = this.ys;
    const n = xs.length;
    if (n === 1 || x <= xs[0]) return ys[0];
    if (x >= xs[n - 1]) return ys[n - 1];
    let lo = 0;
    let hi = n - 1;
    while (hi - lo > 1) {
      const mid = lo + hi >> 1;
      if (xs[mid] <= x) lo = mid;
      else hi = mid;
    }
    return ys[lo] + (x - xs[lo]) * this.slopes[lo];
  }
};

// src/lib/sim/f12026-car/ers-2026.ts
var F1_2026_ERS = {
  /** C5.2.7: the ERS-K's DC power, either way (W) */
  maxDcW: 35e4,
  /** C5.2.11: MGU-K torque at the crank (Nm) */
  maxTorqueNm: 500,
  /** C5.2.9: the store's charge window (J) */
  storeJ: 4e6,
  /** C5.2.10: recharge a lap (J), and Overtake's extra on a race lap (C5.2.10 iii, B7.2.1 b v) */
  rechargePerLapJ: 85e5,
  overtakeRechargeJ: 5e5,
  /** C5.2.21: mechanical power per watt of DC power */
  mechPerDc: 0.97,
  /** C5.2.12: deployment from a standing start (km/h) */
  standingStartKmh: 50,
  /** C5.12.4: the drop in the driver's maximum demand as a power-limited period starts (W) */
  limitStepW: 15e4,
  /** C5.12.4: how long the initial drop stays fixed before ramping down (s) */
  limitHoldS: 1,
  /** C5.12.6 b: the ERS-K power's rate of drop after it (W/s); 50 kW/s where the FIA finds over 3.5 km power-limited */
  limitRateWps: 1e5,
  /** C5.12.7: the rate holds only while the ERS-K's power is over this (W) and the car over this speed (km/h) */
  limitFreeBelowW: 1e5,
  limitFreeBelowKmh: 210
};
var SUPERCLIP_DC_W = 35e4;
var SUPERCLIP_RAMP_WPS = 54e4;
var BOOST_RAMP_WPS = 2e6;
var DEPLOY_THROTTLE_START = 0.6;
var CUT_ENERGY_MARGIN_J = 2e4;
var SUPERCLIP_ENTRY_KMH = 245;
var BOOST_RACE_FLOOR_W = 15e4;
var PENDING_THROTTLE = 0.98;
var PENDING_S = 1;
var FLAT_OUT = 0.95;
function maxSafeDeployW(energyJ, rateWps = F1_2026_ERS.limitRateWps) {
  if (energyJ <= CUT_ENERGY_MARGIN_J) return 0;
  const R = F1_2026_ERS;
  const p0 = R.limitFreeBelowW;
  return Math.min(R.maxDcW, Math.sqrt(p0 * p0 + 2 * rateWps * (energyJ - CUT_ENERGY_MARGIN_J)));
}
function ersKDeployLimitW(speedKmh, overtake, curves = "base", alt1 = false) {
  const v = Math.max(0, speedKmh);
  let kw;
  if (curves === "rev1") {
    if (overtake) kw = v >= 310 ? 0 : v >= 300 ? 4650 - 15 * v : 750 - 2 * v;
    else kw = v >= 300 ? 0 : 1050 - 3.5 * v;
  } else if (overtake) kw = v >= 355 ? 0 : 7100 - 20 * v;
  else if (alt1) {
    kw = v >= 345 ? 0 : v >= 340 ? 6900 - 20 * v : v >= 310 ? 1800 - 5 * v : 250;
  } else if (v >= 345) kw = 0;
  else if (v >= 340) kw = 6900 - 20 * v;
  else kw = 1800 - 5 * v;
  return Math.max(0, Math.min(F1_2026_ERS.maxDcW, kw * 1e3));
}
function ersValueSPerMJ(speedMs, toBrakeM, massKg) {
  if (!Number.isFinite(toBrakeM)) return Number.POSITIVE_INFINITY;
  const v = Math.max(5, speedMs);
  return 1e6 * Math.max(0, toBrakeM) / (massKg * v * v * v);
}
var Ers2026Control = class {
  /** The control unit's own deployment ceiling (DC W): what its cuts have left of the motor */
  levelW = 0;
  /** Flat out above 210 km/h (in either Power Limited Pending or Power Limited) */
  inPeriod = false;
  /** Power has been reduced below full demand or superclipping is active inside this period */
  limited = false;
  /** Remaining mandatory 1 s fixed hold for the Power Limited Pending (PLP) initial reduction (C5.12.4) */
  holdS = 0;
  /** Whether the previous step was flat out (`throttle >= FLAT_OUT`), to detect entering PLP at >= 210 km/h */
  prevFlatOut = false;
  /** Harvesting flat out in this power-limited period */
  superclipping = false;
  /** Ramped superclipping harvest power (DC W, 0..SUPERCLIP_DC_W) */
  superclipW = 0;
  /** Latched when speed drops below 210 km/h during superclipping, cleared on lift/reset/boost to stop 210 km/h chatter */
  superclipInhibited = false;
  /** Holding the deployment back after a standing start (C5.2.12) */
  standingStart = false;
  /** The DC power the store gave the motor last step (W, + deploy): a cut runs from it */
  lastDcW = 0;
  /** The driver's Boost held since this press, and the power it was pressed at (DC W) */
  boostHeld = false;
  boostFromW = 0;
  /** Time flat out at >= PENDING_THROTTLE (s), towards Alt 1 power-limited period */
  flatS = 0;
  /** The deployment ceiling this step, the rules' and the control unit's (DC W) */
  deployCeilingW = 0;
  /** What the motor may fill the turbo's lag with this step (DC W): the rules' limit where the management deploys */
  fillCeilingW = 0;
  /** A standing start from the grid: no deployment until 50 km/h */
  armStandingStart() {
    this.standingStart = true;
  }
  /** Standing-start 50 km/h lockout still active (C5.2.12) */
  get isStandingStart() {
    return this.standingStart;
  }
  reset() {
    this.levelW = 0;
    this.inPeriod = this.limited = this.superclipping = this.superclipInhibited = this.standingStart = this.boostHeld = this.prevFlatOut = false;
    this.holdS = this.superclipW = this.lastDcW = this.deployCeilingW = this.fillCeilingW = this.boostFromW = this.flatS = 0;
  }
  /** A step the control did not run: the driver lifting or braking, or the drive out. Any power-limited period ends */
  release() {
    this.inPeriod = this.limited = this.superclipping = this.superclipInhibited = this.prevFlatOut = false;
    this.holdS = this.superclipW = this.deployCeilingW = this.fillCeilingW = this.boostFromW = this.flatS = 0;
  }
  /** The driver's Boost under way */
  get boosting() {
    return this.boostHeld;
  }
  /** A power-limited period under way: the deployment cut or the car harvesting flat out */
  get clipping() {
    return this.limited;
  }
  /** The DC power asked for this step (W, + deploy, − harvest) */
  step(i) {
    const R = F1_2026_ERS;
    if (this.standingStart && i.speedKmh >= R.standingStartKmh) this.standingStart = false;
    const share = Math.max(0, i.share);
    const flatOut = i.throttle >= FLAT_OUT;
    const wasFlatOut = this.prevFlatOut;
    this.prevFlatOut = flatOut;
    this.flatS = i.throttle >= PENDING_THROTTLE ? this.flatS + i.h : 0;
    const alt1 = i.alt1Sector && this.flatS >= PENDING_S;
    let capW = ersKDeployLimitW(i.speedKmh, i.overtake, i.curves, alt1);
    if (i.overtake && i.overtakeShare < 1) {
      const normalW = ersKDeployLimitW(i.speedKmh, false, i.curves, alt1);
      capW = normalW + Math.max(0, i.overtakeShare) * (capW - normalW);
    }
    const fullW = R.maxDcW * share;
    const managed = !Number.isNaN(i.deployAboveSPerMJ);
    const managedCut = managed && !(i.valueSPerMJ > i.deployAboveSPerMJ);
    if (i.boost && !this.boostHeld) this.boostFromW = Math.max(0, this.lastDcW);
    else if (i.boost && !managedCut && !this.limited) this.boostFromW = Math.max(this.boostFromW, Math.max(0, this.lastDcW));
    this.boostHeld = i.boost;
    const boostRaises = this.boostHeld && !i.boostHoldOnly;
    const boostHolds = this.boostHeld && i.boostHoldOnly;
    const slow = i.speedKmh < R.limitFreeBelowKmh;
    const liftedOrSlow = !flatOut || slow;
    if (!flatOut) this.superclipInhibited = false;
    const energyJ = i.soc * R.storeJ;
    const safeW = this.standingStart ? 0 : maxSafeDeployW(energyJ, i.cutRateWps);
    let wantW = fullW;
    if (managedCut && !boostRaises) wantW = 0;
    else if (boostRaises && managedCut && i.boostCapped) wantW = Math.min(fullW, Math.max(this.boostFromW, BOOST_RACE_FLOOR_W));
    wantW = Math.min(wantW, safeW);
    const allowed = wantW > 0;
    if (liftedOrSlow || i.resetSector) {
      if (slow && flatOut && this.superclipping) this.superclipInhibited = true;
      if (i.resetSector) this.superclipInhibited = false;
      this.inPeriod = this.limited = this.superclipping = false;
      this.holdS = 0;
      this.superclipW = 0;
      this.levelW = wantW;
    } else if (boostRaises && wantW >= this.levelW - 1) {
      this.superclipInhibited = false;
      this.limited = this.superclipping = false;
      this.holdS = 0;
      this.superclipW = 0;
      this.inPeriod = true;
      this.levelW = wantW > this.levelW ? Math.min(wantW, this.levelW + BOOST_RAMP_WPS * i.h) : wantW;
    } else if (i.shifting) {
      this.inPeriod = true;
      if (wantW < this.levelW && !(boostHolds && this.levelW <= safeW + 1)) {
        this.levelW = wantW;
        this.limited = true;
        this.holdS = 0;
      }
      this.superclipping = false;
      this.superclipW = 0;
    } else if (!this.inPeriod) {
      this.inPeriod = true;
      const bigCut = i.cutStepW > R.limitStepW;
      if (!wasFlatOut && wantW < Math.min(capW * share, safeW) - 1) {
        const startW = Math.min(capW * share, safeW);
        this.levelW = Math.max(wantW, startW - i.cutStepW);
        this.limited = true;
        this.holdS = bigCut ? 0 : R.limitHoldS;
        if (this.holdS <= 0 && this.levelW < R.limitFreeBelowW) this.levelW = wantW;
      } else if (wantW < this.levelW - 1 && !(boostHolds && this.levelW <= safeW + 1)) {
        const from = Math.min(this.levelW, Math.max(0, this.lastDcW));
        this.levelW = Math.max(wantW, from - i.cutRateWps * i.h);
        if (this.levelW < R.limitFreeBelowW) this.levelW = wantW;
        this.limited = true;
        this.holdS = 0;
      } else {
        this.levelW = wantW;
      }
    } else if (boostHolds && this.levelW <= safeW + 1 && wantW < this.levelW) {
    } else if (wantW < this.levelW - 1) {
      const bigCut = i.cutStepW > R.limitStepW;
      if (!this.limited && bigCut) {
        const from = Math.min(this.levelW, Math.max(0, this.lastDcW));
        this.levelW = Math.max(wantW, from - i.cutStepW);
        if (this.levelW < R.limitFreeBelowW) this.levelW = wantW;
        this.limited = true;
        this.holdS = 0;
      } else if (this.holdS > 0 && this.levelW <= safeW + 1) {
        this.holdS = Math.max(0, this.holdS - i.h);
      } else {
        this.holdS = 0;
        const from = this.limited ? this.levelW : Math.min(this.levelW, Math.max(0, this.lastDcW));
        this.levelW = Math.max(wantW, from - i.cutRateWps * i.h);
        if (this.levelW < R.limitFreeBelowW) this.levelW = wantW;
        this.limited = true;
      }
    } else if (!this.limited) {
      this.levelW = wantW;
    }
    this.deployCeilingW = Math.min(this.levelW, capW * share);
    const fillCapW = Math.min(capW * Math.max(0, i.fillShare), safeW);
    const cappedFill = safeW < capW || boostRaises && managedCut && i.boostCapped;
    const deployPedal = boostRaises ? Math.min(1, i.throttle) : Math.max(0, Math.min(1, (i.throttle - DEPLOY_THROTTLE_START) / (1 - DEPLOY_THROTTLE_START)));
    this.fillCeilingW = allowed && !this.limited && (boostRaises || i.throttle > DEPLOY_THROTTLE_START) ? cappedFill ? Math.min(fillCapW, this.levelW) : fillCapW : this.deployCeilingW * (boostRaises || i.throttle > DEPLOY_THROTTLE_START ? 1 : 0);
    const deployW = this.deployCeilingW * deployPedal;
    if (deployW > 0) {
      this.superclipping = false;
      this.superclipW = 0;
      return deployW;
    }
    if (!liftedOrSlow && !i.shifting && managed && !boostRaises && this.levelW <= 0 && !this.superclipInhibited) {
      const minEntryKmh = i.superclipBelowSPerMJ >= 1e6 ? R.limitFreeBelowKmh : SUPERCLIP_ENTRY_KMH;
      if (!this.superclipping && !boostHolds && i.speedKmh >= minEntryKmh && i.valueSPerMJ < i.superclipBelowSPerMJ) {
        this.superclipping = this.limited = true;
      }
      if (this.superclipping && i.superclipRoomJ > 0 && i.soc < 1) {
        if (!boostHolds) {
          this.superclipW = Math.min(SUPERCLIP_DC_W, this.superclipW + SUPERCLIP_RAMP_WPS * i.h);
        }
        if (this.superclipW > 0) {
          return -Math.min(this.superclipW, i.superclipRoomJ / Math.max(i.h, 1e-6));
        }
      }
    }
    this.superclipping = false;
    this.superclipW = 0;
    return 0;
  }
};

// src/lib/sim/wet-tyres.ts
var SLICK_TRAITS = {
  dryGrip: 1,
  wetGrip: 0.54,
  clearMm: 0.42,
  treadDepthMm: 0,
  tempShiftC: 0,
  dryWearScale: 1,
  dryHeatScale: 1,
  wetWearScale: 0.5
};
var WET_TYRE_TRAITS = {
  supersoft: SLICK_TRAITS,
  soft: SLICK_TRAITS,
  medium: SLICK_TRAITS,
  hard: SLICK_TRAITS,
  // Intermediate: shallow grooves, high-silica compound for a damp or lightly wet track
  intermediate: {
    dryGrip: 0.9,
    wetGrip: 0.78,
    clearMm: 1.25,
    treadDepthMm: 2.5,
    tempShiftC: -30,
    dryWearScale: 3,
    dryHeatScale: 1.35,
    wetWearScale: 1
  },
  // Full wet (extreme wet): deep grooves and soft silica tread that clear standing water
  wet: {
    dryGrip: 0.82,
    wetGrip: 0.79,
    clearMm: 2.65,
    treadDepthMm: 5.5,
    tempShiftC: -42,
    dryWearScale: 4,
    dryHeatScale: 1.5,
    wetWearScale: 1
  }
};
var F1_RAIN_TYRE_PACK = {
  intermediate: {
    peakTempC: 75,
    thermalCurve: [
      [0, 0.9423],
      [20, 0.9645],
      [40, 0.9854],
      [60, 0.9983],
      [70, 0.9996],
      [75, 1],
      [80, 0.9996],
      [90, 0.985],
      [100, 0.97],
      [110, 0.95],
      [120, 0.92]
    ],
    wetWearScale: 1
  },
  wet: {
    peakTempC: 70,
    thermalCurve: [
      [0, 0.9423],
      [20, 0.9645],
      [40, 0.9854],
      [50, 0.9932],
      [60, 0.9983],
      [65, 0.9996],
      [70, 1],
      [75, 0.9996],
      [80, 0.9983],
      [90, 0.9932],
      [100, 0.9854],
      [120, 0.9645]
    ],
    wetWearScale: 0.7
  }
};
function f1RainTraits(kind, slickPeakC) {
  const pack = F1_RAIN_TYRE_PACK[kind];
  return { ...WET_TYRE_TRAITS[kind], tempShiftC: pack.peakTempC - slickPeakC, wetWearScale: pack.wetWearScale };
}
var NUZZI_RAIN_TYRE_DESIGN = {
  intermediate: {
    clearMm: 1.3,
    treadDepthMm: 2.5,
    dryHeatScale: 1,
    slipHeatScale: 1.722,
    hysteresisScale: 1.2,
    surfaceToCoreScale: 1,
    surfaceCoolingScale: 0.714,
    coreCoolingScale: 0.714,
    speedSensitivityScale: 1.043,
    camberGainScale: 0.978
  },
  wet: {
    clearMm: 4.14,
    treadDepthMm: 6.25,
    dryHeatScale: 1,
    slipHeatScale: 1.833,
    hysteresisScale: 1.218,
    surfaceToCoreScale: 1.4,
    surfaceCoolingScale: 0.557,
    coreCoolingScale: 0.557,
    speedSensitivityScale: 1.042,
    camberGainScale: 0.985
  }
};
var DAMP_MM = 0.08;
var WET_MM = 0.5;
var REAR_FLAP_WET_THRESHOLD = 0.25;
function isRearFlapAllowedInWet(wetness) {
  return !(wetness >= REAR_FLAP_WET_THRESHOLD);
}
function wetnessFromWater(waterMm) {
  if (!(waterMm > 0)) return 0;
  return 1 - Math.exp(-waterMm / 0.4);
}
var smoothstep = (a, b, x) => {
  const t = Math.min(1, Math.max(0, (x - a) / (b - a)));
  return t * t * (3 - 2 * t);
};
var CLEAR_REF_MS = 55.6;
function aquaplaneFactor(traits, waterMm, speedMs, wear = 0) {
  if (!(waterMm > 0)) return 1;
  const w = Math.min(1, Math.max(0, Number.isFinite(wear) ? wear : 0));
  const wearClearScale = (traits.treadDepthMm ?? 0) > 0 ? 1 - 0.55 * w : 1 - 0.2 * w;
  const capacity = Math.max(0.15, traits.clearMm * wearClearScale) * Math.pow(CLEAR_REF_MS / Math.max(12, Math.abs(speedMs)), 0.7);
  const excess = waterMm / capacity;
  return 1 - 0.8 * smoothstep(0.7, 1.8, excess);
}
function wetGripFactor(traits, waterMm, speedMs, severity = 1, wear = 0) {
  if (!(waterMm > 0) || !(severity > 0)) return 1;
  const wet = wetnessFromWater(waterMm);
  const film = 1 - (1 - traits.wetGrip) * wet;
  const slickBoundaryLoss = (traits.treadDepthMm ?? 0) === 0 ? 1 - 0.14 * smoothstep(DAMP_MM, WET_MM, waterMm) : 1;
  const deepWaterLoss = waterMm > WET_MM ? 1 - 0.14 * smoothstep(WET_MM, 2.6, waterMm) : 1;
  const full = film * slickBoundaryLoss * deepWaterLoss * aquaplaneFactor(traits, waterMm, speedMs, wear);
  return 1 - (1 - full) * Math.min(1, severity);
}
function wetPneumaticTrailScale(traits, waterMm, speedMs, wear = 0) {
  if (!(waterMm > 0)) return 1;
  const aqua = aquaplaneFactor(traits, waterMm, speedMs, wear);
  const filmShift = 1 - 0.12 * wetnessFromWater(waterMm) * ((traits.treadDepthMm ?? 0) === 0 ? 1 : 0.45);
  return Math.max(0.25, filmShift * (0.3 + 0.7 * aqua));
}
function hydrodynamicDragN(waterMm, speedMs, tyreWidthM, fzN) {
  if (!(waterMm > 0.6) || !(speedMs > 1) || !(fzN > 10)) return 0;
  const hEffM = Math.min(45e-4, (waterMm - 0.6) * 1e-3);
  const v = Math.min(95, Math.abs(speedMs));
  const rawDragN = 0.5 * 1e3 * 0.16 * Math.max(0.2, tyreWidthM) * hEffM * v * v;
  return Math.min(0.14 * fzN, rawDragN);
}
function evaluateFlashTempAndWlfGrip(traits, surfaceTempC, slipSpeedMs, fzN, wetness) {
  const w = Math.min(1, Math.max(0, Number.isFinite(wetness) ? wetness : 0));
  const vs = Math.max(0, Number.isFinite(slipSpeedMs) ? slipSpeedMs : 0);
  const loadNorm = Math.min(2.2, Math.max(0, (Number.isFinite(fzN) ? fzN : 0) / 3800));
  const quench = 1 - 0.62 * w;
  const flashDeltaC = Math.min(24, 3.2 * loadNorm * Math.sqrt(Math.min(25, vs)) * quench);
  const tEff = surfaceTempC + 0.35 * flashDeltaC;
  const tRef = 92 + traits.tempShiftC;
  const dT = Math.max(-75, Math.min(80, tEff - tRef));
  const logAt = -8.86 * dT / (101.6 + dT);
  const logFreq = logAt + Math.log10(Math.max(0.08, vs));
  const dev = logFreq - -0.35;
  const wlfRaw = Math.exp(-0.028 * dev * dev);
  const activeBlend = Math.min(1, w * 0.85);
  const viscoelasticMult = 1 + (wlfRaw * (1 + 0.035 * (flashDeltaC / 12)) - 1) * activeBlend;
  return {
    flashDeltaC,
    viscoelasticMult: Math.min(1.05, Math.max(0.84, viscoelasticMult))
  };
}
function evaluateWlfGripMultiplier(traits, surfaceTempC, slipSpeedMs, fzN, wetness) {
  if (!(wetness > 0)) return 1;
  const w = wetness > 1 ? 1 : wetness;
  const vs = slipSpeedMs > 0 ? slipSpeedMs : 0;
  const loadRaw = (fzN > 0 ? fzN : 0) / 3800;
  const loadNorm = loadRaw > 2.2 ? 2.2 : loadRaw;
  const quench = 1 - 0.62 * w;
  const flashRaw = 3.2 * loadNorm * Math.sqrt(vs < 25 ? vs : 25) * quench;
  const flashDeltaC = flashRaw > 24 ? 24 : flashRaw;
  const tEff = surfaceTempC + 0.35 * flashDeltaC;
  const tRef = 92 + traits.tempShiftC;
  let dT = tEff - tRef;
  if (dT < -75) dT = -75;
  else if (dT > 80) dT = 80;
  const logAt = -8.86 * dT / (101.6 + dT);
  const logFreq = logAt + Math.log10(vs > 0.08 ? vs : 0.08);
  const dev = logFreq + 0.35;
  const wlfRaw = Math.exp(-0.028 * dev * dev);
  const activeBlend = w * 0.85 > 1 ? 1 : w * 0.85;
  const mult = 1 + (wlfRaw * (1 + 0.035 * (flashDeltaC / 12)) - 1) * activeBlend;
  return mult < 0.84 ? 0.84 : mult > 1.05 ? 1.05 : mult;
}
function dynamicBristleRelaxationScale(fzN, fzRefN, wetness) {
  const w = Math.min(1, Math.max(0, Number.isFinite(wetness) ? wetness : 0));
  if (!(w > 0)) return 1;
  const loadRatio = Math.min(2.5, Math.max(0.35, fzN / Math.max(500, fzRefN)));
  const footprintStretch = Math.pow(loadRatio, 0.16);
  const wetAdhesiveShortening = 1 - 0.14 * w;
  return Math.min(1.22, Math.max(0.76, footprintStretch * wetAdhesiveShortening));
}
function surfaceWetMultiplier(wetFriction, wetness, severity = 1) {
  const w = Math.min(1, Math.max(0, wetness * Math.min(1, severity)));
  return 1 + (wetFriction - 1) * w;
}
function wetWearScale(traits, wetness) {
  const w = Math.min(1, Math.max(0, wetness));
  return traits.dryWearScale + (traits.wetWearScale - traits.dryWearScale) * w;
}
function wetHeatScale(traits, wetness) {
  const w = Math.min(1, Math.max(0, wetness));
  return traits.dryHeatScale + (1 - traits.dryHeatScale) * w;
}
function wetRoadCoolingWK(wetness, speedMs) {
  const w = Math.min(1, Math.max(0, wetness));
  return w * (20 + 1.6 * Math.abs(speedMs));
}
function wetExternalGasCoolingWK(wetness, speedMs) {
  const w = Math.min(1, Math.max(0, wetness));
  const transition = smoothstep(0.05, 0.45, w);
  return transition * (2.5 + 0.18 * Math.abs(speedMs));
}
function rimWetEnvironmentCoolingWK(wetness, speedMs) {
  const w = Math.min(1, Math.max(0, wetness));
  const transition = smoothstep(0.08, 0.5, w);
  return transition * (0.45 + 0.035 * Math.abs(speedMs));
}

// src/lib/sim/lc26-data.ts
function buildLc26LoadCurve(dRef, fz0, lsExp) {
  const loads = [0, 500, 1e3, 1500, 2e3, 2500, 3e3, 3500, 4e3, 4500, 5e3, 6e3, 7e3, 8e3, 9e3, 10500];
  return loads.map((fz) => {
    const ratio = Math.max(0.18, fz / fz0);
    const baseMu = dRef * Math.pow(ratio, lsExp - 1);
    const highLoadSaturation = fz > 6500 ? 1 - 0.01 * Math.pow((fz - 6500) / 3500, 1.3) : 1;
    return [fz, Number((baseMu * highLoadSaturation).toFixed(4))];
  });
}
var WEAR_PER_J_SOFT = 41e-9;
var WEAR_PER_J = {
  soft: WEAR_PER_J_SOFT,
  medium: 0.65 * WEAR_PER_J_SOFT,
  hard: 0.45 * WEAR_PER_J_SOFT
};
var CAMBER_GAIN = {
  soft: { front: 0.136, rear: 0.159 },
  medium: { front: 0.136 * (1.8115 / 1.85569), rear: 0.159 * (1.88516 / 1.93114) },
  hard: { front: 0.136 * (1.76732 / 1.85569), rear: 0.159 * (1.83918 / 1.93114) }
};
var TCURVE_SOFT = [
  [0, 0.75],
  [20, 0.8],
  [40, 0.85],
  [60, 0.9],
  [90, 0.995],
  [95, 1],
  [110, 1],
  [115, 0.995],
  [140, 0.96],
  [180, 0.94],
  [240, 0.88],
  [300, 0.6]
];
var TCURVE_MED = [
  [0, 0.75],
  [20, 0.8],
  [40, 0.85],
  [60, 0.93],
  [95, 0.99],
  [100, 1],
  [125, 1],
  [140, 0.98],
  [180, 0.95],
  [240, 0.88],
  [300, 0.7]
];
var TCURVE_HARD = [
  [0, 0.75],
  [20, 0.8],
  [40, 0.85],
  [60, 0.95],
  [100, 0.99],
  [105, 1],
  [140, 1],
  [150, 0.99],
  [180, 0.97],
  [240, 0.9],
  [300, 0.75]
];
var FRONT_COMMON = {
  width: 0.305,
  radius: 0.35975,
  rimRadius: 0.2286,
  lsExpY: 0.894284,
  lsExpX: 0.929284,
  fz0: 3930,
  frictionLimitAngleDeg: 6.71311,
  peakSlipRatio: 0.10051,
  falloffSpeed: 2,
  dcamber0: 1.2,
  dcamber1: -11,
  contactCamberC1: 1,
  contactCamberC2: 45,
  speedSensitivity: 2e-3,
  rollingResistance: 0.011,
  angularInertia: 1.15,
  relaxationLength: 0.12,
  pressureRefPsi: 23.5,
  brakeDxMod: 0.05
};
var REAR_COMMON = {
  width: 0.405,
  radius: 0.3582,
  rimRadius: 0.2286,
  // Wider 405/720-18 rear carcass has a flatter load-sensitivity curve than the 305 front so rear grip holds up
  // under combined aero + longitudinal acceleration load transfer
  lsExpY: 0.9125,
  lsExpX: 0.9445,
  fz0: 4080,
  frictionLimitAngleDeg: 6.53704,
  peakSlipRatio: 0.10051,
  falloffSpeed: 2,
  dcamber0: 1.32,
  dcamber1: -11,
  contactCamberC1: 1,
  contactCamberC2: 45,
  speedSensitivity: 2e-3,
  rollingResistance: 0.011,
  angularInertia: 1.45,
  relaxationLength: 0.14,
  pressureRefPsi: 21.5,
  brakeDxMod: 0.05
};
var LC26_SLICKS = {
  soft: {
    front: {
      ...FRONT_COMMON,
      name: "Slick Soft (S)",
      rate: 332218,
      damp: 1367.08,
      dyRef: 1.85569,
      dxRef: 1.96326,
      dyCurve: buildLc26LoadCurve(1.85569, FRONT_COMMON.fz0, FRONT_COMMON.lsExpY),
      dxCurve: buildLc26LoadCurve(1.96326, FRONT_COMMON.fz0, FRONT_COMMON.lsExpX),
      falloffLevel: 0.81,
      camberGain: CAMBER_GAIN.soft.front,
      thermalCurve: TCURVE_SOFT,
      wearPerJ: WEAR_PER_J.soft
    },
    rear: {
      ...REAR_COMMON,
      name: "Slick Soft (S)",
      rate: 364491,
      damp: 1499.88,
      dyRef: 1.93114,
      dxRef: 2.04199,
      dyCurve: buildLc26LoadCurve(1.93114, REAR_COMMON.fz0, REAR_COMMON.lsExpY),
      dxCurve: buildLc26LoadCurve(2.04199, REAR_COMMON.fz0, REAR_COMMON.lsExpX),
      falloffLevel: 0.81,
      camberGain: CAMBER_GAIN.soft.rear,
      thermalCurve: TCURVE_SOFT,
      wearPerJ: WEAR_PER_J.soft
    }
  },
  medium: {
    front: {
      ...FRONT_COMMON,
      name: "Slick Medium (M)",
      rate: 345507,
      damp: 1421.76,
      dyRef: 1.8115,
      dxRef: 1.91707,
      dyCurve: buildLc26LoadCurve(1.8115, FRONT_COMMON.fz0, FRONT_COMMON.lsExpY),
      dxCurve: buildLc26LoadCurve(1.91707, FRONT_COMMON.fz0, FRONT_COMMON.lsExpX),
      falloffLevel: 0.8,
      camberGain: CAMBER_GAIN.medium.front,
      thermalCurve: TCURVE_MED,
      wearPerJ: WEAR_PER_J.medium
    },
    rear: {
      ...REAR_COMMON,
      name: "Slick Medium (M)",
      rate: 364491,
      damp: 1499.88,
      dyRef: 1.88516,
      dxRef: 1.99395,
      dyCurve: buildLc26LoadCurve(1.88516, REAR_COMMON.fz0, REAR_COMMON.lsExpY),
      dxCurve: buildLc26LoadCurve(1.99395, REAR_COMMON.fz0, REAR_COMMON.lsExpX),
      falloffLevel: 0.8,
      camberGain: CAMBER_GAIN.medium.rear,
      thermalCurve: TCURVE_MED,
      wearPerJ: WEAR_PER_J.medium
    }
  },
  hard: {
    front: {
      ...FRONT_COMMON,
      name: "Slick Hard (H)",
      rate: 345507,
      damp: 1421.76,
      dyRef: 1.76732,
      dxRef: 1.87087,
      dyCurve: buildLc26LoadCurve(1.76732, FRONT_COMMON.fz0, FRONT_COMMON.lsExpY),
      dxCurve: buildLc26LoadCurve(1.87087, FRONT_COMMON.fz0, FRONT_COMMON.lsExpX),
      falloffLevel: 0.79,
      camberGain: CAMBER_GAIN.hard.front,
      thermalCurve: TCURVE_HARD,
      wearPerJ: WEAR_PER_J.hard
    },
    rear: {
      ...REAR_COMMON,
      name: "Slick Hard (H)",
      rate: 364491,
      damp: 1499.88,
      dyRef: 1.83918,
      dxRef: 1.9459,
      dyCurve: buildLc26LoadCurve(1.83918, REAR_COMMON.fz0, REAR_COMMON.lsExpY),
      dxCurve: buildLc26LoadCurve(1.9459, REAR_COMMON.fz0, REAR_COMMON.lsExpX),
      falloffLevel: 0.79,
      camberGain: CAMBER_GAIN.hard.rear,
      thermalCurve: TCURVE_HARD,
      wearPerJ: WEAR_PER_J.hard
    }
  }
};
function deriveLc26RainTyre(base, kind) {
  const traits = f1RainTraits(kind, 102.5);
  const k = traits.dryGrip;
  const thermalCurve = F1_RAIN_TYRE_PACK[kind].thermalCurve;
  return {
    ...base,
    name: kind === "wet" ? "Full Wet (W)" : "Intermediate (I)",
    dyRef: base.dyRef * k,
    dxRef: base.dxRef * k,
    dyCurve: base.dyCurve?.map(([fz, mu]) => [fz, Number((mu * k).toFixed(4))]),
    dxCurve: base.dxCurve?.map(([fz, mu]) => [fz, Number((mu * k).toFixed(4))]),
    frictionLimitAngleDeg: base.frictionLimitAngleDeg * (kind === "wet" ? 1.12 : 1.06),
    peakSlipRatio: base.peakSlipRatio * (kind === "wet" ? 1.12 : 1.06),
    relaxationLength: base.relaxationLength * (kind === "wet" ? 1.1 : 1.05),
    falloffLevel: Math.min(0.92, base.falloffLevel + (kind === "wet" ? 0.06 : 0.04)),
    thermalCurve,
    wearPerJ: WEAR_PER_J.medium,
    wet: traits
  };
}
var LC26_TYRES = {
  ...LC26_SLICKS,
  // It has no super soft: a super soft fits its soft, as on every car without one
  supersoft: LC26_SLICKS.soft,
  intermediate: {
    front: deriveLc26RainTyre(LC26_SLICKS.medium.front, "intermediate"),
    rear: deriveLc26RainTyre(LC26_SLICKS.medium.rear, "intermediate")
  },
  wet: {
    front: deriveLc26RainTyre(LC26_SLICKS.medium.front, "wet"),
    rear: deriveLc26RainTyre(LC26_SLICKS.medium.rear, "wet")
  }
};
var LC26_TYRE_SETUP_RANGES = {
  coldPsiRange: [14, 27],
  frontCamberRange: [-4.5, -1.5],
  rearCamberRange: [-3, -0.5]
};
var LC26_CHASSIS = {
  name: "LC26 2026",
  /** Total mass incl. driver, excluding fuel (kg) [mod] */
  totalMassKg: 768,
  /** Default race fuel (kg) [setup] */
  fuelKg: 40,
  /** Tank capacity (kg) [assumed — 110 is not in the package; cardata field 1.6 = 120 may be the tank size] */
  fuelTankKg: 110,
  /** Fuel use at full throttle (kg/s) — 2026 energy-flow limit (≈ 70 kg/h) [assumed] */
  fuelFlowKgS: 0.0194,
  /**
   * Equivalent uniform-box dimensions W×H×L (m) for the principal chassis moments of inertia. Not the car's outside
   * size: the mass sits in the tub, power unit, gearbox and wheels, well inside the 1.9 × 5.6 m envelope, so the box that
   * gives the right moments is much smaller. ≈ 930 kg·m² in yaw and 900 in pitch at race weight, the range of a modern
   * F1 car and of a 2026 reference car model; the full envelope gave twice that and made the car slow to rotate.
   * [derived]
   */
  inertiaBox: { width: 0.9, height: 0.62, length: 3.6 },
  /** Wheelbase (m) [mod] */
  wheelbase: 3.4,
  /** Static fraction of weight on the front axle (CG_LOCATION) [mod] */
  frontWeightFraction: 0.454,
  steering: {
    /** Steering-wheel lock (deg) [mod] */
    lockDeg: 270,
    /** Steering ratio [setup] */
    ratio: 14,
    /** Force feedback multiplier [mod] */
    ffbMult: 1.1,
    /** Mechanical trail (m) [assumed] */
    mechanicalTrail: 0.012,
    /** Maximum hand steering speed at the steering wheel (deg/s) [assumed — human limit] */
    maxWheelSpeedDegS: 900
  },
  front: {
    springRate: 2e5,
    progressiveRate: 25e3,
    bumpStopTravel: 0.03831,
    bumpStopRate: 25e4,
    droopTravel: 0.01031,
    damper: { bumpSlow: 1100, bumpFast: 1460, reboundSlow: 3500, reboundFast: 3850, bumpThreshold: 0.05, reboundThreshold: 0.12 },
    heaveRate: 6e4,
    heaveProgressiveRate: 15e3,
    heavePackerTravel: 0.035,
    heavePackerRate: 6e5,
    heaveDamping: 7e3,
    arbRate: 64e3,
    unsprungMassKg: 13,
    staticCamberDeg: -2.6,
    camberGainDegPerM: 4.6,
    staticToeDeg: 0.1,
    staticRideHeight: 0.044,
    track: 1.55,
    baseY: -0.072,
    hardpoints: [
      [0.68522, 0.223332, -0.0138],
      [0.64544, 0.157367, -0.3252],
      [0.6874, 0.021199, 0.0715],
      [0.64544, -0.017681, -0.3252],
      [0.12506, 0.17361, -0.0138],
      [0.0725, -0.025136, 0.0185]
    ]
  },
  rear: {
    springRate: 185e3,
    progressiveRate: 2e4,
    bumpStopTravel: 0.0466301,
    bumpStopRate: 25e4,
    droopTravel: 0.02063,
    damper: { bumpSlow: 1460, bumpFast: 2060, reboundSlow: 4990, reboundFast: 5560, bumpThreshold: 0.05, reboundThreshold: 0.12 },
    heaveRate: 5e4,
    heaveProgressiveRate: 1e4,
    heavePackerTravel: 0.016,
    heavePackerRate: 6e5,
    heaveDamping: 8e3,
    arbRate: 2e4,
    unsprungMassKg: 15,
    staticCamberDeg: -1,
    camberGainDegPerM: -12.7,
    staticToeDeg: 0.2,
    staticRideHeight: 0.06,
    track: 1.476,
    baseY: -0.074,
    hardpoints: [
      [0.66332, 0.103062, 0.342009],
      [0.738479, 0.182562, 0.079167],
      [0.69821, 0.025027, 0.052143],
      [0.74228, -0.01693, -0.212241],
      [0.119245, 0.196534, 0.06647],
      [0.09259, 0.0129, 0.052143]
    ]
  }
};
var AOA_BODY_CL = [[-10, -0.2], [0, 0], [2, 0], [5, 0], [8, 0], [10, 0.2]];
var AOA_BODY_CD = [[-10, 1], [-2, 0.488], [2, 0.478], [3, 0.48], [4, 0.49], [5, 0.51], [8, 0.59], [10, 0.68], [12, 0.69], [14, 0.71], [16, 0.73], [20, 0.75], [24, 0.94], [26, 0.96], [30, 1]];
var AOA_FRONT_CL = [[-10, 0.11], [-4, 0.53], [0, 0.68], [15, 0.9]];
var AOA_FRONT_CD = [[-20, 0.06], [-15, 0.05], [0, 0.1], [15, 0.38]];
var AOA_REAR_CL = [[-10, -0.7], [5, 0.19], [20, 1.4]];
var AOA_REAR_CD = [[-20, 0.15], [0, 0.06], [30, 0.508]];
var AOA_REAR2_CL = [[-10, -0.05], [0, 0.11], [15, 0.442]];
var AOA_REAR2_CD = [[-10, 0.9], [0, 0.02], [15, 0.181], [16, 0.188], [17, 0.193], [18, 0.195], [20, 0.21], [25, 0.26], [28, 0.28], [33, 0.3]];
var AOA_DIFF_CL = [[0, 0.8], [3, 0.86], [3.5, 0.8], [4.115, 0.393333], [5.16353, 0.128333], [10, 0]];
var AOA_DIFF_CD = [[-10, 1], [0, 0.04], [2, 0.06], [3, 0.09], [3.5, 0.1], [4, 0.11], [5, 0.14], [10, 0.35]];
var GH_FRONTWING_CL = [[0, 0.4], [0.019, 0.438], [0.0537562, 0.468], [0.134525, 0.48], [0.16825, 0.486], [0.18887, 0.483]];
var GH_FRONTWING_CD = [[0, 0.97], [5e-3, 0.99], [0.01, 0.994], [0.02, 0.998], [0.03, 1], [0.04, 1.002], [0.05, 1.004], [0.06, 1.006]];
var GH_FLOOR_CL = [[0, 0], [0.016, 0.15], [0.02, 0.39], [0.033, 0.815], [0.0436075, 0.787], [0.05, 0.59], [0.08, 0.48], [0.1, 0.3]];
var GH_FLOOR_CD = [[0, 0.97], [5e-3, 0.99], [0.01, 0.994], [0.016, 0.9967], [0.02, 0.998], [0.03, 1], [0.033, 1.0006], [0.04, 1.002], [0.045, 1.003], [0.05, 1.004], [0.06, 1.006], [0.08, 1.0085], [0.1, 1.01]];
var GH_DIFF_REAR_CL = [[0, 0.63], [6e-3, 0.79], [0.0124, 0.91], [0.02, 1], [0.035, 0.9929], [0.0479683, 0.972767], [0.0570862, 0.92495], [0.0717542, 0.7287], [0.0943508, 0.493], [0.12, 0.388], [0.14668, 0.327], [0.205, 0.274], [0.4, 0.14]];
var GH_DIFF_REAR_CD = [[0, 1], [0.012, 1], [0.0124, 1], [0.02, 0.7], [0.035, 0.6], [0.06, 0.6], [0.0688562, 0.53], [0.0737, 0.45], [0.08, 0.28], [0.0944, 0.18], [0.12, 0.09], [0.1467, 0.04], [0.205, 0.03], [0.4, 0.03]];
var LC26_WINGS = [
  { name: "BODY", chord: 1, span: 1.366, position: [0, 0.15, -0.08], aoaCl: AOA_BODY_CL, aoaCd: AOA_BODY_CD, clGain: 0.9, cdGain: 0.5, angleDeg: 3.5, xModeAngleDeg: 3.5, yawClGain: -0.2 },
  { name: "FRONT_L", chord: 1, span: 0.42, position: [-0.56, -0.09, 2.9], aoaCl: AOA_FRONT_CL, aoaCd: AOA_FRONT_CD, ghCl: GH_FRONTWING_CL, ghCd: GH_FRONTWING_CD, clGain: 3.3, cdGain: 1.25, angleDeg: 6, xModeAngleDeg: -2, yawClGain: -0.571 },
  { name: "FRONT_R", chord: 1, span: 0.42, position: [0.56, -0.09, 2.9], aoaCl: AOA_FRONT_CL, aoaCd: AOA_FRONT_CD, ghCl: GH_FRONTWING_CL, ghCd: GH_FRONTWING_CD, clGain: 3.3, cdGain: 1.25, angleDeg: 6, xModeAngleDeg: -2, yawClGain: -0.571 },
  { name: "REAR", chord: 0.45, span: 2, position: [0, 0.55, -1.7], aoaCl: AOA_REAR_CL, aoaCd: AOA_REAR_CD, clGain: 0.7, cdGain: 1.5, angleDeg: 12, xModeAngleDeg: 12, yawClGain: -1.5 },
  { name: "DRS", chord: 1, span: 1.366, position: [0, 0.59, -1.8], aoaCl: AOA_REAR2_CL, aoaCd: AOA_REAR2_CD, clGain: 0.98, cdGain: 1.7, angleDeg: 17, xModeAngleDeg: 0, yawClGain: -1 },
  { name: "DIFFUSER_RL", chord: 1, span: 0.683, position: [-0.3423, -0.226, -1.57], aoaCl: AOA_DIFF_CL, aoaCd: AOA_DIFF_CD, ghCl: GH_DIFF_REAR_CL, ghCd: GH_DIFF_REAR_CD, clGain: 0.54, cdGain: 0.55, angleDeg: 3.5, xModeAngleDeg: 3.5, yawClGain: -1 },
  { name: "DIFFUSER_RR", chord: 1, span: 0.683, position: [0.3423, -0.226, -1.57], aoaCl: AOA_DIFF_CL, aoaCd: AOA_DIFF_CD, ghCl: GH_DIFF_REAR_CL, ghCd: GH_DIFF_REAR_CD, clGain: 0.54, cdGain: 0.55, angleDeg: 3.5, xModeAngleDeg: 3.5, yawClGain: -1 },
  { name: "FLOOR_FL", chord: 2.5, span: 0.35, position: [0.31, -0.233, 0], aoaCl: AOA_DIFF_CL, aoaCd: AOA_DIFF_CD, ghCl: GH_FLOOR_CL, ghCd: GH_FLOOR_CD, clGain: 1.54, cdGain: 0.83, angleDeg: 3.5, xModeAngleDeg: 3.5, yawClGain: -0.07 },
  { name: "FLOOR_FLL", chord: 2.5, span: 0.35, position: [0.66, -0.233, 0], aoaCl: AOA_DIFF_CL, aoaCd: AOA_DIFF_CD, ghCl: GH_FLOOR_CL, ghCd: GH_FLOOR_CD, clGain: 0.77, cdGain: 0.83, angleDeg: 3.5, xModeAngleDeg: 3.5, yawClGain: -0.07 },
  { name: "FLOOR_FRR", chord: 2.5, span: 0.35, position: [-0.66, -0.233, 0], aoaCl: AOA_DIFF_CL, aoaCd: AOA_DIFF_CD, ghCl: GH_FLOOR_CL, ghCd: GH_FLOOR_CD, clGain: 0.77, cdGain: 0.83, angleDeg: 3.5, xModeAngleDeg: 3.5, yawClGain: -0.07 },
  { name: "FLOOR_FR", chord: 2.5, span: 0.35, position: [-0.31, -0.233, 0], aoaCl: AOA_DIFF_CL, aoaCd: AOA_DIFF_CD, ghCl: GH_FLOOR_CL, ghCd: GH_FLOOR_CD, clGain: 1.54, cdGain: 0.83, angleDeg: 3.5, xModeAngleDeg: 3.5, yawClGain: -0.07 }
];
var LC26_ACTIVE_AERO_TRANSITION_S = 0.2;
var LC26_ENGINE = {
  /** Crank + flywheel inertia (kg·m²) [mod] */
  inertia: 0.05,
  /** Idle speed held by the anti-stall (rpm) [assumed — mod clutch engages 4000→5500 rpm] */
  idleRpm: 4e3,
  /** Rev limiter (rpm) [mod] */
  limiterRpm: 12500,
  /** Absolute maximum rpm (rpm) [mod] */
  maxRpm: 15500,
  /** Naturally-aspirated torque curve, multiplied by (1 + boost) (rpm → Nm) [mod: header_power.curve] */
  torqueCurve: [
    [0, 105.6],
    [1e3, 105.6],
    [1500, 105.6],
    [2e3, 105.6],
    [2743.31, 107.36],
    [3250.74, 109.12],
    [3742.32, 110.88],
    [4107.04, 110.88],
    [4500, 115.28],
    [4884.04, 120.56],
    [5296.33, 128.48],
    [5740.34, 129.36],
    [6358.77, 129.36],
    [6961.35, 132],
    [7452.92, 133.76],
    [8023.79, 134.64],
    [8499.5, 137.28],
    [9165.51, 139.04],
    [11528.2, 140.8],
    [11972.2, 139.92],
    [12500, 140.8],
    [13082.3, 136.4],
    [13558, 140.8],
    [14033.7, 127.6],
    [14500, 123.2],
    [15e3, 105.6],
    [15500, 52.8],
    [16e3, 0]
  ],
  /** Closed-throttle engine braking torque (rpm → Nm, negative = braking) [mod: coast_smooth.curve] */
  coastCurve: [
    [0, 0],
    [3e3, -0.539419],
    [15e3, -30]
  ],
  /** Turbo boost target vs rpm (bar, controller override) [mod: ctrl_turbo0controller_0.curve] */
  boostCurve: [
    [0, 0],
    [4e3, 0],
    [4500, 0.9],
    [5500, 1.6],
    [6e3, 1.8],
    [7e3, 2.2],
    [10500, 2.2],
    [12e3, 2],
    [13e3, 1.5],
    [17e3, 1]
  ],
  /** Turbo spool / decay time constants (s) [assumed — no MGU-H in 2026] */
  turboSpoolTauS: 0.32,
  turboDecayTauS: 0.18
};
var LC26_ERS = {
  /** MGU-K deploy torque at the crank (rpm → Nm) [mod: ers_kinetic_torque.curve] */
  kineticTorque: [
    [500, 654],
    [5730, 654],
    [6e3, 654],
    [6500, 610],
    [7e3, 543],
    [7500, 547],
    [8e3, 494],
    [8500, 445],
    [9e3, 448],
    [9500, 433],
    [1e4, 390],
    [10500, 385],
    [11e3, 370],
    [11500, 363],
    [12e3, 360],
    [12500, 358],
    [13e3, 348],
    [13500, 322],
    [14e3, 300],
    [14500, 285],
    [15e3, 272],
    [15500, 241],
    [16e3, 0]
  ],
  /** MGU-K maximum electrical power (W) — FIA 2026 [regulation] */
  maxPowerW: 35e4,
  /** Usable state-of-charge window (J) — FIA 2026 [regulation] */
  batteryJ: 4e6,
  /** Round-trip efficiency on harvest [assumed] */
  harvestEfficiency: 0.9,
  /**
   * Lift-off (no brake) harvest is limited at the rear axle like an engine-braking map, so a
   * full 350 kW coast harvest can't lock the rear wheels in low gears (≈0.3 g at the rear) [assumed]
   */
  coastHarvestMaxAxleTorqueNm: 900,
  /** Per-gear MGU-K torque clipping ceiling (1st = 33.3 %, 2nd = 66.6 %, 3rd = 90.0 %, 4th–8th = 100 %) [ref_ers_gear.lut] */
  deployVsGear: [
    [0, 0],
    [1, 0.333],
    [2, 0.666],
    [3, 0.9],
    [4, 1],
    [8, 1]
  ],
  /** Per-mode controller LUTs (throttle 0..1, speed km/h, gear, SoC 0..1) [mod: data/kers/<mode>/*.curve] */
  modes: {
    RAC: {
      throttle: [[0.02, 0], [0.2, 0], [1, 0.8]],
      speed: [[0, 0], [100, 0], [120, 0.75], [160, 1], [260, 1], [270, 1], [300, 0.75], [310, 0.2], [320, 0], [340, 0]],
      gear: [[0, 0], [1, 0.333], [2, 0.666], [3, 0.9], [4, 0.95], [5, 1], [6, 1], [7, 0.85], [8, 0.6]],
      soc: [[0.15, 0], [0.2, 0.5], [0.3, 1], [1, 1]],
      // The mod's RAC throttle_coast curve multiplies a zero throttle term, so RAC barely
      // harvests on lift-off (that is the LIC mode's job) [mod: race/ers_controller_throttle_coast_rac]
      coastHarvest: 0.1
    },
    BAL: {
      throttle: [[0, 0], [0.02, 0], [1, 2]],
      speed: [[0, 0], [100, 0], [120, 0.5], [160, 1], [340, 1]],
      gear: [[0, 0], [1, 0.333], [2, 0.666], [3, 0.9], [4, 1], [8, 1]],
      soc: [[0.4, 1], [1, 1]],
      coastHarvest: 0.035
    },
    PSH: {
      throttle: [[0, 0], [0.02, 0], [0.4, -1], [0.6, 1], [1, 1]],
      speed: [[0, 0], [100, 0], [120, 0.5], [160, 1], [290, 1], [310, 0.5], [320, 0.3], [330, 0.2], [340, 0.1]],
      gear: [[0, 0], [1, 0.333], [2, 0.666], [3, 0.9], [4, 1], [5, 1], [6, 1], [7, 1], [8, 1]],
      soc: [[0.4, 1], [1, 1]],
      coastHarvest: 1
    },
    CHR: {
      throttle: [[0, 0], [0.02, 0], [0.8, -1.5], [1, -0.7]],
      speed: [[0, 0], [100, 0], [120, 0.5], [160, 1], [250, 1], [260, 0], [340, 0]],
      gear: [[0, 0], [1, 0.333], [2, 0.666], [3, 0.9], [4, 1], [8, 1]],
      soc: [[0.75, 1], [1, 1]],
      coastHarvest: 1
    }
  }
};
function mgukDeployCapW(speedKmh, overrideActive) {
  return ersKDeployLimitW(speedKmh, overrideActive);
}
var LC26_DRIVETRAIN = {
  /** Forward gear ratios 1..8 [mod] */
  gearRatios: [2.9688, 2.3978, 2.0334, 1.7155, 1.48, 1.28, 1.1111, 0.9667],
  reverseRatio: -4.5,
  /** Final drive [mod] */
  finalDrive: 4.75,
  /** Seamless shift durations (s) [mod] */
  upshiftTimeS: 0.015,
  downshiftTimeS: 0.02,
  /** Auto-shifter thresholds (rpm) [mod] */
  autoUpshiftRpm: 12200,
  autoDownshiftRpm: 8e3,
  /** Gearbox + driveshaft inertia on the engine side (kg·m²) [mod] */
  gearboxInertia: 0.01,
  /** Driveline efficiency [assumed] */
  efficiency: 0.95,
  /** Clutch capacity (Nm) and launch auto-clutch rpm window [mod] */
  clutchMaxTorqueNm: 1600,
  autoClutchStartRpm: 4e3,
  autoClutchFullRpm: 5500,
  /** Engine speed the auto-clutch holds off the line at full pedal (rpm) [assumed: typical F1 launch] */
  launchRpm: 10500,
  /**
   * Seconds over which the auto-clutch lets the launch rpm down to its anti-stall window once the car rolls, as a
   * driver easing the paddle out: the engine dips to meet the road instead of sitting at the launch rpm with the clutch
   * slipping through all of first gear [assumed]
   */
  launchReleaseS: 1,
  /**
   * Limited-slip differential [setup: default setup power 0.20 / coast 0.10 / preload 45 Nm; field
   * order inferred from the setup limits 0–0.5 / 0–0.5 / 0–150 Nm. The drivetrain base is 0.15 / 0.3 / 150]
   */
  diffPreloadNm: 45,
  diffPowerLock: 0.2,
  diffCoastLock: 0.1
};
var LC26_BRAKES = {
  /** Max brake torque per wheel scaled by share (MAX_TORQUE) (Nm) [mod] */
  maxTorqueNm: 6500,
  /** Front brake share [setup: 56 %] */
  frontBias: 0.56,
  /** Brake power [setup] */
  powerMult: 1,
  /**
   * Brake migration: front-share shift at full pedal, linear in the pedal [brakesystem presets Mig0–Mig8 =
   * ebb_controller_migration_N.curve `0|0 1|N/100`; setup default Mig6]
   */
  migrationAtFullPedal: 0.06
};
function computeRollCentreHeight(axle, tyreRadius) {
  const hp = axle.hardpoints;
  const avg = (a, b) => [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
  const upperCar = avg(hp[0], hp[1]);
  const lowerCar = avg(hp[2], hp[3]);
  const upperTyre = [hp[4][0], hp[4][1]];
  const lowerTyre = [hp[5][0], hp[5][1]];
  const su = (upperCar[1] - upperTyre[1]) / (upperCar[0] - upperTyre[0]);
  const sl = (lowerCar[1] - lowerTyre[1]) / (lowerCar[0] - lowerTyre[0]);
  if (Math.abs(su - sl) < 1e-6) {
    return Math.max(0, tyreRadius + lowerTyre[1] + sl * (axle.track * 0.5 - lowerTyre[0]));
  }
  const icU = (lowerTyre[1] - sl * lowerTyre[0] - upperTyre[1] + su * upperTyre[0]) / (su - sl);
  const icV = upperTyre[1] + su * (icU - upperTyre[0]);
  const slope = (icV + tyreRadius) / icU;
  const v = -tyreRadius + slope * (axle.track * 0.5);
  return Math.max(0, v + tyreRadius);
}

// src/lib/sim/lc26-aero.ts
var AERO_PACKAGES = {
  low_downforce: { front: -1.5, rear: -3, flap: -4 },
  balanced: { front: 0, rear: 0, flap: 0 },
  high_downforce: { front: 2, rear: 3, flap: 0 }
};
var NO_TRIM = { front: 0, rear: 0 };
var LC26_CG_HEIGHT_M = 0.5 * (LC26_TYRES.soft.front.radius + LC26_CHASSIS.front.baseY + LC26_TYRES.soft.rear.radius + LC26_CHASSIS.rear.baseY);
function createWingRuntimes() {
  return LC26_WINGS.map((spec) => ({
    spec,
    area: spec.chord * spec.span,
    aoaCl: new Lut(spec.aoaCl),
    aoaCd: new Lut(spec.aoaCd),
    ghCl: spec.ghCl ? new Lut(spec.ghCl) : null,
    ghCd: spec.ghCd ? new Lut(spec.ghCd) : null
  }));
}
function wingAngleDeg(spec, preset, xModeBlend, trim = NO_TRIM) {
  const pkg = AERO_PACKAGES[preset];
  let offset = 0;
  if (spec.name.startsWith("FRONT")) offset = pkg.front + trim.front;
  else if (spec.name === "REAR") offset = pkg.rear + trim.rear;
  else if (spec.name === "DRS") offset = pkg.flap;
  const z = spec.angleDeg + offset;
  const x = spec.xModeAngleDeg === spec.angleDeg ? z : spec.xModeAngleDeg;
  return z + (x - z) * xModeBlend;
}
function estimateAeroCoefficients(preset, airDensity, heaveM, pitchRad, xModeBlend = 0, wings = createWingRuntimes(), trim = NO_TRIM) {
  let down = 0;
  let drag = 0;
  let front = 0;
  const L = LC26_CHASSIS.wheelbase;
  const b = L * LC26_CHASSIS.frontWeightFraction;
  for (const w of wings) {
    const s = w.spec;
    const angle = wingAngleDeg(s, preset, xModeBlend, trim);
    const h = Math.max(0, LC26_CG_HEIGHT_M + s.position[1] + heaveM + s.position[2] * pitchRad);
    const ghCl = w.ghCl ? w.ghCl.evaluate(h) : 1;
    const ghCd = w.ghCd ? w.ghCd.evaluate(h) : 1;
    const fd = w.area * w.aoaCl.evaluate(angle) * s.clGain * ghCl;
    down += fd;
    drag += w.area * w.aoaCd.evaluate(angle) * s.cdGain * ghCd;
    front += fd * Math.min(1.5, Math.max(-0.5, (s.position[2] + b) / L));
  }
  const q = 0.5 * airDensity;
  return { downforceCoef: q * down, dragCoef: q * drag, frontShare: down !== 0 ? front / down : 0.5 };
}

// src/lib/sim/speed-profile.ts
var G = 9.81;
function plannedDownforceCoef(car, vMs) {
  return car.downforceCoefAt ? car.downforceCoefAt(vMs) : car.downforceCoef;
}
function plannedMu(car, mu, vMs) {
  const k = car.muLoadExp ?? 0;
  if (k === 0) return mu;
  const n = 1 + plannedDownforceCoef(car, vMs) * vMs * vMs / (car.massKg * G);
  return mu * Math.pow(n, -k);
}
var AI_LINE_WIDTH_SCALE = 0.3;
function aiLineOffsetM(sample, line = "f1") {
  const gt3 = sample.racingLineOffsetGt3 ?? sample.racingLineOffset;
  const norm = line === "road" ? sample.racingLineOffsetRoad ?? gt3 : line === "gt3" ? gt3 : sample.racingLineOffset;
  return norm * sample.width * AI_LINE_WIDTH_SCALE;
}
function withPlanningGrip(car, grip) {
  return grip === 1 ? car : { ...car, muLat: car.muLat * grip, muLong: car.muLong * grip };
}
var NOMINAL_AIR_DENSITY = 1.06;
function lc26FullBrakeForceN() {
  const t = LC26_BRAKES.maxTorqueNm * LC26_BRAKES.powerMult;
  return 2 * (t * LC26_BRAKES.frontBias / LC26_TYRES.soft.front.radius) + 2 * (t * (1 - LC26_BRAKES.frontBias) / LC26_TYRES.soft.rear.radius);
}
function createLc26ProfileCarModel(preset = "balanced", airDensity = NOMINAL_AIR_DENSITY, wingTrimDeg) {
  const aero = estimateAeroCoefficients(preset, airDensity, -0.017, 15e-4, 0, void 0, wingTrimDeg);
  const downforceCoefAt = lc26DownforceCurve(preset, airDensity, wingTrimDeg);
  return {
    massKg: LC26_CHASSIS.totalMassKg + LC26_CHASSIS.fuelKg,
    downforceCoef: aero.downforceCoef,
    dragCoef: aero.dragCoef,
    rearDownforceShare: 1 - aero.frontShare,
    rearWeightFraction: 1 - LC26_CHASSIS.frontWeightFraction,
    muLat: 1.66,
    muLong: 1.65,
    maxBrakeForceN: lc26FullBrakeForceN() * 0.92,
    maxDrivePowerW: 65e4,
    vMaxMs: 95,
    // Fitted to the car's own steady cornering limit on the flat pad (2.03 / 3.33 / 4.27 g at 86 / 180 / 248 km/h, sea
    // level), 4–6 % under it: the tyres give less μ as the aero load grows, and the downforce follows the ride height
    muLoadExp: 0.1,
    downforceCoefAt
  };
}
function lc26DownforceCurve(preset, airDensity, wingTrimDeg) {
  const L = LC26_CHASSIS.wheelbase;
  const a = L * (1 - LC26_CHASSIS.frontWeightFraction);
  const b = L - a;
  const axleDrop = (ax, tyreRate, forceN) => {
    const sprung = 2 * ax.springRate + ax.heaveRate;
    let d = forceN / sprung;
    if (d > ax.heavePackerTravel) d = ax.heavePackerTravel + (forceN - ax.heavePackerTravel * sprung) / (sprung + ax.heavePackerRate);
    return d + forceN / (2 * tyreRate);
  };
  const table = [];
  for (let v = 0; v <= 100; v += 5) {
    let heave = 0;
    let pitch = 0;
    let coef = 0;
    for (let it = 0; it < 6; it++) {
      const e = estimateAeroCoefficients(preset, airDensity, heave, pitch, 0, void 0, wingTrimDeg);
      coef = e.downforceCoef;
      const df = coef * v * v;
      const dF = axleDrop(LC26_CHASSIS.front, LC26_TYRES.soft.front.rate, df * e.frontShare);
      const dR = axleDrop(LC26_CHASSIS.rear, LC26_TYRES.soft.rear.rate, df * (1 - e.frontShare));
      pitch = (dR - dF) / L;
      heave = -(dF * b + dR * a) / L;
    }
    table.push(coef);
  }
  return (vMs) => {
    const x = Math.min(table.length - 1.001, Math.max(0, vMs / 5));
    const i = Math.floor(x);
    return table[i] + (table[i + 1] - table[i]) * (x - i);
  };
}
function catmullRom(p0, p1, p2, p3, t) {
  const t2 = t * t;
  const t3 = t2 * t;
  return 0.5 * (2 * p1 + (-p0 + p2) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t2 + (-p0 + 3 * p1 - 3 * p2 + p3) * t3);
}
var FINE_GRID_TRIGGER_M = 6;
var FINE_GRID_TARGET_M = 4.5;
var CURVATURE_CHORD_HALF_M = 9;
var BRAKING_ZONE_LOOK_M = 13.5;
function computeSpeedProfile(samples, car, line = "f1", opts = {}) {
  const n = samples.length;
  const m = car.massKg;
  const lineOffsetM = new Float64Array(n);
  const px = new Float64Array(n);
  const pz = new Float64Array(n);
  for (let i = 0; i < n; i++) {
    const sp = samples[i];
    const lat = aiLineOffsetM(sp, line);
    lineOffsetM[i] = lat;
    px[i] = sp.position.x + sp.binormal.x * lat;
    pz[i] = sp.position.z + sp.binormal.z * lat;
  }
  const segLenM = new Float64Array(n);
  let totalLenM = 0;
  for (let i = 0; i < n; i++) {
    const j = (i + 1) % n;
    const len = Math.max(0.1, Math.hypot(px[j] - px[i], pz[j] - pz[i]));
    segLenM[i] = len;
    totalLenM += len;
  }
  const avgStepM = totalLenM / Math.max(1, n);
  const sub = avgStepM > FINE_GRID_TRIGGER_M ? Math.ceil(avgStepM / FINE_GRID_TARGET_M) : 1;
  const gn = n * sub;
  const gx = sub === 1 ? px : new Float64Array(gn);
  const gz = sub === 1 ? pz : new Float64Array(gn);
  const gBank = new Float64Array(gn);
  const gSlope = new Float64Array(gn);
  const gCrest = new Float64Array(gn);
  const gSegLen = sub === 1 ? segLenM : new Float64Array(gn);
  if (sub === 1) {
    for (let i = 0; i < n; i++) {
      const sp = samples[i];
      gBank[i] = sp.bankingRad;
      if (opts.crests) {
        gSlope[i] = sp.slopeSin ?? 0;
        gCrest[i] = Math.max(0, -sp.verticalCurvature);
      }
    }
  } else {
    for (let i = 0; i < n; i++) {
      const i0 = (i - 1 + n) % n;
      const i1 = i;
      const i2 = (i + 1) % n;
      const i3 = (i + 2) % n;
      const s1 = samples[i1];
      const s2 = samples[i2];
      const c1 = opts.crests ? Math.max(0, -s1.verticalCurvature) : 0;
      const c2 = opts.crests ? Math.max(0, -s2.verticalCurvature) : 0;
      const sl1 = opts.crests ? s1.slopeSin ?? 0 : 0;
      const sl2 = opts.crests ? s2.slopeSin ?? 0 : 0;
      for (let q = 0; q < sub; q++) {
        const gi = i * sub + q;
        const t = q / sub;
        gx[gi] = q === 0 ? px[i1] : catmullRom(px[i0], px[i1], px[i2], px[i3], t);
        gz[gi] = q === 0 ? pz[i1] : catmullRom(pz[i0], pz[i1], pz[i2], pz[i3], t);
        gBank[gi] = s1.bankingRad + (s2.bankingRad - s1.bankingRad) * t;
        gSlope[gi] = sl1 + (sl2 - sl1) * t;
        gCrest[gi] = c1 + (c2 - c1) * t;
      }
    }
    for (let i = 0; i < gn; i++) {
      const j = (i + 1) % gn;
      gSegLen[i] = Math.max(0.1, Math.hypot(gx[j] - gx[i], gz[j] - gz[i]));
    }
  }
  const gridStepM = totalLenM / Math.max(1, gn);
  const chordStep = sub === 1 ? 2 : Math.max(1, Math.round(CURVATURE_CHORD_HALF_M / Math.max(0.5, gridStepM)));
  const raw = new Float64Array(gn);
  for (let i = 0; i < gn; i++) {
    const a = (i - chordStep + gn) % gn;
    const c = (i + chordStep) % gn;
    const abx = gx[i] - gx[a];
    const abz = gz[i] - gz[a];
    const bcx = gx[c] - gx[i];
    const bcz = gz[c] - gz[i];
    const cross = abx * bcz - abz * bcx;
    const den = Math.hypot(abx, abz) * Math.hypot(bcx, bcz) * Math.hypot(gx[c] - gx[a], gz[c] - gz[a]);
    raw[i] = den > 1e-9 ? 2 * cross / den : 0;
  }
  const gCurv = new Float64Array(gn);
  const gCurvAbs = new Float64Array(gn);
  if (sub === 1) {
    for (let i = 0; i < gn; i++) {
      const k = (raw[(i - 2 + gn) % gn] + 2 * raw[(i - 1 + gn) % gn] + 3 * raw[i] + 2 * raw[(i + 1) % gn] + raw[(i + 2) % gn]) / 9;
      gCurv[i] = k;
      gCurvAbs[i] = Math.abs(k);
    }
  } else {
    for (let i = 0; i < gn; i++) {
      const prev = raw[(i - 1 + gn) % gn];
      const cur = raw[i];
      const next = raw[(i + 1) % gn];
      gCurv[i] = 0.25 * (prev + 2 * cur + next);
      gCurvAbs[i] = 0.25 * (Math.abs(prev) + 2 * Math.abs(cur) + Math.abs(next));
    }
  }
  const gN = new Float64Array(gn);
  const gT = new Float64Array(gn);
  const gSpeedMs = new Float64Array(gn);
  const constantGrip = !car.muLoadExp && !car.downforceCoefAt;
  const aeroLat = car.muLat * car.downforceCoef / m;
  const cl = (v) => plannedDownforceCoef(car, v);
  const muLatAt = (v) => plannedMu(car, car.muLat, v);
  const muLongAt = (v) => plannedMu(car, car.muLong, v);
  for (let i = 0; i < gn; i++) {
    const k = gCurvAbs[i];
    const bankInto = gBank[i] * Math.sign(gCurv[i] || raw[i] || 1);
    gN[i] = G * Math.cos(bankInto);
    gT[i] = G * Math.sin(bankInto);
    if (constantGrip) {
      const den = k + car.muLat * gCrest[i] - aeroLat;
      const vLat = den > 1e-7 ? Math.sqrt(Math.max(0, (car.muLat * gN[i] + gT[i]) / den)) : car.vMaxMs;
      gSpeedMs[i] = Math.min(car.vMaxMs, vLat);
    } else {
      const spare = (v) => muLatAt(v) * Math.max(0, gN[i] - gCrest[i] * v * v + cl(v) * v * v / m) + gT[i] - v * v * k;
      if (spare(car.vMaxMs) >= 0) gSpeedMs[i] = car.vMaxMs;
      else {
        let lo = 0;
        let hi = car.vMaxMs;
        for (let it = 0; it < 28; it++) {
          const mid = 0.5 * (lo + hi);
          if (spare(mid) >= 0) lo = mid;
          else hi = mid;
        }
        gSpeedMs[i] = lo;
      }
    }
  }
  if (opts.standingStartAt !== void 0) {
    const startIdx = opts.standingStartAt * sub;
    gSpeedMs[startIdx] = Math.min(gSpeedMs[startIdx], 0.5);
  }
  const longShare = (i, v) => {
    const latMax = muLatAt(v) * Math.max(0, gN[i] - gCrest[i] * v * v + cl(v) * v * v / m);
    const latUsed = Math.max(0, v * v * gCurvAbs[i] - gT[i]);
    const r = Math.min(1, latUsed / Math.max(1e-6, latMax));
    return Math.max(0, 1 - r * r) ** 0.75;
  };
  const backwardPass = (v) => {
    const decelAt = (i, u) => Math.max(
      0.5,
      Math.min(muLongAt(u) * Math.max(0, G - gCrest[i] * u * u + cl(u) * u * u / m), car.maxBrakeForceN / m) * longShare(i, u) + car.dragCoef * u * u / m + G * gSlope[i]
    );
    for (let step = 0; step < gn; step++) {
      const i = gn - 1 - step;
      const j = (i + 1) % gn;
      const vn = v[j];
      const vEst = Math.min(v[i], Math.sqrt(vn * vn + 2 * decelAt(i, vn) * gSegLen[i]));
      const decel = decelAt(i, 0.5 * (vn + vEst));
      v[i] = Math.min(v[i], Math.sqrt(vn * vn + 2 * decel * gSegLen[i]));
    }
  };
  const gBrakeEnvelopeMs = Float64Array.from(gSpeedMs);
  backwardPass(gBrakeEnvelopeMs);
  backwardPass(gBrakeEnvelopeMs);
  for (let pass = 0; pass < 3; pass++) {
    backwardPass(gSpeedMs);
    for (let i = 0; i < gn; i++) {
      const j = (i + 1) % gn;
      const v = gSpeedMs[i];
      const traction = muLongAt(v) * Math.max(0, car.rearWeightFraction * (G - gCrest[i] * v * v) + car.rearDownforceShare * cl(v) * v * v / m);
      const power = car.maxDrivePowerW / (m * Math.max(5, v));
      const accel = Math.min(traction, power) * longShare(i, v) - car.dragCoef * v * v / m - G * gSlope[i];
      gSpeedMs[j] = Math.min(gSpeedMs[j], Math.sqrt(Math.max(0, v * v + 2 * accel * gSegLen[i])));
    }
  }
  if (sub === 1) {
    return { lineOffsetM, curvature: gCurv, speedMs: gSpeedMs, brakeEnvelopeMs: gBrakeEnvelopeMs, segLenM, pointX: px, pointZ: pz };
  }
  const curvature = new Float64Array(n);
  const speedMs = new Float64Array(n);
  const brakeEnvelopeMs = new Float64Array(n);
  const halfLo = Math.floor((sub - 1) / 2);
  const halfHi = Math.ceil((sub - 1) / 2);
  for (let i = 0; i < n; i++) {
    const center = i * sub;
    let minV = gSpeedMs[center];
    let minEnv = gBrakeEnvelopeMs[center];
    let peakCurv = gCurv[center];
    for (let q = -halfLo; q <= halfHi; q++) {
      const gi = (center + q + gn) % gn;
      if (gSpeedMs[gi] < minV) minV = gSpeedMs[gi];
      if (gBrakeEnvelopeMs[gi] < minEnv) minEnv = gBrakeEnvelopeMs[gi];
      if (Math.abs(gCurv[gi]) > Math.abs(peakCurv)) peakCurv = gCurv[gi];
    }
    speedMs[i] = minV;
    brakeEnvelopeMs[i] = minEnv;
    curvature[i] = peakCurv;
  }
  return { lineOffsetM, curvature, speedMs, brakeEnvelopeMs, segLenM, pointX: px, pointZ: pz };
}
function brakingZoneLevel(speedMs, i) {
  const n = speedMs.length;
  const drop = speedMs[i] - speedMs[(i + 3) % n];
  return drop > 4.2 ? 1 : drop > 1.6 ? 0.5 : 0;
}
var BRAKING_ZONE_RED = 0.52;
var BRAKING_ZONE_AMBER = 0.2;
var brakingGuides = /* @__PURE__ */ new WeakMap();
function brakingGuideFor(samples, carId, car, line = "f1") {
  let perCar = brakingGuides.get(samples);
  if (!perCar) brakingGuides.set(samples, perCar = /* @__PURE__ */ new Map());
  const key = `${carId}:${line}`;
  let guide = perCar.get(key);
  if (!guide) {
    const profile = computeSpeedProfile(samples, car, line, { crests: true });
    const n = samples.length;
    const brakingZone = new Float32Array(n);
    const slopeSin = new Float64Array(n);
    for (let i = 0; i < n; i++) slopeSin[i] = samples[i].slopeSin ?? 0;
    gradeBrakingZones(profile.speedMs, profile.segLenM, slopeSin, car, brakingZone);
    guide = {
      line,
      speedMs: profile.speedMs,
      brakeEnvelopeMs: profile.brakeEnvelopeMs,
      brakingZone,
      car,
      segLenM: profile.segLenM,
      slopeSin
    };
    perCar.set(key, guide);
  }
  return guide;
}
function gradeBrakingZones(speedMs, segLenM, slopeSin, car, out, grip = 1, massRatio = 1) {
  const n = speedMs.length;
  let totalSegLen = 0;
  for (let i = 0; i < n; i++) totalSegLen += segLenM[i];
  const avgStepM = totalSegLen / Math.max(1, n);
  const lookSteps = Math.max(1, Math.round(BRAKING_ZONE_LOOK_M / Math.max(0.5, avgStepM)));
  const m = car.massKg * massRatio;
  for (let i = 0; i < n; i++) {
    const v = speedMs[i];
    const w = speedMs[(i + lookSteps) % n];
    let ds = 0;
    for (let k = 0; k < lookSteps; k++) ds += segLenM[(i + k) % n];
    const need = (v * v - w * w) / (2 * Math.max(0.1, ds));
    const tyre = grip * plannedMu(car, car.muLong, v) * (G + plannedDownforceCoef(car, v) * v * v / m);
    const can = Math.max(0.5, Math.min(tyre, car.maxBrakeForceN / m) + car.dragCoef * v * v / m + G * slopeSin[i]);
    out[i] = need > BRAKING_ZONE_RED * can ? 1 : need > BRAKING_ZONE_AMBER * can ? 0.5 : 0;
  }
}
function circuitBrakingGuide(samples, line = "f1") {
  return brakingGuideFor(samples, "lc26", createLc26ProfileCarModel("balanced"), line);
}
function sampleProfile(values, s, totalLengthM) {
  const n = values.length;
  const x = (s % totalLengthM + totalLengthM) % totalLengthM / totalLengthM * n;
  const i0 = Math.floor(x) % n;
  const t = x - Math.floor(x);
  return values[i0] + (values[(i0 + 1) % n] - values[i0]) * t;
}

// src/lib/sim/track-surfaces.ts
var DEFAULT_SURFACE_TABLE = {
  road: { friction: 1, wetFriction: 1, rollingResistance: 0, bumpHeightM: 0, bumpLengthM: 0, bumpRise: 0, vibration: 0, validTrack: true, maxRiseM: Infinity },
  // Serrated painted concrete: a 2 mm ripple every 0.65 m, slippery when wet. The tyres feel the road over their
  // contact patch, but a 0.15-0.25 m patch barely smooths a 0.65 m wave (and at speed it comes far above the wheel-hop
  // frequency, so the tyre spring takes all of it): 4 mm still lifts an F1 wheel off for 13-20 % of its kerb time on
  // Sepang and Suzuka (12-18 % for the GT3), against 6-14 % at 2 mm and 5-13 % with no ripple at all. A circuit whose
  // kerbs are modelled block by block gives them as `bumpRise` blocks instead (RISE Motordrome: 16 mm every 0.8 m)
  kerb: { friction: 0.96, wetFriction: 0.72, rollingResistance: 2e-3, bumpHeightM: 2e-3, bumpLengthM: 0.65, bumpRise: 0, vibration: 1, validTrack: true, maxRiseM: Infinity },
  sausage: { friction: 0.85, wetFriction: 0.7, rollingResistance: 0.01, bumpHeightM: 0, bumpLengthM: 0, bumpRise: 0, vibration: 1, validTrack: false, maxRiseM: Infinity },
  // Paved ground past the track limits: asphalt and concrete run-off, painted strips, slip roads, and on some circuits
  // the astroturf behind the kerbs. Dry, it grips nearly as the track does (no rubber laid down, a little dust): a car
  // that runs wide onto it can still brake and turn. Wet, the paint and the turf go slick: about 0.7 of the wet road
  runoff: { friction: 0.92, wetFriction: 0.75, rollingResistance: 0, bumpHeightM: 0, bumpLengthM: 0, bumpRise: 0, vibration: 0.15, validTrack: false, maxRiseM: Infinity },
  // Not the track: a car in the pit lane is never off it (it is in the pit lane), and one run onto the pit lane's road
  // from the lap is off it
  pitlane: { friction: 0.97, wetFriction: 0.95, rollingResistance: 0, bumpHeightM: 0, bumpLengthM: 0, bumpRise: 0, vibration: 0, validTrack: false, maxRiseM: Infinity },
  // Soft and uneven, and very slippery once wet
  grass: { friction: 0.6, wetFriction: 0.55, rollingResistance: 0.04, bumpHeightM: 0.01, bumpLengthM: 2.4, bumpRise: 0, vibration: 0.5, validTrack: false, maxRiseM: Infinity },
  // Loose stones: little grip, and the car ploughs in: about 0.5 g of drag on top of what the tyres give, less once a
  // fast car skims over the top (`surfaceDragN`)
  gravel: { friction: 0.45, wetFriction: 0.9, rollingResistance: 0.5, bumpHeightM: 8e-3, bumpLengthM: 1.1, bumpRise: 0, vibration: 0.8, validTrack: false, maxRiseM: Infinity }
};
var SURFACE_DRAG_FULL_SPEED_MS = 20;
var SURFACE_DRAG_SKIM_FROM_MS = 22;
var SURFACE_DRAG_SKIM_FULL_MS = 50;
var SURFACE_DRAG_SKIM_SHARE = 0.45;
function surfaceDragN(rollingResistance, fzN, patchSpeedMs) {
  if (!(rollingResistance > 0) || !(fzN > 0) || !(patchSpeedMs > 0)) return 0;
  const x = Math.min(1, patchSpeedMs / SURFACE_DRAG_FULL_SPEED_MS);
  const k = Math.min(1, Math.max(0, (patchSpeedMs - SURFACE_DRAG_SKIM_FROM_MS) / (SURFACE_DRAG_SKIM_FULL_MS - SURFACE_DRAG_SKIM_FROM_MS)));
  const skim = 1 - (1 - SURFACE_DRAG_SKIM_SHARE) * k * k * (3 - 2 * k);
  return rollingResistance * fzN * x * x * (3 - 2 * x) * skim;
}
function isTrackSurfaceKind(v) {
  return typeof v === "string" && Object.prototype.hasOwnProperty.call(DEFAULT_SURFACE_TABLE, v);
}
function resolveSurfaceTable(overrides) {
  const out = {};
  for (const kind of Object.keys(DEFAULT_SURFACE_TABLE)) {
    const base = DEFAULT_SURFACE_TABLE[kind];
    const o = overrides?.[kind];
    const props = { ...base };
    if (o) {
      for (const key of Object.keys(base)) {
        const v = o[key];
        if (typeof v === typeof base[key]) props[key] = v;
      }
    }
    out[kind] = props;
  }
  return out;
}
var KERB_PROFILE_L = [-0.3, 0.05, 0.45, 0.95, 1.35];
var KERB_PROFILE_Z = [0, 0.018, 0.032, 0.026, 0];
function kerbProfileM(outwardM) {
  const L = KERB_PROFILE_L;
  const Z = KERB_PROFILE_Z;
  if (outwardM <= L[0] || outwardM >= L[L.length - 1]) return 0;
  let i = 0;
  while (outwardM > L[i + 1]) i++;
  const f = (outwardM - L[i]) / (L[i + 1] - L[i]);
  return Z[i] + (Z[i + 1] - Z[i]) * f;
}
var MAX_BUMP_RISE = 0.95;
function surfaceRippleM(props, alongM, lateralFade = 1) {
  if (props.bumpHeightM <= 0 || props.bumpLengthM <= 0) return 0;
  if (props.bumpRise > 0) {
    const rise = Math.min(props.bumpRise, MAX_BUMP_RISE);
    const x = alongM / props.bumpLengthM;
    const f = x - Math.floor(x);
    return props.bumpHeightM * lateralFade * (f < rise ? f / rise : (1 - f) / (1 - rise));
  }
  return props.bumpHeightM * lateralFade * Math.sin(2 * Math.PI * alongM / props.bumpLengthM);
}

// src/lib/drs-zone-fixes.ts
var LENGTH_TOLERANCE_M = 1;
var DRS_ZONE_FIXES = {
  spielberg: {
    lengthM: 4314.25,
    zones: {
      // Ended at 861 m, ahead of the Turn 2 kink, 230 m short of the braking point for Remus (Turn 3, 1095 m on an
      // autopilot lap). The 2026 FIA zone runs from Turn 1 to Turn 3, the kink included
      // Started at 466 m. A racing line straight enough out of Turn 1 opened the flaps from 410 m anyway; the line kept
      // off the modelled kerbs bends a little longer, so the start is set here, not left to the line
      ZONE_2: { startM: 410, endM: 1120, why: "Turn 1 to Turn 3 runs from Turn 1's exit through the Turn 2 kink to the braking point for Remus" }
    }
  },
  norisring: {
    lengthM: 2157.33,
    zones: {
      // Started at 1661 m, 85 m before the apex of the last corner (1746 m, a 100 m radius): the flaps could open into it
      ZONE_0: { startM: 1830, why: "Starts where the last corner opens out (radius over 400 m), not before its apex" }
    }
  }
};
function correctedDrsZones(trackId, lengthM, zones) {
  const fix = DRS_ZONE_FIXES[trackId];
  if (!fix) return zones.map((z) => ({ ...z }));
  if (Math.abs(fix.lengthM - lengthM) > LENGTH_TOLERANCE_M) {
    console.warn(`DRS zone corrections for "${trackId}" were measured on a ${fix.lengthM} m lap, not ${lengthM} m: not made`);
    return zones.map((z) => ({ ...z }));
  }
  const frac = (m) => Math.round((m / lengthM % 1 + 1) % 1 * 1e4) / 1e4;
  return zones.map((z) => {
    const f = fix.zones[z.id];
    if (!f) return { ...z };
    return { ...z, start: f.startM !== void 0 ? frac(f.startM) : z.start, end: f.endM !== void 0 ? frac(f.endM) : z.end };
  });
}

// src/lib/sim/ai/plan-tracking.ts
var PLAN_LOOK_S_DEFAULT = 0.22;
var PLAN_LOOK_S = {
  liana: 0.4,
  "vw-scirocco-gtx": 0.4,
  "nissan-r32-jtcc": 0.4,
  "nissan-r33-jgtc": 0.4,
  "bmw-m1-procar": 0.4,
  "porsche-934-rsr": 0.4,
  "chaparral-2d": 0.4,
  "chaparral-2d-67": 0.4,
  "mtr-496r": 0.4,
  "lc-lmdh": 0.4
};
var planLookS = (vehicleId) => (vehicleId !== void 0 ? PLAN_LOOK_S[vehicleId] : void 0) ?? PLAN_LOOK_S_DEFAULT;
var tracksOwnPlanChecks = (vehicleId) => PLAN_LOOK_S[vehicleId] !== void 0;

// src/lib/track-data.ts
var DEFAULT_TRACK_ID = "rwanda_official_short";
var DEFAULT_TRACK_FILE = `public/tracks/${DEFAULT_TRACK_ID}/track_data.json`;
var NO_TRACK = {
  metadata: { lengthMeters: 0, baseAltitudeM: 0 },
  drsZones: [],
  cameras: [],
  turns: [],
  spawnGrid: [],
  samples: []
};
function scriptStartTrack() {
  const node = globalThis.process;
  if (typeof node?.getBuiltinModule !== "function" || process.env.NEXT_RUNTIME) return null;
  const fs = node.getBuiltinModule("node:fs");
  if (!fs.existsSync(DEFAULT_TRACK_FILE)) return null;
  return { id: DEFAULT_TRACK_ID, raw: JSON.parse(fs.readFileSync(DEFAULT_TRACK_FILE, "utf8")) };
}
var startTrack = scriptStartTrack();
var startRaw = startTrack?.raw ?? NO_TRACK;
var activeRaw = startRaw;
var ACTIVE_TRACK_ID = startTrack?.id ?? "";
var BASE_ALTITUDE_M = startRaw.metadata.baseAltitudeM;
var TRACK_TOTAL_LENGTH_M = startRaw.metadata.lengthMeters;
var inDeadZone = (p, s) => s > p.endS && s < p.startS;
function createTrackSampleBuffer() {
  return {
    index: 0,
    s: 0,
    t: 0,
    position: new Vector3(),
    racingLinePos: new Vector3(),
    tangent: new Vector3(0, 0, 1),
    normal: new Vector3(0, 1, 0),
    binormal: new Vector3(1, 0, 0),
    bankingRad: 0,
    width: 12,
    curvature: 0,
    verticalCurvature: 0,
    slopeSin: 0,
    sector: 1,
    turnNumber: 0,
    turnName: "",
    runoffStyle: "main_straight",
    kerbLeft: false,
    kerbRight: false,
    drsZone: false,
    racingLineOffset: 0,
    racingLineOffsetGt3: 0,
    optimalSpeedKmh: 0,
    brakeLimitKmh: 0,
    brakingZone: 0,
    gripMultiplier: 1,
    yProf: void 0
  };
}
var RWANDA_DRS_ZONES = correctedDrsZones(
  ACTIVE_TRACK_ID,
  startRaw.metadata.lengthMeters,
  startRaw.drsZones
);
var RWANDA_TV_CAMERAS = [...startRaw.cameras];
var RWANDA_SPAWN_GRID = [...startRaw.spawnGrid];
var LIVERIES = [
  // ---- House originals
  {
    id: "librecorsa",
    name: "LibreCorsa #26",
    team: "LibreCorsa",
    primary: "#ccff00",
    secondary: "#11131a",
    accent: "#ff2a3c",
    number: "26",
    category: "house",
    visual: {
      pattern: "librecorsa",
      finish: "satin",
      bodyBase: "#ccff00",
      bodySecondary: "#12151d",
      stripePrimary: "#ff2a3c",
      stripeSecondary: "#f4f7fb",
      noseTip: "#12151d",
      airbox: "#12151d",
      halo: "#12151d",
      wingMain: "#12151d",
      endplate: "#ccff00",
      numberBg: "#12151d",
      numberColor: "#ccff00",
      carbonExposure: 0.85,
      sponsors: {
        title: "LIBRECORSA",
        wing: "APEX LABS",
        nose: "VELOX",
        halo: "KRONOS",
        tech: "STRATA"
      },
      swatchCss: "linear-gradient(125deg, #ccff00 0 44%, #ff2a3c 44% 52%, #12151d 52% 86%, #ccff00 86% 100%)"
    }
  },
  {
    id: "aurora",
    name: "Aurora #7",
    team: "Aurora GP",
    primary: "#eef1f5",
    secondary: "#0b3d4a",
    accent: "#ff6a1a",
    number: "7",
    category: "house",
    visual: {
      pattern: "aurora",
      finish: "gloss",
      bodyBase: "#eef2f6",
      bodySecondary: "#0b3d4a",
      stripePrimary: "#ff6a1a",
      stripeSecondary: "#22d3ee",
      noseTip: "#0b3d4a",
      airbox: "#0b3d4a",
      halo: "#0b3d4a",
      wingMain: "#0b3d4a",
      endplate: "#ff6a1a",
      numberBg: "#0b3d4a",
      numberColor: "#eef2f6",
      carbonExposure: 0.55,
      sponsors: {
        title: "AURORA",
        wing: "NOVA CLOUD",
        nose: "HELIOS",
        halo: "PRISM",
        tech: "AETHER"
      },
      swatchCss: "linear-gradient(130deg, #eef2f6 0 46%, #ff6a1a 46% 55%, #22d3ee 55% 62%, #0b3d4a 62% 100%)"
    }
  },
  {
    id: "verdant",
    name: "Verdant #29",
    team: "Greenline Racing",
    primary: "#0d5c46",
    secondary: "#0a0f0d",
    accent: "#e8c35a",
    number: "29",
    category: "house",
    visual: {
      pattern: "verdant",
      finish: "metallic",
      bodyBase: "#0d5c46",
      bodySecondary: "#0b110f",
      stripePrimary: "#e8c35a",
      stripeSecondary: "#eef2f0",
      noseTip: "#e8c35a",
      airbox: "#0d5c46",
      halo: "#0b110f",
      wingMain: "#0b110f",
      endplate: "#0d5c46",
      numberBg: "#0b110f",
      numberColor: "#e8c35a",
      carbonExposure: 0.65,
      sponsors: {
        title: "GREENLINE",
        wing: "STRATA",
        nose: "KRONOS",
        halo: "MONOLITH",
        tech: "ZENITH"
      },
      swatchCss: "linear-gradient(135deg, #0d5c46 0 54%, #e8c35a 54% 63%, #0a0f0d 63% 100%)"
    }
  },
  // ---- 2026 Grid (11 real-life-inspired 2026 liveries, original teams, fake sponsors, neutral numbers)
  {
    // 1. Papaya Orange & exposed carbon + sky-blue accents
    id: "grid26_papaya",
    name: "Solaris Papaya #24",
    team: "Solaris GP",
    primary: "#ff7a00",
    secondary: "#14161c",
    accent: "#00b7ff",
    number: "24",
    category: "grid2026",
    visual: {
      pattern: "papaya26",
      finish: "satin",
      bodyBase: "#ff7a00",
      bodySecondary: "#14161c",
      stripePrimary: "#00c2ff",
      stripeSecondary: "#f8fafc",
      noseTip: "#ff7a00",
      airbox: "#14161c",
      halo: "#14161c",
      wingMain: "#14161c",
      endplate: "#ff7a00",
      numberBg: "#14161c",
      numberColor: "#ff7a00",
      carbonExposure: 1,
      sponsors: {
        title: "SOLARIS",
        wing: "NOVA CLOUD",
        nose: "APEX LABS",
        halo: "PRISM",
        tech: "VELOX"
      },
      swatchCss: "linear-gradient(122deg, #ff7a00 0 48%, #00c2ff 48% 55%, #14161c 55% 84%, #ff7a00 84% 100%)"
    }
  },
  {
    // 2. Gloss Rosso Crimson & crisp white engine-cover/wing blocks + blue/yellow accents
    id: "grid26_rosso",
    name: "Corsa Vermilion #19",
    team: "Corsa Italiana",
    primary: "#dc0000",
    secondary: "#f4f6f9",
    accent: "#ffd200",
    number: "19",
    category: "grid2026",
    visual: {
      pattern: "rosso26",
      finish: "gloss",
      bodyBase: "#d80008",
      bodySecondary: "#f5f7fa",
      stripePrimary: "#0088e8",
      stripeSecondary: "#ffd200",
      noseTip: "#d80008",
      airbox: "#f5f7fa",
      halo: "#d80008",
      wingMain: "#f5f7fa",
      endplate: "#d80008",
      numberBg: "#f5f7fa",
      numberColor: "#d80008",
      carbonExposure: 0.45,
      sponsors: {
        title: "CORTEX",
        wing: "CORSA PAY",
        nose: "VELOCE",
        halo: "AETHER",
        tech: "SOLIS"
      },
      swatchCss: "linear-gradient(128deg, #d80008 0 54%, #ffd200 54% 59%, #0088e8 59% 65%, #f5f7fa 65% 100%)"
    }
  },
  {
    // 3. Brushed Silver & Obsidian Black + vivid teal diagonal stripe + subtle star-field fade
    id: "grid26_silver",
    name: "Aether Alloy #42",
    team: "Aether Works",
    primary: "#c8d0d8",
    secondary: "#0d1115",
    accent: "#00d2be",
    number: "42",
    category: "grid2026",
    visual: {
      pattern: "silver26",
      finish: "metallic",
      bodyBase: "#cdd5dd",
      bodySecondary: "#0e1217",
      stripePrimary: "#00e0c6",
      stripeSecondary: "#e11d48",
      noseTip: "#d4dce4",
      airbox: "#0e1217",
      halo: "#0e1217",
      wingMain: "#0e1217",
      endplate: "#0e1217",
      numberBg: "#0e1217",
      numberColor: "#00e0c6",
      carbonExposure: 0.85,
      sponsors: {
        title: "AETHER",
        wing: "ZENITH",
        nose: "PRISM",
        halo: "NEXA",
        tech: "HELIOS"
      },
      swatchCss: "linear-gradient(124deg, #d5dde5 0 42%, #00e0c6 42% 52%, #0e1217 52% 90%, #e11d48 90% 100%)"
    }
  },
  {
    // 4. Deep Matte Navy + bright yellow nose-cone & sweeping crimson/gold sidepod charge motif
    id: "grid26_cobalt",
    name: "Apex Cobalt #52",
    team: "Apex Racing",
    primary: "#3c46c2",
    secondary: "#0d1018",
    accent: "#c91c34",
    number: "52",
    category: "grid2026",
    visual: {
      pattern: "cobalt26",
      finish: "matte",
      bodyBase: "#142052",
      bodySecondary: "#0d132e",
      stripePrimary: "#e01b36",
      stripeSecondary: "#ffd200",
      noseTip: "#ffd200",
      airbox: "#ffd200",
      halo: "#142052",
      wingMain: "#142052",
      endplate: "#e01b36",
      numberBg: "#ffd200",
      numberColor: "#142052",
      carbonExposure: 0.7,
      sponsors: {
        title: "ORBITAL",
        wing: "VORTEX",
        nose: "KRONOS",
        halo: "TURBOFIN",
        tech: "STRATA"
      },
      swatchCss: "linear-gradient(126deg, #ffd200 0 22%, #e01b36 22% 38%, #142052 38% 100%)"
    }
  },
  {
    // 5. Metallic British Racing Green + electric lime pinstripe along nose, sidepods, halo & wings
    id: "grid26_emerald",
    name: "Veridian GT #34",
    team: "Veridian Motorsport",
    primary: "#00594f",
    secondary: "#0c1412",
    accent: "#cedc00",
    number: "34",
    category: "grid2026",
    visual: {
      pattern: "emerald26",
      finish: "metallic",
      bodyBase: "#00594f",
      bodySecondary: "#0a1715",
      stripePrimary: "#d4ef00",
      stripeSecondary: "#f8fafc",
      noseTip: "#00594f",
      airbox: "#00594f",
      halo: "#00594f",
      wingMain: "#00473f",
      endplate: "#00594f",
      numberBg: "#00423a",
      numberColor: "#d4ef00",
      carbonExposure: 0.6,
      sponsors: {
        title: "HELIOS",
        wing: "VALKYRIE",
        nose: "MONOLITH",
        halo: "STRATA",
        tech: "KRONOS"
      },
      swatchCss: "linear-gradient(132deg, #00594f 0 58%, #d4ef00 58% 66%, #003a33 66% 100%)"
    }
  },
  {
    // 6. Metallic French Blue + electric pink swooshes & exposed carbon
    id: "grid26_bleu",
    name: "Azur Magenta #38",
    team: "Azur Motorsport",
    primary: "#0074c8",
    secondary: "#131620",
    accent: "#ff5fa2",
    number: "38",
    category: "grid2026",
    visual: {
      pattern: "bleu26",
      finish: "metallic",
      bodyBase: "#0074cc",
      bodySecondary: "#131620",
      stripePrimary: "#ff52a0",
      stripeSecondary: "#f8fafc",
      noseTip: "#ff52a0",
      airbox: "#0074cc",
      halo: "#131620",
      wingMain: "#131620",
      endplate: "#ff52a0",
      numberBg: "#131620",
      numberColor: "#ff52a0",
      carbonExposure: 0.95,
      sponsors: {
        title: "VALKYRIE",
        wing: "PRISM",
        nose: "NEXA",
        halo: "CORSA PAY",
        tech: "AETHER"
      },
      swatchCss: "linear-gradient(124deg, #0074cc 0 42%, #ff52a0 42% 62%, #131620 62% 100%)"
    }
  },
  {
    // 7. Royal Blue + navy gradient + signature copper/black top-intake airbox accent & sky pinstripes
    id: "grid26_royal",
    name: "Sovereign Blue #46",
    team: "Sovereign Racing",
    primary: "#168be8",
    secondary: "#0a1122",
    accent: "#f5a623",
    number: "46",
    category: "grid2026",
    visual: {
      pattern: "royal26",
      finish: "metallic",
      bodyBase: "#0d5bd6",
      bodySecondary: "#091430",
      stripePrimary: "#38c6ff",
      stripeSecondary: "#d97a1a",
      noseTip: "#168be8",
      airbox: "#d97a1a",
      halo: "#091430",
      wingMain: "#091430",
      endplate: "#0d5bd6",
      numberBg: "#091430",
      numberColor: "#f8fafc",
      carbonExposure: 0.7,
      sponsors: {
        title: "STRATA",
        wing: "ORBITAL",
        nose: "TURBOFIN",
        halo: "VELOX",
        tech: "NOVA CLOUD"
      },
      swatchCss: "linear-gradient(128deg, #168be8 0 38%, #091430 38% 68%, #d97a1a 68% 82%, #38c6ff 82% 100%)"
    }
  },
  {
    // 8. Crisp Pearl White + electric blue swooshes & yellow/crimson nose-to-engine-cover flashes
    id: "grid26_bianco",
    name: "Alba Sport #58",
    team: "Alba Corse",
    primary: "#eef2f6",
    secondary: "#182954",
    accent: "#c81e30",
    number: "58",
    category: "grid2026",
    visual: {
      pattern: "bianco26",
      finish: "gloss",
      bodyBase: "#f4f7fb",
      bodySecondary: "#1546d4",
      stripePrimary: "#e01b32",
      stripeSecondary: "#ffd200",
      noseTip: "#ffd200",
      airbox: "#1546d4",
      halo: "#182954",
      wingMain: "#f4f7fb",
      endplate: "#1546d4",
      numberBg: "#1546d4",
      numberColor: "#f4f7fb",
      carbonExposure: 0.5,
      sponsors: {
        title: "VELOX",
        wing: "TURBOFIN",
        nose: "PRISM",
        halo: "NEXA",
        tech: "CORTEX"
      },
      swatchCss: "linear-gradient(126deg, #f4f7fb 0 52%, #1546d4 52% 70%, #ffd200 70% 80%, #e01b32 80% 100%)"
    }
  },
  {
    // 9. Stark White & Carbon Black + bold crimson wing/sidepod/nose racing slashes
    id: "grid26_carbon",
    name: "Vanguard Carbon #64",
    team: "Vanguard GP",
    primary: "#1b1d23",
    secondary: "#eceff3",
    accent: "#cc2952",
    number: "64",
    category: "grid2026",
    visual: {
      pattern: "carbon26",
      finish: "satin",
      bodyBase: "#f2f4f8",
      bodySecondary: "#14161c",
      stripePrimary: "#d91c3a",
      stripeSecondary: "#14161c",
      noseTip: "#d91c3a",
      airbox: "#f2f4f8",
      halo: "#14161c",
      wingMain: "#14161c",
      endplate: "#d91c3a",
      numberBg: "#14161c",
      numberColor: "#f2f4f8",
      carbonExposure: 1,
      sponsors: {
        title: "MONOLITH",
        wing: "VORTEX",
        nose: "APEX LABS",
        halo: "KRONOS",
        tech: "STRATA"
      },
      swatchCss: "linear-gradient(122deg, #f2f4f8 0 42%, #d91c3a 42% 54%, #14161c 54% 100%)"
    }
  },
  {
    // 10. Titanium Silver & Matte Carbon + bold lava-red diagonal geometric split & interlocking rings
    id: "grid26_titanium",
    name: "Kestrel Titanium #72",
    team: "Kestrel Works",
    primary: "#b4b9c0",
    secondary: "#131418",
    accent: "#ff521b",
    number: "72",
    category: "grid2026",
    visual: {
      pattern: "titanium26",
      finish: "metallic",
      bodyBase: "#b8bec6",
      bodySecondary: "#14151a",
      stripePrimary: "#ff3b14",
      stripeSecondary: "#f8fafc",
      noseTip: "#b8bec6",
      airbox: "#ff3b14",
      halo: "#14151a",
      wingMain: "#14151a",
      endplate: "#ff3b14",
      numberBg: "#14151a",
      numberColor: "#ff3b14",
      carbonExposure: 0.95,
      sponsors: {
        title: "KRONOS",
        wing: "NEXA",
        nose: "AETHER",
        halo: "CORTEX",
        tech: "HELIOS"
      },
      swatchCss: "linear-gradient(135deg, #b8bec6 0 45%, #ff3b14 45% 58%, #14151a 58% 100%)"
    }
  },
  {
    // 11. Stealth Carbon Black & Chrome Silver + bold gold/blue geometric crest & angular flank stripes
    id: "grid26_crest",
    name: "Meridian Crest #86",
    team: "Meridian Racing",
    primary: "#141820",
    secondary: "#d6dbe2",
    accent: "#d4af37",
    number: "86",
    category: "grid2026",
    visual: {
      pattern: "crest26",
      finish: "chrome",
      bodyBase: "#12151d",
      bodySecondary: "#d8dee6",
      stripePrimary: "#dfb83c",
      stripeSecondary: "#1d6fe8",
      noseTip: "#d8dee6",
      airbox: "#12151d",
      halo: "#12151d",
      wingMain: "#12151d",
      endplate: "#d8dee6",
      rimColor: "#262b36",
      numberBg: "#12151d",
      numberColor: "#dfb83c",
      carbonExposure: 0.9,
      sponsors: {
        title: "ZENITH",
        wing: "NOVA CLOUD",
        nose: "CORSA PAY",
        halo: "ORBITAL",
        tech: "MONOLITH"
      },
      swatchCss: "linear-gradient(125deg, #12151d 0 44%, #d8dee6 44% 66%, #dfb83c 66% 78%, #1d6fe8 78% 100%)"
    }
  },
  // ---- Retro Classics (6 iconic historical-era liveries, 100% fake retro sponsors, neutral numbers)
  {
    // 1. 1988 Red & White Chevron
    id: "retro_red_white",
    name: "1988 Crimson Chevron #74",
    team: "Classic 1988",
    primary: "#f4f5f7",
    secondary: "#ff2418",
    accent: "#16181e",
    number: "74",
    category: "retro",
    visual: {
      pattern: "retro88_chevron",
      finish: "gloss",
      bodyBase: "#f5f6f8",
      bodySecondary: "#ff2418",
      stripePrimary: "#14161b",
      stripeSecondary: "#ffd200",
      noseTip: "#f5f6f8",
      airbox: "#ff2418",
      halo: "#14161b",
      wingMain: "#ff2418",
      endplate: "#f5f6f8",
      numberBg: "#f5f6f8",
      numberColor: "#14161b",
      carbonExposure: 0,
      sponsors: {
        title: "MARVEX",
        wing: "KAZE",
        nose: "SHIELD",
        halo: "CHRONO",
        tech: "APEX OIL"
      },
      swatchCss: "linear-gradient(118deg, #f5f6f8 0 46%, #ff2418 46% 88%, #14161b 88% 100%)"
    }
  },
  {
    // 2. 1978 Black & Gold Pinstripe
    id: "retro_black_gold",
    name: "1978 Imperial Black & Gold #68",
    team: "Classic 1978",
    primary: "#0e1014",
    secondary: "#1a1814",
    accent: "#dfba52",
    number: "68",
    category: "retro",
    visual: {
      pattern: "retro78_pinstripe",
      finish: "gloss",
      bodyBase: "#0c0e12",
      bodySecondary: "#161410",
      stripePrimary: "#e2bc54",
      stripeSecondary: "#f6dc84",
      noseTip: "#0c0e12",
      airbox: "#0c0e12",
      halo: "#0c0e12",
      wingMain: "#0c0e12",
      endplate: "#0c0e12",
      rimColor: "#d6ad42",
      numberBg: "#0c0e12",
      numberColor: "#e2bc54",
      carbonExposure: 0,
      sponsors: {
        title: "IMPERIAL GOLD",
        wing: "IMPERIAL",
        nose: "REGAL",
        halo: "CHRONO",
        tech: "AURELIA"
      },
      swatchCss: "linear-gradient(135deg, #0c0e12 0 38%, #e2bc54 38% 43%, #0c0e12 43% 50%, #e2bc54 50% 55%, #0c0e12 55% 100%)"
    }
  },
  {
    // 3. 1993 Blue, Yellow & White
    id: "retro_tri_93",
    name: "1993 Savanna Tricolore #82",
    team: "Classic 1993",
    primary: "#133294",
    secondary: "#f8cb0e",
    accent: "#f4f6f8",
    number: "82",
    category: "retro",
    visual: {
      pattern: "retro93_tri",
      finish: "gloss",
      bodyBase: "#123296",
      bodySecondary: "#f8cb0e",
      stripePrimary: "#f5f7fa",
      stripeSecondary: "#e01e24",
      noseTip: "#123296",
      airbox: "#123296",
      halo: "#123296",
      wingMain: "#123296",
      endplate: "#f8cb0e",
      numberBg: "#f5f7fa",
      numberColor: "#e01e24",
      carbonExposure: 0,
      sponsors: {
        title: "SAVANNA",
        wing: "OPTIX",
        nose: "KAZE",
        halo: "VELOCE",
        tech: "PRISM"
      },
      swatchCss: "linear-gradient(128deg, #123296 0 38%, #f8cb0e 38% 68%, #e01e24 68% 74%, #f5f7fa 74% 100%)"
    }
  },
  {
    // 4. 2005 Sky-Blue & Yellow
    id: "retro_sky_05",
    name: "2005 Zephyr Sky & Gold #98",
    team: "Classic 2005",
    primary: "#36a8e0",
    secondary: "#ffd400",
    accent: "#0f234a",
    number: "98",
    category: "retro",
    visual: {
      pattern: "retro05_sky",
      finish: "gloss",
      bodyBase: "#34a8e2",
      bodySecondary: "#ffd500",
      stripePrimary: "#0e224a",
      stripeSecondary: "#ffffff",
      noseTip: "#ffd500",
      airbox: "#ffd500",
      halo: "#0e224a",
      wingMain: "#34a8e2",
      endplate: "#ffd500",
      numberBg: "#0e224a",
      numberColor: "#ffd500",
      carbonExposure: 0.1,
      sponsors: {
        title: "ZEPHYR",
        wing: "SONIC",
        nose: "SOLAR",
        halo: "NEXA",
        tech: "AETHER"
      },
      swatchCss: "linear-gradient(124deg, #34a8e2 0 46%, #0e224a 46% 53%, #ffd500 53% 100%)"
    }
  },
  {
    // 5. 2009 White & Fluoro-Lime
    id: "retro_fluoro_09",
    name: "2009 Brawler Fluoro #91",
    team: "Classic 2009",
    primary: "#f5f7fa",
    secondary: "#d8ff00",
    accent: "#111318",
    number: "91",
    category: "retro",
    visual: {
      pattern: "retro09_fluoro",
      finish: "gloss",
      bodyBase: "#f6f8fb",
      bodySecondary: "#d8ff00",
      stripePrimary: "#111318",
      stripeSecondary: "#d8ff00",
      noseTip: "#d8ff00",
      airbox: "#f6f8fb",
      halo: "#111318",
      wingMain: "#f6f8fb",
      endplate: "#d8ff00",
      numberBg: "#111318",
      numberColor: "#d8ff00",
      carbonExposure: 0.15,
      sponsors: {
        title: "BRAWLER",
        wing: "VEX",
        nose: "STRATA",
        halo: "ORBITAL",
        tech: "CORTEX"
      },
      swatchCss: "linear-gradient(130deg, #f6f8fb 0 56%, #111318 56% 63%, #d8ff00 63% 88%, #111318 88% 100%)"
    }
  },
  {
    // 6. 1999 Buzzing Yellow & Black
    id: "retro_hornet_99",
    name: "1999 Hornet Sting #94",
    team: "Classic 1999",
    primary: "#f6c90e",
    secondary: "#121318",
    accent: "#ff3b1f",
    number: "94",
    category: "retro",
    visual: {
      pattern: "retro99_hornet",
      finish: "gloss",
      bodyBase: "#f6c90e",
      bodySecondary: "#121318",
      stripePrimary: "#ff3b1f",
      stripeSecondary: "#ffffff",
      noseTip: "#121318",
      airbox: "#f6c90e",
      halo: "#121318",
      wingMain: "#121318",
      endplate: "#121318",
      numberBg: "#121318",
      numberColor: "#f6c90e",
      carbonExposure: 0.05,
      sponsors: {
        title: "HORNET",
        wing: "BEACON",
        nose: "VORTEX",
        halo: "KRONOS",
        tech: "SHIELD"
      },
      swatchCss: "linear-gradient(122deg, #f6c90e 0 50%, #121318 50% 62%, #f6c90e 62% 72%, #121318 72% 88%, #ff3b1f 88% 100%)"
    }
  }
];
var LIVERY_CATEGORY_LABELS = {
  house: "LibreCorsa",
  get grid2026() {
    return text("game.livery.grid2026");
  },
  get retro() {
    return text("game.livery.retro");
  },
  get mod() {
    return text("game.carQuality.mod");
  }
};
var DEFAULT_CUSTOM_LIVERY = {
  primary: "#00c8ff",
  secondary: "#12151e",
  accent: "#ff3355"
};
var CUSTOM_LIVERY_PALETTE = [
  { hex: "#eef2f6", get name() {
    return text("game.livery.colourChalk");
  } },
  { hex: "#141820", get name() {
    return text("game.livery.colourCarbon");
  } },
  { hex: "#b4b9c0", get name() {
    return text("game.livery.colourAlloy");
  } },
  { hex: "#dc0000", get name() {
    return text("game.livery.colourVermilion");
  } },
  { hex: "#ff7a00", get name() {
    return text("game.livery.colourPapaya");
  } },
  { hex: "#f0b429", get name() {
    return text("game.livery.colourGold");
  } },
  { hex: "#cedc00", get name() {
    return text("game.livery.colourVolt");
  } },
  { hex: "#0d6e4f", get name() {
    return text("game.livery.colourEmerald");
  } },
  { hex: "#00c8ff", get name() {
    return text("game.livery.colourCyan");
  } },
  { hex: "#1d4ed8", get name() {
    return text("game.livery.colourCobalt");
  } },
  { hex: "#1c2e6b", get name() {
    return text("game.livery.colourIndigo");
  } },
  { hex: "#ff4d94", get name() {
    return text("game.livery.colourMagenta");
  } }
];
var HEX_COLOR_RE = /^#[0-9a-fA-F]{6}$/;
function sanitizeCustomLivery(v) {
  const d = DEFAULT_CUSTOM_LIVERY;
  if (!v || typeof v !== "object") return { ...d };
  const o = v;
  const pick = (raw, fb) => typeof raw === "string" && HEX_COLOR_RE.test(raw) ? raw.toLowerCase() : fb;
  return {
    primary: pick(o.primary, d.primary),
    secondary: pick(o.secondary, d.secondary),
    accent: pick(o.accent, d.accent)
  };
}
function buildCustomLivery(colors) {
  const clean = sanitizeCustomLivery(colors);
  return {
    id: "custom",
    name: "Custom Paint",
    team: "Custom",
    primary: clean.primary,
    secondary: clean.secondary,
    accent: clean.accent,
    number: "26",
    category: "custom",
    visual: {
      pattern: "custom",
      finish: "satin",
      bodyBase: clean.primary,
      bodySecondary: clean.secondary,
      stripePrimary: clean.accent,
      stripeSecondary: "#f8fafc",
      noseTip: clean.secondary,
      airbox: clean.secondary,
      halo: clean.secondary,
      wingMain: clean.secondary,
      endplate: clean.primary,
      numberBg: clean.secondary,
      numberColor: clean.accent,
      carbonExposure: 0.75,
      sponsors: {
        title: "LIBRECORSA",
        wing: "APEX LABS",
        nose: "VELOX",
        halo: "KRONOS",
        tech: "STRATA"
      },
      swatchCss: `linear-gradient(126deg, ${clean.primary} 0 48%, ${clean.accent} 48% 60%, ${clean.secondary} 60% 100%)`
    }
  };
}
var LEGACY_LIVERY_ALIASES = {
  oracle_red_bull: "grid26_cobalt",
  retro_tri_92: "retro_tri_93",
  retro_emerald_91: "retro_fluoro_09",
  retro_powder_69: "retro_hornet_99"
};
var MOD_F1_LIVERIES = [];
function registerModF1Liveries(liveries) {
  MOD_F1_LIVERIES.length = 0;
  MOD_F1_LIVERIES.push(...liveries);
}
function modF1Liveries() {
  return MOD_F1_LIVERIES;
}
function liveryAppliesToCar(livery, carId) {
  if (!livery.atlas) return true;
  if ((carId === "lc26" || carId === "lc25") && livery.atlas[carId]) return true;
  return Boolean(livery.visual);
}
function liveriesForCar(carId) {
  return [...LIVERIES, ...MOD_F1_LIVERIES].filter((l) => liveryAppliesToCar(l, carId));
}
function resolveLivery(id, custom, carId) {
  if (id === "custom") return buildCustomLivery(custom ?? DEFAULT_CUSTOM_LIVERY);
  if (id) {
    const modHit = MOD_F1_LIVERIES.find((l) => l.id === id && liveryAppliesToCar(l, carId));
    if (modHit) return modHit;
  }
  const canonical = id ? LEGACY_LIVERY_ALIASES[id] ?? id : void 0;
  const builtIn = LIVERIES.find((l) => l.id === canonical && liveryAppliesToCar(l, carId));
  return builtIn ?? LIVERIES[0];
}
var AI_DRIVER_LIVERY_ID = {
  KIG: "grid26_papaya",
  MUS: "grid26_rosso",
  NYA: "grid26_silver",
  RUB: "grid26_cobalt",
  HUY: "grid26_titanium",
  GIS: "grid26_emerald",
  KAR: "grid26_bleu",
  NYU: "grid26_royal",
  BUT: "grid26_crest",
  RUH: "grid26_bianco",
  KIB: "grid26_carbon"
};
function liveryForDriverCode(code) {
  const mappedId = AI_DRIVER_LIVERY_ID[code];
  if (mappedId) {
    const found = LIVERIES.find((l) => l.id === mappedId);
    if (found) return found;
  }
  const grid = LIVERIES.filter((l) => l.category === "grid2026");
  const pool = grid.length > 0 ? grid : LIVERIES;
  let hash = 0;
  for (let i = 0; i < code.length; i++) hash = hash * 31 + code.charCodeAt(i) >>> 0;
  return pool[hash % pool.length] ?? LIVERIES[0];
}
function turnsOf(raw) {
  return raw.turns.map((t) => ({ ...t, sector: t.sector }));
}
var TURN_METADATA = turnsOf(startRaw);
function isInDrsZone(t) {
  const normT = (t % 1 + 1) % 1;
  for (const z of RWANDA_DRS_ZONES) {
    if (z.start <= z.end) {
      if (normT >= z.start && normT <= z.end) return true;
    } else {
      if (normT >= z.start || normT <= z.end) return true;
    }
  }
  return false;
}
var LEFT_HAND_TURNS = new Set(
  TURN_METADATA.filter((t) => t.direction === "left").map((t) => t.number)
);
var TURN_NAMES = new Map(TURN_METADATA.map((t) => [t.number, t.name]));
var RAW_DS = startRaw.samples.length ? startRaw.metadata.lengthMeters / startRaw.samples.length : 1;
function rawSampleAtS(s) {
  const n = activeRaw.samples.length;
  const i = (Math.round(s / RAW_DS) % n + n) % n;
  return activeRaw.samples[i];
}
function racingLineFor(line, vehicleId) {
  if (line !== "road") return line;
  return getActiveTrackMetadata().aiPlansByLine?.road?.[vehicleId]?.ok === true ? "road" : "gt3";
}
function planCheckFor(vehicleId, line) {
  const meta = getActiveTrackMetadata();
  const own = meta.aiPlansByLine?.[line]?.[vehicleId];
  if (own || line === "road" || tracksOwnPlanChecks(vehicleId)) return own;
  return meta.aiPlans?.[vehicleId];
}
var lerpOptional = (a, b, t) => a === void 0 || b === void 0 ? void 0 : a + (b - a) * t;
function getActiveTrackSource() {
  return { id: ACTIVE_TRACK_ID, raw: activeRaw };
}
function getActiveTrackMetadata() {
  return activeRaw.metadata;
}
function getActivePointToPoint() {
  return getActiveTrackMetadata().pointToPoint ?? null;
}
var activeLapWord = () => getActivePointToPoint() ? "Run" : "Lap";
function getActiveTimedLengthM() {
  return getActivePointToPoint()?.finishS ?? TRACK_TOTAL_LENGTH_M;
}
var cachedSurfaceTable = null;
function getActiveSurfaceTable() {
  if (cachedSurfaceTable?.raw !== activeRaw) {
    cachedSurfaceTable = { raw: activeRaw, table: resolveSurfaceTable(getActiveTrackMetadata().surfaceTable) };
  }
  return cachedSurfaceTable.table;
}
function refill(target, items) {
  target.length = 0;
  target.push(...items);
}
function setActiveTrack(id, raw) {
  const meta = raw.metadata;
  const rawDs = meta.lengthMeters / raw.samples.length;
  const drsZones = correctedDrsZones(id, meta.lengthMeters, raw.drsZones);
  const cameras = [...raw.cameras];
  const spawnGrid = [...raw.spawnGrid];
  const turns = turnsOf(raw);
  if (meta.baseAltitudeM === void 0) {
    console.warn(`Circuit "${id}" has no baseAltitudeM: air density as at sea level`);
  }
  activeRaw = raw;
  ACTIVE_TRACK_ID = id;
  TRACK_TOTAL_LENGTH_M = meta.lengthMeters;
  BASE_ALTITUDE_M = meta.baseAltitudeM ?? 0;
  refill(RWANDA_DRS_ZONES, drsZones);
  refill(RWANDA_TV_CAMERAS, cameras);
  refill(RWANDA_SPAWN_GRID, spawnGrid);
  refill(TURN_METADATA, turns);
  LEFT_HAND_TURNS = new Set(TURN_METADATA.filter((t) => t.direction === "left").map((t) => t.number));
  TURN_NAMES = new Map(TURN_METADATA.map((t) => [t.number, t.name]));
  RAW_DS = rawDs;
  cachedBuiltTrack = null;
  cachedSurfaceTable = null;
}
function getTurnInfoAtS(s, totalLen) {
  const wrapped = (s % totalLen + totalLen) % totalLen;
  const raw = rawSampleAtS(wrapped);
  const sector = raw.sec;
  const turnNumber = raw.turn;
  const turnName = TURN_NAMES.get(turnNumber) ?? (sector === 1 ? "Start / Finish Straight" : `Sector ${sector}`);
  return {
    sector,
    turnNumber,
    turnName,
    runoffStyle: raw.zone,
    minBankRad: (LEFT_HAND_TURNS.has(turnNumber) ? -1 : 1) * Math.abs(raw.b)
  };
}
var cachedBuiltTrack = null;
var LAT_PROFILE_OFFSETS = [-12, -8, -5, -2.5, 0, 2.5, 5, 8, 12];
var EDGE_COLUMN_RAMP_M = 0.5;
var LAT_CENTRE = LAT_PROFILE_OFFSETS.length - 1 >> 1;
function profileBetweenColumns(yp, lat) {
  for (let k = 0; k < LAT_PROFILE_OFFSETS.length - 1; k++) {
    const l0 = LAT_PROFILE_OFFSETS[k];
    const l1 = LAT_PROFILE_OFFSETS[k + 1];
    if (lat >= l0 && lat <= l1) return yp[k] + (yp[k + 1] - yp[k]) * (lat - l0) / (l1 - l0);
  }
  return yp[LAT_CENTRE];
}
function columnLat(side, m) {
  return Math.abs(LAT_PROFILE_OFFSETS[LAT_CENTRE + side * m]);
}
function columnLine(yp, side, m0, m1, x) {
  const y0 = yp[LAT_CENTRE + side * m0];
  const l0 = columnLat(side, m0);
  return y0 + (yp[LAT_CENTRE + side * m1] - y0) * (x - l0) / (columnLat(side, m1) - l0);
}
function roadSurface(yp, side, j, halfWidth, x) {
  if (j <= 1) return columnLine(yp, side, 0, 1, x);
  if (x <= columnLat(side, j - 1)) return profileBetweenColumns(yp, side * x);
  const w = Math.min(1, (halfWidth - columnLat(side, j)) / EDGE_COLUMN_RAMP_M);
  return (1 - w) * columnLine(yp, side, j - 2, j - 1, x) + w * columnLine(yp, side, j - 1, j, x);
}
function easeToColumn(yp, side, m, yEdge, halfWidth, lat) {
  const a = Math.abs(lat);
  if (m > LAT_CENTRE || a >= columnLat(side, m)) return profileBetweenColumns(yp, lat);
  return yEdge + (yp[LAT_CENTRE + side * m] - yEdge) * (a - halfWidth) / (columnLat(side, m) - halfWidth);
}
function roadProfileHeight(yp, halfWidth, lat) {
  const side = lat > 0 ? 1 : -1;
  const a = Math.abs(lat);
  let j = 0;
  while (j < LAT_CENTRE && columnLat(side, j + 1) < halfWidth) j++;
  if (a <= halfWidth) return roadSurface(yp, side, j, halfWidth, a);
  if (j >= LAT_CENTRE) return profileBetweenColumns(yp, lat);
  const yEdge = roadSurface(yp, side, j, halfWidth, halfWidth);
  const u = Math.min(1, (columnLat(side, j + 1) - halfWidth) / EDGE_COLUMN_RAMP_M);
  const next = easeToColumn(yp, side, j + 1, yEdge, halfWidth, lat);
  if (u >= 1 || j + 2 > LAT_CENTRE) return next;
  return u * next + (1 - u) * easeToColumn(yp, side, j + 2, yEdge, halfWidth, lat);
}
function evaluateSampleLateralHeightM(sample, lateralOffsetM) {
  const yp = sample.yProf;
  if (!yp || yp.length !== LAT_PROFILE_OFFSETS.length) {
    return sample.position.y - Math.sin(sample.bankingRad) * lateralOffsetM;
  }
  const n = LAT_PROFILE_OFFSETS.length;
  if (lateralOffsetM <= LAT_PROFILE_OFFSETS[0]) {
    const slopeLeft = (yp[1] - yp[0]) / (LAT_PROFILE_OFFSETS[1] - LAT_PROFILE_OFFSETS[0]);
    return yp[0] + slopeLeft * (lateralOffsetM - LAT_PROFILE_OFFSETS[0]);
  }
  if (lateralOffsetM >= LAT_PROFILE_OFFSETS[n - 1]) {
    const slopeRight = (yp[n - 1] - yp[n - 2]) / (LAT_PROFILE_OFFSETS[n - 1] - LAT_PROFILE_OFFSETS[n - 2]);
    return yp[n - 1] + slopeRight * (lateralOffsetM - LAT_PROFILE_OFFSETS[n - 1]);
  }
  return roadProfileHeight(yp, sample.width / 2, lateralOffsetM);
}
function catmullRomWeights(t) {
  const t2 = t * t;
  const t3 = t2 * t;
  return [
    0.5 * (-t3 + 2 * t2 - t),
    0.5 * (3 * t3 - 5 * t2 + 2),
    0.5 * (-3 * t3 + 4 * t2 + t),
    0.5 * (t3 - t2)
  ];
}
var VIR_NO_SHADOW_MATERIALS = [
  // Barriers, tyre walls, cones (keep PIT-WALL for pitlane grounding)
  "ARMCO GREEN",
  "ARMCO ORANGE",
  "TYRE01",
  "TYRE WALL1",
  "CONCRETE BARRIER",
  "BARRIER",
  "CONE",
  "CONCRETE BARRIER SOUTH PADDOCK",
  "CONCRETE WALL SOUTH PADDOCK",
  // Trackside workers, marshals, crowd
  "WORKERS",
  "MARSHALLS",
  "3DCROWD",
  "PeopleSit1",
  // Fence posts, paddock posts, bins
  "METALPOST02",
  "FENCE POST1",
  "PADDOCK POST",
  "RUBBISH BIN",
  // Distant off-track parked campers & spectator cars
  "05 - Default",
  "PARKED CARS",
  // Flat terrain, ground, water, edging, road, white lines spanning hill elevation
  "TERRAIN",
  "EDGING1",
  "WHITE-LINE",
  "WATER",
  "EARTH",
  "SKIDPAN",
  "PADDOCK MAIN",
  "ROAD",
  "ROAD_ALT1__asphalt-patriot_dds",
  "ASPHALT-PLAIN",
  "ROAD ALT1-3",
  "ROAD ALT1-2",
  "ASPHALT PLAIN DARK",
  "CONCRETE BEIGE",
  "CONCRETE-LIGHT"
];
var TRACK_NO_SHADOW_MATERIALS = {
  vir: VIR_NO_SHADOW_MATERIALS,
  vir_grand_east: VIR_NO_SHADOW_MATERIALS,
  vir_grand_west: VIR_NO_SHADOW_MATERIALS,
  vir_north: VIR_NO_SHADOW_MATERIALS,
  vir_patriot: VIR_NO_SHADOW_MATERIALS,
  vir_patriot_reverse: VIR_NO_SHADOW_MATERIALS,
  vir_south: VIR_NO_SHADOW_MATERIALS
};
function trackNoShadowMaterials(trackId, extra) {
  const builtIn = trackId ? TRACK_NO_SHADOW_MATERIALS[trackId] : void 0;
  if (!builtIn?.length && !extra?.length) return [];
  return [.../* @__PURE__ */ new Set([...builtIn ?? [], ...extra ?? []])];
}
var GAME_TRACK_SAMPLES = 1200;
var MAX_SAMPLE_SPACING_M = 5;
function trackSampleCount(lengthM, numSamples = GAME_TRACK_SAMPLES) {
  return numSamples >= GAME_TRACK_SAMPLES ? Math.max(numSamples, Math.ceil(lengthM / MAX_SAMPLE_SPACING_M)) : numSamples;
}
function getActiveTrackData(numSamples = GAME_TRACK_SAMPLES) {
  if (!ACTIVE_TRACK_ID) {
    throw new Error(
      `No circuit is active: activate one first. The default, ${DEFAULT_TRACK_ID}, is hosted on librecorsa.org (npm run fetch-dev-content puts it in public/ for scripts)`
    );
  }
  const count = trackSampleCount(activeRaw.metadata.lengthMeters, numSamples);
  if (cachedBuiltTrack && cachedBuiltTrack.samples.length === count && cachedBuiltTrack.id === ACTIVE_TRACK_ID) {
    return cachedBuiltTrack;
  }
  const rawSamples = activeRaw.samples;
  const rawCount = rawSamples.length;
  const totalLength = activeRaw.metadata.lengthMeters;
  const splinePts = rawSamples.map(
    (s) => new Vector3(s.p[0], s.p[1], s.p[2])
  );
  const spline = new CatmullRomCurve3(splinePts, true, "centripetal", 0.5);
  const NUM_SAMPLES = count;
  const ds = totalLength / NUM_SAMPLES;
  const positions = [];
  const racingOffsetsM = [];
  const gt3OffsetsM = [];
  const hasRoadLine = rawSamples.some((r) => r.roRoad !== void 0);
  const roadOffsetsM = [];
  const yProfs = [];
  const widths = [];
  const bankings = [];
  const grips = [];
  const aiSpeedsKmh = [];
  const edges = [];
  let rawIdx = 0;
  for (let i = 0; i < NUM_SAMPLES; i++) {
    const targetS = i * ds;
    while (rawIdx < rawCount - 1 && rawSamples[(rawIdx + 1) % rawCount].s <= targetS) {
      rawIdx++;
    }
    const r0 = rawSamples[rawIdx];
    const r1 = rawSamples[(rawIdx + 1) % rawCount];
    const s0 = r0.s;
    const s1 = rawIdx + 1 < rawCount ? r1.s : totalLength;
    const span = Math.max(1e-3, s1 - s0);
    const alpha = MathUtils.clamp((targetS - s0) / span, 0, 1);
    const rm1 = rawSamples[(rawIdx - 1 + rawCount) % rawCount];
    const r2 = rawSamples[(rawIdx + 2) % rawCount];
    const [cw0, cw1, cw2, cw3] = catmullRomWeights(alpha);
    const cubic = (a, b, c, d) => cw0 * a + cw1 * b + cw2 * c + cw3 * d;
    const cx = cubic(rm1.p[0], r0.p[0], r1.p[0], r2.p[0]);
    const cy = cubic(rm1.p[1], r0.p[1], r1.p[1], r2.p[1]);
    const cz = cubic(rm1.p[2], r0.p[2], r1.p[2], r2.p[2]);
    positions.push(new Vector3(cx, cy, cz));
    racingOffsetsM.push(cubic(rm1.ro, r0.ro, r1.ro, r2.ro));
    const roGt3 = (r) => r.roGt3 ?? r.ro;
    gt3OffsetsM.push(cubic(roGt3(rm1), roGt3(r0), roGt3(r1), roGt3(r2)));
    if (hasRoadLine) {
      const roRoad = (r) => r.roRoad ?? roGt3(r);
      roadOffsetsM.push(cubic(roRoad(rm1), roRoad(r0), roRoad(r1), roRoad(r2)));
    }
    widths.push(MathUtils.lerp(r0.w, r1.w, alpha));
    const meshBank = MathUtils.lerp(r0.b, r1.b, alpha);
    bankings.push(meshBank);
    const nLat = LAT_PROFILE_OFFSETS.length;
    if (rm1.yProf?.length === nLat && r0.yProf?.length === nLat && r1.yProf?.length === nLat && r2.yProf?.length === nLat) {
      const yp = new Array(nLat);
      for (let k = 0; k < nLat; k++) {
        yp[k] = cubic(rm1.yProf[k], r0.yProf[k], r1.yProf[k], r2.yProf[k]);
      }
      yProfs.push(yp);
    } else {
      yProfs.push(
        LAT_PROFILE_OFFSETS.map((lat) => cy - Math.sin(meshBank) * lat)
      );
    }
    grips.push(MathUtils.lerp(r0.g ?? 1, r1.g ?? 1, alpha));
    const v0 = r0.v ?? 315;
    const v1 = r1.v ?? 315;
    aiSpeedsKmh.push(MathUtils.lerp(v0, v1, alpha));
    const near = alpha < 0.5 ? r0 : r1;
    edges.push({
      rL: MathUtils.lerp(r0.rL, r1.rL, alpha),
      rR: MathUtils.lerp(r0.rR, r1.rR, alpha),
      gL: MathUtils.lerp(r0.gL, r1.gL, alpha),
      gR: MathUtils.lerp(r0.gR, r1.gR, alpha),
      wL: MathUtils.lerp(r0.wL, r1.wL, alpha),
      wR: MathUtils.lerp(r0.wR, r1.wR, alpha),
      kL: near.kL === 1,
      kR: near.kR === 1
    });
  }
  {
    const n = NUM_SAMPLES;
    const ys = positions.map((p) => p.y);
    const yp = yProfs.map((row) => row.slice());
    for (let i = 0; i < n; i++) {
      const a = (i - 1 + n) % n;
      const b = (i + 1) % n;
      positions[i].y = 0.25 * ys[a] + 0.5 * ys[i] + 0.25 * ys[b];
      for (let k = 0; k < yp[i].length; k++) {
        yProfs[i][k] = 0.25 * yp[a][k] + 0.5 * yp[i][k] + 0.25 * yp[b][k];
      }
    }
  }
  const idxStart = Math.round(15 / ds);
  const idxEnd = Math.round(195 / ds);
  const pStart = positions[idxStart].clone();
  const pEnd = positions[idxEnd].clone();
  const straightDirX = pEnd.x - pStart.x;
  const straightDirZ = pEnd.z - pStart.z;
  const straightLen = Math.hypot(straightDirX, straightDirZ) || 1;
  const ux = straightDirX / straightLen;
  const uz = straightDirZ / straightLen;
  let chordDeviationM = 0;
  for (let i = idxStart; i <= idxEnd; i++) {
    const dx = positions[i].x - pStart.x;
    const dz = positions[i].z - pStart.z;
    chordDeviationM = Math.max(chordDeviationM, Math.abs(dx * uz - dz * ux));
  }
  const snapStraight = chordDeviationM < 0.05;
  for (let i = 0; snapStraight && i < NUM_SAMPLES; i++) {
    const s = i * ds;
    if (s <= 230) {
      const blend = s < 15 ? MathUtils.smoothstep(s, 0, 15) : s <= 195 ? 1 : 1 - MathUtils.smoothstep(s, 195, 230);
      const dx = positions[i].x - pStart.x;
      const dz = positions[i].z - pStart.z;
      const projDist = dx * ux + dz * uz;
      const lineX = pStart.x + projDist * ux;
      const lineZ = pStart.z + projDist * uz;
      positions[i].x = MathUtils.lerp(positions[i].x, lineX, blend);
      positions[i].z = MathUtils.lerp(positions[i].z, lineZ, blend);
    }
  }
  const racingPositions = [];
  for (let i = 0; i < NUM_SAMPLES; i++) {
    const a = positions[(i - 2 + NUM_SAMPLES) % NUM_SAMPLES];
    const b = positions[(i + 2) % NUM_SAMPLES];
    const tx = b.x - a.x;
    const tz = b.z - a.z;
    const tl = Math.hypot(tx, tz) || 1;
    const e = racingOffsetsM[i];
    racingPositions.push(
      new Vector3(
        positions[i].x + -tz / tl * e,
        positions[i].y - Math.tan(bankings[i]) * e,
        positions[i].z + tx / tl * e
      )
    );
  }
  const tangents = [];
  const normals = [];
  const binormals = [];
  const curvatures = [];
  const verticalCurvatures = [];
  const slopeSins = [];
  const racingOffsetsNorm = [];
  const gt3OffsetsNorm = [];
  const roadOffsetsNorm = [];
  for (let i = 0; i < NUM_SAMPLES; i++) {
    const prev2 = positions[(i - 2 + NUM_SAMPLES) % NUM_SAMPLES];
    const next2 = positions[(i + 2) % NUM_SAMPLES];
    const curr = positions[i];
    const tangentRaw = next2.clone().sub(prev2);
    const segLen = Math.max(0.01, tangentRaw.length());
    const slopeSin = MathUtils.clamp(tangentRaw.y / segLen, -0.28, 0.28);
    slopeSins.push(slopeSin);
    const tangent = tangentRaw.clone().normalize();
    const rightFlat = new Vector3(-tangent.z, 0, tangent.x).normalize();
    const upFlat = new Vector3().crossVectors(rightFlat, tangent).normalize();
    const bankRad = bankings[i];
    const normal = upFlat.clone().applyAxisAngle(tangent, bankRad).normalize();
    const binormal = new Vector3().crossVectors(tangent, normal).normalize();
    tangents.push(tangent);
    normals.push(normal);
    binormals.push(binormal);
    const rPrev = racingPositions[(i - 4 + NUM_SAMPLES) % NUM_SAMPLES];
    const rCurr = racingPositions[i];
    const rNext = racingPositions[(i + 4) % NUM_SAMPLES];
    const vIn = new Vector2(
      rCurr.x - rPrev.x,
      rCurr.z - rPrev.z
    ).normalize();
    const vOut = new Vector2(
      rNext.x - rCurr.x,
      rNext.z - rCurr.z
    ).normalize();
    const cross = vIn.x * vOut.y - vIn.y * vOut.x;
    const dot = MathUtils.clamp(vIn.dot(vOut), -1, 1);
    const dThetaRace = Math.atan2(cross, dot);
    const chordLenRace = Math.max(
      1,
      Math.hypot(rNext.x - rPrev.x, rNext.z - rPrev.z)
    );
    const kRace = dThetaRace / (0.5 * chordLenRace);
    const cPrev = positions[(i - 4 + NUM_SAMPLES) % NUM_SAMPLES];
    const cNext = positions[(i + 4) % NUM_SAMPLES];
    const cIn = new Vector2(curr.x - cPrev.x, curr.z - cPrev.z).normalize();
    const cOut = new Vector2(cNext.x - curr.x, cNext.z - curr.z).normalize();
    const cCross = cIn.x * cOut.y - cIn.y * cOut.x;
    const cDot = MathUtils.clamp(cIn.dot(cOut), -1, 1);
    const dThetaCenter = Math.atan2(cCross, cDot);
    const chordLenCenter = Math.max(
      1,
      Math.hypot(cNext.x - cPrev.x, cNext.z - cPrev.z)
    );
    const kCenter = dThetaCenter / (0.5 * chordLenCenter);
    const kBlend = Math.abs(kCenter) > Math.abs(kRace) ? 0.55 * kCenter + 0.45 * kRace : 0.35 * kCenter + 0.65 * kRace;
    curvatures.push(kBlend);
    const prevSlope = (curr.y - prev2.y) / Math.max(0.5, prev2.distanceTo(curr));
    const nextSlope = (next2.y - curr.y) / Math.max(0.5, curr.distanceTo(next2));
    verticalCurvatures.push((nextSlope - prevSlope) / (2 * ds));
    racingOffsetsNorm.push(racingOffsetsM[i] / (widths[i] * AI_LINE_WIDTH_SCALE));
    gt3OffsetsNorm.push(gt3OffsetsM[i] / (widths[i] * AI_LINE_WIDTH_SCALE));
    if (hasRoadLine) roadOffsetsNorm.push(roadOffsetsM[i] / (widths[i] * AI_LINE_WIDTH_SCALE));
  }
  const samples = [];
  for (let i = 0; i < NUM_SAMPLES; i++) {
    const s = i * ds;
    const t = i / NUM_SAMPLES;
    const turnInfo = getTurnInfoAtS(s, totalLength);
    samples.push({
      index: i,
      s,
      t,
      position: positions[i],
      racingLinePos: racingPositions[i],
      yProf: yProfs[i],
      tangent: tangents[i],
      normal: normals[i],
      binormal: binormals[i],
      bankingRad: bankings[i],
      width: widths[i],
      curvature: curvatures[i],
      verticalCurvature: verticalCurvatures[i],
      slopeSin: slopeSins[i],
      sector: turnInfo.sector,
      turnNumber: turnInfo.turnNumber,
      turnName: turnInfo.turnName,
      runoffStyle: turnInfo.runoffStyle,
      kerbLeft: edges[i].kL,
      kerbRight: edges[i].kR,
      runoffLeftM: edges[i].rL,
      runoffRightM: edges[i].rR,
      gravelLeftM: edges[i].gL,
      gravelRightM: edges[i].gR,
      wallLeftM: edges[i].wL,
      wallRightM: edges[i].wR,
      drsZone: isInDrsZone(t),
      racingLineOffset: racingOffsetsNorm[i],
      racingLineOffsetGt3: gt3OffsetsNorm[i],
      ...hasRoadLine ? { racingLineOffsetRoad: roadOffsetsNorm[i] } : {},
      optimalSpeedKmh: 0,
      brakingZone: 0,
      gripMultiplier: grips[i]
    });
  }
  const nominalProfile = computeSpeedProfile(samples, createLc26ProfileCarModel("balanced"));
  for (let i = 0; i < NUM_SAMPLES; i++) {
    samples[i].optimalSpeedKmh = nominalProfile.speedMs[i] * 3.6;
    samples[i].brakeLimitKmh = nominalProfile.brakeEnvelopeMs[i] * 3.6;
    samples[i].brakingZone = brakingZoneLevel(nominalProfile.speedMs, i);
  }
  const splineDX = new Float64Array(NUM_SAMPLES);
  const splineDZ = new Float64Array(NUM_SAMPLES);
  {
    const rhsX = new Float64Array(NUM_SAMPLES);
    const rhsZ = new Float64Array(NUM_SAMPLES);
    for (let i = 0; i < NUM_SAMPLES; i++) {
      const pn = positions[(i + 1) % NUM_SAMPLES];
      const pp = positions[(i - 1 + NUM_SAMPLES) % NUM_SAMPLES];
      rhsX[i] = 3 * (pn.x - pp.x);
      rhsZ[i] = 3 * (pn.z - pp.z);
      splineDX[i] = rhsX[i] / 6;
      splineDZ[i] = rhsZ[i] / 6;
    }
    for (let iter = 0; iter < 60; iter++) {
      for (let i = 0; i < NUM_SAMPLES; i++) {
        const ip = (i - 1 + NUM_SAMPLES) % NUM_SAMPLES;
        const inx = (i + 1) % NUM_SAMPLES;
        splineDX[i] = (rhsX[i] - splineDX[ip] - splineDX[inx]) / 4;
        splineDZ[i] = (rhsZ[i] - splineDZ[ip] - splineDZ[inx]) / 4;
      }
    }
  }
  const samplePosX = new Float64Array(NUM_SAMPLES);
  const samplePosZ = new Float64Array(NUM_SAMPLES);
  const hTanX = new Float64Array(NUM_SAMPLES);
  const hTanZ = new Float64Array(NUM_SAMPLES);
  for (let i = 0; i < NUM_SAMPLES; i++) {
    samplePosX[i] = samples[i].position.x;
    samplePosZ[i] = samples[i].position.z;
    const len = Math.hypot(splineDX[i], splineDZ[i]) || 1;
    hTanX[i] = splineDX[i] / len;
    hTanZ[i] = splineDZ[i] / len;
  }
  const _herm = { x: 0, z: 0, dx: 0, dz: 0, ddx: 0, ddz: 0 };
  const _segTmp = { i0: 0, i1: 0, t: 0, lateralH: 0 };
  const _segChosen = { i0: 0, i1: 0, t: 0, lateralH: 0 };
  const _segFallback = { i0: 0, i1: 0, t: 0, lateralH: 0 };
  const _locScratch = { i0: 0, i1: 0, t: 0, s: 0, lateralH: 0 };
  const SEG_OFFSETS = [-1, 0, -2, 1];
  const hermiteXZInto = (i0, t) => {
    const i1 = i0 + 1 < NUM_SAMPLES ? i0 + 1 : 0;
    const p0x = samplePosX[i0];
    const p0z = samplePosZ[i0];
    const p1x = samplePosX[i1];
    const p1z = samplePosZ[i1];
    const m0x = splineDX[i0];
    const m0z = splineDZ[i0];
    const m1x = splineDX[i1];
    const m1z = splineDZ[i1];
    const t2 = t * t;
    const t3 = t2 * t;
    const h00 = 2 * t3 - 3 * t2 + 1;
    const h10 = t3 - 2 * t2 + t;
    const h01 = -2 * t3 + 3 * t2;
    const h11 = t3 - t2;
    const d00 = 6 * t2 - 6 * t;
    const d10 = 3 * t2 - 4 * t + 1;
    const d01 = -6 * t2 + 6 * t;
    const d11 = 3 * t2 - 2 * t;
    const e00 = 12 * t - 6;
    const e10 = 6 * t - 4;
    const e01 = -12 * t + 6;
    const e11 = 6 * t - 2;
    _herm.x = h00 * p0x + h10 * m0x + h01 * p1x + h11 * m1x;
    _herm.z = h00 * p0z + h10 * m0z + h01 * p1z + h11 * m1z;
    _herm.dx = d00 * p0x + d10 * m0x + d01 * p1x + d11 * m1x;
    _herm.dz = d00 * p0z + d10 * m0z + d01 * p1z + d11 * m1z;
    _herm.ddx = e00 * p0x + e10 * m0x + e01 * p1x + e11 * m1x;
    _herm.ddz = e00 * p0z + e10 * m0z + e01 * p1z + e11 * m1z;
  };
  const sampleCurvatureAtDistance = (s) => {
    const n = samples.length;
    const wrappedS = Number.isFinite(s) ? (s % totalLength + totalLength) % totalLength : 0;
    const exactIdx = wrappedS / totalLength * n;
    const fIdx = Math.floor(exactIdx);
    const idx0 = fIdx % n;
    const idx1 = idx0 + 1 < n ? idx0 + 1 : 0;
    const alpha = exactIdx - fIdx;
    const c0 = samples[idx0].curvature;
    return c0 + (samples[idx1].curvature - c0) * alpha;
  };
  const getSampleAtDistanceInto = (s, out) => {
    const n = samples.length;
    const wrappedS = Number.isFinite(s) ? (s % totalLength + totalLength) % totalLength : 0;
    const exactIdx = wrappedS / totalLength * n;
    const fIdx = Math.floor(exactIdx);
    const idx0 = fIdx % n;
    const idx1 = idx0 + 1 < n ? idx0 + 1 : 0;
    const alpha = exactIdx - fIdx;
    const s0 = samples[idx0];
    const s1 = samples[idx1];
    const sPrev = samples[idx0 > 0 ? idx0 - 1 : n - 1];
    const sNext = samples[idx1 + 1 < n ? idx1 + 1 : 0];
    const a2 = alpha * alpha;
    const a3 = a2 * alpha;
    const w0 = 0.5 * (-a3 + 2 * a2 - alpha);
    const w1 = 0.5 * (3 * a3 - 5 * a2 + 2);
    const w2 = 0.5 * (-3 * a3 + 4 * a2 + alpha);
    const w3 = 0.5 * (a3 - a2);
    if (s0.yProf && s1.yProf && sPrev.yProf && sNext.yProf) {
      const len = s0.yProf.length;
      let yp = out.yProf;
      if (!yp || yp.length !== len) {
        yp = new Array(len);
        out.yProf = yp;
      }
      for (let k = 0; k < len; k++) {
        yp[k] = w0 * sPrev.yProf[k] + w1 * s0.yProf[k] + w2 * s1.yProf[k] + w3 * sNext.yProf[k];
      }
    } else {
      out.yProf = void 0;
    }
    hermiteXZInto(idx0, alpha);
    const posY = w0 * sPrev.position.y + w1 * s0.position.y + w2 * s1.position.y + w3 * sNext.position.y;
    out.position.set(_herm.x, posY, _herm.z);
    if (s0.racingLinePos && s1.racingLinePos) {
      (out.racingLinePos ??= new Vector3()).lerpVectors(s0.racingLinePos, s1.racingLinePos, alpha);
    } else {
      out.racingLinePos = void 0;
    }
    out.tangent.lerpVectors(s0.tangent, s1.tangent, alpha).normalize();
    out.normal.lerpVectors(s0.normal, s1.normal, alpha).normalize();
    out.binormal.lerpVectors(s0.binormal, s1.binormal, alpha).normalize();
    out.index = s0.index;
    out.s = wrappedS;
    out.t = wrappedS / totalLength;
    out.bankingRad = s0.bankingRad + (s1.bankingRad - s0.bankingRad) * alpha;
    out.width = s0.width + (s1.width - s0.width) * alpha;
    out.curvature = s0.curvature + (s1.curvature - s0.curvature) * alpha;
    out.verticalCurvature = s0.verticalCurvature + (s1.verticalCurvature - s0.verticalCurvature) * alpha;
    out.slopeSin = s0.slopeSin + (s1.slopeSin - s0.slopeSin) * alpha;
    out.sector = s0.sector;
    out.turnNumber = s0.turnNumber;
    out.turnName = s0.turnName;
    out.runoffStyle = s0.runoffStyle;
    out.kerbLeft = s0.kerbLeft;
    out.kerbRight = s0.kerbRight;
    out.drsZone = s0.drsZone;
    out.racingLineOffset = s0.racingLineOffset + (s1.racingLineOffset - s0.racingLineOffset) * alpha;
    const gt30 = s0.racingLineOffsetGt3 ?? s0.racingLineOffset;
    const gt31 = s1.racingLineOffsetGt3 ?? s1.racingLineOffset;
    out.racingLineOffsetGt3 = gt30 + (gt31 - gt30) * alpha;
    out.racingLineOffsetRoad = lerpOptional(s0.racingLineOffsetRoad, s1.racingLineOffsetRoad, alpha);
    out.optimalSpeedKmh = s0.optimalSpeedKmh + (s1.optimalSpeedKmh - s0.optimalSpeedKmh) * alpha;
    const bl0 = s0.brakeLimitKmh ?? s0.optimalSpeedKmh;
    const bl1 = s1.brakeLimitKmh ?? s1.optimalSpeedKmh;
    out.brakeLimitKmh = bl0 + (bl1 - bl0) * alpha;
    out.brakingZone = s0.brakingZone;
    const g0 = s0.gripMultiplier ?? 1;
    const g1 = s1.gripMultiplier ?? 1;
    out.gripMultiplier = g0 + (g1 - g0) * alpha;
    out.runoffLeftM = s0.runoffLeftM;
    out.runoffRightM = s0.runoffRightM;
    out.gravelLeftM = s0.gravelLeftM;
    out.gravelRightM = s0.gravelRightM;
    out.wallLeftM = s0.wallLeftM;
    out.wallRightM = s0.wallRightM;
    return out;
  };
  const getSampleAtDistance = (s) => {
    const n = samples.length;
    const wrappedS = Number.isFinite(s) ? (s % totalLength + totalLength) % totalLength : 0;
    const exactIdx = wrappedS / totalLength * n;
    const fIdx = Math.floor(exactIdx);
    const idx0 = fIdx % n;
    const idx1 = idx0 + 1 < n ? idx0 + 1 : 0;
    const alpha = exactIdx - fIdx;
    const s0 = samples[idx0];
    const s1 = samples[idx1];
    const sPrev = samples[idx0 > 0 ? idx0 - 1 : n - 1];
    const sNext = samples[idx1 + 1 < n ? idx1 + 1 : 0];
    const a2 = alpha * alpha;
    const a3 = a2 * alpha;
    const w0 = 0.5 * (-a3 + 2 * a2 - alpha);
    const w1 = 0.5 * (3 * a3 - 5 * a2 + 2);
    const w2 = 0.5 * (-3 * a3 + 4 * a2 + alpha);
    const w3 = 0.5 * (a3 - a2);
    let interpYProf;
    if (s0.yProf && s1.yProf && sPrev.yProf && sNext.yProf) {
      const len = s0.yProf.length;
      interpYProf = new Array(len);
      for (let k = 0; k < len; k++) {
        interpYProf[k] = w0 * sPrev.yProf[k] + w1 * s0.yProf[k] + w2 * s1.yProf[k] + w3 * sNext.yProf[k];
      }
    }
    hermiteXZInto(idx0, alpha);
    const posY = w0 * sPrev.position.y + w1 * s0.position.y + w2 * s1.position.y + w3 * sNext.position.y;
    const gt30 = s0.racingLineOffsetGt3 ?? s0.racingLineOffset;
    const gt31 = s1.racingLineOffsetGt3 ?? s1.racingLineOffset;
    const bl0 = s0.brakeLimitKmh ?? s0.optimalSpeedKmh;
    const bl1 = s1.brakeLimitKmh ?? s1.optimalSpeedKmh;
    const g0 = s0.gripMultiplier ?? 1;
    const g1 = s1.gripMultiplier ?? 1;
    return {
      ...s0,
      s: wrappedS,
      t: wrappedS / totalLength,
      position: new Vector3(_herm.x, posY, _herm.z),
      racingLinePos: s0.racingLinePos && s1.racingLinePos ? new Vector3().lerpVectors(s0.racingLinePos, s1.racingLinePos, alpha) : void 0,
      yProf: interpYProf,
      tangent: new Vector3().lerpVectors(s0.tangent, s1.tangent, alpha).normalize(),
      normal: new Vector3().lerpVectors(s0.normal, s1.normal, alpha).normalize(),
      binormal: new Vector3().lerpVectors(s0.binormal, s1.binormal, alpha).normalize(),
      bankingRad: s0.bankingRad + (s1.bankingRad - s0.bankingRad) * alpha,
      width: s0.width + (s1.width - s0.width) * alpha,
      curvature: s0.curvature + (s1.curvature - s0.curvature) * alpha,
      verticalCurvature: s0.verticalCurvature + (s1.verticalCurvature - s0.verticalCurvature) * alpha,
      slopeSin: s0.slopeSin + (s1.slopeSin - s0.slopeSin) * alpha,
      racingLineOffset: s0.racingLineOffset + (s1.racingLineOffset - s0.racingLineOffset) * alpha,
      racingLineOffsetGt3: gt30 + (gt31 - gt30) * alpha,
      racingLineOffsetRoad: lerpOptional(s0.racingLineOffsetRoad, s1.racingLineOffsetRoad, alpha),
      optimalSpeedKmh: s0.optimalSpeedKmh + (s1.optimalSpeedKmh - s0.optimalSpeedKmh) * alpha,
      brakeLimitKmh: bl0 + (bl1 - bl0) * alpha,
      gripMultiplier: g0 + (g1 - g0) * alpha
    };
  };
  const solveSegmentInto = (worldX, worldZ, i0, out) => {
    const i1 = i0 + 1 < NUM_SAMPLES ? i0 + 1 : 0;
    const a0x = samplePosX[i0];
    const a0z = samplePosZ[i0];
    const dx = samplePosX[i1] - a0x;
    const dz = samplePosZ[i1] - a0z;
    const rx = worldX - a0x;
    const rz = worldZ - a0z;
    const t0x = hTanX[i0];
    const t0z = hTanZ[i0];
    const ex = hTanX[i1] - t0x;
    const ez = hTanZ[i1] - t0z;
    const c = rx * t0x + rz * t0z;
    const b = rx * ex + rz * ez - (dx * t0x + dz * t0z);
    const a = -(dx * ex + dz * ez);
    let t = Math.abs(b) > 1e-9 ? -c / b : 0;
    for (let k = 0; k < 3; k++) {
      const df = b + 2 * a * t;
      if (Math.abs(df) < 1e-9) break;
      t -= (c + b * t + a * t * t) / df;
    }
    hermiteXZInto(i0, t);
    for (let k = 0; k < 4; k++) {
      const px = worldX - _herm.x;
      const pz = worldZ - _herm.z;
      const f = px * _herm.dx + pz * _herm.dz;
      const df = -(_herm.dx * _herm.dx + _herm.dz * _herm.dz) + px * _herm.ddx + pz * _herm.ddz;
      if (Math.abs(df) < 1e-9) break;
      let step = f / df;
      if (step < -0.5) step = -0.5;
      else if (step > 0.5) step = 0.5;
      t -= step;
      hermiteXZInto(i0, t);
      if (Math.abs(step) < 1e-7) break;
    }
    const tLen = Math.hypot(_herm.dx, _herm.dz) || 1;
    const lateralH = ((worldX - _herm.x) * -_herm.dz + (worldZ - _herm.z) * _herm.dx) / tLen;
    out.i0 = i0;
    out.i1 = i1;
    out.t = t;
    out.lateralH = lateralH;
  };
  const locateWorldPointInto = (worldX, worldZ, out, hintS) => {
    const n = NUM_SAMPLES;
    let bestIdx = 0;
    let bestDistSq = Infinity;
    if (hintS !== void 0 && Number.isFinite(hintS)) {
      const wrappedHint = (hintS % totalLength + totalLength) % totalLength;
      const centerIdx = Math.floor(wrappedHint / totalLength * n) % n;
      const searchRadius = 40;
      for (let offset = -searchRadius; offset <= searchRadius; offset++) {
        let idx = centerIdx + offset;
        if (idx < 0) idx += n;
        else if (idx >= n) idx -= n;
        const dx = worldX - samplePosX[idx];
        const dz = worldZ - samplePosZ[idx];
        const dSq = dx * dx + dz * dz;
        if (dSq < bestDistSq) {
          bestDistSq = dSq;
          bestIdx = idx;
        }
      }
    }
    if (bestDistSq > 1225) {
      bestDistSq = Infinity;
      for (let i = 0; i < n; i++) {
        const dx = worldX - samplePosX[i];
        const dz = worldZ - samplePosZ[i];
        const dSq = dx * dx + dz * dz;
        if (dSq < bestDistSq) {
          bestDistSq = dSq;
          bestIdx = i;
        }
      }
    }
    let hasChosen = false;
    let hasFallback = false;
    let fallbackOut = Infinity;
    for (let k = 0; k < 4; k++) {
      const off = SEG_OFFSETS[k];
      let segIdx = bestIdx + off;
      if (segIdx < 0) segIdx += n;
      else if (segIdx >= n) segIdx -= n;
      solveSegmentInto(worldX, worldZ, segIdx, _segTmp);
      if (_segTmp.t >= 0 && _segTmp.t <= 1) {
        if (!hasChosen || Math.abs(_segTmp.lateralH) < Math.abs(_segChosen.lateralH)) {
          _segChosen.i0 = _segTmp.i0;
          _segChosen.i1 = _segTmp.i1;
          _segChosen.t = _segTmp.t;
          _segChosen.lateralH = _segTmp.lateralH;
          hasChosen = true;
        }
      } else {
        const outDist = _segTmp.t < 0 ? -_segTmp.t : _segTmp.t - 1;
        if (outDist < fallbackOut) {
          fallbackOut = outDist;
          _segFallback.i0 = _segTmp.i0;
          _segFallback.i1 = _segTmp.i1;
          _segFallback.t = _segTmp.t;
          _segFallback.lateralH = _segTmp.lateralH;
          hasFallback = true;
        }
      }
      if (hasChosen && off === 0) break;
    }
    if (!hasChosen) {
      solveSegmentInto(worldX, worldZ, hasFallback ? _segFallback.i0 : bestIdx, _segChosen);
      const tVal = _segChosen.t;
      _segChosen.t = Number.isFinite(tVal) ? tVal < 0 ? 0 : tVal > 1 ? 1 : tVal : 0;
    }
    const s = ((_segChosen.i0 + _segChosen.t) * ds % totalLength + totalLength) % totalLength;
    out.i0 = _segChosen.i0;
    out.i1 = _segChosen.i1;
    out.t = _segChosen.t;
    out.lateralH = _segChosen.lateralH;
    out.s = s;
  };
  const locateWorldPointFn = (worldX, worldZ, hintS) => {
    locateWorldPointInto(worldX, worldZ, _locScratch, hintS);
    return {
      i0: _locScratch.i0,
      i1: _locScratch.i1,
      t: _locScratch.t,
      lateralH: _locScratch.lateralH,
      s: _locScratch.s
    };
  };
  const projectWorldToTrackInto = (worldX, worldZ, out, hintS) => {
    locateWorldPointInto(worldX, worldZ, _locScratch, hintS);
    const sample = getSampleAtDistanceInto(_locScratch.s, out.sample);
    const bHorizLen = Math.hypot(sample.binormal.x, sample.binormal.z) || 1;
    const cosBank = bHorizLen > 0.85 ? bHorizLen : 0.85;
    out.s = _locScratch.s;
    out.lateralOffset = _locScratch.lateralH / cosBank;
    out.distSq = _locScratch.lateralH * _locScratch.lateralH;
    return out;
  };
  const projectWorldToTrackFn = (worldX, worldZ, hintS) => {
    locateWorldPointInto(worldX, worldZ, _locScratch, hintS);
    const sample = getSampleAtDistance(_locScratch.s);
    const bHorizLen = Math.hypot(sample.binormal.x, sample.binormal.z) || 1;
    const cosBank = bHorizLen > 0.85 ? bHorizLen : 0.85;
    return {
      sample,
      s: _locScratch.s,
      lateralOffset: _locScratch.lateralH / cosBank,
      distSq: _locScratch.lateralH * _locScratch.lateralH
    };
  };
  const meshMeta = getActiveTrackMetadata().mesh;
  const meshUrl = meshMeta?.url;
  if (!meshUrl) console.warn(`Circuit "${ACTIVE_TRACK_ID}" has no mesh url: drawing the procedural stand-in`);
  const noShadowMeshes = meshMeta?.noShadowMeshes?.length ? [...meshMeta.noShadowMeshes] : void 0;
  const mergedNoShadowMaterials = trackNoShadowMaterials(ACTIVE_TRACK_ID, meshMeta?.noShadowMaterials);
  const noShadowMaterials = mergedNoShadowMaterials.length ? mergedNoShadowMaterials : void 0;
  cachedBuiltTrack = {
    id: ACTIVE_TRACK_ID,
    pointToPoint: getActiveTrackMetadata().pointToPoint,
    meshUrl,
    roadMaterials: meshMeta?.roadMaterials,
    sceneryCuts: meshMeta?.cutBoxes,
    sceneryCutMaterials: meshMeta?.cutMaterials,
    sceneryUrls: meshMeta?.scenery,
    noShadowMeshes,
    noShadowMaterials,
    otherLayoutRoads: getActiveTrackMetadata().otherLayoutRoads,
    nightLighting: getActiveTrackMetadata().nightLighting,
    spawnGrid: [...RWANDA_SPAWN_GRID],
    samples,
    totalLengthM: totalLength,
    spline,
    getSampleAtDistance,
    getSampleAtDistanceInto,
    sampleCurvatureAtDistance,
    projectWorldToTrack: projectWorldToTrackFn,
    projectWorldToTrackInto,
    locateWorldPoint: locateWorldPointFn
  };
  const built = cachedBuiltTrack;
  const pitData = activeRaw.pitLane;
  const pitboxes = activeRaw.metadata.pitboxes;
  let pitModel;
  const pitTrackId = ACTIVE_TRACK_ID;
  Object.defineProperty(built, "pitLane", {
    enumerable: false,
    get: () => pitModel === void 0 ? pitModel = PitLaneModel.build(pitData, built, pitboxes, pitTrackId) : pitModel
  });
  return cachedBuiltTrack;
}
function getTrackData() {
  return getActiveTrackData(1200);
}
function sampleTrackAtDistance(s) {
  return getActiveTrackData(1200).getSampleAtDistance(s);
}
function projectWorldToTrack(worldX, worldZ, hintS) {
  return getActiveTrackData(1200).projectWorldToTrack(worldX, worldZ, hintS);
}
function findClosestTrackSample(worldPos, hintS) {
  const proj = projectWorldToTrack(worldPos.x, worldPos.z, hintS);
  return {
    sample: proj.sample,
    lateralOffset: proj.lateralOffset
  };
}
function getTracksideTvCameras() {
  return RWANDA_TV_CAMERAS;
}
function getActiveTvCamera(progress01) {
  const p = (progress01 % 1 + 1) % 1;
  for (const cam of RWANDA_TV_CAMERAS) {
    if (p >= cam.inPoint && p <= cam.outPoint) {
      return cam;
    }
  }
  return RWANDA_TV_CAMERAS[0];
}

export {
  F1_2026_ERS,
  DEPLOY_THROTTLE_START,
  CUT_ENERGY_MARGIN_J,
  ersValueSPerMJ,
  Ers2026Control,
  SLICK_TRAITS,
  WET_TYRE_TRAITS,
  F1_RAIN_TYRE_PACK,
  f1RainTraits,
  NUZZI_RAIN_TYRE_DESIGN,
  isRearFlapAllowedInWet,
  wetnessFromWater,
  wetGripFactor,
  wetPneumaticTrailScale,
  hydrodynamicDragN,
  evaluateFlashTempAndWlfGrip,
  evaluateWlfGripMultiplier,
  dynamicBristleRelaxationScale,
  surfaceWetMultiplier,
  wetWearScale,
  wetHeatScale,
  wetRoadCoolingWK,
  wetExternalGasCoolingWK,
  rimWetEnvironmentCoolingWK,
  LC26_TYRES,
  LC26_TYRE_SETUP_RANGES,
  LC26_CHASSIS,
  LC26_WINGS,
  LC26_ACTIVE_AERO_TRANSITION_S,
  LC26_ENGINE,
  LC26_ERS,
  mgukDeployCapW,
  LC26_DRIVETRAIN,
  LC26_BRAKES,
  computeRollCentreHeight,
  PIT_LIMIT_KMH_DEFAULT,
  PitLaneTracker,
  Lut,
  LC26_CG_HEIGHT_M,
  createWingRuntimes,
  wingAngleDeg,
  aiLineOffsetM,
  withPlanningGrip,
  NOMINAL_AIR_DENSITY,
  lc26FullBrakeForceN,
  createLc26ProfileCarModel,
  computeSpeedProfile,
  brakingGuideFor,
  circuitBrakingGuide,
  sampleProfile,
  DEFAULT_SURFACE_TABLE,
  surfaceDragN,
  isTrackSurfaceKind,
  KERB_PROFILE_L,
  kerbProfileM,
  surfaceRippleM,
  planLookS,
  tracksOwnPlanChecks,
  DEFAULT_TRACK_ID,
  DEFAULT_TRACK_FILE,
  ACTIVE_TRACK_ID,
  BASE_ALTITUDE_M,
  TRACK_TOTAL_LENGTH_M,
  inDeadZone,
  createTrackSampleBuffer,
  RWANDA_DRS_ZONES,
  RWANDA_TV_CAMERAS,
  RWANDA_SPAWN_GRID,
  LIVERIES,
  LIVERY_CATEGORY_LABELS,
  DEFAULT_CUSTOM_LIVERY,
  CUSTOM_LIVERY_PALETTE,
  sanitizeCustomLivery,
  buildCustomLivery,
  registerModF1Liveries,
  modF1Liveries,
  liveryAppliesToCar,
  liveriesForCar,
  resolveLivery,
  liveryForDriverCode,
  TURN_METADATA,
  racingLineFor,
  planCheckFor,
  getActiveTrackSource,
  getActiveTrackMetadata,
  getActivePointToPoint,
  activeLapWord,
  getActiveTimedLengthM,
  getActiveSurfaceTable,
  setActiveTrack,
  LAT_PROFILE_OFFSETS,
  evaluateSampleLateralHeightM,
  catmullRomWeights,
  trackNoShadowMaterials,
  GAME_TRACK_SAMPLES,
  MAX_SAMPLE_SPACING_M,
  trackSampleCount,
  getActiveTrackData,
  getTrackData,
  sampleTrackAtDistance,
  projectWorldToTrack,
  findClosestTrackSample,
  getTracksideTvCameras,
  getActiveTvCamera
};
