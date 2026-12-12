// LibreCorsa's own LC26 physics (MIT, commit 70b4bf7fb), unchanged, behind a small API for Monzaire.
import { getActiveTrackData } from '@/lib/track-data';
import { createLc26Sim } from '@/lib/sim/f12026-car/Lc26Sim';

const track = getActiveTrackData();
const sim = createLc26Sim(track, null);
sim.resetToStartGrid(false, 0);

export function step(dt: number, throttle: number, brake: number, padSteer: number, up: boolean, down: boolean, xMode: boolean) {
  const t = sim.step(dt, { throttle, brake, steerLeft: 0, steerRight: 0, padSteer, manualOverride: false, toggleXMode: xMode, shiftUp: up, shiftDown: down });
  const p = sim.worldPosition, q = sim.worldQuaternion;
  return [p.x, p.y, p.z, q.x, q.y, q.z, q.w, t.speedMs, t.rpm, t.gear, t.lateralG, t.longitudinalG];
}
export function reset() { sim.resetToStartGrid(false, 0); }
export const samples = () => track.samples.map((s: any) => [s.position.x, s.position.y, s.position.z]);
