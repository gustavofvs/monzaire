import { createLc26Sim } from '@/lib/sim/f12026-car/Lc26Sim';
import { createFlatTestTrack } from './lib/flat-track';
const car = createLc26Sim(createFlatTestTrack(), null) as any;
car.teleportToDistance(200, 0, 0);
car.vehicle.drsZones.push({ id: 'all', detection: 0, start: 0.0, end: 0.999 });
car.vehicle.drsGatedByDetection = false;
const DT = 1 / 120;
let toggled = false;
for (let t = 0; t < 60; t += DT) {
  const x = !toggled && car.vxMs > 50;
  if (x) toggled = true;
  const tel = car.step(DT, { throttle: 1, brake: 0, analogSteer: 0, toggleXMode: x });
  if (Math.abs(t % 3) < DT) console.log(t.toFixed(0), (car.vxMs * 3.6).toFixed(0), 'g', tel.gear, tel.rpm.toFixed(0), 'ers', tel.ersBatteryPercent.toFixed(0), tel.activeAeroMode, 'ice', tel.icePowerKw.toFixed(0), 'mguk', tel.mgukPowerKw.toFixed(0), 'drag', tel.dragN.toFixed(0), 'df', tel.downforceN.toFixed(0));
}
