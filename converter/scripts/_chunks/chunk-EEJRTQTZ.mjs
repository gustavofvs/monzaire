import { createRequire as __lcCreateRequire } from "node:module";
import { existsSync as __lcExists } from "node:fs";
import { fileURLToPath as __lcFileURLToPath, pathToFileURL as __lcPathToFileURL } from "node:url";
import { dirname as __lcDirname, join as __lcJoin } from "node:path";
const require = __lcCreateRequire(import.meta.url);
const __lcRoot = (() => { let d = __lcDirname(__lcFileURLToPath(import.meta.url)); while (!__lcExists(__lcJoin(d, "converter.json")) && __lcDirname(d) !== d) d = __lcDirname(d); return d; })();
const __lcUrlOf = (rel) => __lcPathToFileURL(__lcJoin(__lcRoot, rel)).href;
import {
  physicsLap
} from "./chunk-ZIS7OASZ.mjs";
import {
  loadGlbGeometry
} from "./chunk-4UKR5ZUR.mjs";
import {
  G,
  carLimitsFor,
  pathGeometry,
  planSpeeds
} from "./chunk-KHJ6GSIE.mjs";
import {
  getActiveTrackData,
  setActiveTrack
} from "./chunk-GYIERVA6.mjs";
import {
  __require
} from "./chunk-P7V2EJ4H.mjs";

