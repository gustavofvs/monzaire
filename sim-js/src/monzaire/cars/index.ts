/**
 * The cars the physics can drive, by id. A car is a LibreCorsa `CarSimProfile`: a vehicle model config (mass,
 * inertia, engine, gearbox, tyres, suspension, aero, brakes, electronics) and its driver aids. Add a ported car as a
 * file beside this one and a line below (docs/PORTING_CARS.md says how); the game picks it with `MONZAIRE_CAR=<id>`.
 */
import type { CarSimProfile } from '@/lib/sim/f12026-car/F12026CarSim';
import { LC26_SIM_PROFILE } from '@/lib/sim/f12026-car/Lc26Sim';
import { GT3_296 } from './gt3-296';
import { LMH_499 } from './lmh-499';
import { SR3_XXR } from './sr3-xxr';
import { AMG_GT3_SIM_PROFILE } from '@/lib/sim/gt3/AmgGt3Sim';
import { LC_LMDH_SIM_PROFILE } from '@/lib/sim/proto/LcLmdhSim';

export const CAR_PROFILES: Record<string, CarSimProfile> = {
  lc26: LC26_SIM_PROFILE,
  'gt3-296': GT3_296,
  'lmh-499': LMH_499,
  'sr3-xxr': SR3_XXR,
  'amg-gt3': AMG_GT3_SIM_PROFILE,
  'lc-lmdh': LC_LMDH_SIM_PROFILE,
};

export function carProfile(id: string | undefined): CarSimProfile {
  return (id && CAR_PROFILES[id]) || LC26_SIM_PROFILE;
}
