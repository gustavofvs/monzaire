import { createRequire as __lcCreateRequire } from "node:module";
import { existsSync as __lcExists } from "node:fs";
import { fileURLToPath as __lcFileURLToPath, pathToFileURL as __lcPathToFileURL } from "node:url";
import { dirname as __lcDirname, join as __lcJoin } from "node:path";
const require = __lcCreateRequire(import.meta.url);
const __lcRoot = (() => { let d = __lcDirname(__lcFileURLToPath(import.meta.url)); while (!__lcExists(__lcJoin(d, "converter.json")) && __lcDirname(d) !== d) d = __lcDirname(d); return d; })();
const __lcUrlOf = (rel) => __lcPathToFileURL(__lcJoin(__lcRoot, rel)).href;
import {
  BASE_MODELS,
  acCarFacts,
  carModelPath,
  chooseBaseModel,
  chooseCarClass,
  drivablePhysics,
  findKn5,
  kn5IsPlain,
  kunosContent,
  kunosSound,
  notCarriedLines,
  readLicence,
  readUiCar,
  uiCarFacts
} from "./chunk-IXKHOHOM.mjs";
import {
  ModData
} from "./chunk-ZH5DIOW6.mjs";
import {
  ffbWords,
  fitFfbReference,
  withFfbReference
} from "./chunk-2ITQ4H4Z.mjs";
import {
  classBase,
  classLabel,
  classOption
} from "./chunk-BZBSHHEN.mjs";
import {
  packageCar
} from "./chunk-Y7WLNMHC.mjs";
import {
  PERSONAL_USE_NOTE,
  carriedName,
  creditLicence,
  licenceTextFiles,
  mergeReadings,
  statementFiles
} from "./chunk-NBUOI2H2.mjs";
import {
  PACKAGE_USAGE,
  importTarget,
  localIdFrom,
  packageCredit,
  parseImportArgs
} from "./chunk-DKAFSABB.mjs";
import {
  BUILT_IN_CAR_IDS,
  MAX_CAR_LIVERIES,
  MOD_CAR_CLASSES,
  anyCarById,
  report,
  runPython
} from "./chunk-MLVZYGDU.mjs";
import {
  VEHICLE_MODELS
} from "./chunk-OA57P4JC.mjs";
import {
  VEHICLE_CLASS_OF
} from "./chunk-KHJ6GSIE.mjs";

