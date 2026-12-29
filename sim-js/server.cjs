// The game's physics process: LibreCorsa's car (lc_sim.cjs) behind a line protocol on stdin/stdout.
//   I                              -> the circuit, one JSON line
//   S dt th br stick kb up dn x b  -> one row of numbers (comma separated)
//   R | V | A 0/1 | G 0/1          -> reset to grid | recover | autopilot | auto gearbox; answered "ok"
//   C {json}                       -> the menu's settings (entry.ts configure); answers the car's tuner state
//   P {json} | F | E               -> start a race against the AI field | this frame's race (JSON) | end it
//   K dx dz dvx dvz dyaw           -> a knock from the traffic (entry.ts bump): no answer, so it can go between steps
const sim = require('./lc_sim.cjs');
const rl = require('readline').createInterface({ input: process.stdin });
const out = (s) => process.stdout.write(s + '\n');
rl.on('close', () => { try { sim.quietPad(); } catch {} process.exit(0); });
const prof = process.env.MONZAIRE_SIMPROF ? {} : null;
let profN = 0;
rl.on('line', (line) => {
  const a = line.split(' ');
  const t0 = prof ? performance.now() : 0;
  try {
    switch (a[0]) {
      case 'S': {
        const n = a.slice(1).map(Number);
        const row = sim.step(n[0], n[1], n[2], n[3], n[4], n[5] > 0, n[6] > 0, n[7] > 0, n[8] > 0);
        out(row.map((x) => (Number.isFinite(x) ? +x.toPrecision(9) : 0)).join(','));
        break;
      }
      case 'I': out(JSON.stringify({ ...sim.trackInfo(), lockDeg: sim.steerLockDeg(), onColliders: sim.onColliders(), carFields: sim.CAR_FIELDS, wheelFields: sim.WHEEL_FIELDS, hapticFields: sim.HAPTIC_FIELDS })); break;
      case 'R': sim.reset(); out('ok'); break;
      case 'V': sim.recover(); out('ok'); break;
      case 'A': sim.setAutopilot(a[1] === '1'); out('ok'); break;
      case 'G': sim.setAutoGearbox(a[1] === '1'); out('ok'); break;
      case 'H': sim.setHdHaptics(a[1] === '1'); out('ok'); break;
      case 'D': sim.setDriving(a[1] === '1'); out('ok'); break;
      case 'Q': sim.quietPad(); out('ok'); break;
      case 'C': out(JSON.stringify(sim.configure(line.slice(2)))); break;
      // A race against the AI field: P {json} starts it, F answers this frame's race state, E ends it
      case 'P': out(JSON.stringify(sim.startRace(line.slice(2)))); break;
      case 'F': out(JSON.stringify(sim.raceFrame())); break;
      case 'E': sim.endRace(); out('ok'); break;
      // LibreCorsa's HUD page: T its telemetry this frame, M the circuit for its map
      case 'K': { const n = a.slice(1).map(Number); sim.bump(n[0], n[1], n[2], n[3], n[4]); break; }
      case 'T': out(sim.telemetryJson()); break;
      case 'M': out(sim.hudMap()); break;
      default: out('err unknown ' + a[0]);
    }
  } catch (e) {
    if (a[0] === 'K') return;
    out('err ' + String(e && e.stack || e).replace(/\n/g, ' | '));
  }
  if (prof) {
    const k = a[0];
    (prof[k] ??= [0, 0, 0]);
    const ms = performance.now() - t0;
    prof[k][0] += ms; prof[k][1]++; prof[k][2] = Math.max(prof[k][2], ms);
    if (++profN % 600 === 0) {
      process.stderr.write('SIMPROF ' + Object.entries(prof).map(([c, [t, n, w]]) => `${c} ${(t / n).toFixed(2)}ms max ${w.toFixed(1)} x${n}`).join(' | ') + '\n');
      for (const c in prof) delete prof[c];
    }
  }
});
