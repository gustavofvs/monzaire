/**
 * Monzaire's bridge to LibreCorsa's own car physics (MIT, commit 70b4bf7fb), copied unchanged into `src/`.
 *
 * The game runs this in a Node process (`server.cjs`) and talks to it once a frame: the inputs go in as
 * LibreCorsa's `drive-session.ts` builds them for a controller (the stick shaped by the default pad tuning, then
 * handed to the car's own steering assist), and the pose, wheels and telemetry come back as one row of numbers.
 *
 * Change the physics in `src/` and run `npm run build`: nothing in the game needs to change.
 */
import { getActiveTrackData, setActiveTrack } from '@/lib/track-data';
import { loadGlbGeometry } from '@/lib/node/glb-geometry';
import * as fs from 'node:fs';
import * as path from 'node:path';
import { createLc26Sim } from '@/lib/sim/f12026-car/Lc26Sim';
import { carProfile } from '@/monzaire/cars';
import { shapeStick } from '@/lib/input/stick-shape';
import { PAD_SENSITIVITY } from '@/lib/input/device-input';
import { LC26_ENGINE } from '@/lib/sim/lc26-data';
import { NodeDualSense } from '@/monzaire/dualsense-node';
import { AiOpponentField, aiDriversFor } from '@/lib/sim/ai-opponents';

const LIMITER_RPM = LC26_ENGINE.limiterRpm;

/**
 * The circuit: `MONZAIRE_TRACK` names a folder with an imported circuit (`track_data.json` and its `track.glb`), as
 * LibreCorsa loads a mod circuit; without it, the bundled RISE Motordrome. The GLB's collider meshes are the ground and
 * the walls, as in LibreCorsa with the circuit's model loaded.
 */
const trackDir = process.env.MONZAIRE_TRACK;
let trackRoot: any = null;
if (trackDir) {
  const raw = JSON.parse(fs.readFileSync(path.join(trackDir, 'track_data.json'), 'utf8'));
  setActiveTrack(raw.metadata?.id ?? path.basename(trackDir), raw);
  const glb = path.join(trackDir, raw.metadata?.mesh?.url ?? 'track.glb');
  if (fs.existsSync(glb)) trackRoot = loadGlbGeometry(glb);
}
const track = getActiveTrackData();
const sim = createLc26Sim(track, null, carProfile(process.env.MONZAIRE_CAR));
if (trackRoot) sim.attachTrackRoot(trackRoot);
sim.resetToStartGrid(false, 0);
/** The circuit's own driving on colliders (false: on the track samples) */
export const onColliders = () => sim.onTrackColliders;

/** `DEFAULT_PAD_TUNING` of LibreCorsa's player settings */
const PAD = { deadzone: PAD_SENSITIVITY.default.deadzone, outerDeadzone: 0.02, linearity: 1, throttleGamma: 1, brakeGamma: 1 };

/** The circuit as the game draws it: every sample's centre, right vector across the road and its widths */
export function trackInfo() {
  return {
    length: track.totalLengthM,
    samples: track.samples.map((s: any) => ({
      s: s.s,
      p: [s.position.x, s.position.y, s.position.z],
      t: [s.tangent.x, s.tangent.y, s.tangent.z],
      b: [s.binormal.x, s.binormal.y, s.binormal.z],
      n: [s.normal.x, s.normal.y, s.normal.z],
      w: s.width,
      kL: s.kerbLeft ? 1 : 0,
      kR: s.kerbRight ? 1 : 0,
      rL: s.runoffLeftM ?? 0,
      rR: s.runoffRightM ?? 0,
      gL: s.gravelLeftM ?? 0,
      gR: s.gravelRightM ?? 0,
      wL: s.wallLeftM ?? s.width * 0.5 + 15,
      wR: s.wallRightM ?? s.width * 0.5 + 15,
      y: s.yProf ?? null,
    })),
  };
}

