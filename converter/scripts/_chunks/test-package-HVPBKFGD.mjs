import { createRequire as __lcCreateRequire } from "node:module";
import { existsSync as __lcExists } from "node:fs";
import { fileURLToPath as __lcFileURLToPath, pathToFileURL as __lcPathToFileURL } from "node:url";
import { dirname as __lcDirname, join as __lcJoin } from "node:path";
const require = __lcCreateRequire(import.meta.url);
const __lcRoot = (() => { let d = __lcDirname(__lcFileURLToPath(import.meta.url)); while (!__lcExists(__lcJoin(d, "converter.json")) && __lcDirname(d) !== d) d = __lcDirname(d); return d; })();
const __lcUrlOf = (rel) => __lcPathToFileURL(__lcJoin(__lcRoot, rel)).href;
import {
  driveCheck
} from "./chunk-IXKHOHOM.mjs";
import "./chunk-ZH5DIOW6.mjs";
import {
  classLabel
} from "./chunk-BZBSHHEN.mjs";
import {
  AI_CHECK_CARS,
  aiCheckWords,
  lapTime
} from "./chunk-KNNDS42M.mjs";
import "./chunk-NBUOI2H2.mjs";
import {
  anyCarById,
  checkPackage,
  hashFolder,
  lerpTable,
  modCarProfile,
  modContentId,
  modDefinitions,
  report,
  validateModManifest
} from "./chunk-MLVZYGDU.mjs";
import {
  isCleanLap
} from "./chunk-DIQ6DLZS.mjs";
import "./chunk-LLF3GSFJ.mjs";
import {
  physicsLap,
  physicsLapLine
} from "./chunk-ZIS7OASZ.mjs";
import {
  loadGlbGeometry
} from "./chunk-4UKR5ZUR.mjs";
import "./chunk-OA57P4JC.mjs";
import {
  VEHICLE_CLASS_OF,
  VEHICLE_DISPLAY_NAME,
  aiTrackFor
} from "./chunk-KHJ6GSIE.mjs";
import {
  DEFAULT_TRACK_FILE,
  DEFAULT_TRACK_ID,
  aiLineOffsetM,
  getActiveTrackData,
  setActiveTrack
} from "./chunk-GYIERVA6.mjs";
import "./chunk-UAJMXFLH.mjs";
import "./chunk-64VMYLPK.mjs";
import "./chunk-5HIUSGH6.mjs";
import "./chunk-M3KT3LUI.mjs";
import "./chunk-P7V2EJ4H.mjs";

// scripts/mods/test-package.ts
import { existsSync, readFileSync } from "node:fs";
import { basename, join, resolve } from "node:path";

// scripts/mods/lib/ai-laps.ts
var GRIP = 0.95;
function aiLapsOn(trackId, raw, root, cars = AI_CHECK_CARS) {
  setActiveTrack(trackId, raw);
  const track = getActiveTrackData(1200);
  const t = aiTrackFor(track);
  const lines = /* @__PURE__ */ new Map();
  const offsetsOf = (line) => {
    let o = lines.get(line);
    if (!o) {
      o = new Float64Array(t.n);
      for (let i = 0; i < t.n; i++) o[i] = aiLineOffsetM(track.getSampleAtDistance(i * t.ds), line);
      lines.set(line, o);
    }
    return o;
  };
  const r3 = (x) => Math.round(x * 1e3) / 1e3;
  return cars.map((car) => {
    const line = physicsLapLine(car, track);
    const offsets = offsetsOf(line);
    const lap = physicsLap(track, root, car, offsets, GRIP, void 0, { line });
    const out = {
      car,
      line,
      ok: isCleanLap(lap, 3),
      physicsLapS: r3(lap.lapS),
      planLapS: r3(lap.plan.lapS),
      wallHits: lap.wallHits,
      offTrackFrames: lap.offTrackFrames,
      maxErrM: r3(lap.maxErrM)
    };
    if (!out.ok) {
      const own = physicsLap(track, root, car, offsets, GRIP, void 0, { plan: false, line });
      out.own = { ok: isCleanLap(own, 3), lapS: r3(own.lapS), wallHits: own.wallHits, offTrackFrames: own.offTrackFrames };
    }
    return out;
  });
}

