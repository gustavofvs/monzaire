import { createRequire as __lcCreateRequire } from "node:module";
import { existsSync as __lcExists } from "node:fs";
import { fileURLToPath as __lcFileURLToPath, pathToFileURL as __lcPathToFileURL } from "node:url";
import { dirname as __lcDirname, join as __lcJoin } from "node:path";
const require = __lcCreateRequire(import.meta.url);
const __lcRoot = (() => { let d = __lcDirname(__lcFileURLToPath(import.meta.url)); while (!__lcExists(__lcJoin(d, "converter.json")) && __lcDirname(d) !== d) d = __lcDirname(d); return d; })();
const __lcUrlOf = (rel) => __lcPathToFileURL(__lcJoin(__lcRoot, rel)).href;
import {
  MAX_LIVERIES,
  carModel,
  carTitle,
  previewOf,
  soundBanks,
  soundCarFor,
  uiFile
} from "./chunk-L5AIHLWT.mjs";
import {
  acCarFacts,
  chooseBaseModel,
  chooseCarClass,
  drivablePhysics,
  groupNotCarried,
  kn5IsPlain,
  kunosContent,
  kunosSound,
  readLicence,
  readUiCar,
  uiCarFacts
} from "./chunk-IXKHOHOM.mjs";
import {
  ModData,
  readCarDataWithReason
} from "./chunk-ZH5DIOW6.mjs";
import {
  kunosLicence,
  licenceNotice,
  readAutoEntries,
  trackLicence
} from "./chunk-TFPN7HXV.mjs";
import "./chunk-2ITQ4H4Z.mjs";
import {
  classLabel
} from "./chunk-BZBSHHEN.mjs";
import "./chunk-Y7WLNMHC.mjs";
import "./chunk-KNNDS42M.mjs";
import "./chunk-LU4YZU3R.mjs";
import {
  PERSONAL_USE_NOTE,
  creditLicence,
  mergeReadings,
  statementFiles
} from "./chunk-NBUOI2H2.mjs";
import "./chunk-DKAFSABB.mjs";
import "./chunk-MLVZYGDU.mjs";
import "./chunk-LLF3GSFJ.mjs";
import "./chunk-OA57P4JC.mjs";
import "./chunk-KHJ6GSIE.mjs";
import "./chunk-GYIERVA6.mjs";
import "./chunk-UAJMXFLH.mjs";
import "./chunk-64VMYLPK.mjs";
import "./chunk-5HIUSGH6.mjs";
import "./chunk-M3KT3LUI.mjs";
import "./chunk-P7V2EJ4H.mjs";