/** The controller's triggers, lights and the HD haptics levels, from LibreCorsa's DualSense feedback */
const dualSense = new NodeDualSense();

/** Numbers per wheel in a `step` row, after the car's */
export const CAR_FIELDS = 28;
export const WHEEL_FIELDS = 12;
/** After the wheels: pad state (0 none, 1 Bluetooth, 2 USB), shift knock, then the 15 HD haptics levels */
export const HAPTIC_FIELDS = 17;
const HAPTIC_KEYS = ['gain', 'kerbL', 'kerbR', 'kerbHz', 'roughL', 'roughR', 'lockL', 'lockR', 'spinL', 'spinR', 'scrub', 'slide', 'impact', 'engine', 'engineHz'] as const;

/**
 * One frame. `stick` is the raw left stick (−1..1, + right) or NaN without a controller; `kb` the steering keys'
 * direction (−1, 0, +1). Returns the car (pose, speed, engine, g, tyres) then the four wheels in the sim's order
 * FR, FL, RR, RL.
 */
let driving = true;
/** In the car and running (false: paused, the pad's triggers go free) */
export function setDriving(on: boolean) {
  driving = on;
}

/** The game's HD haptics stream is (not) playing on the pad */
export function setHdHaptics(on: boolean) {
  dualSense.hdHaptics = on;
}

export function quietPad() {
  dualSense.quiet();
}

const PROF = process.env.MONZAIRE_SIMPROF ? { car: 0, ai: 0, n: 0, dt: 0 } : null;

