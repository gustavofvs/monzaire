/**
 * Monzaire's bridge to LibreCorsa's own car physics (MIT, commit 70b4bf7fb), copied unchanged into `src/`.
 *
 * The game runs this in a Node process (`server.cjs`) and talks to it once a frame: the inputs go in as
 * LibreCorsa's `drive-session.ts` builds them for a controller (the stick shaped by the default pad tuning, then
 * handed to the car's own steering assist), and the pose, wheels and telemetry come back as one row of numbers.
 *
 * Change the physics in `src/` and run `npm run build`: nothing in the game needs to change.
 */
import { getActiveTrackData } from '@/lib/track-data';
import { createLc26Sim } from '@/lib/sim/f12026-car/Lc26Sim';
import { shapeStick } from '@/lib/input/stick-shape';
import { PAD_SENSITIVITY } from '@/lib/input/device-input';
import { LC26_ENGINE } from '@/lib/sim/lc26-data';

const LIMITER_RPM = LC26_ENGINE.limiterRpm;

const track = getActiveTrackData();
const sim = createLc26Sim(track, null);
sim.resetToStartGrid(false, 0);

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

/** Numbers per wheel in a `step` row, after the 24 of the car */
export const CAR_FIELDS = 28;
export const WHEEL_FIELDS = 12;

/**
 * One frame. `stick` is the raw left stick (−1..1, + right) or NaN without a controller; `kb` the steering keys'
 * direction (−1, 0, +1). Returns the car (pose, speed, engine, g, tyres) then the four wheels in the sim's order
 * FR, FL, RR, RL.
 */
export function step(dt: number, throttle: number, brake: number, stick: number, kb: number, up: boolean, down: boolean, xMode: boolean, boost: boolean): number[] {
  const pad = Number.isFinite(stick);
  const t = sim.step(dt, {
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
  return row;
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
export function steerLockDeg() {
  return (sim as any).maxSteerAngleRad * (180 / Math.PI);
}
