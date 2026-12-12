/**
 * The cars the physics can drive, by id. A car is a LibreCorsa `CarSimProfile`: a vehicle model config (mass,
 * inertia, engine, gearbox, tyres, suspension, aero, brakes, electronics) and its driver aids. Add a ported car as a
 * file beside this one and a line below (docs/PORTING_CARS.md says how); the game picks it with `MONZAIRE_CAR=<id>`.
 */
import type { CarSimProfile } from '@/lib/sim/f12026-car/F12026CarSim';
import { LC26_SIM_PROFILE } from '@/lib/sim/f12026-car/Lc26Sim';

export const CAR_PROFILES: Record<string, CarSimProfile> = {
  lc26: LC26_SIM_PROFILE,
};

export function carProfile(id: string | undefined): CarSimProfile {
  return (id && CAR_PROFILES[id]) || LC26_SIM_PROFILE;
}