export function step(dt: number, throttle: number, brake: number, stick: number, kb: number, up: boolean, down: boolean, xMode: boolean, boost: boolean): number[] {
  const pad = Number.isFinite(stick);
  // On the grid behind the lights the car stands, as in LibreCorsa's drive session (the field holds it)
  const frozen = field?.playerFrozen === true;
  const pt0 = PROF ? performance.now() : 0;
  const t = frozen ? (sim as any).telemetry : sim.step(dt, {
    throttle: pad ? Math.pow(throttle, PAD.throttleGamma) : throttle,
    brake: pad ? Math.pow(brake, PAD.brakeGamma) : brake,
    steerLeft: 0,
    steerRight: 0,
    padSteer: pad ? shapeStick(stick, PAD.deadzone, PAD.outerDeadzone, PAD.linearity) : undefined,
    kbSteer: kb,
    manualOverride: boost,
    toggleXMode: xMode,
    shiftUp: up,
    shiftDown: down,
  });
  const pt1 = PROF ? performance.now() : 0;
  // The AI field: its cars driven, the start, the order, the flags (the player's car was stepped above)
  field?.update(dt);
  if (PROF) {
    const pt2 = performance.now();
    PROF.car += pt1 - pt0; PROF.ai += pt2 - pt1; PROF.n++; PROF.dt += dt;
    if (PROF.n === 300) {
      process.stderr.write(`SIMSPLIT car ${(PROF.car / PROF.n).toFixed(2)}ms ai ${(PROF.ai / PROF.n).toFixed(2)}ms dt ${(PROF.dt / PROF.n * 1000).toFixed(1)}ms rivals ${field ? (field as any).peers?.().length : 0}\n`);
      PROF.car = PROF.ai = PROF.dt = 0; PROF.n = 0;
    }
  }
  const p = sim.worldPosition;
  const q = sim.worldQuaternion;
  const v = sim.vehicle as any;
  const row = [
    p.x, p.y, p.z, q.x, q.y, q.z, q.w,
    t.speedMs, t.rpm, t.gear, t.steering, t.lateralG, t.longitudinalG,
    t.ersBatteryPercent, Number.isFinite(v.trackProgress) ? v.trackProgress : -1, sim.autoGearbox ? 1 : 0,
    // FL, FR, RL, RR as the telemetry orders them
    ...t.tireTempsC, ...t.tireWearPct,
    t.throttle, t.brake, t.activeAeroMode === 'X_MODE' ? 1 : 0, LIMITER_RPM,
  ];
  for (let i = 0; i < 4; i++) {
    const w = sim.wheels[i];
    const tv = sim.tyreVisuals[i];
    const c = tv.contactInCar ?? { x: 0, y: 0, z: 0 };
    row.push(c.x, c.y, c.z, tv.loadedRadiusM, tv.verticalDeflectionM, tv.lateralForceN, tv.carcassDeflectionXM ?? 0, tv.carcassDeflectionYM ?? 0, w.spinVel, w.fzN, w.slideSpeedMs, w.combinedSlipNorm);
  }
  const f = dualSense.frame(t, dt, driving);
  row.push(f ? (dualSense.usb ? 2 : 1) : 0, f?.shift ? 1 : 0);
  for (const k of HAPTIC_KEYS) row.push(f ? f.haptics[k] : 0);
  // The tyres' surface state, FL, FR, RL, RR: graining, blistering, flat-spot severity (0..1)
  const z4 = [0, 0, 0, 0];
  row.push(...(t.tireGrainLevel ?? z4), ...(t.tireBlisterLevel ?? z4), ...(t.tireFlatSpotSeverity ?? z4));
  // The HUD's extras: tread bands (outer/middle/inner as seen from behind), pressures and their optimum, the tread's
  // working window, brake disc surface and core, dirt, then MGU-K power, the boost, the steering torque and its
  // clipping, and whether the car is off the track
  const tb = t.tireBandTempsC ?? [[0, 0, 0], [0, 0, 0], [0, 0, 0], [0, 0, 0]];
  for (let i = 0; i < 4; i++) row.push(tb[i][0], tb[i][1], tb[i][2]);
  row.push(...(t.tirePressuresPsi ?? z4), ...(t.tireOptimalPsi ?? z4), ...(t.tireOptimalTempC ?? [85, 105]));
  row.push(...(t.brakeTempsC ?? z4), ...(t.brakeCoreTempsC ?? z4), ...(t.tireDirtyLevel ?? z4));
  row.push(t.mgukPowerKw ?? 0, t.manualOverrideActive ? 1 : 0, t.ffbTorqueNorm ?? 0, t.ffbClipping ? 1 : 0, t.offTrack ? 1 : 0);
  // What LibreCorsa's CarAudio hands its sound bank: the turbo gauge (bar absolute), traction control's intervention
  // and engine cut, engine off, the driveshafts (speed, torque; a flag first: not every physics gives them), the
  // electric machine's speed (flag first), the suspension's mean travel speed, then per wheel FL, FR, RL, RR the slip
  // ratio, slip angle (deg) and normal load (N)
  const tt = t as any;
  const fin = (x: unknown) => typeof x === 'number' && Number.isFinite(x);
  const sv = tt.suspensionVelocityMs as number[] | undefined;
  const susp = sv ? sv.reduce((a, x) => a + Math.abs(fin(x) ? x : 0), 0) / 4 : 0;
  row.push(
    fin(tt.turboBoostBar) ? tt.turboBoostBar : 0,
    tt.f12026?.tcActive ? 1 : 0,
    fin(tt.liveTuner?.tcCutFraction) ? tt.liveTuner.tcCutFraction : 0,
    tt.engineStalled === true || tt.iceOff === true ? 1 : 0,
    fin(tt.driveshaftRadS) ? 1 : 0, fin(tt.driveshaftRadS) ? tt.driveshaftRadS : 0, fin(tt.driveshaftTorqueNm) ? tt.driveshaftTorqueNm : 0,
    fin(tt.mguRpm) ? 1 : 0, fin(tt.mguRpm) ? tt.mguRpm : 0,
    susp,
    ...(tt.wheelSlipRatios ?? z4), ...(tt.wheelSlipAnglesDeg ?? z4), ...(tt.wheelLoadsN ?? z4),
  );
  return row;
}