// scripts/ai/lib/line-cost-incremental.ts
var WALL_W = 200;
var LOCK_W = 1e3;
var COMBINED_EXP = 2;
var longShare = (aLatUsed, aLatMax) => {
  const r = Math.min(1, Math.abs(aLatUsed) / Math.max(1e-6, aLatMax));
  return Math.pow(Math.max(0, 1 - Math.pow(r, COMBINED_EXP)), 1 / COMBINED_EXP);
};
function cyclicRanges(lo, hi, n, out = []) {
  if (hi - lo + 1 >= n) {
    out.push(0, n - 1);
    return out;
  }
  const a = (lo % n + n) % n;
  const b = a + (hi - lo);
  if (b < n) out.push(a, b);
  else out.push(a, n - 1, 0, b - n);
  return out;
}
var Journal = class {
  arrays = [];
  shadows = [];
  entries = [];
  track(arr) {
    this.arrays.push(arr);
    this.shadows.push(new Float64Array(arr.length));
    return this.arrays.length - 1;
  }
  /** Keeps a's old values over the index range [a, b] */
  save(id, a, b) {
    this.shadows[id].set(this.arrays[id].subarray(a, b + 1), a);
    this.entries.push(id, a, b);
  }
  /** The shadow of an array, for a caller that keeps old values itself as it writes (then `record`s the ranges) */
  shadow(id) {
    return this.shadows[id];
  }
  /** Index range [a, b] of an array whose old values the caller put in its shadow */
  record(id, a, b) {
    this.entries.push(id, a, b);
  }
  undo() {
    const e = this.entries;
    for (let k = e.length - 3; k >= 0; k -= 3) {
      const id = e[k], a = e[k + 1], b = e[k + 2];
      this.arrays[id].set(this.shadows[id].subarray(a, b + 1), a);
    }
    this.entries = [];
  }
  clear() {
    this.entries = [];
  }
};
var win = (lo, hi, n, all) => all ? [0, n - 1] : cyclicRanges(lo, hi, n);
var first = (rs, n) => {
  let f = n;
  for (let r = 0; r < rs.length; r += 2) f = Math.min(f, rs[r]);
  return f;
};
var LineGeometry = class {
  constructor(t, param, b, c, span, j) {
    this.t = t;
    this.b = b;
    this.c = c;
    this.span = span;
    this.j = j;
    const n = this.n = t.n;
    this.m = param.m;
    const arr = () => new Float64Array(n);
    [this.off, this.px, this.pz, this.seg, this.raw, this.kap] = [arr(), arr(), arr(), arr(), arr(), arr()];
    this.ids = [this.off, this.px, this.pz, this.seg, this.raw, this.kap].map((a) => j.track(a));
  }
  t;
  b;
  c;
  span;
  j;
  n;
  m;
  off;
  px;
  pz;
  seg;
  raw;
  kap;
  ids;
  /** Saves the old values over each range, then sets each index in them */
  each(rs, id, f) {
    for (let r = 0; r < rs.length; r += 2) {
      this.j.save(id, rs[r], rs[r + 1]);
      for (let i = rs[r]; i <= rs[r + 1]; i++) f(i);
    }
  }
  /**
   * After the caller moved controls ka..kb (a cyclic run: ka may be below 0, kb above m − 1), or all of them. Returns
   * the grid points moved (g0..g1, unwrapped) and the ranges the step lengths and the curvature changed over
   */
  update(ka, kb, all) {
    const { n, m, t, span } = this;
    const [idOff, idPx, idPz, idSeg, idRaw, idKap] = this.ids;
    let g0 = Math.floor((ka - 2) * n / m) - 1;
    let g1 = Math.ceil((kb + 2) * n / m) + 1;
    if (all || g1 - g0 + 1 + 16 > n / 2) {
      all = true;
      g0 = 0;
      g1 = n - 1;
    }
    const c = this.c, lo = this.b.lo, hi = this.b.hi;
    const off = this.off, px = this.px, pz = this.pz, seg = this.seg, raw = this.raw, kap = this.kap;
    const wOff = win(g0, g1, n, all);
    this.each(wOff, idOff, (i) => {
      const u = i * m / n;
      const k = Math.floor(u);
      const s = u - k;
      const p0 = c[(k - 1 + m) % m], p1 = c[k % m], p2 = c[(k + 1) % m], p3 = c[(k + 2) % m];
      const v = 0.5 * (2 * p1 + (-p0 + p2) * s + (2 * p0 - 5 * p1 + 4 * p2 - p3) * s * s + (-p0 + 3 * p1 - 3 * p2 + p3) * s * s * s);
      off[i] = Math.min(hi[i], Math.max(lo[i], v));
    });
    this.each(wOff, idPx, (i) => px[i] = t.x[i] + t.rx[i] * off[i]);
    this.each(wOff, idPz, (i) => pz[i] = t.z[i] + t.rz[i] * off[i]);
    const wSeg = win(g0 - 1, g1, n, all);
    this.each(wSeg, idSeg, (i) => {
      const jj = (i + 1) % n;
      seg[i] = Math.hypot(px[jj] - px[i], pz[jj] - pz[i]);
    });
    this.each(win(g0 - span, g1 + span, n, all), idRaw, (i) => {
      const a = (i - span + n) % n, b = (i + span) % n;
      const ax = px[a], az = pz[a], bx = px[i], bz = pz[i], cx = px[b], cz = pz[b];
      const cross = (bx - ax) * (cz - az) - (bz - az) * (cx - ax);
      const d1 = Math.hypot(bx - ax, bz - az), d2 = Math.hypot(cx - bx, cz - bz), d3 = Math.hypot(cx - ax, cz - az);
      const kk = 2 * Math.abs(cross) / Math.max(1e-6, d1 * d2 * d3);
      const mx = 0.5 * (ax + cx), mz = 0.5 * (az + cz);
      const side = (mx - bx) * t.rx[i] + (mz - bz) * t.rz[i];
      raw[i] = side >= 0 ? kk : -kk;
    });
    const wKap = win(g0 - span - 1, g1 + span + 1, n, all);
    this.each(wKap, idKap, (i) => {
      let sum = 0;
      for (let k = -1; k <= 1; k++) sum += raw[(i + k + n) % n];
      kap[i] = sum / 3;
    });
    return { all, g0, g1, wSeg, wKap };
  }
};
var IncrementalCurvatureEnergy = class {
  g;
  j = new Journal();
  term;
  termId;
  P;
  from = 0;
  cur = NaN;
  pending = null;
  constructor(t, param, b, c) {
    this.g = new LineGeometry(t, param, b, c, 2, this.j);
    this.term = new Float64Array(t.n);
    this.termId = this.j.track(this.term);
    this.P = new Float64Array(t.n + 1);
    this.reset();
  }
  /** The energy of the controls as they are now, over the whole lap */
  reset() {
    this.pending = null;
    this.evaluate(0, 0, true);
    this.accept();
    return this.cur;
  }
  get current() {
    return this.cur;
  }
  trial(ka, kb) {
    if (this.pending !== null) throw new Error("IncrementalCurvatureEnergy: accept or reject the previous trial first");
    return this.evaluate(ka, kb, false);
  }
  accept() {
    if (this.pending === null) return;
    const P = this.P, T = this.term, n = this.g.n;
    let s = P[this.from];
    for (let i = this.from; i < n; i++) P[i + 1] = s += T[i];
    this.j.clear();
    this.cur = this.pending;
    this.pending = null;
  }
  reject() {
    if (this.pending === null) return;
    this.j.undo();
    this.pending = null;
  }
  evaluate(ka, kb, all) {
    const g = this.g, n = g.n, kap = g.kap, seg = g.seg, T = this.term;
    const { wKap } = g.update(ka, kb, all);
    g.each(wKap, this.termId, (i) => T[i] = kap[i] * kap[i] * seg[i]);
    const f = this.from = first(wKap, n);
    let s = this.P[f];
    for (let i = f; i < n; i++) s += T[i];
    this.pending = s;
    return s;
  }
};
var IncrementalLineCost = class {
  constructor(t, param, b, limits, c, smoothW, walls, straightW = 0, run) {
    this.t = t;
    this.limits = limits;
    this.smoothW = smoothW;
    this.walls = walls;
    this.straightW = straightW;
    this.run = run;
    const n = this.n = t.n;
    this.vTop = limits.topSpeedMs;
    this.kMax = limits.maxKappa;
    this.gc = new Float64Array(n);
    this.gsb = new Float64Array(n);
    this.gss = new Float64Array(n);
    for (let i = 0; i < n; i++) {
      this.gc[i] = G * Math.cos(t.slope[i]) * Math.cos(t.bank[i]);
      this.gsb[i] = G * Math.sin(t.bank[i]);
      this.gss[i] = G * Math.sin(t.slope[i]);
    }
    const arr = (name) => {
      const a = new Float64Array(n);
      this.id[name] = this.j.track(a);
      return a;
    };
    this.g = new LineGeometry(t, param, b, c, 3, this.j);
    for (let s = 0; s <= 12; s++) {
      const a = new Float64Array(n);
      this.stage.push(a);
      this.stageId.push(this.j.track(a));
    }
    this.lapT = arr("lapT");
    this.smT = arr("smT");
    this.lockT = arr("lockT");
    this.enT = straightW > 0 ? arr("enT") : null;
    this.nProbes = walls ? walls.probes.length : 0;
    if (walls) {
      this.wallT = new Float64Array(n * this.nProbes);
      this.id.wallT = this.j.track(this.wallT);
      this.wallCnt = arr("wallCnt");
    } else this.wallT = this.wallCnt = null;
    if (run) {
      this.runV = new Float64Array(run.finishI + 1);
      this.runT = new Float64Array(Math.max(1, run.finishI));
      this.id.runV = this.j.track(this.runV);
      this.id.runT = this.j.track(this.runT);
    } else this.runV = this.runT = null;
    this.lapP = new Float64Array(n + 1);
    this.smP = new Float64Array(n + 1);
    this.lockP = new Float64Array(n + 1);
    this.enP = straightW > 0 ? new Float64Array(n + 1) : null;
    this.wallP = walls ? new Float64Array(n + 1) : null;
    this.runP = run ? new Float64Array(run.finishI + 1) : null;
    this.reset();
  }
  t;
  limits;
  smoothW;
  walls;
  straightW;
  run;
  n;
  vTop;
  kMax;
  gc;
  gsb;
  gss;
  g;
  /** vLat, then each lap of each pass of the plan: 4 braking laps (vLimit), then F F B B F F B B (v) */
  stage = [];
  lapT;
  smT;
  lockT;
  enT;
  /** Per grid point and barrier probe, the wall penalty's term (0 where none is added) */
  wallT;
  /** Per grid point, how many of its probe terms are not 0 (most points have none) */
  wallCnt;
  /** The standing run of a point-to-point course: speed at the start of each step, and each step's time */
  runV;
  runT;
  /** Running totals before each index, in lineCost's order */
  lapP;
  smP;
  lockP;
  enP;
  wallP;
  runP;
  j = new Journal();
  id = {};
  stageId = [];
  nProbes;
  /** First index each sum was changed from by the pending trial (its running totals are updated on accept) */
  from = { lap: 0, sm: 0, lock: 0, en: 0, wall: 0, run: 0 };
  cur = { cost: NaN, lapS: NaN };
  pending = null;
  /** The cost of the controls as they are now, worked out over the whole lap (after the caller changed them all) */
  reset() {
    this.pending = null;
    this.evaluate(0, 0, true);
    this.accept();
    return this.cur;
  }
  get current() {
    return this.cur;
  }
  /**
   * The cost with controls ka..kb (a cyclic run: ka may be below 0, kb above m − 1) moved by the caller since the last
   * accept or reject
   */
  trial(ka, kb) {
    if (this.pending) throw new Error("IncrementalLineCost: accept or reject the previous trial first");
    return this.evaluate(ka, kb, false);
  }
  accept() {
    const p = this.pending;
    if (!p) return;
    const n = this.n;
    const prefix = (P, T, f, end, skipZero) => {
      let s = P[f];
      for (let i = f; i < end; i++) {
        const v = T[i];
        if (!skipZero || v !== 0) s += v;
        P[i + 1] = s;
      }
    };
    prefix(this.lapP, this.lapT, this.from.lap, n, false);
    prefix(this.smP, this.smT, this.from.sm, n, false);
    prefix(this.lockP, this.lockT, this.from.lock, n, true);
    if (this.enT && this.enP) prefix(this.enP, this.enT, this.from.en, n, false);
    if (this.wallT && this.wallP && this.wallCnt) {
      const P = this.wallP, T = this.wallT, np = this.nProbes;
      let s = P[this.from.wall];
      for (let i = this.from.wall; i < n; i++) {
        if (this.wallCnt[i] !== 0) {
          for (let q = i * np; q < i * np + np; q++) if (T[q] !== 0) s += T[q];
        }
        P[i + 1] = s;
      }
    }
    if (this.runT && this.runP && this.run) prefix(this.runP, this.runT, this.from.run, this.run.finishI, false);
    this.j.clear();
    this.cur = p;
    this.pending = null;
  }
  reject() {
    if (!this.pending) return;
    this.j.undo();
    this.pending = null;
  }
  /** The grid offsets of the current line (a copy) */
  grid() {
    return Float64Array.from(this.g.off);
  }
  /** Whether the current cost is lineCost's to the last bit (`full` is lineCost on the current controls) */
  matches(full) {
    return full.cost === this.cur.cost && full.lapS === this.cur.lapS;
  }
  evaluate(ka, kb, all) {
    const { n, t } = this;
    const j = this.j, g = this.g, seg = g.seg, kap = g.kap;
    const each = (rs, id, f) => g.each(rs, id, f);
    const geo = g.update(ka, kb, all);
    all = geo.all;
    const { g0, g1, wSeg, wKap } = geo;
    const L = this.limits, vTop = this.vTop, gc = this.gc, gsb = this.gsb, gss = this.gss, vc = t.vcurv;
    const vLat = this.stage[0];
    each(wKap, this.stageId[0], (i) => {
      const k = Math.abs(kap[i]);
      if (k < 1e-5) {
        vLat[i] = vTop;
        return;
      }
      const help = gsb[i] * Math.sign(kap[i] || 1);
      let lo2 = 1, hi2 = vTop;
      for (let it = 0; it < 30; it++) {
        const v2 = 0.5 * (lo2 + hi2);
        if (v2 * v2 * k <= L.lateral(v2, gc[i] + v2 * v2 * vc[i]) + help) lo2 = v2;
        else hi2 = v2;
      }
      vLat[i] = lo2;
    });
    let dirty = win(g0 - 5, g1 + 5, n, all);
    const back = (i, vin, vj) => {
      const jj = i + 1 === n ? 0 : i + 1;
      const gEff = gc[jj] + vj * vj * vc[jj];
      const aLatMax = L.lateral(vj, gEff) + gsb[jj] * Math.sign(kap[jj] || 1);
      const aBrake = L.braking(vj, gEff) * longShare(vj * vj * kap[jj], aLatMax) + gss[i];
      const vMax = Math.sqrt(vj * vj + 2 * Math.max(0.5, aBrake) * seg[i]);
      return vMax < vin ? vMax : vin;
    };
    const fwd = (jj, vin, vi) => {
      const i = jj === 0 ? n - 1 : jj - 1;
      const aLatMax = L.lateral(vi, gc[i] + vi * vi * vc[i]) + gsb[i] * Math.sign(kap[i] || 1);
      const aAcc = L.traction(vi) * longShare(vi * vi * kap[i], aLatMax) - gss[i];
      const vMax = Math.sqrt(Math.max(0, vi * vi + 2 * aAcc * seg[i]));
      return vMax < vin ? Math.max(vMax, 1) : vin;
    };
    const passes = [-1, -1, -1, -1, 1, 1, -1, -1, 1, 1, -1, -1];
    for (let s = 1; s <= 12; s++) dirty = this.lap(s, passes[s - 1], dirty, passes[s - 1] < 0 ? back : fwd);
    const v = this.stage[12];
    const wLap = [];
    for (let r = 0; r < dirty.length; r += 2) cyclicRanges(dirty[r] - 1, dirty[r + 1], n, wLap);
    if (!all) wLap.push(...wSeg);
    const lapT = this.lapT;
    each(wLap.length > 0 ? merged(wLap) : [], this.id.lapT, (i) => lapT[i] = seg[i] / Math.max(1, 0.5 * (v[i] + v[(i + 1) % n])));
    const fLap = first(wLap, n);
    let lapS = this.lapP[fLap];
    for (let i = fLap; i < n; i++) lapS += lapT[i];
    const wSm = win(g0 - 5, g1 + 4, n, all);
    const smT = this.smT, ds = t.ds;
    each(wSm, this.id.smT, (i) => {
      const d = kap[(i + 1) % n] - kap[i];
      smT[i] = d * d / ds;
    });
    const fSm = first(wSm, n);
    let sm = this.smP[fSm];
    for (let i = fSm; i < n; i++) sm += smT[i];
    const lockT = this.lockT, kMax = this.kMax;
    each(wKap, this.id.lockT, (i) => {
      const e = Math.abs(kap[i]) - kMax;
      lockT[i] = e > 0 ? e * e * seg[i] : 0;
    });
    const fLock = first(wKap, n);
    let lock = this.lockP[fLock];
    for (let i = fLock; i < n; i++) if (lockT[i] !== 0) lock += lockT[i];
    let en = 0;
    const enT = this.enT;
    if (enT && this.enP) {
      each(wKap, this.id.enT, (i) => enT[i] = kap[i] * kap[i] * seg[i]);
      en = this.enP[fLock];
      for (let i = fLock; i < n; i++) en += enT[i];
    }
    let wall = 0, fWall = n;
    if (this.walls && this.wallT && this.wallCnt && this.wallP) {
      const wWall = win(g0 - 1, g1 + 1, n, all);
      const T = this.wallT, cnt = this.wallCnt, np = this.nProbes;
      for (let r = 0; r < wWall.length; r += 2) j.save(this.id.wallT, wWall[r] * np, wWall[r + 1] * np + np - 1);
      each(wWall, this.id.wallCnt, (i) => cnt[i] = this.wallTerms(i, T));
      fWall = first(wWall, n);
      wall = this.wallP[fWall];
      for (let i = fWall; i < n; i++) if (cnt[i] !== 0) {
        for (let q = i * np; q < i * np + np; q++) if (T[q] !== 0) wall += T[q];
      }
    }
    let fRun = 0;
    if (this.run && this.runV && this.runT && this.runP) lapS = this.standingRun(all, wKap, this.stageDirty[4], (f) => fRun = f);
    let cost = lapS + this.smoothW * sm + LOCK_W * lock;
    if (this.walls) cost += WALL_W * wall;
    if (this.straightW > 0) cost += this.straightW * en;
    this.from = { lap: fLap, sm: fSm, lock: fLock, en: fLock, wall: fWall, run: fRun };
    this.pending = { cost, lapS };
    return this.pending;
  }
  /** The dirty ranges each stage left, for the standing run (it reads the braking envelope, stage 4) */
  stageDirty = [];
  /**
   * One lap of a pass, stage `s` from stage s − 1, in place (speed-plan.ts's backward / forward loops: a braking lap
   * runs from the last point down to 0, each point from the one after it; a forward lap from point 1 up to the last
   * and then 0, each from the one before it; both start from point 0 as the previous lap left it). Only the points
   * whose inputs changed, and the ones after them until the speed is what it was, are stepped. Returns the ranges it
   * stepped, where its output may differ
   */
  lap(s, dir, dirty, step) {
    const n = this.n;
    const IN = this.stage[s - 1], OUT = this.stage[s];
    const id = this.stageId[s];
    const OLD = this.j.shadow(id);
    const idx = dir < 0 ? (p) => n - 1 - p : (p) => p === n - 1 ? 0 : p + 1;
    const runs = [];
    let zero = false;
    for (let r2 = 0; r2 < dirty.length; r2 += 2) {
      const a = dirty[r2], b = dirty[r2 + 1];
      if (a === 0) zero = true;
      if (dir < 0) runs.push(n - 1 - b, n - 1 - a);
      else if (a === 0) {
        runs.push(n - 1, n - 1);
        if (b >= 1) runs.push(0, b - 1);
      } else runs.push(a - 1, b - 1);
    }
    if (zero) runs.push(0, 0);
    const sorted = merged(runs);
    const done = [];
    let r = 0;
    while (r < sorted.length) {
      const pa = sorted[r];
      let pb = sorted[r + 1];
      r += 2;
      let p = pa;
      let carry = p === 0 ? IN[0] : OUT[idx(p - 1)];
      for (; ; ) {
        while (r < sorted.length && sorted[r] <= p) {
          pb = Math.max(pb, sorted[r + 1]);
          r += 2;
        }
        if (p >= n) break;
        const i = idx(p);
        const was = OUT[i];
        const o = step(i, IN[i], carry);
        OLD[i] = was;
        OUT[i] = o;
        carry = o;
        p++;
        if (p > pb && o === was) break;
      }
      const P0 = pa, P1 = p - 1;
      if (dir < 0) done.push(n - 1 - P1, n - 1 - P0);
      else if (P1 === n - 1) {
        if (P0 <= n - 2) done.push(P0 + 1, n - 1);
        done.push(0, 0);
      } else done.push(P0 + 1, P1 + 1);
    }
    for (let k = 0; k < done.length; k += 2) this.j.record(id, done[k], done[k + 1]);
    const out = merged(done);
    this.stageDirty[s] = out;
    return out;
  }
  /** The wall penalty's terms at grid point i (line-opt.ts wallPenalty), into T; how many are not 0 */
  wallTerms(i, T) {
    const t = this.t, w = this.walls, N = this.n, n = this.g.off, np = this.nProbes;
    for (let q = i * np; q < i * np + np; q++) T[q] = 0;
    const room = Math.min(w.left[i], w.right[i]) - Math.abs(n[i]);
    if (room > 4) return 0;
    const a = (i - 1 + N) % N, b = (i + 1) % N;
    const px = t.x[i] + t.rx[i] * n[i], pz = t.z[i] + t.rz[i] * n[i];
    let hx = t.x[b] + t.rx[b] * n[b] - (t.x[a] + t.rx[a] * n[a]);
    let hz = t.z[b] + t.rz[b] * n[b] - (t.z[a] + t.rz[a] * n[a]);
    const hl = Math.hypot(hx, hz) || 1;
    hx /= hl;
    hz /= hl;
    const sgn = Math.sign(t.rx[i] * -t.tz[i] + t.rz[i] * t.tx[i]) || 1;
    const qx0 = -hz * sgn, qz0 = hx * sgn;
    let cnt = 0;
    for (let p = 0; p < np; p++) {
      const pr = w.probes[p];
      const r = -pr.x;
      const qx = px + hx * pr.z + qx0 * r, qz = pz + hz * pr.z + qz0 * r;
      let jj = (i + Math.round(pr.z / t.ds) + N) % N;
      for (let it = 0; it < 3; it++) {
        const along = (qx - t.x[jj]) * t.tx[jj] + (qz - t.z[jj]) * t.tz[jj];
        const step = Math.round(along / t.ds);
        if (step === 0) break;
        jj = (jj + step + N) % N;
      }
      const nq = (qx - t.x[jj]) * t.rx[jj] + (qz - t.z[jj]) * t.rz[jj];
      const e = nq >= 0 ? nq - (w.right[jj] - w.marginM) : -nq - (w.left[jj] - w.marginM);
      if (e > 0) {
        T[i * np + p] = e * e * t.ds;
        cnt++;
      }
    }
    return cnt;
  }
  /** The standing run's time (line-opt.ts standingRunS), stepped again from the first step whose inputs changed */
  standingRun(all, wKap, envDirty, setFrom) {
    const t = this.t, L = this.limits, finishI = this.run.finishI;
    const V = this.runV, T = this.runT, P = this.runP, kap = this.g.kap, seg = this.g.seg, env = this.stage[4];
    const n = this.n;
    let f = all ? 0 : finishI;
    let last = -1;
    for (let r = 0; r < wKap.length; r += 2) {
      f = Math.min(f, wKap[r]);
      last = Math.max(last, wKap[r + 1]);
    }
    for (let r = 0; r < envDirty.length; r += 2) {
      f = Math.min(f, Math.max(0, envDirty[r] - 1));
      last = Math.max(last, envDirty[r + 1] - 1);
    }
    if (all) last = finishI;
    f = Math.min(f, finishI);
    setFrom(f);
    let time = P[f];
    if (f >= finishI) return time;
    this.j.save(this.id.runV, f + 1, finishI);
    this.j.save(this.id.runT, f, finishI - 1);
    let v = V[f];
    let i = f;
    for (; i < finishI; i++) {
      const gEff = this.gc[i] + v * v * t.vcurv[i];
      const aLatMax = L.lateral(v, gEff) + this.gsb[i] * Math.sign(kap[i] || 1);
      const r = Math.min(1, Math.abs(v * v * kap[i]) / Math.max(1e-6, aLatMax));
      const aAcc = L.traction(v) * Math.sqrt(Math.max(0, 1 - r * r)) - this.gss[i];
      const vNext = Math.min(env[(i + 1) % n], Math.sqrt(Math.max(0, v * v + 2 * aAcc * seg[i])));
      const dt = seg[i] / Math.max(0.5, 0.5 * (v + vNext));
      T[i] = dt;
      time += dt;
      const was = V[i + 1];
      V[i + 1] = vNext;
      v = vNext;
      if (i >= last && vNext === was) {
        i++;
        break;
      }
    }
    for (; i < finishI; i++) time += T[i];
    return time;
  }
};
function merged(rs) {
  if (rs.length <= 2) return rs.slice();
  const pairs = [];
  for (let r = 0; r < rs.length; r += 2) pairs.push([rs[r], rs[r + 1]]);
  pairs.sort((x, y) => x[0] - y[0]);
  const out = [pairs[0][0], pairs[0][1]];
  for (let k = 1; k < pairs.length; k++) {
    const [a, b] = pairs[k];
    if (a <= out[out.length - 1] + 1) out[out.length - 1] = Math.max(out[out.length - 1], b);
    else out.push(a, b);
  }
  return out;
}