// scripts/mods/inspect.ts
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { basename, join, resolve } from "node:path";
import { parseArgs } from "node:util";
var step = (what) => console.log(`==> ${what}`);
var warnings = 0;
var warn = (what) => {
  warnings++;
  console.log(`warning: ${what}`);
};
var say = (what) => console.log(`  ${what}`);
var converts = (summary) => ({ ok: true, summary });
var wont = (summary) => ({ ok: false, summary });
var count = (n, what) => `${n} ${what}${n === 1 ? "" : "s"}`;
function listed(names) {
  const some = names.slice(0, 6);
  if (names.length > some.length) some.push(`${names.length - some.length} more`);
  return some.length > 1 ? `${some.slice(0, -1).join(", ")} and ${some[some.length - 1]}` : some[0] ?? "";
}
var isDir = (p) => existsSync(p) && statSync(p).isDirectory();
var isFile = (p) => existsSync(p) && statSync(p).isFile();
var entries = (dir) => isDir(dir) ? readdirSync(dir) : [];
var named = (dir, name) => entries(dir).find((f) => f.toLowerCase() === name.toLowerCase());
var has = (dir, name, kind) => {
  const f = named(dir, name);
  return !!f && (kind === "file" ? isFile(join(dir, f)) : isDir(join(dir, f)));
};
function looksLikeCar(dir) {
  const data = named(dir, "data");
  return has(dir, "data.acd", "file") || !!data && has(join(dir, data), "car.ini", "file") || has(join(dir, named(dir, "ui") ?? "ui"), "ui_car.json", "file");
}
function looksLikeTrack(dir) {
  if (looksLikeCar(dir)) return false;
  const names = entries(dir);
  const ui = named(dir, "ui");
  if (ui && (has(join(dir, ui), "ui_track.json", "file") || entries(join(dir, ui)).some((d) => has(join(dir, ui, d), "ui_track.json", "file")))) return true;
  if (names.some((f) => /^models.*\.ini$/i.test(f) && isFile(join(dir, f)))) return true;
  if (names.some((f) => /^track[ _-]?link.*\.txt$/i.test(f))) return true;
  if (has(dir, "ai", "dir") || has(dir, "extension", "dir")) return true;
  if (names.some((f) => /\.kn5$/i.test(f)) && has(dir, "data", "dir")) return true;
  return names.some((d) => !/^(ui|skins|sfx|extension|texture|animations)$/i.test(d) && isDir(join(dir, d)) && !looksLikeCar(join(dir, d)) && (has(join(dir, d), "ai", "dir") || has(join(dir, d), "data", "dir")));
}
function modsInside(dir) {
  const content = named(dir, "content");
  const roots = [dir, ...content ? ["cars", "tracks"].map((k) => join(dir, content, named(join(dir, content), k) ?? k)) : []];
  const subs = [...new Set(roots.flatMap((r) => entries(r).map((d) => join(r, d)).filter(isDir)))];
  return { cars: subs.filter(looksLikeCar), tracks: subs.filter(looksLikeTrack) };
}
function whatItIs(dir) {
  const missing = readCarDataWithReason(dir).missing ?? "";
  if (/^this folder (is|holds)/.test(missing)) return missing;
  const names = entries(dir);
  if (!names.length) return "the folder is empty";
  const folders = names.filter((n) => isDir(join(dir, n)));
  const files = names.filter((n) => !folders.includes(n));
  const held = [...folders.map((f) => `${f}/`), ...files];
  return `it is neither an Assetto Corsa car (data/ or data.acd, with ui/ui_car.json) nor a circuit (.kn5 models with ai/ or data/, or ui/ui_track.json): it holds ${listed(held)}`;
}
var claim = (spec) => spec && /\d/.test(spec.replace(/0\s*-\s*(100|60|62)\b/g, "")) ? spec.trim() : void 0;
function skinFolders(carDir) {
  const skins = named(carDir, "skins");
  return skins ? entries(join(carDir, skins)).filter((d) => isDir(join(carDir, skins, d))).sort((a, b) => a.localeCompare(b)) : [];
}
function factsLine(f, locked) {
  const drive = { RWD: "rear-wheel drive", FWD: "front-wheel drive", AWD: "four-wheel drive", AWD2: "four-wheel drive" };
  return [
    f.className ? `class "${f.className}"` : "",
    f.year ? String(f.year) : "",
    drive[f.traction] ?? f.traction,
    Number.isFinite(f.massKg) ? `${Math.round(f.massKg)} kg` : "",
    f.peakKw > 0 ? `${Math.round(f.peakKw)} kW` : "",
    f.turbo ? "turbo" : "",
    !locked && f.clA > 0.05 ? `${f.clA.toFixed(2)} m\xB2 of downforce` : ""
  ].filter(Boolean).join(", ");
}
function printNotCarried(p) {
  const kindOf = (u) => groupNotCarried([u])[0]?.kind;
  for (const g of p.notCarried) {
    say(`  ${g.count} ${g.kind} (${g.files.map((f) => `${f.file} ${f.count}`).join(", ")}):`);
    for (const u of p.unmapped.filter((x) => kindOf(x) === g.kind)) say(`    ${u.from}: ${u.why}`);
  }
}
var baseName = (base) => carTitle(base) !== base ? `${carTitle(base)} (${base})` : base;
async function inspectCar(carDir, opts) {
  const folder = basename(carDir);
  step("Reading the car");
  const ui = readUiCar(carDir);
  const mod = new ModData(carDir);
  const name = ui.name ?? folder;
  const brand = ui.brand && !name.includes(ui.brand) && ui.brand !== ui.author ? ` (${ui.brand})` : "";
  say(`${name}${brand}${ui.author ? `, by ${ui.author}` : ""}${ui.version ? `, version ${ui.version}` : ""}`);
  if (!has(join(carDir, named(carDir, "ui") ?? "ui"), "ui_car.json", "file")) warn("it has no ui/ui_car.json, so its name, class and specs are unknown: its folder's name stands in");
  const lodFiles = mod.sections("lods.ini").map((s) => mod.text("lods.ini", s, "FILE") ?? "").filter(Boolean);
  const kunos = kunosContent(carDir, ui, lodFiles);
  if (kunos) say(`Kunos Simulazioni's own car (${kunos}): it converts from your copy of Assetto Corsa, for your own use only`);
  if (!mod.present && !mod.locked) {
    say(`its data: none (${mod.missing})`);
    return wont(`${folder} won't convert: ${mod.missing ?? "no car data (data/ or data.acd with car.ini)"}`);
  }
  const locked = !mod.present;
  const dataDir = named(carDir, "data");
  if (locked) warn(`${mod.missing}. It converts all the same, driving as the base model it is matched to, with none of its own physics`);
  else say(`its data: ${dataDir && has(join(carDir, dataDir), "car.ini", "file") ? "data/ (unpacked)" : has(carDir, "data.acd", "file") ? "data.acd (packed), read with Assetto Corsa's own key" : "car.ini in the folder itself"}`);
  step("Finding its model");
  let model;
  try {
    model = carModel(carDir, mod.text("lods.ini", "LOD_0", "FILE"), ui.parent);
  } catch (err) {
    const why = err.message.replace(`${carDir}: `, "");
    say(`model: none (${why})`);
    return wont(`${folder} won't convert: ${why}`);
  }
  const kn5Path = join(carDir, model.kn5);
  say(`model: ${model.kn5} (${(statSync(kn5Path).size / 1024 / 1024).toFixed(1)} MB)`);
  if (model.note) say(model.note);
  if (model.warning) warn(model.warning);
  if (!kn5IsPlain(kn5Path)) return wont(`${folder} won't convert: refused: ${model.kn5} is encrypted, as some paid mods are (by the game's format or by an extension): it can't be read. An unencrypted copy from the mod's author would convert`);
  const facts = locked ? uiCarFacts(ui) : acCarFacts(mod, ui);
  const chosen = chooseBaseModel(facts);
  let base = chosen.base;
  let physics = null;
  let driveWords = "";
  if (locked) {
    step("Choosing its base model");
    say(`the car, from its ui_car.json: ${factsLine(facts, true)}`);
    say(`base: ${base} (${chosen.why})`);
    say(`physics: none of its own (locked by its author): it drives as ${base}`);
  } else {
    step(`Testing the physics${opts.lap ? " (with two laps of RISE on each base it tries, 15 s or more)" : " (a few seconds)"}`);
    say(`the car, from its data: ${factsLine(facts, false)}`);
    let fitted;
    try {
      fitted = await drivablePhysics(carDir, { ui, lap: opts.lap });
    } catch (err) {
      return wont(`${folder} won't convert: its physics can't be made: ${err.message}`);
    }
    physics = fitted.patch;
    const drive = fitted.drive;
    base = physics.base;
    say(`base: ${physics.base} (${physics.why})`);
    say(`physics: ${physics.mapped.length} of the car's values carried onto ${physics.base}, ${physics.unmapped.length} not`);
    printNotCarried(physics);
    for (const w of new Set(physics.warnings)) warn(w);
    const acc = claim(ui.specs.acceleration);
    const top = claim(ui.specs.topspeed);
    say(
      `driven on a flat pad: 0\u2013100 km/h in ${Number.isFinite(drive.t100) ? `${drive.t100.toFixed(2)} s` : "never"}${acc ? ` (ui_car.json says "${acc}")` : ""}, ${drive.topKmh.toFixed(0)} km/h flat out${top ? ` (ui_car.json says "${top}")` : ""}, ` + (drive.brakeStopped ? `${drive.brakeFromKmh}\u21920 km/h in ${drive.brakeM.toFixed(0)} m (${drive.brakeG.toFixed(2)} g)` : `no stop from ${drive.brakeFromKmh} km/h`) + (drive.lap ? `; two laps of RISE on the autopilot: ${drive.lap.done ? `${drive.lap.lapS.toFixed(2)} s a lap` : "not finished"}` : "")
    );
    if (!drive.ok) {
      const also = fitted.tried.map((t) => t.base).filter((b) => b !== physics?.base);
      return wont(
        `${folder} won't convert: its physics don't drive sanely on ${physics.base}: ${drive.problems.join("; ")}` + (also.length ? `. It was tried on ${listed(also)} as well, and drove on none of them` : "") + ". The import takes --base <model> to try another, or --no-physics to drive as the base does"
      );
    }
    if (!opts.lap) say("the import also drives two laps of RISE on the autopilot, which can move it to another base (--lap drives them here, 15 s or more)");
    driveWords = `its own physics (${physics.mapped.length} values)`;
  }
  const kind = chooseCarClass(facts, base);
  say(`class: ${classLabel(kind.classId)} (${kind.why})`);
  step("Its liveries, sound and pictures");
  const skins = skinFolders(carDir);
  if (skins.length) say(`liveries: ${skins.length} (skins/), the first ${skins.length > 1 ? `the paint it is made in, and ${skins.length - 1} more` : "the paint it is made in"}`);
  else say("liveries: none in skins/: it is made in its model's own paint");
  if (skins.length > MAX_LIVERIES) warn(`it has ${skins.length} liveries and the game takes ${MAX_LIVERIES} a car: ${skins.length - MAX_LIVERIES} are left out`);
  const limiter = mod.num("engine.ini", "ENGINE_DATA", "LIMITER");
  const borrowed = soundCarFor(base, limiter, facts.turbo);
  const banks = soundBanks(carDir, folder);
  const soundWords = banks.length ? "its own sound" : `the ${carTitle(borrowed)}'s sound`;
  if (banks.length) {
    say(`sound: its own bank, sfx/${basename(banks[0])}${banks.length > 1 ? ` (of ${banks.length})` : ""}, converted by the import (were it not to convert, the ${carTitle(borrowed)}'s from the game)`);
  } else say(`sound: no bank in sfx/: it uses the ${carTitle(borrowed)}'s sound from the game`);
  const kunosBank = kunosSound(carDir);
  if (kunosBank) say(`${kunosBank}: its own bank is converted all the same`);
  const preview = skins.map((s) => previewOf(carDir, s)).find(Boolean);
  const badge = uiFile(carDir, /^badge\.png$/i) ?? uiFile(carDir, /^logo\.png$/i) ?? (has(carDir, "logo.png", "file") ? "logo.png" : null);
  if (preview || badge) say(`picture: ${preview ? `${basename(join(preview, "..", ".."))}/${basename(join(preview, ".."))}/${basename(preview)}` : `its ${basename(badge)}`}`);
  else warn("it has no preview picture or badge, so the car browser shows it without a picture");
  const licence = readLicence(carDir, ui);
  const held = mergeReadings([licence.reading, ...skins.flatMap((s) => statementFiles(join(carDir, named(carDir, "skins") ?? "skins", s), { anyText: true }).map((st) => st.reading))]);
  const terms = kunos ? { license: "unknown", note: PERSONAL_USE_NOTE, personal: true } : creditLicence(held);
  if (kunos) say("licence: Kunos Simulazioni's own: the package is for your own use only. Keep it to yourself");
  else if (terms.personal) say(`licence: none that lets a converted copy be shared (${held.problems.slice(0, 2).join("; ")}): the package is for your own use only`);
  else say(`licence: ${terms.license}: the package may be shared under it, crediting the author`);
  const n = Math.max(1, Math.min(skins.length, MAX_LIVERIES));
  const liveries = `${n} ${n === 1 ? "livery" : "liveries"}`;
  if (locked) return converts(`${folder} converts on a stand-in base: ${name} drives as the ${baseName(base)}, its own physics locked by its author; ${liveries}, ${soundWords}`);
  return converts(`${folder} converts: ${name} on the ${baseName(base)} base with ${driveWords}, ${liveries}, ${soundWords}`);
}
var BUILD_MAX_CELLS = 3e8;
var MAX_LANE_M = 8e4;
function laneSpread(path) {
  let data;
  try {
    data = readFileSync(path);
  } catch {
    return null;
  }
  if (data.length < 16) return null;
  const n = data.readInt32LE(4);
  if (n < 50 || data.length < 16 + n * 20) return null;
  const stride = Math.max(1, Math.floor(n / 4096));
  let [x0, x1, z0, z1, length] = [Infinity, -Infinity, Infinity, -Infinity, 0];
  let last = null;
  for (let i = 0; i < n; i += stride) {
    const x = data.readFloatLE(16 + i * 20);
    const z = data.readFloatLE(16 + i * 20 + 8);
    if (!Number.isFinite(x) || !Number.isFinite(z)) return null;
    [x0, x1, z0, z1] = [Math.min(x0, x), Math.max(x1, x), Math.min(z0, z), Math.max(z1, z)];
    if (last) length += Math.hypot(x - last[0], z - last[1]);
    last = [x, z];
  }
  return { w: x1 - x0, h: z1 - z0, lengthM: length };
}
function mapSpread(layoutPath) {
  const data = named(layoutPath, "data");
  const ini = data && named(join(layoutPath, data), "map.ini");
  if (!data || !ini) return null;
  const text = readFileSync(join(layoutPath, data, ini), "latin1");
  const num = (key) => Number(new RegExp(`^\\s*${key}\\s*=\\s*([-\\d.eE+]+)`, "mi").exec(text)?.[1]);
  const [w, h, scale] = [num("WIDTH"), num("HEIGHT"), num("SCALE_FACTOR")];
  if (![w, h, scale].every((v) => Number.isFinite(v) && v > 0) || w * scale < 100 || h * scale < 100) return null;
  return { w: w * scale, h: h * scale };
}
function courseTooLarge(layoutPath, lanes) {
  const cells = (w, h) => (w + 240) / 0.5 * ((h + 240) / 0.5);
  const km = (m) => (m / 1e3).toFixed(0);
  const own = lanes.filter((l) => /\.ai$/i.test(l)).map((l) => laneSpread(join(layoutPath, l))).find((s) => s && s.lengthM <= MAX_LANE_M);
  if (own) {
    if (cells(own.w, own.h) <= BUILD_MAX_CELLS) return {};
    return { refusal: `its course (its AI lane) spreads over ${km(own.w)} by ${km(own.h)} km, a whole region's map: too large to convert as one circuit (its build would need more than the 12 GB of memory or so the converter allows itself, which a 16 GB computer can spare)` };
  }
  const map = mapSpread(layoutPath);
  if (map && cells(map.w, map.h) > BUILD_MAX_CELLS) {
    return { warning: `its map (data/map.ini) spreads over ${km(map.w)} by ${km(map.h)} km, a whole region's: if the course its build finds runs that far, it is too large to convert as one circuit` };
  }
  return {};
}
function shown(v) {
  const s = Array.isArray(v) ? v.map(String).join("; ") : v === null || v === void 0 ? "" : String(v);
  return s.length > 60 ? `${s.slice(0, 57)}...` : s;
}
function printFacts(e) {
  for (const f of e._auto.facts ?? []) {
    if (f.key === "kn5_files") continue;
    const guessed = f.from.startsWith("guessed: ");
    const where = f.from.replace(/^guessed: /, "");
    if (f.key === "physicsNodeOverrides") {
      const notes = Array.isArray(f.value) ? f.value.map(String) : [];
      const shared = notes.length === 1 && /shared surface names/.test(notes[0]);
      say(`  ${"read".padEnd(8)} ${"surfaces".padEnd(16)} ${(shared ? "the shared surface names" : `${count(notes.length, "key")} of its own: ${shown(notes)}`).padEnd(60)} ${where}`);
      continue;
    }
    say(`  ${(guessed ? "GUESSED" : "read").padEnd(8)} ${f.key.padEnd(16)} ${shown(f.value).padEnd(60)} ${where}`);
  }
}
async function inspectTrack(folder) {
  const shortName = basename(folder);
  step("Reading the circuit's layouts (the circuit porter, a few seconds)");
  let read;
  try {
    read = readAutoEntries(folder, {});
  } catch (err) {
    const why = (err.message.split("\n").find((l) => l.trim()) ?? "the circuit porter stopped").trim();
    return wont(`${shortName} won't convert: ${why}`);
  }
  if (resolve(read.src) !== resolve(folder)) say(`the circuit is in ${read.src}`);
  const keyOf = (layout) => read.layouts.find((l) => l.layout === layout)?.key ?? layout;
  say(`${count(read.layouts.length, "layout")}: ${listed(read.layouts.map((l) => l.name ? `${l.key} (${l.name})` : l.key))}`);
  const ready = [];
  const refused = [];
  const twins = [];
  const n = read.entries.length;
  read.entries.forEach((row, k) => {
    const key = keyOf(row.layout);
    step(`Layout ${k + 1}/${n}: ${key}`);
    if (row.error) {
      warn(`The layout ${key} can't be converted: ${row.error}`);
      refused.push({ key, why: row.error });
      return;
    }
    if (row.sameAs !== void 0) {
      say(`the same circuit as ${keyOf(row.sameAs)} (the same road and models): converted once, as that one`);
      twins.push(key);
      return;
    }
    const e = row.entry;
    say(`${e.name} \u2014 ${e.layout}${e._auto.uiLengthM ? `, ${(e._auto.uiLengthM / 1e3).toFixed(3)} km by its ui_track.json` : ""}`);
    printFacts(e);
    const modelsFrom = e._auto.facts?.find((f) => f.key === "kn5_files")?.from;
    say(`models: ${count(e.kn5_files.length, "model")}${modelsFrom ? ` (${modelsFrom})` : ""}: ${listed(e.kn5_files)}`);
    for (const note of e._auto.models ?? []) {
      const m = /^(.*?): (.*)$/.exec(note);
      say(`  left out: ${m ? `${m[1]} \u2014 ${m[2].replace(/, left out$/, "")}` : note}`);
    }
    for (const note of e._auto.placed ?? []) {
      const m = /^(.*?): placed by (.*)$/.exec(note);
      say(`  placed: ${m ? `${m[1]} \u2014 by ${m[2]}` : note}`);
    }
    const lanes = e._auto.lanes ?? [];
    const others = e._auto.otherLanes ?? [];
    if (lanes.length) say(`AI lane: has its own lane file, ${lanes[0]}${lanes.length > 1 ? ` (and ${count(lanes.length - 1, "more candidate")})` : ""}`);
    else if (others.length) say(`AI lane: no lane file of its own: it may borrow another layout's (${listed(others)}) if one runs on its road, else its course is traced along its road`);
    else warn(`The layout ${key} has no AI lane: its build traces a course along its road, and fails if the road doesn't close into a loop or run from one end to another`);
    const layoutPath = e.layout_dir ? join(read.src, e.layout_dir) : read.src;
    const size = courseTooLarge(layoutPath, lanes);
    if (size.warning) warn(`The layout ${key}: ${size.warning}`);
    if (size.refusal) {
      warn(`The layout ${key} can't be converted: ${size.refusal}`);
      refused.push({ key, why: size.refusal });
      return;
    }
    ready.push(e);
  });
  step("The licence");
  const first = ready[0] ?? read.entries.find((r) => r.entry)?.entry;
  if (first) {
    const kunos = ready.map((e) => e._auto.kunos).find(Boolean);
    const lic = kunosLicence(trackLicence(read.src, (ready.length ? ready : [first]).map((e) => e.layout_dir), void 0), kunos);
    const games = ready.flatMap((e) => e._auto.gameCircuit ? [e._auto.gameCircuit] : []);
    for (const l of licenceNotice(first, lic, games)) say(l);
  } else say("none read: no layout's settings could be read");
  const found = read.layouts.length;
  const same = twins.length ? ` (and ${twins.length} the same circuit as one of them)` : "";
  if (!ready.length) {
    if (refused.length === 1) return wont(`${shortName} won't convert: ${refused[0].why}`);
    return wont(`${shortName} won't convert: none of its ${found} layouts can be converted (above)`);
  }
  const names = ready.map((e) => e.layout && e.layout !== e.name ? e.layout : e.name);
  const left = refused.length ? `; ${count(refused.length, "layout")} won't (${listed(refused.map((r) => r.key))})` : "";
  return converts(
    `${shortName} will convert: ${ready.length} of ${count(found, "layout")}${same} (${ready[0].name}: ${listed(names)})${left}. Its road and AI lane are checked as it is built, a few minutes a layout`
  );
}
async function inspect(argv) {
  const { values, positionals } = parseArgs({ args: argv, allowPositionals: true, strict: true, options: { lap: { type: "boolean" } } });
  const target = positionals[0];
  if (!target) return wont("name the folder to inspect: an Assetto Corsa car (content/cars/<car>) or circuit (content/tracks/<circuit>)");
  const dir = resolve(target);
  if (!isDir(dir)) return wont(existsSync(dir) ? `${dir} is a file: inspect reads a car's or circuit's folder` : `${dir}: no such folder`);
  const opts = { lap: !!values.lap };
  const t0 = performance.now();
  warnings = 0;
  const timed = (r) => {
    console.log(`      read in ${((performance.now() - t0) / 1e3).toFixed(1)} s, nothing written`);
    return r.ok && warnings ? { ...r, summary: `${r.summary} (${count(warnings, "warning")} above)` } : r;
  };
  if (looksLikeCar(dir)) {
    console.log(`${basename(dir)}: an Assetto Corsa car`);
    return timed(await inspectCar(dir, opts));
  }
  if (looksLikeTrack(dir)) {
    console.log(`${basename(dir)}: an Assetto Corsa circuit`);
    return timed(await inspectTrack(dir));
  }
  const inside = modsInside(dir);
  const all = [...inside.cars, ...inside.tracks];
  if (all.length === 1) {
    const one = all[0];
    const car = inside.cars.length === 1;
    console.log(`${basename(dir)}: a folder holding one Assetto Corsa ${car ? "car" : "circuit"}, ${one}`);
    return timed(car ? await inspectCar(one, opts) : await inspectTrack(one));
  }
  if (all.length > 1) {
    const what = [inside.cars.length ? count(inside.cars.length, "car") : "", inside.tracks.length ? count(inside.tracks.length, "circuit") : ""].filter(Boolean).join(" and ");
    console.log(`${basename(dir)}: a folder of ${what}`);
    return timed(wont(`${basename(dir)} is a folder of ${what} (${listed(all.map((d) => basename(d)))}): inspect each one's own folder`));
  }
  console.log(`${basename(dir)}: not a car or a circuit`);
  return timed(wont(`${basename(dir)} won't convert: ${whatItIs(dir)}`));
}
export {
  courseTooLarge,
  inspect,
  laneSpread,
  looksLikeCar,
  looksLikeTrack,
  mapSpread
};