// scripts/mods/lib/sound-level.ts
var GAME_ENGINE_DB = { typical: -13.5, quietest: -16.5, loudest: -10.5 };
var SLACK_DB = 3;
function engineLevelDb(m, view, limiterRpm) {
  const on = (m.engine?.[view] ?? []).filter((e) => e.layer === "on" && Number.isFinite(e.rms) && e.rms > 0);
  if (!on.length) return null;
  const rpm = 0.85 * (limiterRpm && limiterRpm > 0 ? limiterRpm : Math.max(...on.map((e) => e.rpm)));
  const db = (x) => 20 * Math.log10(Math.max(1e-9, x));
  if (on.some((e) => e.gain)) {
    const layer = m.throttleGain?.[view]?.on;
    const tg = layer?.length ? lerpTable(layer, 1) : 1;
    const power = on.reduce((p, e) => p + ((e.gain ? lerpTable(e.gain, rpm) : 1) * (e.throttle ? lerpTable(e.throttle, 1) : 1) * tg * e.rms) ** 2, 0);
    return db(Math.sqrt(power));
  }
  const s = [...on].sort((a, b) => a.rpm - b.rpm);
  for (let i = 0; i + 1 < s.length; i++) {
    const [a, b] = [s[i], s[i + 1]];
    if (rpm >= a.rpm && rpm <= b.rpm && b.rpm > a.rpm) {
      const t = (rpm - a.rpm) / (b.rpm - a.rpm);
      return db(Math.hypot(Math.cos(t * Math.PI / 2) * a.rms, Math.sin(t * Math.PI / 2) * b.rms));
    }
  }
  return db(s[s.length - 1].rms);
}
function soundLevelWords(m, limiterRpm) {
  const views = ["int", "ext"].map((v) => ({ v, db: engineLevelDb(m, v, limiterRpm) }));
  const missing = views.filter((x) => x.db === null).map((x) => x.v === "int" ? "the cockpit" : "outside");
  if (missing.length) return { ok: false, words: `its bank has no on-throttle engine loops for ${missing.join(" or ")}, so the game plays its own engine sound there` };
  const said = views.map(({ v, db }) => `${db.toFixed(1)} dB ${v === "int" ? "in the cockpit" : "outside"}`).join(" and ");
  const loudest = Math.max(...views.map((x) => x.db));
  const quietest = Math.min(...views.map((x) => x.db));
  if (loudest > GAME_ENGINE_DB.loudest + SLACK_DB) {
    return { ok: false, words: `its engine plays at ${said} at full throttle: ${(loudest - GAME_ENGINE_DB.typical).toFixed(0)} dB louder than the game's cars (about ${GAME_ENGINE_DB.typical} dB), so it will drown them out. Lower its loops' level` };
  }
  if (quietest < GAME_ENGINE_DB.quietest - SLACK_DB) {
    return { ok: false, words: `its engine plays at ${said} at full throttle: ${(GAME_ENGINE_DB.typical - quietest).toFixed(0)} dB quieter than the game's cars (about ${GAME_ENGINE_DB.typical} dB), so it will be hard to hear beside them. Raise its loops' level` };
  }
  return { ok: true, words: `its engine plays at ${said} at full throttle, as loud as the game's cars (about ${GAME_ENGINE_DB.typical} dB)` };
}