// scripts/ai/lib/line-opt.ts
function lineBoundsFromCar(t, rangeAt, marginM = 0.15) {
  const lo = new Float64Array(t.n), hi = new Float64Array(t.n);
  for (let i = 0; i < t.n; i++) {
    const [a, b] = rangeAt(i * t.ds);
    lo[i] = a + marginM;
    hi[i] = b - marginM;
    if (lo[i] > hi[i]) lo[i] = hi[i] = 0.5 * (lo[i] + hi[i]);
  }
  return { lo, hi };
}
var LineParam = class {
  constructor(t, spacingM = 6) {
    this.t = t;
    this.m = Math.max(8, Math.round(t.lengthM / spacingM));
    this.u = new Float64Array(t.n);
    for (let i = 0; i < t.n; i++) this.u[i] = i * this.m / t.n;
  }
  t;
  m;
  /** Fractional control coordinate of each grid point */
  u;
  /** Grid offsets from control points (periodic Catmull-Rom), clamped into the bounds */
  toGrid(c, b, out = new Float64Array(this.t.n)) {
    const m = this.m;
    for (let i = 0; i < this.t.n; i++) {
      const u = this.u[i];
      const k = Math.floor(u);
      const s = u - k;
      const p0 = c[(k - 1 + m) % m], p1 = c[k % m], p2 = c[(k + 1) % m], p3 = c[(k + 2) % m];
      const v = 0.5 * (2 * p1 + (-p0 + p2) * s + (2 * p0 - 5 * p1 + 4 * p2 - p3) * s * s + (-p0 + 3 * p1 - 3 * p2 + p3) * s * s * s);
      out[i] = Math.min(b.hi[i], Math.max(b.lo[i], v));
    }
    return out;
  }
  /** Control points that reproduce grid offsets (sampled at the control positions) */
  fromGrid(n) {
    const c = new Float64Array(this.m);
    for (let k = 0; k < this.m; k++) {
      const x = k * this.t.n / this.m;
      const i = Math.floor(x), f = x - i;
      c[k] = n[i % this.t.n] * (1 - f) + n[(i + 1) % this.t.n] * f;
    }
    return c;
  }
  /** Per-control bounds: the tightest grid bound around each control point */
  controlBounds(b) {
    const lo = new Float64Array(this.m), hi = new Float64Array(this.m);
    for (let k = 0; k < this.m; k++) {
      const i = Math.round(k * this.t.n / this.m) % this.t.n;
      lo[k] = b.lo[i];
      hi[k] = b.hi[i];
    }
    return { lo, hi };
  }
};
function standingRunS(t, plan, limits, finishI) {
  const { kappa, seg } = plan.geometry;
  let v = 0, time = 0;
  for (let i = 0; i < finishI; i++) {
    const gEff = G * Math.cos(t.slope[i]) * Math.cos(t.bank[i]) + v * v * t.vcurv[i];
    const aLatMax = limits.lateral(v, gEff) + G * Math.sin(t.bank[i]) * Math.sign(kappa[i] || 1);
    const r = Math.min(1, Math.abs(v * v * kappa[i]) / Math.max(1e-6, aLatMax));
    const aAcc = limits.traction(v) * Math.sqrt(Math.max(0, 1 - r * r)) - G * Math.sin(t.slope[i]);
    const vNext = Math.min(plan.vLimit[(i + 1) % t.n], Math.sqrt(Math.max(0, v * v + 2 * aAcc * seg[i])));
    time += seg[i] / Math.max(0.5, 0.5 * (v + vNext));
    v = vNext;
  }
  return time;
}
function curvatureRatePenalty(kappa, ds) {
  let sum = 0;
  const n = kappa.length;
  for (let i = 0; i < n; i++) {
    const d = kappa[(i + 1) % n] - kappa[i];
    sum += d * d / ds;
  }
  return sum;
}
function lockPenalty(kappa, seg, kMax) {
  let sum = 0;
  for (let i = 0; i < kappa.length; i++) {
    const e = Math.abs(kappa[i]) - kMax;
    if (e > 0) sum += e * e * seg[i];
  }
  return sum;
}
function wallPenalty(t, n, w) {
  const N = t.n;
  let sum = 0;
  for (let i = 0; i < N; i++) {
    const room = Math.min(w.left[i], w.right[i]) - Math.abs(n[i]);
    if (room > 4) continue;
    const a = (i - 1 + N) % N, b = (i + 1) % N;
    const px = t.x[i] + t.rx[i] * n[i], pz = t.z[i] + t.rz[i] * n[i];
    let hx = t.x[b] + t.rx[b] * n[b] - (t.x[a] + t.rx[a] * n[a]);
    let hz = t.z[b] + t.rz[b] * n[b] - (t.z[a] + t.rz[a] * n[a]);
    const hl = Math.hypot(hx, hz) || 1;
    hx /= hl;
    hz /= hl;
    const sgn = Math.sign(t.rx[i] * -t.tz[i] + t.rz[i] * t.tx[i]) || 1;
    const qx0 = -hz * sgn, qz0 = hx * sgn;
    for (const pr of w.probes) {
      const r = -pr.x;
      const qx = px + hx * pr.z + qx0 * r, qz = pz + hz * pr.z + qz0 * r;
      let j = (i + Math.round(pr.z / t.ds) + N) % N;
      for (let it = 0; it < 3; it++) {
        const along = (qx - t.x[j]) * t.tx[j] + (qz - t.z[j]) * t.tz[j];
        const step = Math.round(along / t.ds);
        if (step === 0) break;
        j = (j + step + N) % N;
      }
      const nq = (qx - t.x[j]) * t.rx[j] + (qz - t.z[j]) * t.rz[j];
      const e = nq >= 0 ? nq - (w.right[j] - w.marginM) : -nq - (w.left[j] - w.marginM);
      if (e > 0) sum += e * e * t.ds;
    }
  }
  return sum;
}
var WALL_W2 = 200;
var LOCK_W2 = 1e3;
function curvatureEnergy(kappa, seg) {
  let sum = 0;
  for (let i = 0; i < kappa.length; i++) sum += kappa[i] * kappa[i] * seg[i];
  return sum;
}
function lineCost(t, n, limits, smoothW, walls, straightW = 0, run) {
  const geo = pathGeometry(t, n);
  const plan = planSpeeds(t, n, limits, geo);
  const lapS = run ? standingRunS(t, plan, limits, run.finishI) : plan.lapS;
  let cost = lapS + smoothW * curvatureRatePenalty(geo.kappa, t.ds) + LOCK_W2 * lockPenalty(geo.kappa, geo.seg, limits.maxKappa);
  if (walls) cost += WALL_W2 * wallPenalty(t, n, walls);
  if (straightW > 0) cost += straightW * curvatureEnergy(geo.kappa, geo.seg);
  return { cost, lapS, plan };
}
function minCurvatureLine(param, b, start, iters = 300, progress, deadline) {
  const t = param.t;
  const cb = param.controlBounds(b);
  const c = Float64Array.from(start);
  const grid = new Float64Array(t.n);
  const cost = (cc) => {
    const g = pathGeometry(t, param.toGrid(cc, b, grid), 2);
    let s = 0;
    for (let i = 0; i < t.n; i++) s += g.kappa[i] * g.kappa[i] * g.seg[i];
    return s;
  };
  let f = cost(c);
  const energy = new IncrementalCurvatureEnergy(t, param, b, c);
  let exact = energy.current === f;
  let step = 0.5;
  const grad = new Float64Array(param.m);
  const h = 0.02;
  for (let it = 0; it < iters && step > 2e-3; it++) {
    if (deadline !== void 0 && Date.now() > deadline) break;
    progress?.(it / iters);
    for (let k = 0; k < param.m; k++) {
      const keep = c[k];
      c[k] = keep + h;
      if (exact) {
        grad[k] = (energy.trial(k, k) - f) / h;
        energy.reject();
      } else grad[k] = (cost(c) - f) / h;
      c[k] = keep;
    }
    let gmax = 0;
    for (let k = 0; k < param.m; k++) gmax = Math.max(gmax, Math.abs(grad[k]));
    if (gmax === 0) break;
    for (; ; ) {
      const trial = new Float64Array(param.m);
      for (let k = 0; k < param.m; k++) trial[k] = Math.min(cb.hi[k], Math.max(cb.lo[k], c[k] - step * grad[k] / gmax));
      const ft = cost(trial);
      if (ft < f) {
        c.set(trial);
        f = ft;
        if (exact && energy.reset() !== f) {
          exact = false;
          console.error("minCurvatureLine: the incremental curvature energy no longer matches its own sum (line-cost-incremental.ts); using the whole-lap sum");
        }
        step *= 1.3;
        break;
      }
      step *= 0.5;
      if (step < 2e-3) break;
    }
  }
  return c;
}
function optimiseLapTime(param, b, limits, start, opts = {}) {
  const t = param.t;
  const m = param.m;
  const smoothW = opts.smoothW ?? 40;
  const maxSweeps = opts.iters ?? 3;
  const cb = param.controlBounds(b);
  const c = Float64Array.from(start);
  for (let k = 0; k < m; k++) c[k] = Math.min(cb.hi[k], Math.max(cb.lo[k], c[k]));
  const grid = new Float64Array(t.n);
  const evalC = () => lineCost(t, param.toGrid(c, b, grid), limits, smoothW, opts.walls, opts.straightW ?? 0, opts.run);
  const locked = opts.locked;
  const model = new IncrementalLineCost(t, param, b, limits, c, smoothW, opts.walls, opts.straightW ?? 0, opts.run);
  let exact = true;
  const checkExact = () => {
    const full = evalC();
    if (exact && !model.matches(full)) {
      exact = false;
      console.error("optimiseLapTime: the incremental cost no longer matches lineCost (line-cost-incremental.ts); using lineCost for every move");
    }
    return full;
  };
  let cur = checkExact();
  let sweeps = 0;
  const saved = new Float64Array(64);
  const schedule = [
    [10, [0.8, 0.4]],
    [5, [0.8, 0.4, 0.2]],
    [2, [0.4, 0.2, 0.1]],
    [1, [0.2, 0.1, 0.05]],
    [0, [0.1, 0.05]]
  ];
  const bumpWork = (half) => 1 + half / 4;
  let total = 0, done = 0;
  for (const [half, deltas] of schedule) total += deltas.length * maxSweeps * Math.ceil(m / Math.max(1, Math.ceil(half / 2))) * bumpWork(half);
  let timedOut = false;
  search: for (const [half, deltas] of schedule) {
    const w = [];
    for (let j = -half; j <= half; j++) w.push(half === 0 ? 1 : 0.5 * (1 + Math.cos(Math.PI * j / (half + 1))));
    const stride = Math.max(1, Math.ceil(half / 2));
    const sweepWork = Math.ceil(m / stride) * bumpWork(half);
    for (const delta of deltas) {
      for (let sweep = 0; sweep < maxSweeps; sweep++) {
        sweeps++;
        let improved = 0;
        for (let k0 = 0; k0 < m; k0 += stride) {
          if (opts.deadline !== void 0 && Date.now() > opts.deadline) {
            timedOut = true;
            break search;
          }
          done += bumpWork(half);
          opts.progress?.(done / total);
          let accepted = false;
          for (const dir of [1, -1]) {
            for (let run = 0; run < 6; run++) {
              for (let j = -half; j <= half; j++) saved[j + half] = c[(k0 + j + m) % m];
              let changed = false;
              for (let j = -half; j <= half; j++) {
                const k = (k0 + j + m) % m;
                const v = locked?.[k] ? c[k] : Math.min(cb.hi[k], Math.max(cb.lo[k], c[k] + dir * delta * w[j + half]));
                if (v !== c[k]) changed = true;
                c[k] = v;
              }
              if (!changed) break;
              const r = exact ? model.trial(k0 - half, k0 + half) : evalC();
              if (r.cost < cur.cost - 1e-5) {
                if (exact) model.accept();
                cur = r;
                accepted = true;
              } else {
                if (exact) model.reject();
                for (let j = -half; j <= half; j++) c[(k0 + j + m) % m] = saved[j + half];
                break;
              }
            }
            if (accepted) break;
          }
          if (accepted) improved++;
        }
        if (exact) checkExact();
        opts.log?.(`  bump \xB1${half} \u03B4 ${delta} sweep ${sweep}: lap ${cur.lapS.toFixed(3)} s, cost ${cur.cost.toFixed(3)} (${improved} moves kept)`);
        if (improved < 2) {
          done += (maxSweeps - 1 - sweep) * sweepWork;
          break;
        }
      }
    }
  }
  opts.progress?.(timedOut ? done / total : 1);
  return { n: param.toGrid(c, b), lapS: cur.lapS, cost: cur.cost, iters: sweeps, timedOut };
}

