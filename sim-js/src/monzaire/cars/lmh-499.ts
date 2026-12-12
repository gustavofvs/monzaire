/**
 * A Ferrari-499P-style Le Mans Hypercar (LMH): 2.9 twin-turbo 120° V6 in the back, an electric motor on the front axle,
 * four-wheel drive above 190 km/h. Built on LibreCorsa's LMDh prototype model (its tyres, aero map, suspension,
 * brake-by-wire), with what makes an LMH different:
 *  - the front motor (Monzaire's `frontMotor`, added to the physics): up to 200 kW to the front wheels past 190 km/h,
 *    taken from the 500 kW the whole car may put down, so it pulls out of fast corners on four wheels with less
 *    wheelspin and a more stable rear, but adds no top speed
 *  - no rear hybrid: the LMDh class's spec motor on the gearbox is not on an LMH
 *  - the same 29/71-18 tyre at both ends, as four-wheel-drive LMHs run (the LMDh runs a wider rear)
 *  - lighter: 1030 kg minimum
 *
 * Sources: Ferrari (500 kW at the wheels, minimum 1030 kg, seven-speed sequential); the WEC Hypercar rules
 * (front-axle deployment above 190 km/h in the dry, 200 kW front motor limit, 3150 mm maximum wheelbase).
 * [est] marks values nothing public gives.
 */
import type { CarSimProfile } from '@/lib/sim/f12026-car/F12026CarSim';
import { LC_LMDH_SIM_PROFILE } from '@/lib/sim/proto/LcLmdhSim';

const base = LC_LMDH_SIM_PROFILE;
const cfg = base.config;
const front = cfg.tyreCompounds;

/** Every compound on the front tyre's size at both ends */
const sameSize = Object.fromEntries(
  Object.entries(front).map(([k, c]) => [k, c ? { ...c, rear: { ...c.rear, width: c.front.width, radius: c.front.radius } } : c])
) as typeof front;

export const LMH_499: CarSimProfile = {
  ...base,
  id: 'lmh-499',
  hasErs: false,
  motorOnGearbox: false,
  config: {
    ...cfg,
    screenName: 'LMH 499',
    chassis: {
      ...cfg.chassis,
      // 1030 kg minimum + 80 kg driver [Ferrari, rules]
      totalMassKg: 1110,
      // The motor and battery up front move the weight forward of an LMDh's [est]
      frontWeightFraction: 0.47,
      wheelbase: 3.148,
    },
    ers: { ...cfg.ers, ERS_MAX_DEPLOY: 0, maxHarvestW: 0, torqueLut: [[0, 0], [20000, 0]], coastLut: [[0, 0], [20000, 0]] },
    frontMotor: { maxDeployKw: 200, maxHarvestKw: 200, minDeploySpeedKmh: 190, deployShare: 0.4, maxTorqueNm: 1400 },
    tyreCompounds: sameSize,
  },
};