// scripts/mods/test-package.ts
var step = (what) => console.log(`==> ${what}`);
var say = (what) => console.log(`      ${what}`);
var warn = (what) => console.log(`warning: ${what}`);
var result = (what) => console.log(`result: ${what}`);
function driveWords(d) {
  const parts = [
    Number.isFinite(d.t100) ? `0\u2013100 km/h in ${d.t100.toFixed(1)} s` : "never reaches 100 km/h",
    `${d.topKmh.toFixed(0)} km/h flat out`,
    d.brakeStopped ? `stops from ${d.brakeFromKmh} km/h at ${d.brakeG.toFixed(2)} g` : `doesn't stop from ${d.brakeFromKmh} km/h`
  ];
  if (d.lap?.done) parts.push(`laps RISE on the autopilot in ${lapTime(d.lap.lapS)}`);
  return parts.join(", ");
}
var baseOf = (c) => typeof c.physics === "string" ? c.physics : c.physics.base;
async function testCar(folder, m, c, hash) {
  const problems = [];
  const base = baseOf(c);
  const title = `${c.title} (${modContentId(m.id, c.id)})`;
  step(`Driving ${title}`);
  const baseClass = VEHICLE_CLASS_OF[base];
  say(`class: ${classLabel(c.classId)}; base: ${VEHICLE_DISPLAY_NAME[base] ?? base} (${base})`);
  if (baseClass && baseClass !== c.classId) {
    warn(`${c.title} is in the ${classLabel(c.classId)} class on a ${classLabel(baseClass)} car's base: in an online room it races as its base, so a ${classLabel(c.classId)} room turns it away. A base of its own class keeps the two together`);
  }
  if (typeof c.physics === "string") {
    result(`${c.title} drives exactly as the game's ${VEHICLE_DISPLAY_NAME[base] ?? base}, with no physics of its own: nothing of its own to drive.`);
  } else {
    let file;
    try {
      file = JSON.parse(readFileSync(join(folder, c.physics.file), "utf8"));
    } catch (err) {
      problems.push(`${c.title}: its physics file ${c.physics.file} can't be read (${err.message})`);
      return problems;
    }
    const profile = modCarProfile(m, c, file, hash);
    if (!profile.ok) {
      problems.push(`${c.title}: the game refuses its physics file: ${profile.errors[0]}`);
      return problems;
    }
    if (existsSync(DEFAULT_TRACK_FILE)) setActiveTrack(DEFAULT_TRACK_ID, JSON.parse(readFileSync(DEFAULT_TRACK_FILE, "utf8")));
    const drive = await driveCheck(profile.profile, { lap: true });
    if (drive.ok) result(`${c.title} drives sanely: ${driveWords(drive)}.`);
    else problems.push(`${c.title} doesn't drive sanely: ${drive.problems.join("; ")}`);
    if (!drive.lap) say("(RISE Motordrome isn't in this copy, so it didn't lap there: npm run fetch-dev-content fetches it)");
  }
  if ("car" in c.sound) {
    result(`${c.title} plays the ${anyCarById(c.sound.car)?.title ?? c.sound.car}'s sound from the game, on its own limiter.`);
  } else {
    const dir = join(folder, c.sound.dir);
    const manifestPath = join(dir, "manifest.json");
    if (!existsSync(manifestPath)) {
      problems.push(`${c.title}: its sound folder ${c.sound.dir} has no manifest.json`);
      return problems;
    }
    let bank;
    try {
      bank = JSON.parse(readFileSync(manifestPath, "utf8"));
    } catch (err) {
      problems.push(`${c.title}: its sound bank's manifest.json can't be read (${err.message})`);
      return problems;
    }
    const missing = ["int", "ext"].flatMap((v) => (bank.engine?.[v] ?? []).map((e) => e.file)).filter((f) => !existsSync(join(dir, f)));
    if (missing.length) problems.push(`${c.title}: its sound bank names ${missing.length} engine loop(s) it doesn't have, the first ${missing[0]}`);
    const level = soundLevelWords(bank, c.sound.limiterRpm);
    if (level.ok) result(`${c.title}: ${level.words}.`);
    else warn(`${c.title}: ${level.words}`);
  }
  return problems;
}
function testCircuit(folder, m, t) {
  const id = modContentId(m.id, t.id);
  step(`Lapping ${t.name} \u2014 ${t.layout} (${id}) with the AI`);
  let raw;
  try {
    raw = JSON.parse(readFileSync(join(folder, t.data), "utf8"));
  } catch (err) {
    return [`${t.name}: its track data ${t.data} can't be read (${err.message})`];
  }
  if (t.type === "hillclimb" || raw.metadata.pointToPoint) {
    result(`${t.name} is a point-to-point run: the AI's flying-lap check is for closed circuits.`);
    return [];
  }
  const mesh = raw.metadata.mesh?.url;
  if (!mesh || !existsSync(join(folder, mesh))) return [`${t.name}: its model ${mesh ?? "(none named)"} isn't in the package`];
  const checked = Object.keys(raw.metadata.aiPlans ?? {});
  say(checked.length ? `it carries the AI's plan checks for ${checked.join(", ")}` : "it carries no checks of the AI's plans: in the game every car drives its own careful way round");
  let laps;
  try {
    laps = aiLapsOn(id, raw, loadGlbGeometry(join(folder, mesh)));
  } catch (err) {
    return [`${t.name}: the AI couldn't be put on it (${err.message.split("\n")[0]})`];
  }
  for (const line of aiCheckWords(laps)) result(`${t.name}: ${line.trim()}`);
  for (const l of laps.filter((x) => x.own)) {
    const name = VEHICLE_DISPLAY_NAME[l.car] ?? l.car;
    result(`${t.name}: ` + (l.own.ok ? `on its own driver the ${name} AI laps it cleanly in ${lapTime(l.own.lapS)}.` : `on its own driver the ${name} AI doesn't lap it cleanly either (${l.own.wallHits} barrier hits, ${l.own.offTrackFrames} frames off the road).`));
  }
  const clean = laps.filter((l) => l.ok || l.own?.ok);
  if (!clean.length) return [`${t.name}: no AI car laps it cleanly, on its plan or its own driver: its racing lines or its road edges need a look`];
  return [];
}
async function testPackage(args) {
  const folder = resolve(args[0]);
  step("Checking the package as the game loads it");
  const c = checkPackage(folder);
  report(folder, c);
  if (!c.ok) return { ok: false, summary: `${basename(folder)} isn't a package the game loads: ${c.problems[0] ?? "see above"}` };
  const parsed = validateModManifest(JSON.parse(readFileSync(join(folder, "mod.json"), "utf8")), modDefinitions());
  if (!parsed.ok) return { ok: false, summary: `${basename(folder)}: ${parsed.errors[0]}` };
  const m = parsed.manifest;
  const hash = await hashFolder(folder, c.files);
  const problems = [];
  for (const car of m.cars ?? []) problems.push(...await testCar(folder, m, car, hash));
  for (const t of m.tracks ?? []) problems.push(...testCircuit(folder, m, t));
  for (const p of problems) console.log(`problem: ${p}`);
  const cars = m.cars?.length ?? 0;
  const tracks = m.tracks?.length ?? 0;
  const what = [cars ? `${cars} car${cars === 1 ? "" : "s"}` : "", tracks ? `${tracks} circuit${tracks === 1 ? "" : "s"}` : ""].filter(Boolean).join(" and ");
  if (problems.length) return { ok: false, summary: `${m.id}: ${problems.length} problem${problems.length === 1 ? "" : "s"}, the first: ${problems[0]}` };
  return { ok: true, summary: `${m.id} passes: ${what || "its liveries"} tested, as the game's own ports are` };
}
export {
  testPackage
};