// scripts/ai/lib/line-workers.ts
import { existsSync, readFileSync } from "node:fs";
import { availableParallelism } from "node:os";
import { join } from "node:path";
import { isMainThread, parentPort, Worker, workerData } from "node:worker_threads";
var __dirname = __lcJoin(__lcRoot, "scripts/ai/lib");
var JobRunner = class {
  constructor(setup, own) {
    this.setup = setup;
    if (own) {
      this.loaded = { key: "file", raw: own.raw, track: own.track };
      this.root = own.root;
    }
  }
  setup;
  root;
  loaded = null;
  trackFor(readBack) {
    const key = readBack === void 0 ? "file" : readBack;
    if (this.loaded?.key !== key) {
      const raw = readBack === void 0 ? JSON.parse(readFileSync(this.setup.trackPath, "utf8")) : JSON.parse(readBack);
      setActiveTrack(this.setup.trackId, raw);
      this.loaded = { key, raw, track: getActiveTrackData(1200) };
    } else setActiveTrack(this.setup.trackId, this.loaded.raw);
    return this.loaded.track;
  }
  run(job, progress) {
    if (job.kind === "refine") {
      const param = new LineParam(job.t, job.spacingM);
      const limits = carLimitsFor(job.vehicle, job.grip);
      const start = job.minCurvature ? minCurvatureLine(param, job.bounds, job.start, 300, (f) => progress(0.1 * f), job.deadline) : job.start;
      const share = job.minCurvature ? 0.9 : 1;
      return optimiseLapTime(param, job.bounds, limits, start, {
        iters: job.iters,
        walls: job.walls,
        straightW: job.straightW,
        run: job.run,
        locked: job.locked,
        deadline: job.deadline,
        log: job.verbose ? (m) => console.log(m) : void 0,
        progress: (f) => progress(1 - share + share * f)
      });
    }
    const track = this.trackFor(job.readBack);
    if (this.root === void 0) this.root = loadGlbGeometry(`public${track.meshUrl}`);
    const lap = physicsLap(track, this.root, job.car, job.offsets, job.grip, void 0, { line: job.line, progress, deadline: job.deadline });
    return slim(lap);
  }
};
function slim(l) {
  const { plan, ...rest } = l;
  return { ...rest, plan: { lapS: plan.lapS } };
}
function serve() {
  const runner = new JobRunner(workerData.setup);
  parentPort.on("message", (msg) => {
    let last = 0;
    const progress = (done) => {
      const now = Date.now();
      if (now - last < 250) return;
      last = now;
      parentPort.postMessage({ id: msg.id, progress: done });
    };
    try {
      const result = runner.run(msg.job, progress);
      parentPort.postMessage({ id: msg.id, result });
    } catch (e) {
      parentPort.postMessage({ id: msg.id, error: e instanceof Error ? `${e.message}
${e.stack}` : String(e) });
    }
  });
}
if (!isMainThread && workerData?.lineWorker) serve();
var defaultLineJobs = () => Math.max(1, availableParallelism() - 1);
var LineWorkers = class {
  constructor(size, setup, own) {
    this.size = size;
    this.setup = setup;
    this.inline = size > 0 ? null : new JobRunner(setup, own);
    const here = join(__dirname);
    this.script = existsSync(join(here, "line-worker.ts")) ? join(here, "line-worker.ts") : join(here, "line-worker.mjs");
  }
  size;
  setup;
  idle = [];
  all = [];
  queue = [];
  busy = /* @__PURE__ */ new Map();
  nextId = 1;
  /** Set by `close`: the workers' exits from then on are its own, not failed jobs */
  closing = false;
  inline;
  script;
  run(job, progress) {
    if (this.inline) {
      try {
        return Promise.resolve(this.inline.run(job, progress ?? (() => {
        })));
      } catch (e) {
        return Promise.reject(e);
      }
    }
    return new Promise((resolve, reject) => {
      const p = { id: this.nextId++, job, progress, resolve, reject };
      const at = job.kind === "refine" ? this.queue.findIndex((q) => q.job.kind === "lap") : -1;
      if (at >= 0) this.queue.splice(at, 0, p);
      else this.queue.push(p);
      this.pump();
    });
  }
  pump() {
    while (this.queue.length) {
      let w = this.idle.pop();
      if (!w && this.all.length < this.size) w = this.spawn();
      if (!w) return;
      const p = this.queue.shift();
      this.busy.set(w, p);
      w.postMessage({ id: p.id, job: p.job });
    }
  }
  spawn() {
    const workerData2 = { lineWorker: true, setup: this.setup };
    const tsxApi = this.script.endsWith(".ts") ? join(__require.resolve("tsx/package.json"), "..", "dist", "cjs", "api", "index.cjs") : null;
    const w = tsxApi ? new Worker(`require(${JSON.stringify(tsxApi)}).register(); require(${JSON.stringify(this.script)});`, { eval: true, workerData: workerData2 }) : new Worker(this.script, { workerData: workerData2 });
    w.on("message", (msg) => {
      const p = this.busy.get(w);
      if (!p || p.id !== msg.id) return;
      if (msg.progress !== void 0) {
        p.progress?.(msg.progress);
        return;
      }
      this.busy.delete(w);
      this.idle.push(w);
      if (msg.error !== void 0) p.reject(new Error(msg.error));
      else p.resolve(msg.result);
      this.pump();
    });
    const drop = (why) => {
      const p = this.busy.get(w);
      this.busy.delete(w);
      for (const list of [this.all, this.idle]) {
        const at = list.indexOf(w);
        if (at >= 0) list.splice(at, 1);
      }
      p?.reject(why);
    };
    w.on("error", (e) => drop(e instanceof Error ? e : new Error(String(e))));
    w.on("exit", (code) => {
      if (!this.closing) drop(new Error(`a line worker stopped (exit code ${code}) before its job was done`));
    });
    this.all.push(w);
    return w;
  }
  /** Stops the workers (the process exits once they are gone) */
  async close() {
    this.closing = true;
    await Promise.all(this.all.map((w) => w.terminate()));
    this.all.length = 0;
    this.idle.length = 0;
  }
};

export {
  lineBoundsFromCar,
  LineParam,
  wallPenalty,
  lineCost,
  defaultLineJobs,
  LineWorkers
};