/**
 * A knock from something the physics does not drive (the Rodovia mode's traffic): world deltas of position and
 * velocity (m, m/s) and of yaw rate (rad/s, + counter-clockwise from above), as the car-to-car contact gives them
 */
export function bump(dx: number, dz: number, dvx: number, dvz: number, dyaw: number) {
  sim.applyRigidBodyCollision(dx, dz, dvx, dvz, dyaw);
}

/** Back on the grid, standing */
export function reset() {
  sim.resetToStartGrid(false, 0);
}

/** Back on the track at the nearest point, standing */
export function recover() {
  const v = sim.vehicle as any;
  sim.teleportToDistance((Number.isFinite(v.trackProgress) ? v.trackProgress : 0) * track.totalLengthM, 0, 0);
}

export function setAutopilot(on: boolean) {
  sim.aiAutopilot = on;
}

export function setAutoGearbox(on: boolean) {
  sim.autoGearbox = on;
}

/** The front tyres' steering lock (deg), for the drawn wheels */
/**
 * The menu's settings, one JSON object, any subset:
 *  - car: tcLevel, absLevel (0 off .. 12), brakeBiasPct, diffEntry/diffMid/diffExit (1..12), engineMap, ersMode,
 *    steeringAssist (the pad's steering help on or off)
 *  - pad: triggerStrength, rumbleStrength, hapticStrength, engineHaptics (0..1.5), adaptiveTriggers, revLeds (bool),
 *    lightbar ('revs' | 'driver' | 'off')
 * Answers the car's tuner state after.
 */
export function configure(json: string) {
  const o = JSON.parse(json) as Record<string, any>;
  const patch: Record<string, unknown> = {};
  for (const k of ['tcLevel', 'tc2Level', 'absLevel', 'brakeBiasPct', 'diffEntry', 'diffMid', 'diffExit', 'engineMap', 'ersMode']) {
    if (o[k] !== undefined) patch[k] = o[k];
  }
  if (Object.keys(patch).length) sim.setLiveTuner(patch as any);
  if (typeof o.steeringAssist === 'boolean') (sim as any).gamepadAssistEnabled = o.steeringAssist;
  dualSense.configure(o);
  const st = sim.getLiveTunerState();
  return {
    tcLevel: st.tcLevel,
    absLevel: st.absLevel,
    brakeBiasPct: st.brakeBiasPct,
    diffEntry: st.diffEntry,
    diffMid: st.diffMid,
    diffExit: st.diffExit,
    engineMap: st.engineMap,
    ersMode: st.ersMode,
    hasErs: st.hasErs,
    steeringAssist: (sim as any).gamepadAssistEnabled,
    car: (sim as any).profile?.id ?? 'lc26',
  };
}

export function steerLockDeg() {
  return (sim as any).maxSteerAngleRad * (180 / Math.PI);
}

// ---------------------------------------------------------------------------------------------------------------------
// A race against LibreCorsa's AI field (src/lib/sim/ai-opponents.ts): the same cars as the player's, driven by the
// racing-line AI, a standing start behind the five lights, traffic, contact, flags, race control and the classification
// ---------------------------------------------------------------------------------------------------------------------

let field: AiOpponentField | null = null;
let rcSeen = 0;

/** A race: `{ opponents, laps, skill (0..100), grid: 'back' | 'front' | 'middle' | 'random' }`; answers the field */
export function startRace(json: string) {
  const o = JSON.parse(json || '{}') as Record<string, any>;
  const drivers = aiDriversFor(Math.max(1, Math.min(15, o.opponents ?? 9)));
  field = new AiOpponentField(track, sim, drivers, undefined, {
    skill: o.skill ?? 80,
    playerGrid: o.grid ?? 'back',
    damage: o.damage ?? 'reduced',
  });
  if (trackRoot) field.attachTrackRoot(trackRoot);
  field.raceLaps = Math.max(1, o.laps ?? 3);
  field.startRace(true);
  // The lights run as a 3-2-1: five lights a second apart and out on the fifth (no random hold), so the countdown the
  // game draws ends exactly on the start
  (field as any).holdS = 0;
  rcSeen = 0;
  return { cars: field.peers().map((p) => ({ code: p.driverCode, color: p.teamColorHex })) };
}

