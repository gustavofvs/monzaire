/**
 * The cars the physics can drive, by id. A car is a LibreCorsa `CarSimProfile`: a vehicle model config (mass,
 * inertia, engine, gearbox, tyres, suspension, aero, brakes, electronics) and its driver aids.
 *  - Monzaire's own cars (the files beside this one)
 *  - every one of LibreCorsa's vehicle models (`VEHICLE_MODELS`), by its id
 *  - a converted mod car: `MONZAIRE_CAR_DIR` names its folder, whose car.json says `"physics"`: a vehicle model's id,
 *    or `{ "base": <id>, "file": <patch.json> }`, the patch made as LibreCorsa makes a mod car's (mods/mod-physics.ts)
 */
import * as fs from 'node:fs';
import * as path from 'node:path';
import type { CarSimProfile } from '@/lib/sim/f12026-car/F12026CarSim';
import { LC26_SIM_PROFILE } from '@/lib/sim/f12026-car/Lc26Sim';
import { VEHICLE_MODELS } from '@/lib/cars/vehicle-models';
import { modSimProfile } from '@/lib/mods/mod-physics';
import { GT3_296 } from './gt3-296';
import { LMH_499 } from './lmh-499';
import { SR3_XXR } from './sr3-xxr';
import { M3_G80 } from './m3-g80';

const OWN: Record<string, CarSimProfile> = {
  'gt3-296': GT3_296,
  'lmh-499': LMH_499,
  'sr3-xxr': SR3_XXR,
  'm3-g80': M3_G80,
};

/** A car by id: Monzaire's own first, then LibreCorsa's vehicle models */
function byId(id: string | undefined): CarSimProfile | undefined {
  if (!id) return undefined;
  return OWN[id] ?? (VEHICLE_MODELS as Record<string, { simProfile?: CarSimProfile }>)[id]?.simProfile;
}

export function carProfile(id: string | undefined): CarSimProfile {
  const dir = process.env.MONZAIRE_CAR_DIR;
  if (dir && fs.existsSync(path.join(dir, 'car.json'))) {
    const meta = JSON.parse(fs.readFileSync(path.join(dir, 'car.json'), 'utf8'));
    const phys = meta.physics;
    if (typeof phys === 'string' && byId(phys)) return byId(phys)!;
    if (phys && typeof phys === 'object' && byId(phys.base)) {
      const base = byId(phys.base)!;
      const file = JSON.parse(fs.readFileSync(path.join(dir, phys.file), 'utf8'));
      const r = modSimProfile(base, file, `mod:${id ?? path.basename(dir)}`, meta.bodyPlan);
      if (r.ok) return r.profile;
      console.error(`Monzaire: ${id}'s physics: ${r.errors.join('; ')} (driving its base model)`);
      return base;
    }
  }
  return byId(id) ?? LC26_SIM_PROFILE;
}