// scripts/mods/importers/ac-car.ts
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, realpathSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join, relative, resolve, sep } from "node:path";
var MAX_LIVERIES = MAX_CAR_LIVERIES;
var DRIVE = { RWD: "rear-wheel drive", FWD: "front-wheel drive", AWD: "four-wheel drive", AWD2: "four-wheel drive" };
var BASE_SOUND = {
  lc26: "lc26",
  lc25: "lc25",
  "f12026-car": "lc26",
  "f1-2007": "f1-2007",
  "amg-gt3": "amg-gt3",
  "lc-gt3": "lc-gt3",
  "bmw-m6-gt3": "bmw-m6-gt3",
  "mx5-gt4": "mx5-gt4",
  "aston-vantage-gte": "aston-vantage-gte",
  "porsche-911-rsr": "porsche-911-rsr",
  "ferrari-488-gte": "ferrari-488-gte",
  "nissan-gtr-gt1": "nissan-gtr-gt1",
  liana: "liana",
  "mtr-496r": "mtr-496r",
  "zonda-c12r": "zonda-c12r",
  "ligier-jsp4": "ligier-jsp4",
  "audi-r8-hit": "audi-r8-hit",
  "oreca-07": "oreca-07",
  "vanwall-680": "vanwall-680",
  "lc-lmdh": "lc-lmdh",
  "nissan-r33-jgtc": "nissan-r33-jgtc",
  "nissan-r32-jtcc": "nissan-r32-jtcc",
  "bmw-m1-procar": "bmw-m1-procar",
  "vw-scirocco-gtx": "vw-scirocco-gtx",
  "chaparral-2d": "chaparral-2d",
  "chaparral-2d-67": "chaparral-2d-67",
  "porsche-934-rsr": "porsche-934-rsr",
  "copa-montana": "copa-montana",
  // The bank the kart itself plays until it has its own
  ka100: "liana",
  cat04: "cat04"
};
function soundCarFor(base, limiterRpm, turbo) {
  let id = BASE_SOUND[base] ?? "lc26";
  if (VEHICLE_MODELS[base]?.classId === "f1" && base !== "f1-2007" && limiterRpm > 0 && !turbo) id = limiterRpm >= 12e3 ? "f1-2007" : "bmw-m1-procar";
  else if (base === "amg-gt3" && turbo) id = "bmw-m4-gt3";
  return BUILT_IN_CAR_IDS.has(id) ? id : "lc26";
}
var carTitle = (id) => anyCarById(id)?.title ?? id;
function soundBanks(carDir, folder) {
  const sfx = join(carDir, "sfx");
  if (!existsSync(sfx) || !statSync(sfx).isDirectory()) return [];
  const names = readdirSync(sfx);
  const banks = names.filter((f) => /\.bank$/i.test(f) && !/\.strings\.bank$/i.test(f) && !/^(guids|common|showroom)\b/i.test(f) && statSync(join(sfx, f)).isFile());
  const guids = names.find((f) => /^guids\.txt$/i.test(f));
  const evented = new Set(guids ? [...readFileSync(join(sfx, guids), "latin1").matchAll(/event:\/cars\/([^/\s]+)\//gi)].map((m) => m[1].toLowerCase()) : []);
  const stem = (f) => f.replace(/\.bank$/i, "").toLowerCase();
  const rank = (f) => stem(f) === folder.toLowerCase() ? 0 : evented.has(stem(f)) ? 1 : /backup|copy|копия|^_|\bold\b/i.test(f) ? 3 : 2;
  const size = (f) => statSync(join(sfx, f)).size;
  return banks.sort((a, b) => rank(a) - rank(b) || size(b) - size(a)).map((f) => join(sfx, f));
}
function runStep(script, args, packages, work) {
  const failure = join(work, `${basename(script)}.failure.txt`);
  rmSync(failure, { force: true });
  try {
    runPython(script, [...args, "--failure", failure], { withPackages: packages, requirements: null });
  } catch (err) {
    console.log(`      ${err.message.slice(0, 400)}`);
    const why = existsSync(failure) ? readFileSync(failure, "utf8").trim() : "";
    throw new Error(why || err.message.split(":")[0]);
  }
}
var step = (what) => console.log(`==> ${what}`);
var progress = (pct, what) => console.log(`progress: ${pct}% ${what}`);
var warn = (what) => console.log(`warning: ${what}`);
var listed = (items) => items.length > 1 ? `${items.slice(0, -1).join(", ")} and ${items.at(-1)}` : items[0] ?? "";
function lod0Elsewhere(carDir, name) {
  const raw = name.trim();
  const parts = raw.replace(/\\/g, "/").split("/");
  const outside = { why: `lods.ini names ${raw} for its model, outside the folder that holds the cars, where nothing is read` };
  if (!/\.kn5$/i.test(raw)) return { why: `lods.ini names ${raw} for its model, which isn't a model (.kn5)` };
  if (parts[0] === "" || /^[A-Za-z]:/.test(parts[0])) return outside;
  const rel = parts.filter((p) => p && p !== ".");
  const root = realpathSync(carDir);
  const cars = dirname(root);
  const full = resolve(root, ...rel);
  const into = relative(cars, full).split(sep);
  if (into[0] === ".." || into.length < 2 || !into[0] || /^[A-Za-z]:/.test(into[0])) return outside;
  if (into[0] === basename(root)) {
    return existsSync(full) ? outside : { why: `lods.ini names ${raw} for its model, and the folder doesn't have it` };
  }
  if (!existsSync(full) || !statSync(full).isFile()) return { neighbour: into[0], path: rel.join("/"), found: false };
  if (!realpathSync(full).startsWith(cars + sep)) return outside;
  return { neighbour: into[0], path: rel.join("/"), found: true };
}
function carModel(carDir, lod0, parent) {
  const named = lod0?.trim();
  const found = findKn5(carDir, named);
  if (!named || found && (found === `${basename(carDir)}.kn5` || found === carModelPath(carDir, named))) {
    if (!found) throw new Error(`${carDir}: no model (.kn5) in the folder, so the car's body can't be made`);
    return { kn5: found };
  }
  const there = lod0Elsewhere(carDir, named);
  if ("found" in there && there.found) {
    return { kn5: there.path, note: `its model is in the neighbouring car ${there.neighbour}'s folder, as lods.ini names it (${there.path})` };
  }
  if ("why" in there && parent && parent !== basename(carDir).toLowerCase() && !/[\\/]/.test(named)) {
    const theirs = lod0Elsewhere(carDir, `../${parent}/${named}`);
    if ("found" in theirs && theirs.found) {
      return { kn5: theirs.path, note: `its model is its parent car ${theirs.neighbour}'s (${named}): ui_car.json makes it a version of that car` };
    }
  }
  const why = "why" in there ? there.why : `its model is kept in the neighbouring car ${there.neighbour}'s folder (lods.ini names ${named}), and that isn't installed`;
  if (!found) {
    throw new Error(
      "why" in there ? `${why}, nor any other model: the mod looks incomplete, so install it again with its .kn5 files` : `${why}: install ${there.neighbour} beside it, then import this car again`
    );
  }
  return { kn5: found, warning: `${why}, so the body is made from ${found}, the largest model in the folder` };
}
function makeThumbs(jobs, work) {
  if (!jobs.length) return;
  const list = join(work, "thumbs.json");
  writeFileSync(list, JSON.stringify(jobs));
  runPython("scripts/cars/ac_car_thumbs.py", [list], { withPackages: ["pillow==13.0.0"], requirements: null });
}
function previewOf(carDir, folder, name = /^preview\.(jpe?g|png)$/i) {
  if (!folder) return null;
  const dir = join(carDir, "skins", folder);
  if (!existsSync(dir) || !statSync(dir).isDirectory()) return null;
  const f = readdirSync(dir).find((n) => name.test(n));
  return f ? join(dir, f) : null;
}
function uiFile(carDir, name) {
  const dir = join(carDir, "ui");
  if (!existsSync(dir) || !statSync(dir).isDirectory()) return null;
  const f = readdirSync(dir).find((n) => name.test(n));
  return f ? join(dir, f) : null;
}
function skinIds(ids) {
  const seen = /* @__PURE__ */ new Set();
  return ids.map((id) => {
    const base = localIdFrom(id);
    let out = base;
    for (let n = 2; seen.has(out); n++) out = `${base.slice(0, 16 - String(n).length - 1)}-${n}`;
    seen.add(out);
    return out;
  });
}
function liveryName(s) {
  const full = (s.number ? `#${s.number} ` : "") + (s.name || s.folder || s.id);
  if (full.length <= 80) return full;
  let cut = "";
  for (const c of full) {
    if (cut.length + c.length > 79) break;
    cut += c;
  }
  return `${cut.trimEnd()}\u2026`;
}
var swatchOf = (s) => s.length >= 2 ? [s[0], s[1]] : [s[0] ?? "#808080", s[0] ?? "#808080"];
var importer = {
  summary: "an Assetto Corsa car mod (its content/cars/<car> folder): body, liveries, sound and physics",
  usage: `<car folder> [--class <class>] [--base <model>] [--no-physics] [--skins all|<skin,skin,\u2026>] [--id <car id>]
  --class <class>          the game's class it joins in the menus: ${MOD_CAR_CLASSES.join(", ")} (default: its kind,
                           from its class, tags and name); without --base its physics start on that class's base
  --base <model>           the vehicle model it drives on (default: chosen by its class, drivetrain, mass and power):
                           ${BASE_MODELS.join(", ")}
  --no-physics             drive exactly as the base model, with none of the car's own physics
  --skins all|<list>       the liveries to package: all (the default) or skin folders, comma-separated, the first the
                           paint the model is made in
  --id <id>                the car's id in the package (default: made from its name)
${PACKAGE_USAGE}`,
  async run(argv) {
    const { values, positionals } = parseImportArgs(argv, {
      class: { type: "string" },
      base: { type: "string" },
      "no-physics": { type: "boolean" },
      skins: { type: "string" },
      id: { type: "string" }
    });
    const carDir = positionals[0] && resolve(positionals[0]);
    if (!carDir || !existsSync(carDir) || !statSync(carDir).isDirectory()) throw new Error("name the car's folder (content/cars/<car> in Assetto Corsa)");
    step("Reading the car");
    const ui = readUiCar(carDir);
    const mod = new ModData(carDir);
    const lodFiles = mod.sections("lods.ini").map((s) => mod.text("lods.ini", s, "FILE") ?? "").filter(Boolean);
    const kunos = kunosContent(carDir, ui, lodFiles);
    if (kunos) console.log(`  Kunos Simulazioni's own car (${kunos}): converted from your copy of Assetto Corsa, for your own use only`);
    if (!mod.present && !mod.locked) throw new Error(`${carDir}: ${mod.missing ?? "no car data (data/ or data.acd with car.ini)"}`);
    const locked = !mod.present;
    if (locked) warn(`${mod.missing}. It drives as the base model it is matched to, with none of its own physics`);
    const model = carModel(carDir, mod.text("lods.ini", "LOD_0", "FILE"), ui.parent);
    const kn5 = model.kn5;
    if (!kn5IsPlain(join(carDir, kn5))) throw new Error(`refused: ${kn5} is encrypted, as some paid mods are (by the game's format or by an extension): it can't be read. An unencrypted copy from the mod's author would convert`);
    if (model.note) console.log(`  ${model.note}`);
    if (model.warning) warn(model.warning);
    if (values.base && !BASE_MODELS.includes(values.base)) throw new Error(`--base ${values.base}: the bases are ${BASE_MODELS.join(", ")}`);
    const askedClass = classOption(values.class);
    const folder = basename(carDir);
    const name = ui.name ?? folder;
    const licence = readLicence(carDir, ui);
    const creditFor = (r) => {
      const terms = kunos ? { license: "unknown", licenseUrl: void 0, note: PERSONAL_USE_NOTE } : creditLicence(r);
      return packageCredit({ author: ui.author ?? (kunos ? "Kunos Simulazioni" : void 0), url: ui.url, license: terms.license, licenseUrl: terms.licenseUrl, note: terms.note });
    };
    const credit = creditFor(licence.reading);
    const localId = localIdFrom(values.id ?? name);
    const { info, packageDir } = importTarget(values, { author: credit.author, name, credit, description: ui.description?.slice(0, 1e3), folder: carDir });
    const facts = locked ? uiCarFacts(ui) : acCarFacts(mod, ui);
    let physics = null;
    let ownPhysicsFailed = false;
    const chosen = chooseBaseModel(facts).base;
    const classStart = askedClass && !values.base && facts.traction === "RWD" && VEHICLE_CLASS_OF[chosen] !== askedClass ? classBase(askedClass) ?? void 0 : void 0;
    let base = values.base ?? classStart ?? chosen;
    if (!values["no-physics"] && !locked) {
      step("Testing the physics");
      const fitted = await drivablePhysics(carDir, { base: values.base, prefer: classStart, ui, lap: true });
      physics = fitted.patch;
      const drive = fitted.drive;
      base = physics.base;
      console.log(`physics: on ${physics.base} (${physics.why}): ${physics.mapped.length} values from the car's data, ${physics.unmapped.length} not carried`);
      if (physics.unmapped.length) {
        console.log(`  not carried: ${physics.unmapped.length} of the car's values`);
        for (const line of new Set(notCarriedLines(physics))) console.log(`    ${line}`);
      }
      console.log(
        `  driven: 0\u2013100 km/h ${drive.t100.toFixed(2)} s, ${drive.topKmh.toFixed(0)} km/h flat out (${drive.straightSlipDeg.toFixed(1)}\xB0 of slip), ` + (drive.brakeStopped ? `${drive.brakeFromKmh}\u21920 km/h in ${drive.brakeM.toFixed(0)} m (${drive.brakeG.toFixed(2)} g)` : `no stop from ${drive.brakeFromKmh} km/h`) + (drive.lap ? `; a RISE lap on the autopilot ${drive.lap.done ? `${drive.lap.lapS.toFixed(2)} s` : "not finished"}` : "")
      );
      if (drive.ok) for (const w of new Set(physics.warnings)) warn(w);
      else {
        const also = fitted.tried.map((t) => t.base).filter((b) => b !== physics?.base);
        if (values.base)
          throw new Error(
            `its physics don't drive sanely on ${physics.base}: ${drive.problems.join("; ")}` + (also.length ? `. It was tried on ${listed(also)} as well, and drove on none of them` : "") + ". Try another --base, or --no-physics to drive as the base does"
          );
        warn(
          `its own physics didn't drive sanely on any base tried (on ${physics.base} ${drive.problems.join("; ")}${also.length ? `; on ${listed(also)} as well` : ""}), so it drives as ${physics.base} with none of its own physics`
        );
        ownPhysicsFailed = true;
        physics = null;
      }
      if (physics) {
        const ffb = await fitFfbReference(physics.profile);
        if (!("why" in ffb)) physics = { ...physics, file: { ...physics.file, profile: withFfbReference(physics.file.profile, ffb.referenceNm) } };
        console.log(ffbWords(ffb));
      }
      progress(15, "physics tested");
    } else console.log(`physics: none of its own${locked ? " (locked by its author)" : ""}: it drives as ${base}${values.base ? "" : ` (${chooseBaseModel(facts).why})`}`);
    const work = mkdtempSync(join(tmpdir(), `ac-car-${localId}-`));
    process.env.PYTHONUNBUFFERED = "1";
    process.env.PYTHONUTF8 = "1";
    try {
      step("Converting the body and liveries");
      const glb = join(work, `${localId}.glb`);
      const skinsOut = join(work, "skins");
      const reportPath = join(work, "report.json");
      const only = values.skins && values.skins !== "all" ? values.skins.split(",").map((s) => s.trim()).filter(Boolean) : null;
      try {
        runStep(
          "scripts/cars/port_ac_car.py",
          // The model checked above, named: the porter reads that one and no other
          [carDir, glb, "--kn5", kn5, "--skins-out", skinsOut, "--report", reportPath, "--max-skins", String(MAX_LIVERIES), ...only ? ["--skin", only[0], "--skins-only", only.join(",")] : []],
          ["numpy==2.4.3", "pillow==13.0.0"],
          work
        );
      } catch (err) {
        throw new Error(`the car's body couldn't be converted: ${err.message}`);
      }
      const port = JSON.parse(readFileSync(reportPath, "utf8"));
      if (port.detected) console.log(`body: an automatic preset: ${JSON.stringify(port.detected)}`);
      else console.log(`body: the repository's preset "${port.car}"`);
      if (port.unreadableTextures?.length) warn(`${port.unreadableTextures.length} of the model's textures couldn't be read, so those parts are plain grey (${[...new Set(port.unreadableTextures)].slice(0, 2).join("; ")})`);
      if (port.reducedTextures) warn("the computer ran short of memory at the textures' full size, so they were made at half size: import the car again with less running beside it for the full size");
      progress(65, "body and liveries converted");
      step("Converting the engine sound");
      const limiter = mod.num("engine.ini", "ENGINE_DATA", "LIMITER");
      const idle = mod.num("engine.ini", "ENGINE_DATA", "MINIMUM");
      const topRpm = limiter > 0 ? limiter : VEHICLE_MODELS[base].limiterRpm;
      const borrowed = soundCarFor(base, limiter, facts.turbo);
      const parentDir = ui.parent && /^[\w.-]+$/.test(ui.parent) && ui.parent.toLowerCase() !== folder.toLowerCase() ? join(dirname(carDir), ui.parent) : null;
      let soundFolder = folder;
      let banks = soundBanks(carDir, folder);
      if (!banks.length && parentDir && existsSync(parentDir) && statSync(parentDir).isDirectory()) {
        banks = soundBanks(parentDir, basename(parentDir));
        if (banks.length) {
          soundFolder = basename(parentDir);
          console.log(`  no sound bank in sfx/: its parent car ${soundFolder}'s, as ui_car.json makes it a version of that car`);
        }
      }
      const audio = join(work, "audio");
      let sound = { car: borrowed };
      const kunosBank = kunosSound(soundFolder === folder ? carDir : join(dirname(carDir), soundFolder));
      if (kunosBank) console.log(`  ${kunosBank}: its own bank is converted all the same`);
      if (banks.length) {
        mkdirSync(audio, { recursive: true });
        try {
          runStep(
            "scripts/audio/port_ac_bank.py",
            ["--auto", ...banks, "--out", audio, "--limiter", String(topRpm), "--idle", String(idle > 0 ? idle : 1e3), "--boost", String(facts.turbo ? 1 : 0), "--source", `${name} (${soundFolder}/sfx)`, "--ffmpeg", "none"],
            ["numpy==2.4.3", "scipy==1.18.1", "fsb5==1.0", "soundfile==0.14.0"],
            work
          );
          sound = { dir: audio, limiterRpm: topRpm };
          console.log(`sound: its own, from ${soundFolder}/sfx`);
        } catch (err) {
          warn(`its own engine sound couldn't be converted (${err.message}), so it uses the ${carTitle(borrowed)}'s sound from the game`);
        }
      } else warn(`it brings no sound bank of its own (sfx/ has none), so it uses the ${carTitle(borrowed)}'s sound from the game`);
      progress(85, "engine sound converted");
      step("Making the pictures");
      const listing = [...port.skins ?? []].sort((a, b) => Number((b.folder ?? b.id) === port.skin) - Number((a.folder ?? a.id) === port.skin));
      if (port.skinsLeftOut?.length) warn(`it has ${listing.length + port.skinsLeftOut.length} liveries and the game takes ${MAX_LIVERIES} a car: ${port.skinsLeftOut.length} are left out`);
      const paintEntry = listing[0];
      const thumbs = [];
      const preview = previewOf(carDir, paintEntry ? paintEntry.folder ?? paintEntry.id : port.skin ?? void 0) ?? listing.map((s) => previewOf(carDir, s.folder ?? s.id)).find(Boolean) ?? null;
      const previewThumb = join(work, "thumb.webp");
      const badgeThumb = join(work, "thumb-badge.webp");
      if (preview) thumbs.push({ src: preview, out: previewThumb, fit: "cover" });
      const badgeIn = (dir) => uiFile(dir, /^badge\.png$/i) ?? uiFile(dir, /^logo\.png$/i) ?? (existsSync(join(dir, "logo.png")) ? join(dir, "logo.png") : null);
      const parentBadge = !preview && parentDir && existsSync(parentDir) && statSync(parentDir).isDirectory() ? badgeIn(parentDir) : null;
      const badge = badgeIn(carDir) ?? parentBadge;
      if (badge && badge === parentBadge) console.log(`  no picture or badge of its own: its parent car ${basename(parentDir)}'s badge`);
      if (badge) thumbs.push({ src: badge, out: badgeThumb, fit: "contain" });
      const ids = skinIds(listing.map((s) => s.id));
      const skins = [];
      for (let i = 1; i < listing.length && skins.length < MAX_LIVERIES - 1; i++) {
        const s = listing[i];
        if (s.files && !s.files.length) continue;
        const dir = join(skinsOut, s.id);
        mkdirSync(dir, { recursive: true });
        const own = previewOf(carDir, s.folder ?? s.id) ?? previewOf(carDir, s.folder ?? s.id, /^livery\.png$/i);
        if (own) thumbs.push({ src: own, out: join(dir, "thumb.webp"), fit: own.toLowerCase().endsWith("livery.png") ? "contain" : "cover" });
        skins.push({ id: ids[i], name: liveryName(s), swatch: swatchOf(s.swatch), dir, ...s.files ? { files: s.files } : {}, ...s.variant ? { variant: s.variant } : {} });
      }
      try {
        makeThumbs(thumbs, work);
      } catch (err) {
        warn(`its pictures couldn't be made (${err.message.split(":")[0]}), so the car browser shows it without them`);
      }
      const thumb = [previewThumb, badgeThumb].find((f) => existsSync(f));
      if (!thumb) warn("it has no preview picture or badge, so the car browser shows it without a picture");
      progress(92, "pictures made");
      const paint = paintEntry ? { id: ids[0], name: liveryName(paintEntry), swatch: swatchOf(paintEntry.swatch) } : { id: "factory", name: "Factory", swatch: ["#808080", "#202020"] };
      const skinStatements = listing.flatMap((s) => statementFiles(join(carDir, "skins", s.folder ?? s.id), { anyText: true }).map((st) => ({ skin: s.folder ?? s.id, st })));
      const held = mergeReadings([licence.reading, ...skinStatements.map((x) => x.st.reading)]);
      info.credit = creditFor(held);
      const extraFiles = [
        ...(kunos ? [] : licenceTextFiles(held)).map((f) => ({ from: f.from, to: `cars/${localId}/${f.name}` })),
        ...licence.statements.filter((s) => s.readable).map((s) => ({ from: s.path, to: `cars/${localId}/${carriedName("assetto-corsa", s.file)}` })),
        ...skinStatements.filter((x) => x.st.readable).map((x) => ({ from: x.st.path, to: `cars/${localId}/${carriedName(`assetto-corsa-skin-${x.skin}`, x.st.file)}` }))
      ];
      step("Packaging");
      const traction = physics?.profile.config.eAxle && facts.traction === "RWD" ? "hybrid all-wheel drive" : DRIVE[facts.traction] ?? "rear-wheel drive";
      const bhp = ui.specs.bhp ?? `${Math.round(facts.peakKw * 1.341)} bhp`;
      const kind = chooseCarClass(facts, base);
      const classId = askedClass ?? kind.classId;
      console.log(`class: ${classLabel(classId)} (${askedClass ? "asked for" : kind.why})`);
      if (VEHICLE_CLASS_OF[base] !== classId) console.log(`  its base, ${base}, is a ${classLabel(VEHICLE_CLASS_OF[base])} car: in an online room it races as that car`);
      const out = packageCar({
        packageDir,
        info,
        car: {
          localId,
          title: name.slice(0, 80),
          sub: [ui.year, bhp, traction].filter(Boolean).join(" \xB7 ").slice(0, 120),
          badge: (ui.brand ?? name).slice(0, 16),
          classId,
          year: ui.year && ui.year >= 1890 && ui.year <= 2100 ? ui.year : (/* @__PURE__ */ new Date()).getFullYear(),
          base,
          ...physics ? { physicsPatch: physics.file.profile } : {}
        },
        model: glb,
        thumb,
        paint,
        skins,
        sound,
        extraFiles
      });
      report(packageDir, out.checked);
      if (out.skipped.length) console.log(`      left out: ${out.skipped.join(", ")}`);
      console.log(`      ${out.contentId} in ${packageDir}: ${skins.length + 1} liveries, ${"dir" in sound ? "its own sound" : `the ${carTitle(sound.car)}'s sound (${sound.car})`}, ${physics ? `its physics on ${base}` : `${base}'s physics${ownPhysicsFailed ? " (its own didn't drive)" : ""}`}`);
      console.log(`      licence: ${info.credit.license}${held.problems.length ? ` (${held.problems.join("; ")})` : ""}`);
      if (info.credit.note) console.log(`      ${info.credit.note}. Keep the package to yourself unless ${info.credit.author} says otherwise.`);
      if (!out.checked.ok) throw new Error("the package fails the game's checks (above)");
      progress(100, "packaged");
      return packageDir;
    } finally {
      if (values["keep-build"]) console.log(`      kept the working copy in ${work}`);
      else rmSync(work, { recursive: true, force: true });
    }
  }
};
var ac_car_default = importer;

export {
  MAX_LIVERIES,
  soundCarFor,
  carTitle,
  soundBanks,
  carModel,
  previewOf,
  uiFile,
  ac_car_default
};