/** Back to practice: no field, the car on the grid */
export function endRace() {
  field = null;
  sim.resetToStartGrid(false, 0);
}

const r3 = (x: number) => Math.round(x * 1000) / 1000;

/**
 * The race this frame: phase, lights, the player's place and lap, the order with gaps, race control's new messages,
 * the flags, the classification once the player is in, and every AI car's pose for the drawing
 */
export function raceFrame() {
  if (!field) return { phase: 'none' };
  const st = field.status();
  const rc = (st.raceControl ?? []).filter((m) => m.id > rcSeen);
  for (const m of rc) rcSeen = Math.max(rcSeen, m.id);
  return {
    phase: st.phase,
    lights: st.lightsOn ?? 0,
    pos: st.position,
    n: st.fieldSize,
    lap: st.lap,
    laps: st.totalLaps ?? field.raceLaps,
    t: r3(field.timeS),
    order: (st.standings ?? []).map((c) => ({
      code: c.driverCode,
      color: c.teamColorHex,
      me: c.isPlayer,
      lap: c.lap,
      gap: r3(c.gapToLeaderS ?? 0),
      int: c.intervalS === undefined ? null : r3(c.intervalS),
      best: c.bestLapMs,
      last: c.lastLapMs,
      fin: c.finished,
      out: !!c.retired,
      pit: !!c.inPit,
      s: r3(c.trackS ?? 0),
    })),
    results: st.results?.map((r) => ({
      pos: r.position,
      code: r.driverCode,
      name: r.name,
      color: r.teamColorHex,
      me: r.isPlayer,
      time: r.finishTimeS,
      gap: r.gapS,
      down: r.lapsDown,
      laps: r.lapsCompleted,
      best: r.bestLapMs,
    })),
    final: !!st.resultsFinal,
    rc: rc.map((m) => ({ kind: m.kind, text: m.text, detail: m.detail ?? '' })),
    yellow: st.doubleYellow ? 2 : st.yellow ? 1 : 0,
    blue: st.blueFlag ?? null,
    vsc: !!(st as any).vsc?.active,
    cars: field.peers().map((p) => ({
      code: p.driverCode,
      color: p.teamColorHex,
      p: [r3(p.position.x), r3(p.position.y), r3(p.position.z)],
      q: [r3(p.quaternion.x), r3(p.quaternion.y), r3(p.quaternion.z), r3(p.quaternion.w)],
      steer: r3(p.steerAngle),
      rpm: p.wheelRPMs.map(r3),
      kmh: Math.round(p.speedKmh),
      // What LibreCorsa's opponent sound plays each car from: its velocity, engine revs and gear, pedal, a touch
      v: [r3(p.linearVelocity.x), r3(p.linearVelocity.y), r3(p.linearVelocity.z)],
      er: Math.round(p.rpm ?? 0),
      g: p.gear ?? 0,
      thr: r3(p.throttle ?? 0),
      ct: p.contact ? 1 : 0,
    })),
  };
}

/**
 * LibreCorsa's own telemetry object, with the race's status on it as its in-race HUD gets it (drive-session.ts): what
 * LibreCorsa's HUD layouts read, handed as is to the HUD page the game draws over its window
 */
export function telemetryJson(): string {
  const t = (sim as any).telemetry;
  t.race = field ? (field as any).status() : undefined;
  return JSON.stringify(t);
}

/** The circuit for the HUD's map (HudMapSource) */
export function hudMap(): string {
  return JSON.stringify({
    totalLengthM: track.totalLengthM,
    pointToPoint: (track as any).pointToPoint,
    samples: track.samples.map((s: any) => ({ position: { x: s.position.x, z: s.position.z }, sector: s.sector })),
  });
}
