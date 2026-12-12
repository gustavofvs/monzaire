import { createRequire as __lcCreateRequire } from "node:module";
import { existsSync as __lcExists } from "node:fs";
import { fileURLToPath as __lcFileURLToPath, pathToFileURL as __lcPathToFileURL } from "node:url";
import { dirname as __lcDirname, join as __lcJoin } from "node:path";
const require = __lcCreateRequire(import.meta.url);
const __lcRoot = (() => { let d = __lcDirname(__lcFileURLToPath(import.meta.url)); while (!__lcExists(__lcJoin(d, "converter.json")) && __lcDirname(d) !== d) d = __lcDirname(d); return d; })();
const __lcUrlOf = (rel) => __lcPathToFileURL(__lcJoin(__lcRoot, rel)).href;
import {
  AMG_GT3_CONFIG,
  AMG_GT3_SOUND,
  ASTON_VANTAGE_GTE_SOUND,
  AUDI_R8_HIT_SOUND,
  BMW_M1_PROCAR_SOUND,
  BMW_M6_GT3_SOUND,
  CAT04_SOUND,
  CHAPARRAL_2D_67_SOUND,
  CHAPARRAL_2D_SOUND,
  COPA_MONTANA_SOUND,
  F12007_SOUND,
  FERRARI_488_GTE_SOUND,
  HOSTED_CONTENT,
  KA100_KART_SOUND,
  LC25_SOUND,
  LC_GT3_SOUND,
  LC_LMDH_SOUND,
  LIGIER_JSP4_SOUND,
  MTR_496R_SOUND,
  MX5_GT4_SOUND,
  NISSAN_GTR_GT1_SOUND,
  NISSAN_R32_SOUND,
  NISSAN_R33_SOUND,
  ORECA_07_SOUND,
  PORSCHE_911_RSR_SOUND,
  PORSCHE_934_RSR_SOUND,
  SUZUKI_LIANA_SOUND,
  VANWALL_680_SOUND,
  VEHICLE_MODELS,
  VW_SCIROCCO_SOUND,
  ZONDA_C12R_SOUND,
  carListed,
  f12007Sound
} from "./chunk-OA57P4JC.mjs";
import {
  VEHICLE_CLASS_IDS,
  VEHICLE_MODEL_IDS
} from "./chunk-KHJ6GSIE.mjs";
import {
  LC26_ENGINE
} from "./chunk-GYIERVA6.mjs";
import {
  text
} from "./chunk-64VMYLPK.mjs";

// src/lib/mods/mod-manifest.ts
var MOD_FORMAT_VERSION = 1;
var MOD_ID_PREFIX = "mod:";
var MODS_PATH = "/mods";
var PACKAGE_ID = /^[a-z0-9][a-z0-9_-]{0,15}\.[a-z0-9][a-z0-9_-]{0,23}$/;
var LOCAL_ID = /^[a-z0-9][a-z0-9_-]{0,15}$/;
var HEX_COLOUR = /^#[0-9a-fA-F]{6}$/;
var SHA256_HEX = /^[0-9a-f]{64}$/;
var DIRECTIONS = ["clockwise", "anticlockwise"];
var CIRCUIT_TYPES = ["permanent", "street", "oval", "hillclimb"];
var MAX_CAR_LIVERIES = 128;
var MOD_CAR_CLASSES = VEHICLE_CLASS_IDS;
var LIVERY_FINISHES = ["gloss", "satin", "matte", "metallic", "chrome"];
var ATLAS_LAYOUTS = ["views", "unfolded"];
var TIMES_OF_DAY = ["dawn", "morning", "noon", "midday", "afternoon", "golden_hour", "dusk", "night"];
var isModPackageId = (value) => typeof value === "string" && PACKAGE_ID.test(value);
var isModContentId = (id) => typeof id === "string" && id.startsWith(MOD_ID_PREFIX);
var modContentId = (packageId, localId2) => `${MOD_ID_PREFIX}${packageId}/${localId2}`;
function parseModContentId(id) {
  if (!isModContentId(id)) return null;
  const rest = id.slice(MOD_ID_PREFIX.length);
  const slash = rest.indexOf("/");
  if (slash < 0) return null;
  const packageId = rest.slice(0, slash);
  const localId2 = rest.slice(slash + 1);
  return PACKAGE_ID.test(packageId) && LOCAL_ID.test(localId2) ? { packageId, localId: localId2 } : null;
}
function isSafeModPath(path2) {
  if (typeof path2 !== "string" || path2.length === 0 || path2.length > 240) return false;
  if (path2.startsWith("/") || path2.includes("\\") || path2.includes(":") || path2.includes("?") || path2.includes("#")) return false;
  if (/[\u0000-\u001f\u007f]/.test(path2)) return false;
  return path2.split("/").every((seg) => seg.length > 0 && seg !== "." && seg !== "..");
}
var modFileUrl = (packageId, path2) => `${MODS_PATH}/${packageId}/${path2.split("/").map(encodeURIComponent).join("/")}`;
var Problems = class {
  list = [];
  add(where, what) {
    if (this.list.length < 50) this.list.push(`${where}: ${what}`);
  }
};
var isRecord = (v) => typeof v === "object" && v !== null && !Array.isArray(v);
function str(p, where, v, opts = {}) {
  if (v === void 0 && opts.optional) return void 0;
  if (typeof v !== "string" || v.trim().length === 0) {
    p.add(where, "must be a non-empty string");
    return void 0;
  }
  if (v.length > (opts.max ?? 200)) p.add(where, `must be at most ${opts.max ?? 200} characters`);
  return v;
}
function num(p, where, v, min, max, opts = {}) {
  if (v === void 0 && opts.optional) return void 0;
  if (typeof v !== "number" || !Number.isFinite(v) || v < min || v > max || opts.integer && !Number.isInteger(v)) {
    p.add(where, `must be ${opts.integer ? "an integer" : "a number"} from ${min} to ${max}`);
    return void 0;
  }
  return v;
}
function oneOf(p, where, v, options, optional = false) {
  if (v === void 0 && optional) return void 0;
  if (typeof v !== "string" || !options.includes(v)) {
    p.add(where, `must be one of ${options.join(", ")}`);
    return void 0;
  }
  return v;
}
function path(p, where, v, ext, optional = false) {
  if (v === void 0 && optional) return void 0;
  if (!isSafeModPath(v)) {
    p.add(where, "must be a relative path inside the package (no leading /, no .., no backslashes)");
    return void 0;
  }
  if (ext && !ext.test(v)) p.add(where, `must end in ${ext.source.replace(/[\\$]/g, "")}`);
  return v;
}
function localId(p, where, v, seen) {
  if (typeof v !== "string" || !LOCAL_ID.test(v)) {
    p.add(where, "must be lowercase letters, digits, - or _ (at most 16)");
    return void 0;
  }
  if (seen.has(v)) p.add(where, `"${v}" is used twice`);
  seen.add(v);
  return v;
}
function credit(p, where, v, optional) {
  if (v === void 0 && optional) return void 0;
  if (!isRecord(v)) {
    p.add(where, "must be an object with author and license");
    return void 0;
  }
  return {
    author: str(p, `${where}.author`, v.author, { max: 80 }) ?? "",
    url: httpsUrl(p, `${where}.url`, v.url),
    authorUrl: httpsUrl(p, `${where}.authorUrl`, v.authorUrl),
    license: str(p, `${where}.license`, v.license, { max: 120 }) ?? "",
    licenseUrl: httpsUrl(p, `${where}.licenseUrl`, v.licenseUrl),
    note: str(p, `${where}.note`, v.note, { max: 500, optional: true })
  };
}
function httpsUrl(p, where, v) {
  if (v === void 0) return void 0;
  let url = null;
  try {
    url = typeof v === "string" && v.length <= 500 && /^https:\/\/[^\s]+$/.test(v) && !new RegExp("\\p{Cc}", "u").test(v) ? new URL(v) : null;
  } catch {
    url = null;
  }
  if (!url || url.protocol !== "https:" || !url.hostname) {
    p.add(where, "must be an https:// address");
    return void 0;
  }
  return v;
}
function swatch(p, where, v) {
  if (!Array.isArray(v) || v.length !== 2 && v.length !== 3 || !v.every((c) => typeof c === "string" && HEX_COLOUR.test(c))) {
    p.add(where, 'must be two or three "#rrggbb" colours');
    return ["#808080", "#404040"];
  }
  return v;
}
function skin(p, where, v, seen) {
  if (!isRecord(v)) {
    p.add(where, "must be an object");
    return void 0;
  }
  const id = localId(p, `${where}.id`, v.id, seen);
  const files = list(p, `${where}.files`, v.files, 64, (f, w) => path(p, w, f, /\.(png|jpe?g|webp|ktx2)$/i));
  const atlas = path(p, `${where}.atlas`, v.atlas, /\.(png|jpe?g|webp)$/i, true);
  const finish = oneOf(p, `${where}.finish`, v.finish, LIVERY_FINISHES, true);
  const layout = oneOf(p, `${where}.layout`, v.layout, ATLAS_LAYOUTS, true);
  if (atlas && files !== void 0) p.add(`${where}.files`, 'cannot be used together with "atlas"');
  if (layout !== void 0 && !atlas) p.add(`${where}.layout`, 'needs an "atlas" image');
  const out = {
    id: id ?? "",
    name: str(p, `${where}.name`, v.name, { max: 80 }) ?? "",
    swatch: swatch(p, `${where}.swatch`, v.swatch),
    dir: path(p, `${where}.dir`, v.dir, void 0, true),
    files,
    atlas,
    finish,
    layout,
    variant: str(p, `${where}.variant`, v.variant, { max: 64, optional: true })
  };
  return out;
}
function list(p, where, v, max, item) {
  if (v === void 0) return void 0;
  if (!Array.isArray(v)) {
    p.add(where, "must be a list");
    return void 0;
  }
  if (v.length > max) p.add(where, `may hold at most ${max}`);
  return v.slice(0, max).map((x, i) => item(x, `${where}[${i}]`)).filter((x) => x !== void 0);
}
function validateModManifest(raw, known) {
  const p = new Problems();
  if (!isRecord(raw)) return { ok: false, errors: ["mod.json: must be a JSON object"] };
  if (raw.format !== MOD_FORMAT_VERSION) {
    p.add("format", `must be ${MOD_FORMAT_VERSION} (this game reads mod format ${MOD_FORMAT_VERSION})`);
    return { ok: false, errors: p.list };
  }
  if (!isModPackageId(raw.id)) p.add("id", 'must be "author.name": lowercase letters, digits, - or _, one dot (author at most 16, name at most 24)');
  const manifest = {
    format: MOD_FORMAT_VERSION,
    id: typeof raw.id === "string" ? raw.id : "",
    name: str(p, "name", raw.name, { max: 80 }) ?? "",
    version: str(p, "version", raw.version, { max: 32 }) ?? "",
    description: str(p, "description", raw.description, { max: 1e3, optional: true }),
    credit: credit(p, "credit", raw.credit, false) ?? { author: "", license: "" }
  };
  const trackIds = /* @__PURE__ */ new Set();
  manifest.tracks = list(p, "tracks", raw.tracks, 32, (v, where) => {
    if (!isRecord(v)) return void p.add(where, "must be an object");
    return {
      id: localId(p, `${where}.id`, v.id, trackIds) ?? "",
      name: str(p, `${where}.name`, v.name, { max: 80 }) ?? "",
      layout: str(p, `${where}.layout`, v.layout, { max: 80 }) ?? "",
      country: str(p, `${where}.country`, v.country, { max: 60 }) ?? "",
      city: str(p, `${where}.city`, v.city, { max: 60 }) ?? "",
      lengthM: num(p, `${where}.lengthM`, v.lengthM, 100, 1e5) ?? 0,
      turns: num(p, `${where}.turns`, v.turns, 0, 500, { integer: true }) ?? 0,
      direction: oneOf(p, `${where}.direction`, v.direction, DIRECTIONS) ?? "clockwise",
      type: oneOf(p, `${where}.type`, v.type, CIRCUIT_TYPES, true),
      data: path(p, `${where}.data`, v.data, /\.json$/i) ?? "",
      defaultTimeOfDay: oneOf(p, `${where}.defaultTimeOfDay`, v.defaultTimeOfDay, TIMES_OF_DAY, true),
      credit: credit(p, `${where}.credit`, v.credit, true)
    };
  });
  const skinIds = /* @__PURE__ */ new Set();
  manifest.skins = list(p, "skins", raw.skins, 256, (v, where) => {
    const s = skin(p, where, v, skinIds);
    if (!s || !isRecord(v)) return void 0;
    const skinCars = known.skinCars ?? known.cars;
    const atlasCars = known.atlasCars ?? /* @__PURE__ */ new Set();
    const allSkinCars = /* @__PURE__ */ new Set([...skinCars, ...atlasCars]);
    if (typeof v.car !== "string" || !allSkinCars.has(v.car)) {
      p.add(`${where}.car`, `must be one of the game's cars with liveries (${[...allSkinCars].join(", ")})`);
      return void 0;
    }
    if (s.atlas || v.atlas !== void 0) {
      if (!atlasCars.has(v.car)) {
        p.add(`${where}.car`, `atlas liveries are supported for ${[...atlasCars].join(", ")}`);
        return void 0;
      }
      const unfoldedCars = known.unfoldedCars ?? /* @__PURE__ */ new Set();
      if (s.layout === "unfolded" && !unfoldedCars.has(v.car)) {
        p.add(`${where}.layout`, `"unfolded" is supported for ${[...unfoldedCars].join(", ") || "no car"}`);
        return void 0;
      }
    } else if (!skinCars.has(v.car)) {
      p.add(
        `${where}.car`,
        `requires an "atlas" image file for ${v.car} (atlas cars: ${[...atlasCars].join(", ")}; file-based skin cars: ${[...skinCars].join(", ")})`
      );
      return void 0;
    }
    return { ...s, car: v.car };
  });
  const carIds = /* @__PURE__ */ new Set();
  manifest.cars = list(p, "cars", raw.cars, 16, (v, where) => {
    if (!isRecord(v)) return void p.add(where, "must be an object");
    let physics = "";
    if (typeof v.physics === "string") {
      if (known.vehicles.has(v.physics)) physics = v.physics;
      else p.add(`${where}.physics`, `must be one of the game's vehicle models (${[...known.vehicles].join(", ")}) or { "base": "<model>", "file": "<physics.json>" }`);
    } else if (isRecord(v.physics)) {
      const bases = known.physicsBases ?? known.vehicles;
      const base = typeof v.physics.base === "string" && bases.has(v.physics.base) ? v.physics.base : "";
      if (!base) p.add(`${where}.physics.base`, `must be the vehicle model the physics file changes (${[...bases].join(", ")})`);
      physics = { base, file: path(p, `${where}.physics.file`, v.physics.file, /\.json$/i) ?? "" };
    } else p.add(`${where}.physics`, 'must name a vehicle model, or { "base": "<model>", "file": "<physics.json>" }');
    let sound = { car: "" };
    if (isRecord(v.sound) && v.sound.dir !== void 0) {
      sound = { dir: path(p, `${where}.sound.dir`, v.sound.dir) ?? "", limiterRpm: num(p, `${where}.sound.limiterRpm`, v.sound.limiterRpm, 1e3, 25e3) ?? 0 };
    } else if (isRecord(v.sound) && typeof v.sound.car === "string" && known.cars.has(v.sound.car)) {
      sound = { car: v.sound.car };
    } else p.add(`${where}.sound`, 'must be { "dir": "<folder>", "limiterRpm": <rpm> } or { "car": "<a game car id>" }');
    const plan = v.bodyPlan;
    let bodyPlan;
    if (plan !== void 0) {
      const okPlan = Array.isArray(plan) && plan.length >= 3 && plan.length <= 64 && plan.every((pt) => Array.isArray(pt) && pt.length === 2 && pt.every((n) => typeof n === "number" && Number.isFinite(n) && Math.abs(n) < 10));
      if (okPlan) bodyPlan = plan;
      else p.add(`${where}.bodyPlan`, "must be 3 to 64 [x, z] points in metres");
    }
    const carSkinIds = /* @__PURE__ */ new Set();
    return {
      id: localId(p, `${where}.id`, v.id, carIds) ?? "",
      title: str(p, `${where}.title`, v.title, { max: 80 }) ?? "",
      sub: str(p, `${where}.sub`, v.sub, { max: 120 }) ?? "",
      badge: str(p, `${where}.badge`, v.badge, { max: 16 }) ?? "",
      classId: oneOf(p, `${where}.classId`, v.classId, MOD_CAR_CLASSES) ?? "road",
      year: num(p, `${where}.year`, v.year, 1890, 2100, { integer: true }) ?? 2e3,
      physics,
      model: path(p, `${where}.model`, v.model, /\.glb$/i) ?? "",
      bodyPlan,
      skins: list(p, `${where}.skins`, v.skins, MAX_CAR_LIVERIES, (s, w) => {
        const parsed = skin(p, w, s, carSkinIds);
        if (parsed?.atlas) p.add(`${w}.atlas`, "atlas liveries are only supported for built-in cars");
        return parsed;
      }),
      sound,
      credit: credit(p, `${where}.credit`, v.credit, true)
    };
  });
  if (!manifest.tracks?.length && !manifest.cars?.length && !manifest.skins?.length) {
    p.add("mod.json", "adds nothing: list at least one of tracks, cars or skins");
  }
  return p.list.length ? { ok: false, errors: p.list } : { ok: true, manifest };
}
function modSkinDir(s, car) {
  if (s.dir) return s.dir.replace(/\/+$/, "");
  const base = car ? `${car.model.slice(0, car.model.lastIndexOf("/") + 1)}skins` : "skins";
  return `${base}/${s.id}`;
}
function manifestFiles(m) {
  const files = /* @__PURE__ */ new Set(["mod.json"]);
  const skinFiles = (s, car) => {
    const dir = modSkinDir(s, car);
    if (s.atlas) files.add(`${dir}/${s.atlas}`);
    for (const f of s.files ?? []) files.add(`${dir}/${f}`);
  };
  for (const t of m.tracks ?? []) files.add(t.data);
  for (const s of m.skins ?? []) skinFiles(s);
  for (const c of m.cars ?? []) {
    files.add(c.model);
    if (typeof c.physics === "object") files.add(c.physics.file);
    for (const s of c.skins ?? []) skinFiles(s, c);
  }
  return [...files];
}
async function sha256Hex(data) {
  const bytes = data instanceof Uint8Array ? data : new Uint8Array(data);
  const digest = await crypto.subtle.digest("SHA-256", bytes);
  return [...new Uint8Array(digest)].map((b) => b.toString(16).padStart(2, "0")).join("");
}
async function packageHash(fileHashes) {
  const lines = Object.keys(fileHashes).sort().map((p) => `${p}	${fileHashes[p]}
`).join("");
  return sha256Hex(new TextEncoder().encode(lines));
}
var isSha256Hex = (v) => typeof v === "string" && SHA256_HEX.test(v);

// src/lib/base-path.ts
var BASE_PATH = (process.env.NEXT_PUBLIC_BASE_PATH || "").replace(/\/+$/, "");

// src/lib/render/camera-modes.ts
var CAMERA_MODES = {
  chase_close: {
    get label() {
      return text("game.camera.chaseClose");
    },
    get blurb() {
      return text("game.camera.chaseCloseDetail");
    },
    anchor: null,
    driverEye: false,
    driverHead: false,
    freeLook: false,
    wheelInShot: false,
    mirrorsInShot: false,
    outsideMirrorsInShot: true,
    playerFov: false,
    interiorAudio: false,
    inCabin: false,
    virtualMirror: "onRequest"
  },
  chase: {
    get label() {
      return text("game.camera.chase");
    },
    get blurb() {
      return text("game.camera.chaseDetail");
    },
    anchor: null,
    driverEye: false,
    driverHead: false,
    freeLook: false,
    wheelInShot: false,
    mirrorsInShot: false,
    outsideMirrorsInShot: true,
    playerFov: false,
    interiorAudio: false,
    inCabin: false,
    virtualMirror: "onRequest"
  },
  chase_far: {
    get label() {
      return text("game.camera.chaseFar");
    },
    get blurb() {
      return text("game.camera.chaseFarDetail");
    },
    anchor: null,
    driverEye: false,
    driverHead: false,
    freeLook: false,
    wheelInShot: false,
    mirrorsInShot: false,
    outsideMirrorsInShot: true,
    playerFov: false,
    interiorAudio: false,
    inCabin: false,
    virtualMirror: "onRequest"
  },
  chase_low: {
    get label() {
      return text("game.camera.chaseLow");
    },
    get blurb() {
      return text("game.camera.chaseLowDetail");
    },
    anchor: null,
    driverEye: false,
    driverHead: false,
    freeLook: false,
    wheelInShot: false,
    mirrorsInShot: false,
    outsideMirrorsInShot: true,
    playerFov: false,
    interiorAudio: false,
    inCabin: false,
    virtualMirror: "onRequest"
  },
  tv_pod: {
    get label() {
      return text("game.camera.tvPod");
    },
    get blurb() {
      return text("game.camera.tvPodDetail");
    },
    anchor: "tcam",
    driverEye: false,
    driverHead: false,
    freeLook: false,
    wheelInShot: true,
    mirrorsInShot: false,
    outsideMirrorsInShot: true,
    playerFov: true,
    interiorAudio: true,
    inCabin: false,
    virtualMirror: "always"
  },
  cockpit_shoulder: {
    get label() {
      return text("game.camera.cockpitShoulder");
    },
    anchor: "shoulder",
    driverEye: false,
    driverHead: true,
    freeLook: true,
    wheelInShot: true,
    mirrorsInShot: true,
    outsideMirrorsInShot: true,
    playerFov: true,
    interiorAudio: true,
    inCabin: true,
    virtualMirror: "always"
  },
  cockpit: {
    get label() {
      return text("game.camera.cockpit");
    },
    get blurb() {
      return text("game.camera.cockpitDetail");
    },
    anchor: "cockpit",
    driverEye: true,
    driverHead: true,
    freeLook: true,
    wheelInShot: true,
    mirrorsInShot: true,
    outsideMirrorsInShot: true,
    playerFov: true,
    interiorAudio: true,
    inCabin: true,
    virtualMirror: "noSideMirrors"
  },
  dash: {
    get label() {
      return text("game.camera.dash");
    },
    get blurb() {
      return text("game.camera.dashDetail");
    },
    anchor: "overWheel",
    driverEye: false,
    driverHead: false,
    freeLook: true,
    wheelInShot: true,
    mirrorsInShot: true,
    outsideMirrorsInShot: true,
    playerFov: true,
    interiorAudio: true,
    inCabin: true,
    virtualMirror: "always"
  },
  nose: {
    get label() {
      return text("game.camera.nose");
    },
    anchor: "bumper",
    driverEye: false,
    driverHead: false,
    freeLook: false,
    wheelInShot: false,
    mirrorsInShot: false,
    outsideMirrorsInShot: false,
    playerFov: false,
    interiorAudio: true,
    inCabin: false,
    virtualMirror: "always"
  },
  helicopter: {
    get label() {
      return text("game.camera.helicopter");
    },
    anchor: null,
    driverEye: false,
    driverHead: false,
    freeLook: false,
    wheelInShot: false,
    mirrorsInShot: false,
    outsideMirrorsInShot: false,
    playerFov: false,
    interiorAudio: false,
    inCabin: false,
    virtualMirror: "never"
  },
  tv_side: {
    get label() {
      return text("game.camera.tvSide");
    },
    anchor: null,
    driverEye: false,
    driverHead: false,
    freeLook: false,
    wheelInShot: false,
    mirrorsInShot: false,
    outsideMirrorsInShot: false,
    playerFov: false,
    interiorAudio: false,
    inCabin: false,
    virtualMirror: "never"
  },
  free: {
    get label() {
      return text("game.camera.free");
    },
    get blurb() {
      return text("game.camera.freeDetail");
    },
    anchor: null,
    driverEye: false,
    driverHead: false,
    freeLook: false,
    wheelInShot: false,
    mirrorsInShot: false,
    outsideMirrorsInShot: true,
    playerFov: false,
    interiorAudio: false,
    inCabin: false,
    virtualMirror: "never"
  }
};
var ALL_CAMERA_MODES = Object.keys(CAMERA_MODES);
var DRIVING_CAMERA_MODES = ALL_CAMERA_MODES.filter((m) => m !== "free");

// src/lib/sim/granular-engine.ts
var GRANULAR_WORKLET_SOURCE = String.raw`
/** Points per cycle at which two cycles are compared before crossing between them */
const COMPARE_POINTS = 48;

/** Each cycle's rpm from its length (a cycle is two crank turns) */
function cycleRpm(g, sr) {
  const n = g.length - 1;
  const r = new Float64Array(n);
  for (let c = 0; c < n; c++) r[c] = (120 * sr) / Math.max(1, g[c + 1] - g[c]);
  return r;
}

/** The recording's revs with its cycle-to-cycle jitter taken out: a running median of 7 cycles, then a mean of 5 */
function smoothRpm(r) {
  const n = r.length;
  const med = new Float64Array(n);
  const out = new Float64Array(n);
  const w = [];
  for (let c = 0; c < n; c++) {
    w.length = 0;
    for (let k = Math.max(0, c - 3); k <= Math.min(n - 1, c + 3); k++) w.push(r[k]);
    w.sort((a, b) => a - b);
    med[c] = w[w.length >> 1];
  }
  for (let c = 0; c < n; c++) {
    let s = 0;
    let m = 0;
    for (let k = Math.max(0, c - 2); k <= Math.min(n - 1, c + 2); k++) {
      s += med[k];
      m++;
    }
    out[c] = s / m;
  }
  return out;
}

class SweepPlayer {
  constructor(pcm, grains, sr, opts, seed) {
    this.pcm = pcm;
    this.g = grains;
    this.n = grains.length - 1;
    this.sr = sr;
    this.rs = smoothRpm(cycleRpm(grains, sr));
    const order = new Int32Array(this.n);
    for (let c = 0; c < this.n; c++) order[c] = c;
    order.sort((x, y) => this.rs[x] - this.rs[y]);
    this.order = order;
    this.sorted = new Float64Array(this.n);
    for (let k = 0; k < this.n; k++) this.sorted[k] = this.rs[order[k]];
    this.trigger = opts.trigger;
    this.window = opts.window;
    this.seed = (seed >>> 0) || 1;
    this.a = -1;
    this.b = -1;
    this.phase = 0;
    this.rho = 0;
  }
  rand() {
    let x = this.seed;
    x ^= x << 13;
    x ^= x >>> 17;
    x ^= x << 5;
    this.seed = x >>> 0;
    return this.seed / 4294967296;
  }
  /** First place in the rpm-sorted cycles at or above x */
  lower(x) {
    let lo = 0;
    let hi = this.n;
    while (lo < hi) {
      const mid = (lo + hi) >> 1;
      if (this.sorted[mid] < x) lo = mid + 1;
      else hi = mid;
    }
    return lo;
  }
  /** A cycle recorded near rpm r, other than "not": at random within the window, else among the six nearest */
  pick(r, not) {
    let lo = this.lower(r * (1 - this.window));
    let hi = this.lower(r * (1 + this.window));
    if (hi - lo < 4) {
      const at = this.lower(r);
      lo = Math.max(0, Math.min(this.n - 6, at - 3));
      hi = Math.min(this.n, lo + 6);
    }
    const k = lo + Math.floor(this.rand() * (hi - lo));
    const c = this.order[k];
    if (c !== not || hi - lo < 2) return c;
    return this.order[k + 1 < hi ? k + 1 : lo];
  }
  /** Cycle c at phase 0..1, read between samples with a Catmull-Rom cubic */
  read(c, phase) {
    const g = this.g;
    const p = this.pcm;
    const last = p.length - 1;
    const pos = g[c] + phase * (g[c + 1] - g[c]);
    const i = Math.min(last, Math.max(0, Math.floor(pos)));
    const t = pos - i;
    const y0 = p[i > 0 ? i - 1 : 0];
    const y1 = p[i];
    const y2 = p[i + 1 <= last ? i + 1 : last];
    const y3 = p[i + 2 <= last ? i + 2 : last];
    return y1 + 0.5 * t * (y2 - y0 + t * (2 * y0 - 5 * y1 + 4 * y2 - y3 + t * (3 * (y1 - y2) + y3 - y0)));
  }
  /** How alike two cycles are, 0..1 (their correlation at the same points of the turn, none below 0) */
  alike(c, d) {
    let ab = 0;
    let aa = 0;
    let bb = 0;
    for (let k = 0; k < COMPARE_POINTS; k++) {
      const ph = (k + 0.5) / COMPARE_POINTS;
      const x = this.read(c, ph);
      const y = this.read(d, ph);
      ab += x * y;
      aa += x * x;
      bb += y * y;
    }
    return Math.max(0, Math.min(1, ab / (Math.sqrt(aa * bb) + 1e-12)));
  }
  /** At a cycle boundary: on into the next recorded cycle while it is near the revs, else across into one that is */
  next(r) {
    if (this.b >= 0) {
      this.a = this.b;
      this.b = -1;
    }
    const nx = this.a + 1;
    if (nx < this.n && Math.abs(this.rs[nx] / r - 1) <= this.trigger) {
      this.a = nx;
      return;
    }
    const j = this.pick(r, nx);
    // The fading head plays on into its own next cycle (the last one again at the recording's end), so it never jumps
    if (nx < this.n) this.a = nx;
    if (j !== this.a) {
      this.b = j;
      this.rho = this.alike(this.a, j);
    }
  }
  /** On by one sample at rpm r without reading it (a silent head in lockstep) */
  advance(r) {
    if (this.a < 0) {
      this.a = this.pick(r, -1);
      this.phase = 0;
    }
    this.phase += r / (120 * this.sr);
    if (this.phase >= 1) {
      this.phase -= 1;
      this.next(r);
    }
  }
  /** One sample at rpm r */
  sample(r) {
    if (this.a < 0) {
      this.a = this.pick(r, -1);
      this.phase = 0;
    }
    let y = this.read(this.a, this.phase);
    if (this.b >= 0) {
      // Equal-power gains, divided by the power two signals that alike add up to at them: steady for any likeness
      const q = 0.5 * Math.PI * this.phase;
      const co = Math.cos(q);
      const si = Math.sin(q);
      y = (y * co + this.read(this.b, this.phase) * si) / Math.sqrt(1 + 2 * this.rho * si * co);
    }
    this.phase += r / (120 * this.sr);
    if (this.phase >= 1) {
      this.phase -= 1;
      this.next(r);
    }
    return y;
  }
}

class GranularEngine extends AudioWorkletProcessor {
  static get parameterDescriptors() {
    return [
      { name: "rpm", defaultValue: 6000, minValue: 100, maxValue: 30000 },
      { name: "onExt", defaultValue: 0, minValue: 0, maxValue: 8 },
      { name: "offExt", defaultValue: 0, minValue: 0, maxValue: 8 },
      { name: "onInt", defaultValue: 0, minValue: 0, maxValue: 8 },
      { name: "offInt", defaultValue: 0, minValue: 0, maxValue: 8 },
    ];
  }
  constructor(options) {
    super();
    const o = options.processorOptions;
    this.tracks = o.tracks.map((t, i) => ({
      player: new SweepPlayer(t.pcm, t.grains, sampleRate, o.options, 0x9e3779b9 ^ ((i + 1) * 2654435761)),
      on: t.layer === "on",
      ext: t.ext,
      int: t.int,
    }));
    this.lockstep = !!o.options.lockstep;
    this.alive = true;
    this.port.onmessage = (e) => {
      if (e.data === "stop") this.alive = false;
    };
  }
  process(inputs, outputs, p) {
    if (!this.alive) return false;
    const ext = outputs[0] && outputs[0][0];
    const int = outputs[1] && outputs[1][0];
    if (!ext || !int) return true;
    const n = ext.length;
    const rpm = p.rpm;
    for (const t of this.tracks) {
      const we = t.on ? p.onExt : p.offExt;
      const wi = t.on ? p.onInt : p.offInt;
      // A layer silent in both views through the whole block is not played (its head waits where it was, or in
      // lockstep turns on with the others unread)
      if (we.length === 1 && wi.length === 1 && we[0] * t.ext < 1e-6 && wi[0] * t.int < 1e-6) {
        if (this.lockstep) for (let k = 0; k < n; k++) t.player.advance(rpm.length > 1 ? rpm[k] : rpm[0]);
        continue;
      }
      for (let k = 0; k < n; k++) {
        const y = t.player.sample(rpm.length > 1 ? rpm[k] : rpm[0]);
        ext[k] += y * t.ext * (we.length > 1 ? we[k] : we[0]);
        int[k] += y * t.int * (wi.length > 1 ? wi[k] : wi[0]);
      }
    }
    return true;
  }
}

registerProcessor("lc-granular-engine", GranularEngine);
`;

// src/lib/sim/lc26-audio.ts
var LC26_AUDIO_DIR = "/lc26/audio/";
var lerpTable = (table, x) => {
  if (table.length === 0) return x;
  if (x <= table[0][0]) return table[0][1];
  for (let i = 1; i < table.length; i++) {
    if (x <= table[i][0]) {
      const [x0, y0] = table[i - 1];
      const [x1, y1] = table[i];
      return y0 + (y1 - y0) * (x - x0) / Math.max(1e-6, x1 - x0);
    }
  }
  return table[table.length - 1][1];
};

// src/lib/sim/CarAudio.ts
var LC26_SOUND = { id: "lc26", assetDir: LC26_AUDIO_DIR, limiterRpm: LC26_ENGINE.limiterRpm };
var F1_2026_SOUND = {
  id: "f12026",
  assetDir: HOSTED_CONTENT ? "/cars/f12026-ford/audio/" : "/cars/f12026/audio/",
  limiterRpm: 12500
};
var AMG_GT3_LIMITER_RPM = AMG_GT3_CONFIG.gearbox.gears.redline_rpm;
var BMW_M4_GT3_SOUND = { id: "bmw-m4-gt3", assetDir: "/cars/bmw-m4-gt3/audio/", limiterRpm: 7e3, physicsLimiterRpm: AMG_GT3_LIMITER_RPM };
var KERB_TONE_REF_MS = 120 / 3.6;

// src/lib/cars/classic-skins.ts
var NISSAN_R33_SKINS = [
  {
    id: "23_pennzoil",
    name: "#23 Pennzoil NISMO",
    swatch: ["#b89808", "#f8d808"],
    files: []
  },
  {
    id: "2_zexel",
    name: "#2 ZEXEL NISMO",
    swatch: ["#f8f8f8", "#a8a8a8"],
    files: [
      "body_paint.jpg",
      "ext_banner.jpg",
      "ext_banner.png",
      "hub.jpg",
      "inner_rim.jpg",
      "lip.jpg",
      "rim2.jpg"
    ]
  },
  {
    id: "2_zexel_97",
    name: "#2 ZEXEL NISMO '97",
    swatch: ["#f8f8f8", "#a8a8a8"],
    files: [
      "body_paint.jpg",
      "ext_banner.jpg",
      "ext_banner.png",
      "hub.jpg",
      "inner_rim.jpg",
      "lip.jpg",
      "rim2.jpg"
    ]
  },
  {
    id: "3_unisia_jecs",
    name: "#3 UNISIA JECS",
    swatch: ["#f8f8f8", "#a8a8a8"],
    files: [
      "body_paint.jpg",
      "ext_banner.jpg",
      "ext_banner.png",
      "hub.jpg",
      "inner_rim.jpg",
      "lip.jpg",
      "rim2.jpg"
    ]
  },
  {
    id: "3_unisia_jecs_97",
    name: "#3 UNISIA JECS '97",
    swatch: ["#f8f8f8", "#a8a8a8"],
    files: [
      "body_paint.jpg",
      "ext_banner.jpg",
      "ext_banner.png",
      "hub.jpg",
      "inner_rim.jpg",
      "lip.jpg",
      "rim2.jpg"
    ]
  },
  {
    id: "12_calsonic",
    name: "#12 CALSONIC Impul",
    swatch: ["#182858", "#080818"],
    files: [
      "body_paint.jpg",
      "ext_banner.jpg",
      "ext_banner.png",
      "hub.jpg",
      "inner_rim.jpg",
      "lip.jpg",
      "rim2.jpg"
    ]
  },
  {
    id: "12_calsonic_97",
    name: "#12 CALSONIC Impul '97",
    swatch: ["#182858", "#080818"],
    files: [
      "body_paint.jpg",
      "ext_banner.jpg",
      "ext_banner.png",
      "hub.jpg",
      "inner_rim.jpg",
      "lip.jpg",
      "rim2.jpg"
    ]
  },
  {
    id: "13_endless_sport",
    name: "#13 ENDLESS Sports",
    swatch: ["#283878", "#181838"],
    files: [
      "body_paint.jpg",
      "ext_banner.jpg",
      "ext_banner.png",
      "metal_rgh_001_59533cff.jpg",
      "metal_rgh_001_59583cff.jpg"
    ]
  },
  {
    id: "13_endless_sport_97",
    name: "#13 ENDLESS Sports '97",
    swatch: ["#283878", "#181838"],
    files: [
      "body_paint.jpg",
      "ext_banner.jpg",
      "ext_banner.png",
      "metal_rgh_001_59533cff.jpg",
      "metal_rgh_001_59583cff.jpg"
    ]
  },
  {
    id: "23_pennzoil_40th",
    name: "#23 40th Pennzoil NISMO",
    swatch: ["#b89808", "#f8c808"],
    files: ["body_paint.jpg", "ext_banner.jpg", "ext_banner.png"]
  },
  {
    id: "23_pennzoil_97",
    name: "#23 Pennzoil NISMO '97",
    swatch: ["#b89808", "#f8d808"],
    files: []
  },
  {
    id: "23_pennzoil_champion",
    name: "#23 Pennzoil NISMO Champion",
    swatch: ["#b89808", "#f8c808"],
    files: ["body_paint.jpg"]
  },
  {
    id: "50_arta_autobacs",
    name: "#50 ARTA AUTOBACS",
    swatch: ["#f84808", "#a82808"],
    files: ["body_paint.jpg", "ext_banner.jpg", "ext_banner.png"]
  },
  {
    id: "556_kure_nismo",
    name: "#556 KURE NISMO '97",
    swatch: ["#d83838", "#181818"],
    files: [
      "body_paint.jpg",
      "ext_banner.jpg",
      "ext_banner.png",
      "hub.jpg",
      "inner_rim.jpg",
      "lip.jpg",
      "rim2.jpg"
    ]
  }
];
var NISSAN_R32_SKINS = [
  {
    id: "12_calsonic_skyline",
    name: "#12 CALSONIC SKYLINE'90",
    swatch: ["#0828a8", "#080818"],
    files: []
  },
  {
    id: "1_gibson_motorsport",
    name: "#1 Gibson Motorsport '91",
    swatch: ["#981818", "#082848"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "1_jecs_unisia",
    name: "#1 UNISIA JECS SKYLINE 1993",
    swatch: ["#f8f8f8", "#a8a8a8"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "1_reebok_skyline",
    name: "#1 Reebok Skyline 1991",
    swatch: ["#f8f8f8", "#b8b8b8"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "1_team_winfield",
    name: "#1 Gibson Motorsport",
    swatch: ["#d82828", "#881818"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "1_unisia",
    name: "#1 UNISIA JECS",
    swatch: ["#f8f8f8", "#b8b8b8"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "1_unisia_jecs",
    name: "#1 UNISIA JECS SKYLINE 1993",
    swatch: ["#f8f8f8", "#d81808"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "2_nissan_motorsport_australia",
    name: "#2 Nissan Motorsport Australia",
    swatch: ["#c80808", "#f8f8f8"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "2_otx",
    name: "#2 OTX Curry For Windows",
    swatch: ["#082868", "#080818"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "2_stp_taisan",
    name: "#2 STP TAISAN ADVAN SKYLINE 1992",
    swatch: ["#a80818", "#280808"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "2_taisan_stp",
    name: "#2 STP TAISAN ADVAN SKYLINE 1993",
    swatch: ["#a80818", "#180808"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "2_watsons",
    name: "#2 Watson's Hutchison",
    swatch: ["#f8f8f8", "#b8b8b8"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "3_castrol_rb",
    name: "#3 Castrol RB",
    swatch: ["#085838", "#081808"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "3_macau_guia_hks",
    name: "#3 Macau Guia HKS",
    swatch: ["#f8f8f8", "#b8b8b8"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "4_gio",
    name: "#4 GIO Nissan",
    swatch: ["#c81818", "#180808"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "5_unisia_jecs",
    name: "#5 UNISIA JECS",
    swatch: ["#f8f8f8", "#08a888"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "6_team_repsol",
    name: "#6 Team Repsol",
    swatch: ["#f8f8f8", "#b8b8b8"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "7_auto_tech",
    name: "#7 AUTO TECH",
    swatch: ["#e8b808", "#a88808"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "7_delta",
    name: "#7 DELTA 7 HK CLASSIC MOVIE CAR",
    swatch: ["#c83808", "#b8b8b8"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "8_fet_sports",
    name: "#8 FET Sports",
    swatch: ["#f8f8f8", "#085888"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "8_saltimbanco",
    name: "#8 Saltimbanco Nissan",
    swatch: ["#183878", "#081838"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "steer_center.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "9_singha",
    name: "#9 Singha Taisan",
    swatch: ["#f8f8f8", "#b8b8b8"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "10_cosmo_oil",
    name: "#10 Cosmo OIL",
    swatch: ["#f8f8f8", "#187868"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "11_bpoil_trampio_zippo",
    name: "#11 BP OIL TRAMPIO Zippo 1993",
    swatch: ["#e8d808", "#a89808"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "11_nichirei_acerola",
    name: "#11 Nichirei Acerola",
    swatch: ["#e82828", "#981818"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "12_team_calsonic_red",
    name: "#12 CALSONIC SKYLINE 1990",
    swatch: ["#680808", "#f8f8f8"],
    files: [
      "body.jpg",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg"
    ]
  },
  {
    id: "13_johnson_wax",
    name: "#13 Johnson Wax",
    swatch: ["#f8f8f8", "#080838"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "14_team_repsol",
    name: "#14 Team Repsol",
    swatch: ["#f8f8f8", "#b8b8b8"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "rim.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "15_napolexx",
    name: "#15 NAPOLEXx",
    swatch: ["#080838", "#d8d8d8"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "15_sony",
    name: "#15 Sony Nissan",
    swatch: ["#284868", "#081818"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "16_altia",
    name: "#16 ALTIA NISSAN",
    swatch: ["#a80808", "#180808"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "17_altia",
    name: "#17 ALTIA NISSAN",
    swatch: ["#f8f8f8", "#b8b8b8"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "18_pepsi",
    name: "#18 PEPSI",
    swatch: ["#f8f8f8", "#b8b8b8"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "rim.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "19_scuderia_racing",
    name: "#19 Scuderia Racing",
    swatch: ["#0828b8", "#a80808"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "rim.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "20_fujitsubo_prince_tokyo",
    name: "#20 Fujitsubo Prince Tokyo",
    swatch: ["#f8b808", "#b88808"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "rim.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "21_ai_auto",
    name: "#21 AI AUTO",
    swatch: ["#f8f8f8", "#b8b8b8"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "22_axia_trampio",
    name: "#22 AXIA TRAMPIO GT-R 1991",
    swatch: ["#686868", "#989898"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "22_axia_trampio_black",
    name: "#22 AXIA TRAMPIO GT-R 1991 B",
    swatch: ["#182858", "#d878b8"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "22_ciesse_trampio",
    name: "#22 Ciesse Trampio 1993",
    swatch: ["#0828a8", "#080818"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "22_ciesse_trampio_yellow",
    name: "#22 Ciesse Trampio 1993",
    swatch: ["#b88818", "#083848"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "23_castrol",
    name: "#23 Castrol",
    swatch: ["#f8f8f8", "#a8a8a8"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "23_prince_tokyo",
    name: "#23 Prince Tokyo",
    swatch: ["#f8f8f8", "#a8a8a8"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "23_test_car",
    name: "#23 Test Car",
    swatch: ["#181828", "#9898a8"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "24_repsol_total",
    name: "#24 Repsol Total",
    swatch: ["#f8f8f8", "#989898"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "25_zexel",
    name: "#25 ZEXEL 1993",
    swatch: ["#f8f8f8", "#b8b8b8"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "26_diesel_kiki",
    name: "#26 Diesel KiKi'93",
    swatch: ["#e8e8e8", "#787878"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "rim.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "29_project_m",
    name: "#29 Project M",
    swatch: ["#f8f8f8", "#a8a8a8"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "30_falken",
    name: "#30 Falken",
    swatch: ["#28b898", "#183868"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "30_peter_jackson",
    name: "#30 Peter Jackson",
    swatch: ["#f8f8f8", "#0878d8"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "32_club_lemans",
    name: "#32 Club LeMans",
    swatch: ["#f8f8f8", "#b8b8b8"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "32_lantec",
    name: "#32 Lantec&Sunoco",
    swatch: ["#183878", "#080818"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "32_team_motorsports",
    name: "#32 427 Motorsports",
    swatch: ["#0878a8", "#084868"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg"
    ]
  },
  {
    id: "33_team_motorsports",
    name: "#33 427 Motorsports",
    swatch: ["#0878a8", "#084868"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg"
    ]
  },
  {
    id: "34_tanabe",
    name: "#34 Tanabe",
    swatch: ["#f8f8f8", "#b8b8b8"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "37_aim_motorsports",
    name: "#37 AIM Motorsports",
    swatch: ["#b8b8b8", "#181818"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "46_navan",
    name: "#46 Navan",
    swatch: ["#d83828", "#181818"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "46_tamiya",
    name: "#46 Tamiya",
    swatch: ["#d82828", "#083888"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "47_tamiya",
    name: "#47 Tamiya",
    swatch: ["#0848b8", "#981818"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "50_monroe",
    name: "#50 MONROE",
    swatch: ["#080828", "#787878"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "51_monroe",
    name: "#51 MONROE",
    swatch: ["#580808", "#787878"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "55_nikko_kyoseki_gp1",
    name: "#55 Nikko-Kyoseki Skyline GP-1 Plus 1992",
    swatch: ["#186838", "#082818"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "83_aim_motorsports",
    name: "#83 AIM Motorsports",
    swatch: ["#f81808", "#980808"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "87_hks",
    name: "#87 HKS Skyline Gr.A 1993",
    swatch: ["#088848", "#2828a8"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "87_kenji_hks",
    name: "#87 KENJI HKS Skyline Gr.A 1992",
    swatch: ["#d81808", "#08e808"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "87_team_hks",
    name: "#87 HKS Skyline Gr.A 1992",
    swatch: ["#086838", "#081808"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "27_wise_sports",
    name: "27_wise_sports",
    swatch: ["#484848", "#f8f8f8"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  },
  {
    id: "28_wise_sports",
    name: "28_wise_sports",
    swatch: ["#484848", "#f8f8f8"],
    files: [
      "body.jpg",
      "dashboard_decals.png",
      "in_metalbox.jpg",
      "int_body_metal_2.jpg",
      "interior_metal_color.jpg",
      "steer_center.jpg",
      "vehicle_exterior_mm_wheel.jpg",
      "vehicle_interior_mm_ext.jpg",
      "window_sticker.png"
    ]
  }
];

// src/lib/cars/pfalzdriver-skins.ts
var BMW_M1_PROCAR_SKINS = [
  {
    id: "1979_procar_piquet_6",
    name: "#6 Nelson Piquet \xB7 Procar \u201979",
    swatch: ["#f8f8f8", "#c8c8c8"],
    files: []
  },
  {
    id: "02_jugoplastika",
    name: "#2 Jugoplastika",
    swatch: ["#083858", "#d8d8d8"],
    files: [
      "bmw_m1_paint_bodywork2_bodywork.jpg",
      "bmw_m1_sw_vehicles_basic_vehiclebasic.jpg",
      "glass_up.png",
      "tyre_d_2.jpg"
    ]
  },
  {
    id: "031_jaegermeister",
    name: "#31 J\xE4germeister \xB7 Jan Lammers",
    swatch: ["#d85818", "#180808"],
    files: [
      "bmw_m1_paint_bodywork2_bodywork.jpg",
      "bmw_m1_sw_vehicles_basic_vehiclebasic.jpg",
      "glass_up.png",
      "tyre_d_2.jpg"
    ]
  },
  {
    id: "1979_drm_regazzoni",
    name: "Clay Regazzoni \xB7 DRM \u201979",
    swatch: ["#d8a818", "#886818"],
    files: [
      "bmw_m1_paint_bodywork2_bodywork.jpg",
      "bmw_m1_sw_vehicles_basic_vehiclebasic.jpg",
      "glass_up.png",
      "tyre_d_2.jpg"
    ]
  },
  {
    id: "1979_procar_andretti_1",
    name: "#1 Mario Andretti \xB7 Procar \u201979",
    swatch: ["#f8f8f8", "#c8c8c8"],
    files: [
      "bmw_m1_paint_bodywork2_bodywork.jpg",
      "bmw_m1_sw_vehicles_basic_vehiclebasic.jpg",
      "glass_up.png"
    ]
  },
  {
    id: "1979_procar_giacomelli_70",
    name: "#70 Bruno Giacomelli \xB7 Procar \u201979",
    swatch: ["#f8f8f8", "#080828"],
    files: [
      "bmw_m1_paint_bodywork2_bodywork.jpg",
      "bmw_m1_sw_vehicles_basic_vehiclebasic.jpg",
      "glass_up.png"
    ]
  },
  {
    id: "1979_procar_hagemann_41",
    name: "#41 Achim Pohl \xB7 Procar \u201979",
    swatch: ["#e8e8e8", "#b8b8b8"],
    files: [
      "bmw_m1_paint_bodywork2_bodywork.jpg",
      "bmw_m1_sw_vehicles_basic_vehiclebasic.jpg",
      "glass_up.png"
    ]
  },
  {
    id: "1979_procar_hoettinger_44",
    name: "#44 Markus H\xF6ttinger \xB7 Procar \u201979",
    swatch: ["#181818", "#888888"],
    files: [
      "bmw_m1_paint_bodywork2_bodywork.jpg",
      "bmw_m1_sw_vehicles_basic_vehiclebasic.jpg",
      "glass_up.png"
    ]
  },
  {
    id: "1979_procar_jones_27",
    name: "#27 Alan Jones \xB7 Procar \u201979",
    swatch: ["#f8f8f8", "#c8c8c8"],
    files: [
      "bmw_m1_paint_bodywork2_bodywork.jpg",
      "glass_up.png"
    ]
  },
  {
    id: "1979_procar_kelleners_66",
    name: "#66 Helmut Kelleners \xB7 Procar \u201979",
    swatch: ["#180808", "#d84808"],
    files: [
      "bmw_m1_paint_bodywork2_bodywork.jpg",
      "bmw_m1_sw_vehicles_basic_vehiclebasic.jpg",
      "glass_up.png"
    ]
  },
  {
    id: "1979_procar_konrad_88",
    name: "#88 Franz Konrad \xB7 Procar \u201979",
    swatch: ["#f8f8f8", "#181818"],
    files: [
      "bmw_m1_paint_bodywork2_bodywork.jpg",
      "bmw_m1_sw_vehicles_basic_vehiclebasic.jpg",
      "glass_up.png"
    ]
  },
  {
    id: "1979_procar_lafosse_80",
    name: "#80 Jean-Louis Lafosse \xB7 Procar \u201979",
    swatch: ["#e86808", "#883808"],
    files: [
      "bmw_m1_paint_bodywork2_bodywork.jpg",
      "bmw_m1_sw_vehicles_basic_vehiclebasic.jpg",
      "glass_up.png"
    ]
  },
  {
    id: "1979_procar_pironi_3",
    name: "#3 Didier Pironi \xB7 Procar \u201979",
    swatch: ["#f8f8f8", "#c8c8c8"],
    files: [
      "bmw_m1_paint_bodywork2_bodywork.jpg",
      "glass_up.png"
    ]
  },
  {
    id: "1979_procar_stuck_77",
    name: "#77 Hans-Joachim Stuck \xB7 Procar \u201979",
    swatch: ["#e8e8e8", "#989898"],
    files: [
      "bmw_m1_paint_bodywork2_bodywork.jpg",
      "bmw_m1_sw_vehicles_basic_vehiclebasic.jpg",
      "glass_up.png"
    ]
  },
  {
    id: "1979_procar_sytner_51",
    name: "#51 Frank Sytner \xB7 Procar \u201979",
    swatch: ["#f8f8f8", "#185868"],
    files: [
      "bmw_m1_paint_bodywork2_bodywork.jpg",
      "bmw_m1_sw_vehicles_basic_vehiclebasic.jpg",
      "glass_up.png"
    ]
  },
  {
    id: "1979_procar_winkelhock_55",
    name: "#55 Manfred Winkelhock \xB7 Procar \u201979",
    swatch: ["#b89858", "#181808"],
    files: [
      "bmw_m1_paint_bodywork2_bodywork.jpg",
      "bmw_m1_sw_vehicles_basic_vehiclebasic.jpg",
      "glass_up.png"
    ]
  },
  {
    id: "1979_procar_winkelhock_81",
    name: "#81 Manfred Winkelhock \xB7 Procar \u201979",
    swatch: ["#f8c818", "#a88808"],
    files: [
      "bmw_m1_paint_bodywork2_bodywork.jpg",
      "bmw_m1_sw_vehicles_basic_vehiclebasic.jpg",
      "glass_up.png"
    ]
  },
  {
    id: "1980_drm_lenz",
    name: "#75 Helmut Lenz \xB7 DRM \u201980",
    swatch: ["#980808", "#180808"],
    files: [
      "bmw_m1_paint_bodywork2_bodywork.jpg",
      "glass_up.png",
      "tyre_d_2.jpg"
    ]
  },
  {
    id: "1980_procar_baldi_63",
    name: "#63 Mauro Baldi \xB7 Procar \u201980",
    swatch: ["#f8f8f8", "#181818"],
    files: [
      "bmw_m1_paint_bodywork2_bodywork.jpg",
      "bmw_m1_sw_vehicles_basic_vehiclebasic.jpg",
      "glass_up.png"
    ]
  },
  {
    id: "1980_procar_brun_61",
    name: "#61 Walter Brun \xB7 Procar \u201980",
    swatch: ["#f8f8f8", "#680808"],
    files: [
      "bmw_m1_paint_bodywork2_bodywork.jpg",
      "glass_up.png"
    ]
  },
  {
    id: "1980_procar_cecotto_82",
    name: "#82 Johnny Cecotto \xB7 Procar \u201980",
    swatch: ["#f8f8f8", "#c8c8c8"],
    files: [
      "bmw_m1_paint_bodywork2_bodywork.jpg",
      "glass_up.png"
    ]
  },
  {
    id: "1980_procar_gabbiani_62",
    name: "#62 Beppe Gabbiani \xB7 Procar \u201980",
    swatch: ["#f8f8f8", "#181818"],
    files: [
      "bmw_m1_paint_bodywork2_bodywork.jpg",
      "glass_up.png"
    ]
  },
  {
    id: "1980_procar_gartner_88",
    name: "#88 Jo Gartner \xB7 Procar \u201980",
    swatch: ["#b80808", "#a8a8a8"],
    files: [
      "bmw_m1_paint_bodywork2_bodywork.jpg",
      "glass_up.png"
    ]
  },
  {
    id: "1980_procar_heyer_81",
    name: "#81 Hans Heyer \xB7 Procar \u201980",
    swatch: ["#182858", "#e8e8e8"],
    files: [
      "bmw_m1_paint_bodywork2_bodywork.jpg",
      "glass_up.png"
    ]
  },
  {
    id: "1980_procar_jarier_3",
    name: "#3 Jean-Pierre Jarier \xB7 Procar \u201980",
    swatch: ["#f8f8f8", "#78b808"],
    files: [
      "bmw_m1_paint_bodywork2_bodywork.jpg",
      "glass_up.png"
    ]
  },
  {
    id: "1980_procar_jones_27",
    name: "#27 Alan Jones \xB7 Procar \u201980",
    swatch: ["#f8f8f8", "#782828"],
    files: [
      "bmw_m1_paint_bodywork2_bodywork.jpg",
      "glass_up.png"
    ]
  },
  {
    id: "1980_procar_lafitte_26",
    name: "#26 Jacques Laffite \xB7 Procar \u201980",
    swatch: ["#f8f8f8", "#78b808"],
    files: [
      "bmw_m1_paint_bodywork2_bodywork.jpg",
      "glass_up.png"
    ]
  },
  {
    id: "1980_procar_lammers_99",
    name: "#99 Jan Lammers \xB7 Procar \u201980",
    swatch: ["#f8f8f8", "#c8c8c8"],
    files: [
      "bmw_m1_paint_bodywork2_bodywork.jpg",
      "glass_up.png"
    ]
  },
  {
    id: "1980_procar_manhalter_45",
    name: "#45 Sepp Manhalter \xB7 Procar \u201980",
    swatch: ["#c80808", "#180808"],
    files: [
      "bmw_m1_paint_bodywork2_bodywork.jpg",
      "glass_up.png"
    ]
  },
  {
    id: "1980_procar_mueller_66",
    name: "#66 Siggi M\xFCller \xB7 Procar \u201980",
    swatch: ["#f8f8f8", "#989898"],
    files: [
      "bmw_m1_paint_bodywork2_bodywork.jpg",
      "glass_up.png",
      "tyre_d_2.jpg"
    ]
  },
  {
    id: "1980_procar_nussbaumer_91",
    name: "#91 Walter Nussbaumer \xB7 Procar \u201980",
    swatch: ["#f8f8f8", "#989898"],
    files: [
      "bmw_m1_paint_bodywork2_bodywork.jpg",
      "glass_up.png",
      "tyre_d_2.jpg"
    ]
  },
  {
    id: "1980_procar_quester_77",
    name: "#77 Dieter Quester \xB7 Procar \u201980",
    swatch: ["#f8f8f8", "#086848"],
    files: [
      "bmw_m1_paint_bodywork2_bodywork.jpg",
      "glass_up.png",
      "tyre_d_2.jpg"
    ]
  },
  {
    id: "1980_procar_schuetz_41",
    name: "#41 Wolfgang Sch\xFCtz \xB7 Procar \u201980",
    swatch: ["#181818", "#585858"],
    files: [
      "bmw_m1_paint_bodywork2_bodywork.jpg",
      "glass_up.png",
      "tyre_d_2.jpg"
    ]
  },
  {
    id: "1980_procar_sigalla_69",
    name: "#69 Massimo Sigala \xB7 Procar \u201980",
    swatch: ["#f8f8f8", "#181818"],
    files: [
      "bmw_m1_paint_bodywork2_bodywork.jpg",
      "glass_up.png",
      "tyre_d_2.jpg"
    ]
  },
  {
    id: "1980_procar_stuck_40",
    name: "#40 Hans-Joachim Stuck \xB7 Procar \u201980",
    swatch: ["#f8f8f8", "#181818"],
    files: [
      "bmw_m1_paint_bodywork2_bodywork.jpg",
      "glass_up.png",
      "tyre_d_2.jpg"
    ]
  },
  {
    id: "1980_procar_surer_90",
    name: "#90 Marc Surer \xB7 Procar \u201980",
    swatch: ["#58b8f8", "#f8f8e8"],
    files: [
      "bmw_m1_paint_bodywork2_bodywork.jpg",
      "glass_up.png",
      "tyre_d_2.jpg"
    ]
  },
  {
    id: "1980_procar_winkelhock_55",
    name: "#55 Manfred Winkelhock \xB7 Procar \u201980",
    swatch: ["#181818", "#888888"],
    files: [
      "bmw_m1_paint_bodywork2_bodywork.jpg",
      "glass_up.png",
      "tyre_d_2.jpg"
    ]
  },
  {
    id: "1981_drm_bayern",
    name: "#87 Prince Leopold of Bavaria \xB7 DRM \u201981",
    swatch: ["#0878f8", "#080818"],
    files: [
      "bmw_m1_paint_bodywork2_bodywork.jpg",
      "bmw_m1_sw_vehicles_basic_vehiclebasic.jpg",
      "glass_up.png",
      "tyre_d_2.jpg"
    ]
  },
  {
    id: "1981_drm_henzler",
    name: "#76 Helmut Henzler \xB7 DRM \u201981",
    swatch: ["#e80818", "#180808"],
    files: [
      "bmw_m1_paint_bodywork2_bodywork.jpg",
      "bmw_m1_sw_vehicles_basic_vehiclebasic.jpg",
      "glass_up.png"
    ]
  },
  {
    id: "1981_drm_stuck",
    name: "#2 Hans-Joachim Stuck \xB7 DRM \u201981",
    swatch: ["#f8f8f8", "#080818"],
    files: [
      "bmw_m1_paint_bodywork2_bodywork.jpg",
      "bmw_m1_sw_vehicles_basic_vehiclebasic.jpg",
      "glass_up.png",
      "tyre_d_2.jpg"
    ]
  },
  {
    id: "1982_drm_dquester",
    name: "#4 Dieter Quester \xB7 DRM \u201982",
    swatch: ["#084898", "#081838"],
    files: [
      "bmw_m1_paint_bodywork2_bodywork.jpg",
      "bmw_m1_sw_vehicles_basic_vehiclebasic.jpg",
      "glass_up.png",
      "tyre_d_2.jpg"
    ]
  },
  {
    id: "1982_drm_juergensen",
    name: "#7 Hans Christian J\xFCrgensen \xB7 DRM \u201982",
    swatch: ["#f8f8f8", "#181818"],
    files: [
      "bmw_m1_paint_bodywork2_bodywork.jpg",
      "bmw_m1_sw_vehicles_basic_vehiclebasic.jpg",
      "glass_up.png"
    ]
  },
  {
    id: "1982_drm_koenig",
    name: "#1 Kurt K\xF6nig \xB7 DRM \u201982",
    swatch: ["#f84808", "#180808"],
    files: [
      "bmw_m1_paint_bodywork2_bodywork.jpg",
      "bmw_m1_sw_vehicles_basic_vehiclebasic.jpg",
      "glass_up.png",
      "tyre_d_2.jpg"
    ]
  },
  {
    id: "1982_drm_quester",
    name: "#4 Dieter Quester \xB7 DRM \u201982",
    swatch: ["#e8e8e8", "#a80828"],
    files: [
      "bmw_m1_paint_bodywork2_bodywork.jpg",
      "bmw_m1_sw_vehicles_basic_vehiclebasic.jpg",
      "glass_up.png",
      "tyre_d_2.jpg"
    ]
  },
  {
    id: "1983_drm_grohs",
    name: "#3 Harald Grohs \xB7 DRM \u201983",
    swatch: ["#989898", "#f8f8f8"],
    files: [
      "bmw_m1_paint_bodywork2_bodywork.jpg",
      "bmw_m1_sw_vehicles_basic_vehiclebasic.jpg",
      "glass_up.png",
      "tyre_d_2.jpg"
    ]
  },
  {
    id: "1983_drm_lenz",
    name: "#40 Helmut Lenz \xB7 DRM \u201983",
    swatch: ["#080808", "#c8c8c8"],
    files: [
      "bmw_m1_paint_bodywork2_bodywork.jpg",
      "bmw_m1_sw_vehicles_basic_vehiclebasic.jpg",
      "glass_up.png",
      "tyre_d_2.jpg"
    ]
  },
  {
    id: "1983_drm_quester",
    name: "#12 Dieter Quester \xB7 DRM \u201983",
    swatch: ["#f8e8a8", "#c8b888"],
    files: [
      "bmw_m1_paint_bodywork2_bodywork.jpg",
      "bmw_m1_sw_vehicles_basic_vehiclebasic.jpg",
      "glass_up.png",
      "tyre_d_2.jpg"
    ]
  },
  {
    id: "1984_drm_goering",
    name: "#23 Rolf G\xF6ring \xB7 DRM \u201984",
    swatch: ["#f8f8f8", "#181818"],
    files: [
      "bmw_m1_paint_bodywork2_bodywork.jpg",
      "bmw_m1_sw_vehicles_basic_vehiclebasic.jpg",
      "glass_up.png",
      "tyre_d_2.jpg"
    ]
  },
  {
    id: "1984_drm_manthey",
    name: "#111 Olaf Manthey \xB7 DRM \u201984",
    swatch: ["#080818", "#f8f8f8"],
    files: [
      "bmw_m1_paint_bodywork2_bodywork.jpg",
      "bmw_m1_sw_vehicles_basic_vehiclebasic.jpg",
      "glass_up.png"
    ]
  },
  {
    id: "76_warhol",
    name: "#76 Andy Warhol Art Car \xB7 Le Mans \u201979",
    swatch: ["#a80808", "#280808"],
    files: [
      "bmw_m1_paint_bodywork2_bodywork.jpg",
      "bmw_m1_sw_vehicles_basic_vehiclebasic.jpg",
      "glass_up.png",
      "tyre_d_2.jpg"
    ]
  },
  {
    id: "80_martini",
    name: "#80 Martini Racing",
    swatch: ["#e8e8e8", "#181818"],
    files: [
      "bmw_m1_paint_bodywork2_bodywork.jpg",
      "bmw_m1_sw_vehicles_basic_vehiclebasic.jpg",
      "glass_up.png",
      "tyre_d_2.jpg"
    ]
  },
  {
    id: "999_sc",
    name: "Procar Safety Car",
    swatch: ["#181818", "#787878"],
    files: [
      "bmw_m1_paint_bodywork2_bodywork.jpg",
      "bmw_m1_sw_vehicles_basic_vehiclebasic.jpg",
      "glass_up.png",
      "rim.jpg",
      "tyre_d_2.jpg"
    ]
  },
  {
    id: "vln_ah_racing_bmw_m1",
    name: "#606 AH Racing \xB7 VLN",
    swatch: ["#f80808", "#f8f8f8"],
    files: [
      "bmw_m1_paint_bodywork2_bodywork.jpg",
      "bmw_m1_sw_vehicles_basic_vehiclebasic.jpg",
      "glass_up.png",
      "tyre_d_2.jpg"
    ]
  }
];
var VW_SCIROCCO_SKINS = [
  {
    id: "mars_red",
    name: "Mars Red",
    swatch: ["#982838", "#581818"],
    files: []
  },
  {
    id: "alpine_white",
    name: "Alpine White",
    swatch: ["#e8e8d8", "#989888"],
    files: [
      "carpaint.jpg",
      "ext_glass.png",
      "ext_plastic.jpg",
      "plate_d.jpg",
      "rim_chrome.jpg"
    ]
  },
  {
    id: "black_04i",
    name: "Black 04i",
    swatch: ["#101010", "#101010"],
    files: [
      "carpaint.jpg",
      "plate_d.jpg",
      "rim_chrome.jpg"
    ]
  },
  {
    id: "brasil_brown_metallic",
    name: "Brasil Brown Metallic",
    swatch: ["#683828", "#180808"],
    files: [
      "carpaint.jpg",
      "ext_glass.png",
      "plate_d.jpg",
      "rim_chrome.jpg"
    ]
  },
  {
    id: "colibri_green_metallic",
    name: "Colibri Green Metallic",
    swatch: ["#283838", "#080808"],
    files: [
      "carpaint.jpg",
      "ext_glass.png",
      "plate_d.jpg",
      "rim_chrome.jpg"
    ]
  },
  {
    id: "diamond_silver_metallic",
    name: "Diamond Silver Metallic",
    swatch: ["#a8a8b8", "#686878"],
    files: [
      "carpaint.jpg",
      "ext_glass.png",
      "plate_d.jpg",
      "rim_chrome.jpg"
    ]
  },
  {
    id: "florida_blue",
    name: "Florida Blue",
    swatch: ["#7898b8", "#486878"],
    files: [
      "carpaint.jpg",
      "ext_glass.png",
      "plate_d.jpg",
      "rim_chrome.jpg"
    ]
  },
  {
    id: "indiana_red_metallic",
    name: "Indiana Red Metallic",
    swatch: ["#783838", "#c85858"],
    files: [
      "carpaint.jpg",
      "ext_glass.png",
      "plate_d.jpg",
      "rim_chrome.jpg"
    ]
  },
  {
    id: "l90e",
    name: "Alpin White",
    swatch: ["#c8c8b8", "#888878"],
    files: [
      "carpaint.jpg",
      "ext_glass.png",
      "plate_d.jpg",
      "rim_chrome.jpg"
    ]
  },
  {
    id: "l97a",
    name: "Diamantsilber Metallic",
    swatch: ["#686868", "#989898"],
    files: [
      "carpaint.jpg",
      "plate_d.jpg",
      "rim_chrome.jpg"
    ]
  },
  {
    id: "la3a",
    name: "Marsrot",
    swatch: ["#b81818", "#180808"],
    files: [
      "carpaint.jpg",
      "ext_glass.png",
      "plate_d.jpg",
      "rim_chrome.jpg"
    ]
  },
  {
    id: "la5u",
    name: "Royalblau Metallic",
    swatch: ["#081828", "#081828"],
    files: [
      "carpaint.jpg",
      "plate_d.jpg",
      "rim_chrome.jpg"
    ]
  },
  {
    id: "la5y",
    name: "Heliosblau Metallic",
    swatch: ["#285868", "#4888a8"],
    files: [
      "carpaint.jpg",
      "ext_glass.png",
      "plate_d.jpg",
      "rim_chrome.jpg"
    ]
  },
  {
    id: "la7u",
    name: "Perlgrau Metallic",
    swatch: ["#888888", "#585858"],
    files: [
      "carpaint.jpg",
      "plate_d.jpg",
      "rim_chrome.jpg"
    ]
  },
  {
    id: "la8y",
    name: "Bronzegrau Metallic",
    swatch: ["#484838", "#786868"],
    files: [
      "carpaint.jpg",
      "ext_glass.png",
      "plate_d.jpg",
      "rim_chrome.jpg"
    ]
  },
  {
    id: "la9v",
    name: "Brilliantschwarz Metallic",
    swatch: ["#101010", "#101010"],
    files: [
      "carpaint.jpg",
      "plate_d.jpg",
      "rim_chrome.jpg"
    ]
  },
  {
    id: "lb7v",
    name: "Anthrazit Metallic",
    swatch: ["#282828", "#282828"],
    files: [
      "carpaint.jpg",
      "ext_glass.png",
      "plate_d.jpg",
      "rim_chrome.jpg"
    ]
  },
  {
    id: "lc6v",
    name: "Gr\xFCn Perleffect",
    swatch: ["#184828", "#080808"],
    files: [
      "carpaint.jpg",
      "plate_d.jpg",
      "rim_chrome.jpg"
    ]
  },
  {
    id: "ld7v",
    name: "Silbergrau Metallic",
    swatch: ["#788888", "#585858"],
    files: [
      "carpaint.jpg",
      "ext_glass.png",
      "plate_d.jpg",
      "rim_chrome.jpg"
    ]
  },
  {
    id: "lk1a",
    name: "Lagosgelb",
    swatch: ["#e8a808", "#986808"],
    files: [
      "carpaint.jpg",
      "ext_glass.png",
      "plate_d.jpg",
      "rim_chrome.jpg"
    ]
  },
  {
    id: "lk3a",
    name: "Paprikarot",
    swatch: ["#581818", "#080808"],
    files: [
      "carpaint.jpg",
      "ext_glass.png",
      "plate_d.jpg",
      "rim_chrome.jpg"
    ]
  },
  {
    id: "lk4y",
    name: "Violett Metallic",
    swatch: ["#282848", "#080818"],
    files: [
      "carpaint.jpg",
      "plate_d.jpg",
      "rim_chrome.jpg"
    ]
  },
  {
    id: "lk5t",
    name: "Inkablau Metallic",
    swatch: ["#182838", "#182838"],
    files: [
      "carpaint.jpg",
      "ext_glass.png",
      "plate_d.jpg",
      "rim_chrome.jpg"
    ]
  },
  {
    id: "lk5v",
    name: "Cirrus Metallic",
    swatch: ["#485858", "#181818"],
    files: [
      "carpaint.jpg",
      "plate_d.jpg",
      "rim_chrome.jpg"
    ]
  },
  {
    id: "lk5y",
    name: "Cosmos Metallic",
    swatch: ["#586868", "#88a8a8"],
    files: [
      "carpaint.jpg",
      "ext_glass.png",
      "plate_d.jpg",
      "rim_chrome.jpg"
    ]
  },
  {
    id: "lk6t",
    name: "Madison T\xFCrkis Metallic",
    swatch: ["#486868", "#78a8a8"],
    files: [
      "carpaint.jpg",
      "plate_d.jpg",
      "rim_chrome.jpg"
    ]
  },
  {
    id: "lk7v",
    name: "Felsgrau Metallic",
    swatch: ["#586868", "#181818"],
    files: [
      "carpaint.jpg",
      "ext_glass.png",
      "plate_d.jpg",
      "rim_chrome.jpg"
    ]
  },
  {
    id: "lk8y",
    name: "Havanabraun",
    swatch: ["#483828", "#181808"],
    files: [
      "carpaint.jpg",
      "plate_d.jpg",
      "rim_chrome.jpg"
    ]
  },
  {
    id: "lp7y",
    name: "Flashsilber Metallic",
    swatch: ["#b8c8c8", "#687878"],
    files: [
      "carpaint.jpg",
      "ext_glass.png",
      "plate_d.jpg",
      "rim_chrome.jpg"
    ]
  },
  {
    id: "ly3d",
    name: "Tornadorot",
    swatch: ["#781808", "#180808"],
    files: [
      "carpaint.jpg",
      "plate_d.jpg",
      "rim_chrome.jpg"
    ]
  },
  {
    id: "ly5v",
    name: "Saphir Metallic",
    swatch: ["#182838", "#182838"],
    files: [
      "carpaint.jpg",
      "ext_glass.png",
      "plate_d.jpg",
      "rim_chrome.jpg"
    ]
  },
  {
    id: "lemon_yellow",
    name: "Lemon Yellow",
    swatch: ["#989818", "#d8d828"],
    files: [
      "carpaint.jpg",
      "ext_glass.png",
      "plate_d.jpg",
      "rim_chrome.jpg"
    ]
  },
  {
    id: "m8m8",
    name: "Irishgr\xFCn",
    swatch: ["#182818", "#182818"],
    files: [
      "carpaint.jpg",
      "ext_glass.png",
      "plate_d.jpg",
      "rim_chrome.jpg"
    ]
  },
  {
    id: "nepal_orange",
    name: "Nepal Orange",
    swatch: ["#c85828", "#883818"],
    files: [
      "carpaint.jpg",
      "ext_glass.png",
      "plate_d.jpg",
      "rim_chrome.jpg"
    ]
  },
  {
    id: "pearl_metallic",
    name: "Pearl Metallic",
    swatch: ["#987868", "#584838"],
    files: [
      "carpaint.jpg",
      "ext_glass.png",
      "plate_d.jpg",
      "rim_chrome.jpg"
    ]
  },
  {
    id: "platinum_metallic",
    name: "Platinum Metallic",
    swatch: ["#c8c8c8", "#787878"],
    files: [
      "carpaint.jpg",
      "ext_glass.png",
      "plate_d.jpg",
      "rim_chrome.jpg"
    ]
  },
  {
    id: "river_blue_metallic",
    name: "River Blue Metallic",
    swatch: ["#486868", "#78a8a8"],
    files: [
      "carpaint.jpg",
      "ext_glass.png",
      "plate_d.jpg",
      "rim_chrome.jpg"
    ]
  },
  {
    id: "viper_green",
    name: "Viper Green",
    swatch: ["#688848", "#384828"],
    files: [
      "carpaint.jpg",
      "ext_glass.png",
      "plate_d.jpg",
      "rim_chrome.jpg"
    ]
  }
];
var PORSCHE_934_RSR_SKINS = [
  {
    id: "drm_200_miles_nuernberg_6",
    name: "#6 Bob Wollek \xB7 DRM Norisring \u201976",
    swatch: ["#086868", "#181818"],
    files: []
  },
  {
    id: "24hdm76_blaton_70",
    name: "#70 Jean Blaton \xB7 Le Mans \u201976",
    swatch: ["#a8a8a8", "#181818"],
    files: [
      "ext_carpaint.jpg",
      "ext_glass.jpg",
      "ext_glass.png",
      "int_glass.png"
    ]
  },
  {
    id: "24hdm76_haldi_69",
    name: "#69 Claude Haldi \xB7 Le Mans \u201976",
    swatch: ["#181818", "#a8a8a8"],
    files: [
      "ext_carpaint.jpg",
      "ext_glass.jpg",
      "ext_glass.png",
      "int_glass.png"
    ]
  },
  {
    id: "24hdm76_pironi_65",
    name: "#65 Didier Pironi \xB7 Le Mans \u201976",
    swatch: ["#a8a8a8", "#181818"],
    files: [
      "ext_carpaint.jpg",
      "int_glass.png"
    ]
  },
  {
    id: "24hdm76_striebig_54",
    name: "#54 Hubert Striebig \xB7 Le Mans \u201976",
    swatch: ["#880818", "#181818"],
    files: [
      "ext_carpaint.jpg",
      "ext_glass.jpg",
      "ext_glass.png",
      "int_glass.png"
    ]
  },
  {
    id: "24hdm76_zbinden_58",
    name: "#58 Peter Zbinden \xB7 Le Mans \u201976",
    swatch: ["#a80808", "#181818"],
    files: [
      "ext_carpaint.jpg",
      "ext_glass.jpg",
      "ext_glass.png",
      "int_glass.png"
    ]
  },
  {
    id: "24hdm77_baturone_55",
    name: "#55 Eugenio Baturone \xB7 Le Mans \u201977",
    swatch: ["#a8a8a8", "#181818"],
    files: [
      "ext_carpaint.jpg",
      "ext_glass.jpg",
      "ext_glass.png",
      "int_glass.png"
    ]
  },
  {
    id: "24hdm77_grandet_56",
    name: "#56 Cyril Grandet \xB7 Le Mans \u201977",
    swatch: ["#181818", "#a80808"],
    files: [
      "ext_carpaint.jpg",
      "ext_glass.jpg",
      "ext_glass.png",
      "int_glass.png"
    ]
  },
  {
    id: "24hdm77_ortega_57",
    name: "#57 Guillermo Ortega \xB7 Le Mans \u201977",
    swatch: ["#a80808", "#181818"],
    files: [
      "ext_carpaint.jpg",
      "ext_glass.jpg",
      "ext_glass.png",
      "int_glass.png"
    ]
  },
  {
    id: "24hdm77_servanin_59",
    name: "#59 Fran\xE7ois Servanin \xB7 Le Mans \u201977",
    swatch: ["#a80808", "#181818"],
    files: [
      "ext_carpaint.jpg",
      "ext_glass.jpg",
      "ext_glass.png",
      "int_glass.png"
    ]
  },
  {
    id: "24hdm77_wollek_58",
    name: "#58 Bob Wollek \xB7 Le Mans \u201977",
    swatch: ["#181818", "#a8a8a8"],
    files: [
      "ext_carpaint.jpg",
      "ext_glass.jpg",
      "ext_glass.png",
      "int_glass.png"
    ]
  },
  {
    id: "24hdm78_bourdillat_64",
    name: "#64 Georges Bourdillat \xB7 Le Mans \u201978",
    swatch: ["#181818", "#584818"],
    files: [
      "ext_carpaint.jpg",
      "ext_glass.jpg",
      "ext_glass.png",
      "int_glass.png"
    ]
  },
  {
    id: "24hdm78_ravenel_69",
    name: "#69 Jean-Louis Ravenel \xB7 Le Mans \u201978",
    swatch: ["#181818", "#a80808"],
    files: [
      "ext_carpaint.jpg",
      "ext_glass.jpg",
      "ext_glass.png",
      "int_glass.png"
    ]
  },
  {
    id: "24hdm79_bernard_86",
    name: "#86 Alain-Michel Bernard \xB7 Le Mans \u201979",
    swatch: ["#989898", "#181818"],
    files: [
      "ext_carpaint.jpg",
      "ext_glass.jpg",
      "ext_glass.png",
      "int_glass.png"
    ]
  },
  {
    id: "24hdm79_mueller_82",
    name: "#82 Herbert M\xFCller \xB7 Le Mans \u201979",
    swatch: ["#181818", "#a8a8a8"],
    files: [
      "ext_carpaint.jpg",
      "ext_glass.jpg",
      "ext_glass.png",
      "int_glass.png"
    ]
  },
  {
    id: "24hdm79_salam_87",
    name: "#87 Bernard Salam \xB7 Le Mans \u201979",
    swatch: ["#181818", "#b80818"],
    files: [
      "ext_carpaint.jpg",
      "ext_glass.jpg",
      "ext_glass.png",
      "int_glass.png"
    ]
  },
  {
    id: "24hdm79_verney_84",
    name: "#84 Anny-Charlotte Verney \xB7 Le Mans \u201979",
    swatch: ["#888888", "#181818"],
    files: [
      "ext_carpaint.jpg",
      "ext_glass.jpg",
      "ext_glass.png",
      "int_glass.png"
    ]
  },
  {
    id: "24hdm80_almeras_94",
    name: "#94 Jacques Alm\xE9ras \xB7 Le Mans \u201980",
    swatch: ["#880808", "#181818"],
    files: [
      "ext_carpaint.jpg",
      "ext_glass.jpg",
      "ext_glass.png",
      "int_glass.png"
    ]
  },
  {
    id: "24hdm80_bourdillat_90",
    name: "#90 Georges Bourdillat \xB7 Le Mans \u201980",
    swatch: ["#181818", "#884888"],
    files: [
      "ext_carpaint.jpg",
      "ext_glass.jpg",
      "ext_glass.png",
      "int_glass.png"
    ]
  },
  {
    id: "24hdm80_bussi_91",
    name: "#91 Christian Bussi \xB7 Le Mans \u201980",
    swatch: ["#181818", "#a8a8a8"],
    files: [
      "ext_carpaint.jpg",
      "ext_glass.jpg",
      "ext_glass.png",
      "int_glass.png"
    ]
  },
  {
    id: "24hdm81_perrier_70",
    name: "#70 Thierry Perrier \xB7 Le Mans \u201981",
    swatch: ["#b86878", "#181818"],
    files: [
      "ext_carpaint.jpg",
      "ext_glass.jpg",
      "ext_glass.png",
      "int_glass.png"
    ]
  },
  {
    id: "51_300km_nurb_76_heze",
    name: "#51 Toine Hezemans \xB7 N\xFCrburgring \u201976",
    swatch: ["#a80808", "#181818"],
    files: [
      "ext_carpaint.jpg",
      "ext_glass.jpg",
      "ext_glass.png",
      "int_glass.png"
    ]
  },
  {
    id: "52_300km_nurb_76_schenken",
    name: "#52 Tim Schenken \xB7 N\xFCrburgring \u201976",
    swatch: ["#a8a8a8", "#181818"],
    files: [
      "ext_carpaint.jpg",
      "ext_glass.jpg",
      "ext_glass.png",
      "int_glass.png"
    ]
  },
  {
    id: "53_300km_nurb_76_kelleners",
    name: "#53 Helmut Kelleners \xB7 N\xFCrburgring \u201976",
    swatch: ["#b83808", "#181818"],
    files: [
      "cinture.jpg",
      "ext_carpaint.jpg",
      "ext_glass.jpg",
      "ext_glass.png",
      "int_glass.png"
    ]
  },
  {
    id: "53_300km_nurb_sindel",
    name: "#55 Eberhard Sindel \xB7 N\xFCrburgring \u201976",
    swatch: ["#a8a8a8", "#181818"],
    files: [
      "ext_carpaint.jpg",
      "ext_glass.jpg",
      "ext_glass.png",
      "int_glass.png"
    ]
  },
  {
    id: "6hsilverstone77_bourdillat_9",
    name: "#9 Vittorio Brambilla \xB7 Silverstone \u201977",
    swatch: ["#a80808", "#181818"],
    files: [
      "ext_carpaint.jpg",
      "ext_glass.jpg",
      "ext_glass.png",
      "int_glass.png"
    ]
  },
  {
    id: "6hsilverstone78_sindel_25",
    name: "#25 Eberhard Sindel \xB7 Silverstone \u201978",
    swatch: ["#084888", "#181818"],
    files: [
      "ext_carpaint.jpg",
      "ext_glass.jpg",
      "ext_glass.png",
      "int_glass.png"
    ]
  },
  {
    id: "european_gt_championship1976",
    name: "#6 Bob Wollek \xB7 European GT Norisring \u201976",
    swatch: ["#a8a8a8", "#181818"],
    files: [
      "ext_carpaint.jpg",
      "ext_glass.jpg",
      "ext_glass.png",
      "int_glass.png"
    ]
  },
  {
    id: "imsa_100_miles_atlanta_ongais_0",
    name: "#0 Danny Ongais \xB7 Road Atlanta \u201977",
    swatch: ["#181818", "#986878"],
    files: [
      "ext_carpaint.jpg",
      "ext_glass.jpg",
      "ext_glass.png",
      "int_glass.png"
    ]
  },
  {
    id: "imsa_100_miles_portland_vincentz_32",
    name: "#32 Chester Vincentz \xB7 Portland \u201979",
    swatch: ["#a80808", "#181818"],
    files: [
      "ext_carpaint.jpg",
      "ext_glass.jpg",
      "ext_glass.png",
      "int_glass.png"
    ]
  },
  {
    id: "imsa_250_miles_daytona_busby_61",
    name: "#61 Jim Busby \xB7 Daytona \u201976",
    swatch: ["#a8a8a8", "#181818"],
    files: [
      "ext_carpaint.jpg",
      "ext_glass.jpg",
      "ext_glass.png",
      "int_glass.png"
    ]
  },
  {
    id: "tdfa_1977_almeras_167",
    name: "#167 Jacques Alm\xE9ras \xB7 Tour de France \u201977",
    swatch: ["#a8a8a8", "#181818"],
    files: [
      "ext_carpaint.jpg",
      "ext_glass.jpg",
      "ext_glass.png",
      "int_glass.png"
    ]
  },
  {
    id: "trans-am76_follmer_16",
    name: "#16 George Follmer \xB7 Trans-Am \u201976",
    swatch: ["#a8a8a8", "#181818"],
    files: [
      "ext_carpaint.jpg",
      "ext_glass.jpg",
      "ext_glass.png",
      "int_glass.png"
    ]
  },
  {
    id: "trans-am76_holbert_14",
    name: "#14 Al Holbert \xB7 Trans-Am \u201976",
    swatch: ["#080848", "#a89808"],
    files: [
      "ext_carpaint.jpg",
      "ext_glass.jpg",
      "ext_glass.png",
      "int_glass.png"
    ]
  }
];

// src/lib/cars/chaparral-skins.ts
var CHAPARRAL_2D_SKINS = [
  {
    id: "7_nurb_1000_1966",
    name: "#7 Phil Hill / Jo Bonnier \xB7 N\xFCrburgring 1000 km \u201966",
    swatch: ["#f8f8e8", "#989898"],
    files: []
  },
  {
    id: "2_spa_1966",
    name: "#2 Jim Hall / Phil Hill \xB7 Spa 1000 km \u201966",
    swatch: ["#f8f8e8", "#989898"],
    files: ["ext_main_body.jpg"]
  },
  {
    id: "9_le_mans_1966",
    name: "#9 Phil Hill / Jo Bonnier \xB7 Le Mans \u201966",
    swatch: ["#f8f8e8", "#989898"],
    files: ["ext_licence_plate.jpg", "ext_main_body.jpg"]
  },
  {
    id: "11_sebring_1966",
    name: "#11 Hap Sharp / Jim Hall \xB7 Sebring 12 Hours \u201966",
    swatch: ["#f8f8e8", "#181818"],
    files: ["ext_licence_plate.jpg", "ext_main_body.jpg", "int_labels_gauges.png"],
    variant: "sebring"
  },
  {
    id: "12_sebring_1966",
    name: "#12 Jo Bonnier / Phil Hill \xB7 Sebring 12 Hours \u201966",
    swatch: ["#f8f8e8", "#989898"],
    files: ["ext_licence_plate.jpg", "ext_main_body.jpg"],
    variant: "sebring"
  },
  {
    id: "65_daytona_1966",
    name: "#65 Jo Bonnier / Phil Hill \xB7 Daytona 24 Hours \u201966",
    swatch: ["#f8f8e8", "#989898"],
    files: ["ext_licence_plate.jpg", "ext_main_body.jpg"],
    variant: "sebring"
  }
];
var CHAPARRAL_2D_67_SKINS = [
  {
    id: "14_daytona_1967",
    name: "#14 Bob Johnson / Bruce Jennings \xB7 Daytona 24 Hours \u201967",
    swatch: ["#f8f8e8", "#989898"],
    files: []
  },
  {
    id: "5_sebring_1967",
    name: "#5 Bob Johnson / Bruce Jennings \xB7 Sebring 12 Hours \u201967",
    swatch: ["#f8f8e8", "#181818"],
    files: ["ext_main_body.jpg"],
    variant: "sebring"
  }
];

// src/lib/cars/f1-2007-skins.ts
var f12007BodyUrl = (team) => `/cars/f1-2007/model/f1-2007-${team}.glb`;
var F1_2007_SKINS = [
  // Ferrari F2007
  {
    id: "ferrari-raikkonen",
    name: "#6 Eino Lahtinen \xB7 Rossa Corse",
    swatch: ["#c8102e", "#f2f2f2"],
    sound: f12007Sound("ferrari"),
    files: []
  },
  {
    id: "ferrari-massa",
    name: "#5 Tiago Moraes \xB7 Rossa Corse",
    swatch: ["#c8102e", "#f2f2f2"],
    sound: f12007Sound("ferrari"),
    files: ["t_cam1.jpg", "wccarbody.jpg", "wcextra0.jpg", "wcextra1.jpg", "driver_helmet.jpg", "driver_helmet2.jpg"]
  },
  {
    id: "ferrari-massa-early",
    name: "#5 Tiago Moraes \xB7 Rossa Corse, early season",
    swatch: ["#c8102e", "#f2f2f2"],
    sound: f12007Sound("ferrari"),
    variant: "early",
    files: ["t_cam1.jpg", "wcextra5.jpg", "wcextra6.jpg", "wcextra7.jpg", "driver_helmet.jpg", "driver_helmet2.jpg"]
  },
  {
    id: "ferrari-raikkonen-early",
    name: "#6 Eino Lahtinen \xB7 Rossa Corse, early season",
    swatch: ["#c8102e", "#f2f2f2"],
    sound: f12007Sound("ferrari"),
    variant: "early",
    files: []
  },
  // McLaren MP4-22
  {
    id: "mclaren-alonso",
    name: "#1 Iker Salvatierra \xB7 Argento",
    swatch: ["#b8bcc2", "#141414", "#d8232a"],
    modelUrl: f12007BodyUrl("mclaren"),
    sound: f12007Sound("mclaren"),
    useModelPaint: true,
    files: []
  },
  {
    id: "mclaren-hamilton",
    name: "#2 Jordan Ashworth \xB7 Argento",
    swatch: ["#b8bcc2", "#141414", "#d8232a"],
    modelUrl: f12007BodyUrl("mclaren"),
    sound: f12007Sound("mclaren"),
    files: ["t_cam1.jpg", "wccarbody.jpg", "wcextra0.jpg", "wcextra1.jpg", "driver_helmet.jpg", "driver_helmet2.jpg"]
  },
  // Renault R27
  {
    id: "renault-fisichella",
    name: "#3 Marco Benedetti \xB7 \xC9quipe Solaire",
    swatch: ["#f27f1b", "#1c3f94"],
    modelUrl: f12007BodyUrl("renault"),
    sound: f12007Sound("renault"),
    useModelPaint: true,
    files: []
  },
  {
    id: "renault-kovalainen",
    name: "#4 Aleksi Rautio \xB7 \xC9quipe Solaire",
    swatch: ["#f27f1b", "#1c3f94"],
    modelUrl: f12007BodyUrl("renault"),
    sound: f12007Sound("renault"),
    files: ["t_cam1.jpg", "wccarbody.jpg", "driver_helmet.jpg", "driver_helmet2.jpg"]
  },
  // Honda RA107
  {
    id: "honda-button",
    name: "#7 Oliver Penrose \xB7 Terra GP",
    swatch: ["#1f4e8c", "#4e8f3a"],
    modelUrl: f12007BodyUrl("honda"),
    sound: f12007Sound("honda"),
    useModelPaint: true,
    files: []
  },
  {
    id: "honda-barrichello",
    name: "#8 Caio Ventura \xB7 Terra GP",
    swatch: ["#1f4e8c", "#4e8f3a"],
    modelUrl: f12007BodyUrl("honda"),
    sound: f12007Sound("honda"),
    files: ["honda_07extra4.jpg", "wccarbody.jpg", "wcextra0.jpg", "wcextra1.jpg", "driver_helmet.jpg", "driver_helmet2.jpg"]
  },
  // BMW Sauber F1.07
  {
    id: "bmw-sauber-heidfeld",
    name: "#9 Lukas Brenner \xB7 Alpen Motorsport",
    swatch: ["#f2f2f2", "#1e4fa0"],
    modelUrl: f12007BodyUrl("bmw-sauber"),
    sound: f12007Sound("bmw-sauber"),
    useModelPaint: true,
    files: []
  },
  {
    id: "bmw-sauber-kubica",
    name: "#10 Tomasz Wierzba \xB7 Alpen Motorsport",
    swatch: ["#f2f2f2", "#1e4fa0"],
    modelUrl: f12007BodyUrl("bmw-sauber"),
    sound: f12007Sound("bmw-sauber"),
    files: ["t_cam1.jpg", "wccarbody.jpg", "driver_helmet.jpg", "driver_helmet2.jpg"]
  },
  {
    id: "bmw-sauber-vettel",
    name: "#10 Felix Hartwig \xB7 Alpen Motorsport, United States GP",
    swatch: ["#f2f2f2", "#1e4fa0"],
    modelUrl: f12007BodyUrl("bmw-sauber"),
    sound: f12007Sound("bmw-sauber"),
    files: ["t_cam1.jpg", "wccarbody.jpg", "wcextra0.jpg", "wcextra1.jpg", "wcwing.jpg", "driver_helmet.jpg", "driver_helmet2.jpg"]
  },
  // Toyota TF107
  {
    id: "toyota-rschumacher",
    name: "#11 Dominik Albrecht \xB7 Kaze Racing",
    swatch: ["#f2f2f2", "#d0021b"],
    modelUrl: f12007BodyUrl("toyota"),
    sound: f12007Sound("toyota"),
    files: ["t_cam1.jpg", "wccarbody.jpg", "wcextra0.jpg", "wcextra1.jpg", "driver_helmet.jpg", "driver_helmet2.jpg"]
  },
  {
    id: "toyota-trulli",
    name: "#12 Fabio Castellani \xB7 Kaze Racing",
    swatch: ["#f2f2f2", "#d0021b"],
    modelUrl: f12007BodyUrl("toyota"),
    sound: f12007Sound("toyota"),
    useModelPaint: true,
    files: []
  },
  // Red Bull RB3
  {
    id: "red-bull-coulthard",
    name: "#14 Ewan MacLeod \xB7 Torrent Racing",
    swatch: ["#1c2a55", "#d8232a", "#f5c400"],
    modelUrl: f12007BodyUrl("red-bull"),
    sound: f12007Sound("red-bull"),
    useModelPaint: true,
    files: []
  },
  {
    id: "red-bull-webber",
    name: "#15 Liam Kincaid \xB7 Torrent Racing",
    swatch: ["#1c2a55", "#d8232a", "#f5c400"],
    modelUrl: f12007BodyUrl("red-bull"),
    sound: f12007Sound("red-bull"),
    files: ["red_bull_14extra4.jpg", "wccarbody.jpg", "driver_helmet.jpg", "driver_helmet2.jpg"]
  },
  // Williams FW29
  {
    id: "williams-rosberg",
    name: "#16 Niklas Varga \xB7 Albion Racing",
    swatch: ["#1d2a5a", "#f2f2f2"],
    modelUrl: f12007BodyUrl("williams"),
    sound: f12007Sound("williams"),
    useModelPaint: true,
    files: []
  },
  {
    id: "williams-wurz",
    name: "#17 Matthias Egger \xB7 Albion Racing",
    swatch: ["#1d2a5a", "#f2f2f2"],
    modelUrl: f12007BodyUrl("williams"),
    sound: f12007Sound("williams"),
    files: ["t_cam1.jpg", "wccarbody.jpg", "driver_helmet.jpg", "driver_helmet2.jpg"]
  },
  // Toro Rosso STR2
  {
    id: "toro-rosso-liuzzi",
    name: "#18 Simone Rinaldi \xB7 Vento Racing",
    swatch: ["#1c2552", "#c8102e"],
    modelUrl: f12007BodyUrl("toro-rosso"),
    sound: f12007Sound("toro-rosso"),
    useModelPaint: true,
    files: []
  },
  {
    id: "toro-rosso-speed",
    name: "#19 Tyler Bramwell \xB7 Vento Racing",
    swatch: ["#1c2552", "#c8102e"],
    modelUrl: f12007BodyUrl("toro-rosso"),
    sound: f12007Sound("toro-rosso"),
    files: ["t_cam1.jpg", "wccarbody.jpg", "driver_helmet.jpg", "driver_helmet2.jpg"]
  },
  {
    id: "toro-rosso-vettel",
    name: "#19 Felix Hartwig \xB7 Vento Racing",
    swatch: ["#1c2552", "#c8102e"],
    modelUrl: f12007BodyUrl("toro-rosso"),
    sound: f12007Sound("toro-rosso"),
    files: ["t_cam1.jpg", "wccarbody.jpg", "driver_helmet.jpg", "driver_helmet2.jpg"]
  },
  // Spyker F8-VII
  {
    id: "spyker-sutil",
    name: "#20 Daniel Kessler \xB7 Lowland Racing",
    swatch: ["#f07a1a", "#b8bcc2"],
    modelUrl: f12007BodyUrl("spyker"),
    sound: f12007Sound("spyker"),
    useModelPaint: true,
    files: []
  },
  {
    id: "spyker-albers",
    name: "#21 Pieter van Damme \xB7 Lowland Racing",
    swatch: ["#f07a1a", "#b8bcc2"],
    modelUrl: f12007BodyUrl("spyker"),
    sound: f12007Sound("spyker"),
    files: ["t_cam1.jpg", "wccarbody.jpg", "driver_helmet.jpg", "driver_helmet2.jpg"]
  },
  // Super Aguri SA07
  {
    id: "super-aguri-sato",
    name: "#22 Kenji Mori \xB7 Hinode Racing",
    swatch: ["#f2f2f2", "#d0021b"],
    modelUrl: f12007BodyUrl("super-aguri"),
    sound: f12007Sound("super-aguri"),
    useModelPaint: true,
    files: []
  },
  {
    id: "super-aguri-davidson",
    name: "#23 Harry Wexford \xB7 Hinode Racing",
    swatch: ["#f2f2f2", "#d0021b"],
    modelUrl: f12007BodyUrl("super-aguri"),
    sound: f12007Sound("super-aguri"),
    files: ["t_cam1.jpg", "wccarbody.jpg", "driver_helmet.jpg", "driver_helmet2.jpg"]
  }
];

// src/lib/cars/gt3-skins.ts
var AMG_GT3_SKINS = [
  {
    id: "verstappen_3",
    name: "#3 Verstappen Racing",
    swatch: ["#0d1c45", "#dc143c", "#f6c915"],
    useModelPaint: true
  },
  {
    id: "amg_mamba_48",
    name: "#48 Mamba Racing",
    swatch: ["#e8cc00", "#007c36", "#111318"],
    procedural: "amg_mamba_48"
  },
  {
    id: "amg_iron_lynx_61",
    name: "#61 Iron Lynx (WEC)",
    swatch: ["#11141a", "#b0ea00", "#eef3f8"],
    procedural: "amg_iron_lynx_61"
  },
  {
    id: "amg_iron_lynx_79",
    name: "#79 Iron Lynx Cobalt",
    swatch: ["#0042b0", "#10141d", "#29ccf5"],
    procedural: "amg_iron_lynx_79"
  },
  {
    id: "amg_getspeed_17",
    name: "#17 GetSpeed Performance",
    swatch: ["#f2f5f9", "#131720", "#e11d2e"],
    procedural: "amg_getspeed_17"
  },
  {
    id: "amg_gruppem_99",
    name: "#99 GruppeM Racing",
    swatch: ["#dde4ec", "#d60024", "#0d2042"],
    procedural: "amg_gruppem_99"
  },
  {
    id: "amg_express_75",
    name: "#75 75 Express",
    swatch: ["#ff5a00", "#0e1117", "#f5c542"],
    procedural: "amg_express_75"
  },
  {
    id: "amg_silver_arrow_00",
    name: "#00 Affalterbach Works",
    swatch: ["#c7d0da", "#10141a", "#00d4be"],
    procedural: "amg_silver_arrow_00"
  }
];
var BMW_M4_GT3_SKINS = [
  {
    id: "bmw_verstappen_33",
    name: "#33 Verstappen Racing",
    swatch: ["#0d1c45", "#dc143c", "#f6c915"],
    procedural: "bmw_verstappen_33"
  },
  {
    id: "bmw_wrt_32",
    name: "#32 Team WRT Works",
    swatch: ["#f3f6fa", "#009fe3", "#e11d2e"],
    procedural: "bmw_wrt_32"
  },
  {
    id: "bmw_wrt_46",
    name: '#46 WRT "Il Dottore"',
    swatch: ["#0b2363", "#d8ec00", "#f4f7fb"],
    procedural: "bmw_wrt_46"
  },
  {
    id: "bmw_rowe_98",
    name: "#98 ROWE Racing",
    swatch: ["#13161d", "#f2f5f9", "#f2cf00"],
    procedural: "bmw_rowe_98"
  },
  {
    id: "bmw_schubert_11",
    name: "#11 Schubert Motorsport",
    swatch: ["#f5f7fa", "#008f36", "#13171f"],
    procedural: "bmw_schubert_11"
  },
  {
    id: "bmw_paul_miller_1",
    name: "#1 Paul Miller Racing",
    swatch: ["#f6f8fb", "#008e42", "#004da8"],
    procedural: "bmw_paul_miller_1"
  },
  {
    id: "bmw_turner_96",
    name: "#96 Turner Motorsport",
    swatch: ["#ebb800", "#003fa8", "#f8fafc"],
    procedural: "bmw_turner_96"
  },
  {
    id: "bmw_stealth_25",
    name: "#25 Factory Carbon Stealth",
    swatch: ["#14171d", "#2c333f", "#009fe3"],
    useModelPaint: true
  }
];
var BMW_M6_GT3_SKINS = [
  {
    id: "m6",
    name: "Test car",
    swatch: ["#383838", "#989898"],
    files: [],
    variant: "m6"
  },
  {
    id: "m6_endu",
    name: "Test car \xB7 endurance",
    swatch: ["#383838", "#989898"],
    files: ["int_decal_dash.png"],
    variant: "endu"
  }
];
var PORSCHE_911_RSR_SKINS = [
  {
    id: "2017_91_porsche_gt_team_lm24",
    name: "2017 #91 Porsche GT Team LM24",
    swatch: ["#d8d8e8", "#081818"],
    files: [],
    variant: "lm24"
  },
  {
    id: "2017_92_porsche_gt_team_lm24",
    name: "2017 #92 Porsche GT Team LM24",
    swatch: ["#d8d8e8", "#181818"],
    files: ["ext_banner.png", "sidelightnumber.png", "vehicle_exterior_mm_ext.jpg"],
    variant: "lm24"
  },
  {
    id: "2018_56_team_project_1_lm24",
    name: "2018 #56 Team Project 1 LM24",
    swatch: ["#181818", "#f8c808"],
    files: ["ext_banner.png", "ext_rim.jpg", "glass_and_lights_front.png", "sidelightnumber.png", "tyre_d.jpg", "vehicle_exterior_mm_ext.jpg"],
    variant: "lm24"
  },
  {
    id: "2018_56_team_project_1_wec",
    name: "2018 #56 Team Project 1 WEC",
    swatch: ["#f8c808", "#181818"],
    files: ["ext_banner.png", "ext_rim.jpg", "glass_and_lights_front.png", "sidelightnumber.png", "tyre_d.jpg", "vehicle_exterior_mm_ext.jpg"]
  },
  {
    id: "2018_77_dempsey-proton_competition_lm24",
    name: "2018 #77 Dempsey-Proton Competition LM24",
    swatch: ["#181818", "#68b8d8"],
    files: ["ext_banner.png", "ext_carbon.jpg", "ext_carbon_heatshield.jpg", "ext_rim.jpg", "glass_and_lights_front.png", "sidelightnumber.png", "tyre_d.jpg", "vehicle_exterior_mm_ext.jpg"],
    variant: "lm24"
  },
  {
    id: "2018_77_dempsey-proton_competition_wec",
    name: "2018 #77 Dempsey-Proton Competition WEC",
    swatch: ["#181818", "#68b8d8"],
    files: ["ext_banner.png", "ext_carbon.jpg", "ext_carbon_heatshield.jpg", "ext_rim.jpg", "glass_and_lights_front.png", "sidelightnumber.png", "tyre_d.jpg", "vehicle_exterior_mm_ext.jpg"]
  },
  {
    id: "2018_77_proton_competition_elms",
    name: "2018 #77 Proton Competition ELMS",
    swatch: ["#383838", "#080808"],
    files: ["ext_banner.png", "ext_carbon.jpg", "ext_carbon_heatshield.jpg", "ext_rim.jpg", "glass_and_lights_front.png", "sidelightnumber.png", "tyre_d.jpg", "vehicle_exterior_mm_ext.jpg"]
  },
  {
    id: "2018_80_ebimotors_elms",
    name: "2018 #80 Ebimotors ELMS",
    swatch: ["#080818", "#d8b858"],
    files: ["ext_banner.png", "ext_rim.jpg", "glass_and_lights_front.png", "sidelightnumber.png", "tyre_d.jpg", "vehicle_exterior_mm_ext.jpg"]
  },
  {
    id: "2018_80_ebimotors_lm24",
    name: "2018 #80 Ebimotors LM24",
    swatch: ["#080818", "#d8b858"],
    files: ["ext_banner.png", "ext_rim.jpg", "glass_and_lights_front.png", "sidelightnumber.png", "tyre_d.jpg", "vehicle_exterior_mm_ext.jpg"],
    variant: "lm24"
  },
  {
    id: "2018_86_gulf_racing_elms",
    name: "2018 #86 Gulf Racing ELMS",
    swatch: ["#a8c8f8", "#f86818"],
    files: ["ext_banner.png", "ext_carbon.jpg", "ext_carbon_heatshield.jpg", "ext_rim.jpg", "glass_and_lights_front.png", "sidelightnumber.png", "tyre_d.jpg", "vehicle_exterior_mm_ext.jpg"]
  },
  {
    id: "2018_86_gulf_racing_lm24",
    name: "2018 #86 Gulf Racing LM24",
    swatch: ["#a8c8f8", "#080818"],
    files: ["ext_banner.png", "ext_rim.jpg", "glass_and_lights_front.png", "sidelightnumber.png", "tyre_d.jpg", "vehicle_exterior_mm_ext.jpg"],
    variant: "lm24"
  },
  {
    id: "2018_86_gulf_racing_wec",
    name: "2018 #86 Gulf Racing WEC",
    swatch: ["#a8c8f8", "#586888"],
    files: ["ext_banner.png", "ext_rim.jpg", "glass_and_lights_front.png", "sidelightnumber.png", "tyre_d.jpg", "vehicle_exterior_mm_ext.jpg"]
  },
  {
    id: "2018_88_dempsey-proton_competition_lm24",
    name: "2018 #88 Dempsey-Proton Competition LM24",
    swatch: ["#181818", "#585858"],
    files: ["ext_banner.png", "ext_carbon.jpg", "ext_carbon_heatshield.jpg", "ext_rim.jpg", "glass_and_lights_front.png", "sidelightnumber.png", "tyre_d.jpg", "vehicle_exterior_mm_ext.jpg"],
    variant: "lm24"
  },
  {
    id: "2018_88_dempsey-proton_competition_wec",
    name: "2018 #88 Dempsey-Proton Competition WEC",
    swatch: ["#181818", "#585858"],
    files: ["ext_banner.png", "ext_carbon.jpg", "ext_carbon_heatshield.jpg", "ext_rim.jpg", "glass_and_lights_front.png", "sidelightnumber.png", "tyre_d.jpg", "vehicle_exterior_mm_ext.jpg"]
  },
  {
    id: "2018_88_proton_competition_elms",
    name: "2018 #88 Proton Competition ELMS",
    swatch: ["#383838", "#f8f8f8"],
    files: ["ext_banner.png", "ext_carbon.jpg", "ext_carbon_heatshield.jpg", "ext_rim.jpg", "glass_and_lights_front.png", "sidelightnumber.png", "tyre_d.jpg", "vehicle_exterior_mm_ext.jpg"]
  },
  {
    id: "2018_91_porsche_gt_team_lm24",
    name: "2018 #91 Porsche GT Team LM24",
    swatch: ["#f8f8f8", "#181848"],
    files: ["ext_banner.png", "ext_rim.jpg", "glass_and_lights_front.png", "sidelightnumber.png", "vehicle_exterior_mm_ext.jpg"],
    variant: "lm24"
  },
  {
    id: "2018_91_porsche_gt_team_wec",
    name: "2018 #91 Porsche GT Team WEC",
    swatch: ["#d8d8e8", "#181818"],
    files: ["ext_banner.png", "ext_rim.jpg", "glass_and_lights_front.png", "sidelightnumber.png", "tyre_d.jpg", "vehicle_exterior_mm_ext.jpg"]
  },
  {
    id: "2018_92_porsche_gt_team_lm24",
    name: "2018 #92 Porsche GT Team LM24",
    swatch: ["#d89898", "#684848"],
    files: ["ext_banner.png", "glass_and_lights_front.png", "sidelightnumber.png", "vehicle_exterior_mm_ext.jpg"],
    variant: "lm24"
  },
  {
    id: "2018_92_porsche_gt_team_wec",
    name: "2018 #92 Porsche GT Team WEC",
    swatch: ["#d8d8e8", "#181818"],
    files: ["ext_banner.png", "ext_rim.jpg", "glass_and_lights_front.png", "sidelightnumber.png", "tyre_d.jpg", "vehicle_exterior_mm_ext.jpg"]
  },
  {
    id: "2018_93_porsche_gt_team_lm24",
    name: "2018 #93 Porsche GT Team LM24",
    swatch: ["#d8d8e8", "#181818"],
    files: ["ext_banner.png", "ext_rim.jpg", "glass_and_lights_front.png", "sidelightnumber.png", "tyre_d.jpg", "vehicle_exterior_mm_ext.jpg"],
    variant: "lm24"
  },
  {
    id: "2018_94_porsche_gt_team_lm24",
    name: "2018 #94 Porsche GT Team LM24",
    swatch: ["#d8d8e8", "#181818"],
    files: ["ext_banner.png", "ext_rim.jpg", "glass_and_lights_front.png", "sidelightnumber.png", "tyre_d.jpg", "vehicle_exterior_mm_ext.jpg"],
    variant: "lm24"
  },
  {
    id: "2018_99_proton_competition_lm24",
    name: "2018 #99 Proton Competition LM24",
    swatch: ["#18b818", "#282828"],
    files: ["ext_banner.png", "ext_rim.jpg", "glass_and_lights_front.png", "sidelightnumber.png", "tyre_d.jpg", "vehicle_exterior_mm_ext.jpg"],
    variant: "lm24"
  },
  {
    id: "2019_56_team_project_1_elms",
    name: "2019 #56 Team Project 1 ELMS",
    swatch: ["#181818", "#585818"],
    files: ["ext_carbon.jpg", "ext_carbon_heatshield.jpg", "ext_rim.jpg", "glass_and_lights_front.png", "sidelightnumber.png", "tyre_d.jpg", "vehicle_exterior_mm_ext.jpg"]
  },
  {
    id: "2019_56_team_project_1_lm24",
    name: "2019 #56 Team Project 1 LM24",
    swatch: ["#181818", "#682808"],
    files: ["ext_banner.png", "ext_rim.jpg", "glass_and_lights_front.png", "sidelightnumber.png", "tyre_d.jpg", "vehicle_exterior_mm_ext.jpg"],
    variant: "lm24"
  },
  {
    id: "2019_77_dempsey-proton_competition_elms",
    name: "2019 #77 Dempsey-Proton Competition ELMS",
    swatch: ["#a8a8b8", "#181818"],
    files: ["ext_banner.png", "ext_carbon.jpg", "ext_carbon_heatshield.jpg", "ext_rim.jpg", "glass_and_lights_front.png", "sidelightnumber.png", "tyre_d.jpg", "vehicle_exterior_mm_ext.jpg"]
  },
  {
    id: "2019_77_dempsey-proton_competition_lm24",
    name: "2019 #77 Dempsey-Proton Competition LM24",
    swatch: ["#181818", "#68b8d8"],
    files: ["ext_banner.png", "ext_carbon.jpg", "ext_carbon_heatshield.jpg", "ext_rim.jpg", "glass_and_lights_front.png", "sidelightnumber.png", "tyre_d.jpg", "vehicle_exterior_mm_ext.jpg"],
    variant: "lm24"
  },
  {
    id: "2019_78_proton_competition_lm24",
    name: "2019 #78 Proton Competition LM24",
    swatch: ["#080818", "#f8f8f8"],
    files: ["ext_banner.png", "ext_carbon.jpg", "ext_carbon_heatshield.jpg", "ext_rim.jpg", "glass_and_lights_front.png", "sidelightnumber.png", "tyre_d.jpg", "vehicle_exterior_mm_ext.jpg"],
    variant: "lm24"
  },
  {
    id: "2019_80_ebimotors_elms",
    name: "2019 #80 Ebimotors ELMS",
    swatch: ["#081838", "#b89848"],
    files: ["ext_banner.png", "ext_carbon.jpg", "ext_carbon_heatshield.jpg", "ext_rim.jpg", "glass_and_lights_front.png", "sidelightnumber.png", "tyre_d.jpg", "vehicle_exterior_mm_ext.jpg"]
  },
  {
    id: "2019_86_gulf_racing_lm24",
    name: "2019 #86 Gulf Racing LM24",
    swatch: ["#a8c8f8", "#080818"],
    files: ["ext_banner.png", "ext_rim.jpg", "glass_and_lights_front.png", "sidelightnumber.png", "tyre_d.jpg", "vehicle_exterior_mm_ext.jpg"],
    variant: "lm24"
  },
  {
    id: "2019_88_dempsey-proton_competition_lm24",
    name: "2019 #88 Dempsey-Proton Competition LM24",
    swatch: ["#181818", "#585858"],
    files: ["ext_banner.png", "ext_carbon.jpg", "ext_carbon_heatshield.jpg", "ext_rim.jpg", "glass_and_lights_front.png", "sidelightnumber.png", "tyre_d.jpg", "vehicle_exterior_mm_ext.jpg"],
    variant: "lm24"
  },
  {
    id: "2019_88_proton_competition_elms",
    name: "2019 #88 Proton Competition ELMS",
    swatch: ["#0888c8", "#181848"],
    files: ["ext_banner.png", "ext_carbon.jpg", "ext_carbon_heatshield.jpg", "ext_rim.jpg", "glass_and_lights_front.png", "sidelightnumber.png", "tyre_d.jpg", "vehicle_exterior_mm_ext.jpg"]
  },
  {
    id: "2019_91_porsche_gt_team_lm24",
    name: "2019 #91 Porsche GT Team LM24",
    swatch: ["#d8d8e8", "#181818"],
    files: ["ext_banner.png", "ext_rim.jpg", "glass_and_lights_front.png", "sidelightnumber.png", "tyre_d.jpg", "vehicle_exterior_mm_ext.jpg"],
    variant: "lm24"
  },
  {
    id: "2019_92_porsche_gt_team_lm24",
    name: "2019 #92 Porsche GT Team LM24",
    swatch: ["#d8d8e8", "#181818"],
    files: ["ext_banner.png", "ext_rim.jpg", "glass_and_lights_front.png", "sidelightnumber.png", "tyre_d.jpg", "vehicle_exterior_mm_ext.jpg"],
    variant: "lm24"
  },
  {
    id: "2019_93_porsche_gt_team_lm24",
    name: "2019 #93 Porsche GT Team LM24",
    swatch: ["#e8e8f8", "#181818"],
    files: ["ext_banner.png", "ext_carbon.jpg", "ext_carbon_heatshield.jpg", "ext_rim.jpg", "glass_and_lights_front.png", "sidelightnumber.png", "tyre_d.jpg", "vehicle_exterior_mm_ext.jpg"],
    variant: "lm24"
  },
  {
    id: "2019_94_porsche_gt_team_lm24",
    name: "2019 #94 Porsche GT Team LM24",
    swatch: ["#181818", "#787878"],
    files: ["ext_banner.png", "ext_carbon.jpg", "ext_carbon_heatshield.jpg", "ext_rim.jpg", "glass_and_lights_front.png", "sidelightnumber.png", "tyre_d.jpg", "vehicle_exterior_mm_ext.jpg"],
    variant: "lm24"
  },
  {
    id: "2020_56_team_project_1_lm24",
    name: "2020 #56 Team Project 1 LM24",
    swatch: ["#f8f8f8", "#c8c8d8"],
    files: ["ext_banner.png", "ext_carbon.jpg", "ext_carbon_heatshield.jpg", "ext_rim.jpg", "glass_and_lights_front.png", "sidelightnumber.png", "tyre_d.jpg", "vehicle_exterior_mm_ext.jpg"],
    variant: "lm24"
  },
  {
    id: "2020_56_team_project_1_wec",
    name: "2020 #56 Team Project 1 WEC",
    swatch: ["#f8c808", "#181818"],
    files: ["ext_banner.png", "ext_carbon.jpg", "ext_carbon_heatshield.jpg", "ext_rim.jpg", "glass_and_lights_front.png", "sidelightnumber.png", "tyre_d.jpg", "vehicle_exterior_mm_ext.jpg"]
  },
  {
    id: "2020_57_team_project_1_lm24",
    name: "2020 #57 Team Project 1 LM24",
    swatch: ["#683888", "#381848"],
    files: ["ext_banner.png", "ext_rim.jpg", "glass_and_lights_front.png", "sidelightnumber.png", "tyre_d.jpg", "vehicle_exterior_mm_ext.jpg"],
    variant: "lm24"
  },
  {
    id: "2020_57_team_project_1_wec",
    name: "2020 #57 Team Project 1 WEC",
    swatch: ["#f8c808", "#181818"],
    files: ["ext_banner.png", "ext_carbon.jpg", "ext_carbon_heatshield.jpg", "ext_rim.jpg", "glass_and_lights_front.png", "sidelightnumber.png", "tyre_d.jpg", "vehicle_exterior_mm_ext.jpg"]
  },
  {
    id: "2020_77_dempsey-proton_competition_lm24",
    name: "2020 #77 Dempsey-Proton Competition LM24",
    swatch: ["#68b8d8", "#181818"],
    files: ["ext_banner.png", "ext_carbon.jpg", "ext_carbon_heatshield.jpg", "ext_rim.jpg", "glass_and_lights_front.png", "sidelightnumber.png", "tyre_d.jpg", "vehicle_exterior_mm_ext.jpg"],
    variant: "lm24"
  },
  {
    id: "2020_77_dempsey-proton_competition_wec",
    name: "2020 #77 Dempsey-Proton Competition WEC",
    swatch: ["#68b8d8", "#181818"],
    files: ["ext_banner.png", "ext_carbon.jpg", "ext_carbon_heatshield.jpg", "ext_rim.jpg", "glass_and_lights_front.png", "sidelightnumber.png", "tyre_d.jpg", "vehicle_exterior_mm_ext.jpg"]
  },
  {
    id: "2020_77_proton_competition_elms",
    name: "2020 #77 Proton Competition ELMS",
    swatch: ["#080818", "#484858"],
    files: ["ext_banner.png", "ext_carbon.jpg", "ext_carbon_heatshield.jpg", "ext_rim.jpg", "glass_and_lights_front.png", "sidelightnumber.png", "tyre_d.jpg", "vehicle_exterior_mm_ext.jpg"]
  },
  {
    id: "2020_78_proton_competition_lm24",
    name: "2020 #78 Proton Competition LM24",
    swatch: ["#0888c8", "#181848"],
    files: ["ext_banner.png", "ext_carbon.jpg", "ext_carbon_heatshield.jpg", "ext_rim.jpg", "glass_and_lights_front.png", "sidelightnumber.png", "tyre_d.jpg", "vehicle_exterior_mm_ext.jpg"],
    variant: "lm24"
  },
  {
    id: "2020_78_proton_competition_wec",
    name: "2020 #78 Proton Competition WEC",
    swatch: ["#080818", "#f8f8f8"],
    files: ["ext_banner.png", "ext_carbon.jpg", "ext_carbon_heatshield.jpg", "ext_rim.jpg", "glass_and_lights_front.png", "sidelightnumber.png", "tyre_d.jpg", "vehicle_exterior_mm_ext.jpg"]
  },
  {
    id: "2020_86_gulf_racing_elms",
    name: "2020 #86 Gulf Racing ELMS",
    swatch: ["#181818", "#682808"],
    files: ["ext_banner.png", "ext_rim.jpg", "glass_and_lights_front.png", "sidelightnumber.png", "tyre_d.jpg", "vehicle_exterior_mm_ext.jpg"]
  },
  {
    id: "2020_86_gulf_racing_lm24",
    name: "2020 #86 Gulf Racing LM24",
    swatch: ["#180818", "#682808"],
    files: ["ext_banner.png", "ext_rim.jpg", "glass_and_lights_front.png", "sidelightnumber.png", "tyre_d.jpg", "vehicle_exterior_mm_ext.jpg"],
    variant: "lm24"
  },
  {
    id: "2020_86_gulf_racing_wec",
    name: "2020 #86 Gulf Racing WEC",
    swatch: ["#181818", "#682808"],
    files: ["ext_banner.png", "ext_rim.jpg", "glass_and_lights_front.png", "sidelightnumber.png", "tyre_d.jpg", "vehicle_exterior_mm_ext.jpg"]
  },
  {
    id: "2020_88_dempsey_proton_competition_lm24",
    name: "2020 #88 Dempsey-Proton Competition LM24",
    swatch: ["#181818", "#585858"],
    files: ["ext_banner.png", "ext_carbon.jpg", "ext_carbon_heatshield.jpg", "ext_rim.jpg", "glass_and_lights_front.png", "sidelightnumber.png", "tyre_d.jpg", "vehicle_exterior_mm_ext.jpg"],
    variant: "lm24"
  },
  {
    id: "2020_88_dempsey_proton_competition_wec",
    name: "2020 #88 Dempsey-Proton Competition WEC",
    swatch: ["#181818", "#585858"],
    files: ["ext_banner.png", "ext_carbon.jpg", "ext_carbon_heatshield.jpg", "ext_rim.jpg", "glass_and_lights_front.png", "sidelightnumber.png", "tyre_d.jpg", "vehicle_exterior_mm_ext.jpg"]
  },
  {
    id: "2020_89_team_project_1_lm24",
    name: "2020 #89 Team Project 1 LM24",
    swatch: ["#181818", "#f8c808"],
    files: ["ext_banner.png", "ext_rim.jpg", "glass_and_lights_front.png", "sidelightnumber.png", "tyre_d.jpg", "vehicle_exterior_mm_ext.jpg"],
    variant: "lm24"
  },
  {
    id: "2020_93_proton_competition_elms",
    name: "2020 #93 Proton Competition ELMS",
    swatch: ["#081818", "#089858"],
    files: ["ext_banner.png", "ext_carbon.jpg", "ext_carbon_heatshield.jpg", "ext_rim.jpg", "glass_and_lights_front.png", "sidelightnumber.png", "tyre_d.jpg", "vehicle_exterior_mm_ext.jpg"]
  },
  {
    id: "2020_99_dempsey_proton_competition_lm24",
    name: "2020 #99 Dempsey-Proton Competition LM24",
    swatch: ["#484858", "#181818"],
    files: ["ext_banner.png", "ext_carbon.jpg", "ext_carbon_heatshield.jpg", "ext_rim.jpg", "glass_and_lights_front.png", "sidelightnumber.png", "tyre_d.jpg", "vehicle_exterior_mm_ext.jpg"],
    variant: "lm24"
  }
];
var FERRARI_488_GTE_SKINS = [
  { id: "2018_51_af_corse_wec", name: "2018 #51 AF Corse WEC", swatch: ["#980808", "#181818"], files: [], variant: "wec" },
  { id: "2018_71_af_corse_wec", name: "2018 #71 AF Corse WEC", swatch: ["#980808", "#181818"], files: ["vehicle_exterior_mm_ext.jpg"], variant: "wec" },
  { id: "2019_51_luzich_racing_elms", name: "2019 #51 Luzich Racing ELMS", swatch: ["#181818", "#a80808"], files: ["ext_glass_sponsor.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"], variant: "wec" },
  { id: "2019_55_spirit_of_race_elms", name: "2019 #55 Spirit of Race ELMS", swatch: ["#081818", "#f8f8f8"], files: ["ext_glass_sponsor.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"], variant: "wec" },
  { id: "2019_60_kessel_racing_elms", name: "2019 #60 Kessel Racing ELMS", swatch: ["#181818", "#0848a8"], files: ["ext_glass_sponsor.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"], variant: "wec" },
  { id: "2019_66_jmw_motorsport_elms", name: "2019 #66 JMW Motorsport ELMS", swatch: ["#e8b808", "#181818"], files: ["ext_glass_sponsor.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"], variant: "wec" },
  { id: "2019_83_kessel_racing_elms", name: "2019 #83 Kessel Racing ELMS", swatch: ["#0848a8", "#082858"], files: ["ext_glass_sponsor.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"], variant: "wec" },
  { id: "2020_51_af_corse_elms", name: "2020 #51 AF Corse ELMS", swatch: ["#980808", "#181818"], files: ["ext_glass_sponsor.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"], variant: "wec" },
  { id: "2020_51_af_corse_wec", name: "2020 #51 AF Corse WEC", swatch: ["#980808", "#181818"], files: ["ext_glass_sponsor.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"], variant: "wec" },
  { id: "2020_54_af_corse_elms", name: "2020 #54 AF Corse ELMS", swatch: ["#c8c8d8", "#181818"], files: ["ext_glass_sponsor.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"], variant: "wec" },
  { id: "2020_54_af_corse_wec", name: "2020 #54 AF Corse WEC", swatch: ["#a8a8b8", "#181818"], files: ["ext_glass_sponsor.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"], variant: "wec" },
  { id: "2020_55_spirit_of_race_elms", name: "2020 #55 Spirit of Race ELMS", swatch: ["#081818", "#f8f8f8"], files: ["ext_glass_sponsor.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"], variant: "wec" },
  { id: "2020_60_iron_lynx_elms", name: "2020 #60 Iron Lynx ELMS", swatch: ["#181818", "#787808"], files: ["ext_glass_sponsor.jpg", "int_occ_metal_carpaint.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"], variant: "wec" },
  { id: "2020_62_red_river_sport_wec", name: "2020 #62 Red River Sport WEC", swatch: ["#680818", "#f8f8f8"], files: ["ext_glass_sponsor.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"], variant: "wec" },
  { id: "2020_66_jmw_motorsport_elms", name: "2020 #66 JMW Motorsport ELMS", swatch: ["#e8c808", "#181818"], files: ["ext_glass_sponsor.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"], variant: "wec" },
  { id: "2020_70_mr_racing_wec", name: "2020 #70 MR Racing WEC", swatch: ["#181818", "#d8d8e8"], files: ["ext_glass_sponsor.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"], variant: "wec" },
  { id: "2020_71_af_corse_wec", name: "2020 #71 AF Corse WEC", swatch: ["#980808", "#181818"], files: ["ext_glass_sponsor.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"], variant: "wec" },
  { id: "2020_74_kessel_racing_elms", name: "2020 #74 Kessel Racing ELMS", swatch: ["#f8f8f8", "#d82818"], files: ["ext_glass_sponsor.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"], variant: "wec" },
  { id: "2020_83_af_corse_wec", name: "2020 #83 AF Corse WEC", swatch: ["#f8f8f8", "#181818"], files: ["ext_glass_sponsor.jpg", "glass_rear.png", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"], variant: "wec" },
  { id: "2020_83_iron_lynx_elms", name: "2020 #83 Iron Lynx ELMS", swatch: ["#c80848", "#181818"], files: ["ext_glass_sponsor.jpg", "int_occ_metal_carpaint.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"], variant: "wec" },
  { id: "2020_88_af_corse_elms", name: "2020 #88 AF Corse ELMS", swatch: ["#f8f8f8", "#181818"], files: ["ext_glass_sponsor.jpg", "glass_rear.png", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"], variant: "wec" },
  { id: "2021_388_rinaldi_racing_wec", name: "2021 #388 Rinaldi Racing WEC", swatch: ["#f80808", "#181818"], files: ["ext_cbn.jpg", "ext_glass_sponsor.jpg", "ext_rims.jpg", "vehicle_exterior_mm_ext.jpg", "wc_team_body1_fl.jpg", "wheel_b.jpg"] },
  { id: "2021_47_cetilar_racing_wec", name: "2021 #47 Cetilar Racing WEC", swatch: ["#082888", "#080818"], files: ["ext_glass_sponsor.jpg", "int_occ_metal_carpaint.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2021_51_af_corse_wec", name: "2021 #51 AF Corse WEC", swatch: ["#e80808", "#181818"], files: ["ext_glass_sponsor.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2021_52_af_corse_wec", name: "2021 #52 AF Corse WEC", swatch: ["#e80808", "#181818"], files: ["ext_glass_sponsor.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2021_54_af_corse_wec", name: "2021 #54 AF Corse WEC", swatch: ["#a8a8b8", "#181818"], files: ["ext_glass_sponsor.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2021_55_spirit_of_race_elms", name: "2021 #55 Spirit of Race ELMS", swatch: ["#f8f8f8", "#081818"], files: ["ext_glass_sponsor.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2021_57_kessel_racing_wec", name: "2021 #57 Kessel Racing WEC", swatch: ["#d8d808", "#181818"], files: ["ext_glass_sponsor.jpg", "ext_rims.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2021_60_iron_lynx_elms", name: "2021 #60 Iron Lynx ELMS", swatch: ["#f8f808", "#181818"], files: ["ext_glass_sponsor.jpg", "int_occ_metal_carpaint.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2021_60_iron_lynx_wec", name: "2021 #60 Iron Lynx WEC", swatch: ["#f8f808", "#181818"], files: ["ext_glass_sponsor.jpg", "int_occ_metal_carpaint.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2021_61_af_corse_elms", name: "2021 #61 AF Corse ELMS", swatch: ["#e80808", "#181818"], files: ["ext_glass_sponsor.jpg", "int_occ_metal_carpaint.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2021_61_af_corse_wec", name: "2021 #61 AF Corse WEC", swatch: ["#e80808", "#181818"], files: ["ext_glass_sponsor.jpg", "int_occ_metal_carpaint.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2021_66_jmw_motorsport_elms", name: "2021 #66 JMW Motorsport ELMS", swatch: ["#181818", "#e8c808"], files: ["ext_glass_sponsor.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2021_71_inception_racing_wec", name: "2021 #71 Inception Racing WEC", swatch: ["#e80808", "#181818"], files: ["ext_glass_sponsor.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2021_80_iron_lynx_elms", name: "2021 #80 Iron Lynx ELMS", swatch: ["#f8f8f8", "#181818"], files: ["ext_glass_sponsor.jpg", "int_occ_metal_carpaint.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2021_83_af_corse_wec", name: "2021 #83 AF Corse WEC", swatch: ["#989898", "#181818"], files: ["ext_glass_sponsor.jpg", "glass_rear.png", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2021_83_iron_lynx_elms", name: "2021 #83 Iron Lynx ELMS", swatch: ["#181818", "#e80878"], files: ["ext_glass_sponsor.jpg", "int_occ_metal_carpaint.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2021_85_iron_lynx_wec", name: "2021 #85 Iron Lynx WEC", swatch: ["#181818", "#e80878"], files: ["ext_glass_sponsor.jpg", "int_occ_metal_carpaint.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2021_88_af_corse_elms", name: "2021 #88 AF Corse ELMS", swatch: ["#989898", "#484848"], files: ["ext_glass_sponsor.jpg", "glass_rear.png", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2022_21_af_corse_wec", name: "2022 #21 AF Corse WEC", swatch: ["#e80808", "#181818"], files: ["ext_glass_sponsor.jpg", "int_occ_metal_carpaint.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2022_21_af_corse_wec_bahrein", name: "2022 #21 AF Corse WEC Bahrain", swatch: ["#e80808", "#181818"], files: ["ext_glass_sponsor.jpg", "int_occ_metal_carpaint.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2022_21_af_corse_wec_spa", name: "2022 #21 AF Corse WEC Spa", swatch: ["#e80808", "#181818"], files: ["ext_glass_sponsor.jpg", "int_occ_metal_carpaint.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2022_21_af_corse_wec_sebring", name: "2022 #21 AF Corse WEC Sebring", swatch: ["#e80808", "#181818"], files: ["ext_glass_sponsor.jpg", "int_occ_metal_carpaint.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2022_32_rinaldi_racing_elms", name: "2022 #32 Rinaldi Racing ELMS", swatch: ["#f80808", "#181818"], files: ["ext_cbn.jpg", "ext_glass_sponsor.jpg", "ext_rims.jpg", "vehicle_exterior_mm_ext.jpg", "wc_team_body1_fl.jpg", "wheel_b.jpg"] },
  { id: "2022_33_rinaldi_racing_elms", name: "2022 #33 Rinaldi Racing ELMS", swatch: ["#e80808", "#181818"], files: ["ext_glass_sponsor.jpg", "ext_rims.jpg", "glass_rear.png", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2022_51_af_corse_wec", name: "2022 #51 AF Corse WEC", swatch: ["#e80808", "#181818"], files: ["int_occ_metal_carpaint.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2022_52_af_corse_wec", name: "2022 #52 AF Corse WEC", swatch: ["#e80808", "#181818"], files: ["ext_glass_sponsor.jpg", "int_occ_metal_carpaint.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2022_54_af_corse_wec", name: "2022 #54 AF Corse WEC", swatch: ["#a8a8b8", "#181818"], files: ["ext_glass_sponsor.jpg", "int_occ_metal_carpaint.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2022_55_spirit_of_race_elms", name: "2022 #55 Spirit of Race ELMS", swatch: ["#081818", "#f8f8f8"], files: ["ext_glass_sponsor.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2022_57_kessel_racing_elms", name: "2022 #57 Kessel Racing ELMS", swatch: ["#e8f808", "#181818"], files: ["ext_glass_sponsor.jpg", "ext_rims.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2022_60_iron_lynx_elms", name: "2022 #60 Iron Lynx ELMS", swatch: ["#e8e808", "#181818"], files: ["ext_glass_sponsor.jpg", "int_occ_metal_carpaint.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2022_60_iron_lynx_wec", name: "2022 #60 Iron Lynx WEC", swatch: ["#e8e808", "#181818"], files: ["ext_glass_sponsor.jpg", "int_occ_metal_carpaint.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2022_66_jmw_motorsport_elms", name: "2022 #66 JMW Motorsport ELMS", swatch: ["#181818", "#b8c8d8"], files: ["ext_glass_sponsor.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2022_71_spirit_of_race_wec", name: "2022 #71 Spirit of Race WEC", swatch: ["#c80808", "#580808"], files: ["ext_glass_sponsor.jpg", "glass_rear.png", "int_occ_metal_carpaint.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2022_83_iron_lynx_elms", name: "2022 #83 Iron Lynx ELMS", swatch: ["#e80878", "#181818"], files: ["ext_glass_sponsor.jpg", "int_occ_metal_carpaint.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2022_85_iron_lynx_wec", name: "2022 #85 Iron Lynx WEC", swatch: ["#e80878", "#181818"], files: ["ext_glass_sponsor.jpg", "int_occ_metal_carpaint.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2023_21_af_corse_wec_rd1_sebring", name: "2023 #21 AF Corse WEC Sebring", swatch: ["#e80808", "#181818"], files: ["ext_glass_sponsor.jpg", "int_occ_metal_carpaint.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2023_21_af_corse_wec_rd2_portimao", name: "2023 #21 AF Corse WEC Portimao", swatch: ["#e80808", "#181818"], files: ["ext_glass_sponsor.jpg", "int_occ_metal_carpaint.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2023_21_af_corse_wec_rd3_spa", name: "2023 #21 AF Corse WEC Spa", swatch: ["#e80808", "#181818"], files: ["ext_glass_sponsor.jpg", "int_occ_metal_carpaint.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2023_21_af_corse_wec_rd5_monza", name: "2023 #21 AF Corse WEC Monza", swatch: ["#e80808", "#181818"], files: ["ext_glass_sponsor.jpg", "int_occ_metal_carpaint.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2023_21_af_corse_wec_rd6_fuji", name: "2023 #21 AF Corse WEC Fuji", swatch: ["#e80808", "#181818"], files: ["ext_glass_sponsor.jpg", "int_occ_metal_carpaint.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2023_21_af_corse_wec_rd7_bahrain", name: "2023 #21 AF Corse WEC Bahrain", swatch: ["#e80808", "#181818"], files: ["ext_glass_sponsor.jpg", "int_occ_metal_carpaint.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2023_50_formula_racing_elms", name: "2023 #50 Formula Racing ELMS", swatch: ["#680808", "#181818"], files: ["ext_glass_sponsor.jpg", "glass_rear.png", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2023_51_af_corse_elms", name: "2023 #51 AF Corse ELMS", swatch: ["#e80808", "#0858a8"], files: ["ext_glass_sponsor.jpg", "glass_rear.png", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2023_54_af_corse_wec_rd1_sebring", name: "2023 #54 AF Corse WEC Sebring", swatch: ["#a8a8b8", "#686878"], files: ["ext_glass_sponsor.jpg", "int_occ_metal_carpaint.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2023_54_af_corse_wec_rd2_portimao", name: "2023 #54 AF Corse WEC Portimao", swatch: ["#a8a8b8", "#686878"], files: ["ext_glass_sponsor.jpg", "int_occ_metal_carpaint.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2023_54_af_corse_wec_rd3_spa", name: "2023 #54 AF Corse WEC Spa", swatch: ["#a8a8b8", "#686878"], files: ["ext_glass_sponsor.jpg", "int_occ_metal_carpaint.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2023_54_af_corse_wec_rd5_monza", name: "2023 #54 AF Corse WEC Monza", swatch: ["#a8a8b8", "#686878"], files: ["ext_glass_sponsor.jpg", "int_occ_metal_carpaint.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2023_54_af_corse_wec_rd6_fuji", name: "2023 #54 AF Corse WEC Fuji", swatch: ["#a8a8b8", "#686878"], files: ["ext_glass_sponsor.jpg", "int_occ_metal_carpaint.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2023_54_af_corse_wec_rd7_bahrain", name: "2023 #54 AF Corse WEC Bahrain", swatch: ["#a8a8b8", "#686878"], files: ["ext_glass_sponsor.jpg", "int_occ_metal_carpaint.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2023_55_spirit_of_race_elms", name: "2023 #55 Spirit of Race ELMS", swatch: ["#f8f8f8", "#081818"], files: ["ext_glass_sponsor.jpg", "glass_rear.png", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2023_57_kessel_racing_elms", name: "2023 #57 Kessel Racing ELMS", swatch: ["#e8f808", "#181818"], files: ["ext_glass_sponsor.jpg", "glass_rear.png", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2023_57_kessel_racing_wec", name: "2023 #57 Kessel Racing WEC", swatch: ["#e8f808", "#181818"], files: ["ext_glass_sponsor.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2023_66_jmw_motorsport_elms", name: "2023 #66 JMW Motorsport ELMS", swatch: ["#d8f808", "#181818"], files: ["ext_calipers_hub_spring.jpg", "ext_glass_sponsor.jpg", "ext_rims.jpg", "glass_rear.png", "int_occ_metal_carpaint.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2023_83_richard_mille_wec_rd1_sebring", name: "2023 #83 Richard Mille WEC Sebring", swatch: ["#e80808", "#181818"], files: ["ext_glass_sponsor.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2023_83_richard_mille_wec_rd2_portimao", name: "2023 #83 Richard Mille WEC Portimao", swatch: ["#e80808", "#181818"], files: ["ext_glass_sponsor.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2023_83_richard_mille_wec_rd2_spa", name: "2023 #83 Richard Mille WEC Spa", swatch: ["#e80808", "#181818"], files: ["ext_glass_sponsor.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2023_83_richard_mille_wec_rd5_monza", name: "2023 #83 Richard Mille WEC Monza", swatch: ["#e80808", "#181818"], files: ["ext_glass_sponsor.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2023_83_richard_mille_wec_rd6_fuji", name: "2023 #83 Richard Mille WEC Fuji", swatch: ["#e80808", "#181818"], files: ["ext_glass_sponsor.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] },
  { id: "2023_83_richard_mille_wec_rd7_bahrain", name: "2023 #83 Richard Mille WEC Bahrain", swatch: ["#e80808", "#181818"], files: ["ext_glass_sponsor.jpg", "vehicle_exterior_mm_ext.jpg", "wheel_b.jpg"] }
];

// src/lib/cars/oreca-07-skins.ts
var ORECA_07_SKINS = [
  {
    id: "2022_01_richard_mille_racing_lm24",
    name: "2022 #1 Richard Mille Racing LM24",
    swatch: ["#180808", "#e8e8e8"],
    files: []
  },
  {
    id: "2022_01_richard_mille_racing_wec",
    name: "2022 #1 Richard Mille Racing WEC",
    swatch: ["#180808", "#e8e8e8"],
    files: ["wccarbody.jpg"]
  },
  {
    id: "2022_03_dkr_engineering_lm24",
    name: "2022 #3 DKR Engineering LM24",
    swatch: ["#282828", "#a84808"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_05_team_penske_lm24",
    name: "2022 #5 Team Penske LM24",
    swatch: ["#584808", "#987808"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_05_team_penske_wec",
    name: "2022 #5 Team Penske WEC",
    swatch: ["#584808", "#181808"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_09_prema_orlen_team_elms",
    name: "2022 #9 Prema Orlen Team ELMS",
    swatch: ["#181818", "#989898"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_09_prema_orlen_team_lm24",
    name: "2022 #9 Prema Orlen Team LM24",
    swatch: ["#181818", "#989898"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_09_prema_orlen_team_wec",
    name: "2022 #9 Prema Orlen Team WEC",
    swatch: ["#181818", "#787878"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_10_vector_sport_lm24",
    name: "2022 #10 Vector Sport LM24",
    swatch: ["#585858", "#181818"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_10_vector_sport_wec",
    name: "2022 #10 Vector Sport WEC",
    swatch: ["#585858", "#181818"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_13_tds_racing_elms",
    name: "2022 #13 TDS Racing ELMS",
    swatch: ["#484848", "#181818"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_13_tds_racing_lm24",
    name: "2022 #13 TDS Racing LM24",
    swatch: ["#181818", "#484848"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_19_algarve_pro_racing_elms",
    name: "2022 #19 Algarve Pro Racing ELMS",
    swatch: ["#181818", "#3878b8"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_21_muehlner_motorsport_elms",
    name: "2022 #21 M\xFChlner Motorsport ELMS",
    swatch: ["#181818", "#686868"],
    files: ["branch_paint_front_1.jpg", "branch_paint_front_2.jpg", "branch_paint_rear_1.jpg", "branch_paint_rear_2.jpg", "rims_front_face.jpg", "rims_rear_face.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_22_united_autosport_lm24",
    name: "2022 #22 United Autosport LM24",
    swatch: ["#080818", "#a80808"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_22_united_autosports_elms",
    name: "2022 #22 United Autosports ELMS",
    swatch: ["#080818", "#980808"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_22_united_autosports_wec",
    name: "2022 #22 United Autosports WEC",
    swatch: ["#080818", "#a80808"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_23_united_autosport_lm24",
    name: "2022 #23 United Autosport LM24",
    swatch: ["#080818", "#680808"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_23_united_autosports_aslms",
    name: "2022 #23 United Autosports AsLMS",
    swatch: ["#080818", "#680808"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "tyre_d.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_23_united_autosports_wec",
    name: "2022 #23 United Autosports WEC",
    swatch: ["#080818", "#680808"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_24_nielsen_racing_elms",
    name: "2022 #24 Nielsen Racing ELMS",
    swatch: ["#080808", "#980808"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_24_nielsen_racing_lm24",
    name: "2022 #24 Nielsen Racing LM24",
    swatch: ["#080808", "#980808"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_28_idec_sport_elms",
    name: "2022 #28 Idec Sport ELMS",
    swatch: ["#282828", "#981828"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_28_jota_sport_lm24",
    name: "2022 #28 Jota Sport LM24",
    swatch: ["#082818", "#580808"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_28_jota_sport_wec",
    name: "2022 #28 Jota Sport WEC",
    swatch: ["#082818", "#580808"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_30_duqueine_engineering_elms",
    name: "2022 #30 Duqueine Engineering ELMS",
    swatch: ["#089818", "#181818"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_30_duqueine_engineering_lm24",
    name: "2022 #30 Duqueine Engineering LM24",
    swatch: ["#089818", "#181818"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_31_team_wrt_lm24",
    name: "2022 #31 Team WRT LM24",
    swatch: ["#880808", "#180808"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_31_team_wrt_wec",
    name: "2022 #31 Team WRT WEC",
    swatch: ["#880808", "#180808"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_32_team_wrt_lm24",
    name: "2022 #32 Team WRT LM24",
    swatch: ["#085808", "#282828"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_34_inter_europol_competition_lm24",
    name: "2022 #34 Inter Europol Competition LM24",
    swatch: ["#084808", "#787818"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_34_inter_europol_competition_wec",
    name: "2022 #34 Inter Europol Competition WEC",
    swatch: ["#787818", "#085808"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_34_inter_europol_competition_wec-1",
    name: "2022 #34 Inter Europol Competition WEC (alternate)",
    swatch: ["#787818", "#084808"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_34_racing_team_turkey_cerberus_elms",
    name: "2022 #34 Racing Team Turkey Cerberus ELMS",
    swatch: ["#881818", "#180808"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_35_bhk_motorsport_elms",
    name: "2022 #35 BHK Motorsport ELMS",
    swatch: ["#082868", "#080818"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_35_team_ultimate_lm24",
    name: "2022 #35 Team Ultimate LM24",
    swatch: ["#380808", "#989898"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_35_team_ultimate_wec",
    name: "2022 #35 Team Ultimate WEC",
    swatch: ["#380808", "#989898"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_37_cool_racing_elms",
    name: "2022 #37 Cool Racing ELMS",
    swatch: ["#080838", "#888888"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_37_cool_racing_lm24",
    name: "2022 #37 Cool Racing LM24",
    swatch: ["#080838", "#888888"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_38_jota_sport_lm24",
    name: "2022 #38 Jota Sport LM24",
    swatch: ["#082818", "#580808"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_38_jota_sport_wec",
    name: "2022 #38 Jota Sport WEC",
    swatch: ["#082818", "#580808"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_39_graff_racing_aslms",
    name: "2022 #39 Graff Racing AsLMS",
    swatch: ["#080808", "#184878"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "tyre_d.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_39_graff_racing_lm24",
    name: "2022 #39 Graff Racing LM24",
    swatch: ["#080808", "#184878"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_40_graff_racing_elms",
    name: "2022 #40 Graff Racing ELMS",
    swatch: ["#082838", "#184878"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_41_real_team_by_wrt_lm24",
    name: "2022 #41 Real Team by WRT LM24",
    swatch: ["#081858", "#383838"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_41_real_team_by_wrt_wec",
    name: "2022 #41 Real Team by WRT WEC",
    swatch: ["#081858", "#383838"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_43_inter_europol_competition_elms",
    name: "2022 #43 Inter Europol Competition ELMS",
    swatch: ["#085808", "#787818"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_43_inter_europol_competition_lm24",
    name: "2022 #43 Inter Europol Competition LM24",
    swatch: ["#084808", "#787818"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_44_arc_bratislava_lm24",
    name: "2022 #44 ARC Bratislava LM24",
    swatch: ["#989808", "#181818"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_44_arc_bratislava_wec",
    name: "2022 #44 ARC Bratislava WEC",
    swatch: ["#989808", "#181818"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_45_algarve_pro_racing_lm24",
    name: "2022 #45 Algarve Pro Racing LM24",
    swatch: ["#081828", "#084878"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_45_algarve_pro_racing_wec",
    name: "2022 #45 Algarve Pro Racing WEC",
    swatch: ["#081828", "#085888"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_47_algarve_pro_racing_elms",
    name: "2022 #47 Algarve Pro Racing ELMS",
    swatch: ["#081828", "#085888"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_47_algarve_pro_racing_lm24",
    name: "2022 #47 Algarve Pro Racing LM24",
    swatch: ["#081828", "#085888"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_48_idec_sport_lm24",
    name: "2022 #48 Idec Sport LM24",
    swatch: ["#282828", "#981828"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_49_high_class_racing_aslms",
    name: "2022 #49 High Class Racing AsLMS",
    swatch: ["#580808", "#989898"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "tyre_d.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_51_team_virage_elms",
    name: "2022 #51 Team Virage ELMS",
    swatch: ["#281808", "#886818"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_65_panis_racing_elms",
    name: "2022 #65 Panis Racing ELMS",
    swatch: ["#1868c8", "#181818"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_65_panis_racing_lm24",
    name: "2022 #65 Panis Racing LM24",
    swatch: ["#081868", "#180808"],
    files: ["branch_paint_front_1.jpg", "branch_paint_front_2.jpg", "branch_paint_rear_1.jpg", "branch_paint_rear_2.jpg", "shark_antenna_paint.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_83_afcorse_lm24",
    name: "2022 #83 AFCorse LM24",
    swatch: ["#585858", "#282828"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_83_afcorse_wec",
    name: "2022 #83 AFCorse WEC",
    swatch: ["#585858", "#181818"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2022_88_afcorse_elms",
    name: "2022 #88 AFCorse ELMS",
    swatch: ["#383838", "#686868"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "wccarbody.jpg"]
  },
  {
    id: "2023_03_dkr_engineering_aslms",
    name: "2023 #3 DKR Engineering AsLMS",
    swatch: ["#282828", "#a84808"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "tyre_d.jpg", "wccarbody.jpg"]
  },
  {
    id: "2023_22_united_autosports_aslms",
    name: "2023 #22 United Autosports AsLMS",
    swatch: ["#080818", "#980808"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "tyre_d.jpg", "wccarbody.jpg"]
  },
  {
    id: "2023_23_united_autosports_aslms",
    name: "2023 #23 United Autosports AsLMS",
    swatch: ["#884808", "#180808"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "tyre_d.jpg", "wccarbody.jpg"]
  },
  {
    id: "2023_25_algarve_pro_racing_aslms",
    name: "2023 #25 Algarve Pro Racing AsLMS",
    swatch: ["#081828", "#085888"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "tyre_d.jpg", "wccarbody.jpg"]
  },
  {
    id: "2023_37_cool_racing_aslms",
    name: "2023 #37 Cool Racing AsLMS",
    swatch: ["#d8d8d8", "#080838"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "tyre_d.jpg", "wccarbody.jpg"]
  },
  {
    id: "2023_43_inter_europol_competition_aslms",
    name: "2023 #43 Inter Europol Competition AsLMS",
    swatch: ["#085808", "#787818"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "tyre_d.jpg", "wccarbody.jpg"]
  },
  {
    id: "2023_44_arc_bratislava_aslms",
    name: "2023 #44 ARC Bratislava AsLMS",
    swatch: ["#989808", "#181818"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "tyre_d.jpg", "wccarbody.jpg"]
  },
  {
    id: "2023_98_99_racing_aslms",
    name: "2023 #98 99 Racing AsLMS",
    swatch: ["#a8a8a8", "#282828"],
    files: ["branch_paint_front_1.jpg", "branch_paint_rear_1.jpg", "tyre_d.jpg", "wccarbody.jpg"]
  }
];

// src/lib/cars/lmdh-skins.ts
var LC_LMDH_SKINS = [
  {
    id: "lmdh_factory_01",
    name: "#01 LibreCorsa Factory",
    swatch: ["#eef2f6", "#00b3cc", "#12161e"],
    useModelPaint: true
  },
  {
    id: "lmdh_rossa_51",
    name: "#51 Scuderia Rossa",
    swatch: ["#c40814", "#f2c200", "#111419"],
    procedural: "lmdh_rossa_51"
  },
  {
    id: "lmdh_penske_6",
    name: "#6 Stuttgart Penske",
    swatch: ["#f4f6fa", "#d91628", "#12151c"],
    procedural: "lmdh_penske_6"
  },
  {
    id: "lmdh_gold_12",
    name: "#12 Jota Gold",
    swatch: ["#cfa024", "#101319", "#f8fafc"],
    procedural: "lmdh_gold_12"
  },
  {
    id: "lmdh_alpine_36",
    name: "#36 Bleu Endurance",
    swatch: ["#004ec7", "#11151d", "#e11d2e"],
    procedural: "lmdh_alpine_36"
  },
  {
    id: "lmdh_bavaria_15",
    name: "#15 WRT Hybrid V8",
    swatch: ["#12161f", "#009fe3", "#e11d2e"],
    procedural: "lmdh_bavaria_15"
  },
  {
    id: "lmdh_valkyrie_009",
    name: "#009 British Racing Works",
    swatch: ["#004d3d", "#b4ee00", "#10141a"],
    procedural: "lmdh_valkyrie_009"
  },
  {
    id: "lmdh_gazoo_7",
    name: "#7 Matte Works Kuro",
    swatch: ["#13161c", "#e11d2e", "#f4f7fb"],
    procedural: "lmdh_gazoo_7"
  }
];

// src/lib/cars/liana-skins.ts
var LIANA_SKINS = [
  {
    id: "liana_factory_silver",
    name: "Factory Ice Blue",
    swatch: ["#b6c5dc", "#6f809b"],
    useModelPaint: true
  },
  {
    id: "liana_middle_gear",
    name: "#106 Middle Gear Special",
    swatch: ["#0d5634", "#f0c800", "#ff5a00"],
    procedural: "liana_middle_gear"
  }
];

// src/lib/render/livery-projection.ts
var F1_PROJECTION = {
  atlasSize: 2048,
  padPx: 2,
  bounds: {
    zMin: -2.75,
    zMax: 2.85,
    zSpan: 5.6,
    xMin: -0.95,
    xMax: 0.95,
    xSpan: 1.9,
    yMin: 0,
    yMax: 1.15,
    ySpan: 1.15
  },
  panels: {
    top: { x: 0, y: 0, w: 2048, h: 768 },
    left: { x: 0, y: 768, w: 2048, h: 480 },
    right: { x: 0, y: 1248, w: 2048, h: 480 },
    rear: { x: 0, y: 1728, w: 1024, h: 320 },
    front: { x: 1024, y: 1728, w: 512, h: 320 },
    fwEndplateLeft: { x: 1536, y: 1728, w: 512, h: 160 },
    fwEndplateRight: { x: 1536, y: 1888, w: 512, h: 160 }
  },
  fwEndplate: {
    zMinTrigger: 1.75,
    absXMinTrigger: 0.55,
    zMin: 1.8,
    zMax: 2.75,
    zSpan: 0.95,
    yMax: 0.46,
    ySpan: 0.38
  },
  haloInner: {
    yMin: 0.8,
    zMin: -0.06,
    zMax: 0.7,
    absXMax: 0.36
  },
  rearFace: {
    xMax: 0.65,
    xSpan: 1.3,
    yMax: 1,
    ySpan: 0.65,
    midCarZFrom: -1.4,
    midCarZTo: -1.3,
    midCarYFrom: 0.6,
    midCarYTo: 0.64
  },
  frontFace: {
    yMax: 0.65,
    ySpan: 0.57
  },
  weights: {
    xPower: 4,
    yPower: 4,
    yNegScale: 0.35,
    zPower: 6,
    rearWingZMax: -2.02,
    rearWingYMin: 0.58,
    rearWingAbsXMax: 0.52,
    rearWingNzMax: -0.22,
    rearWingWzMin: 4
  },
  carbon: {
    smoothFrom: 0.016,
    smoothTo: 0.032
  }
};
function glslNum(n) {
  return Number.isInteger(n) ? n.toFixed(1) : String(n);
}
function glslFixed2(n) {
  return n.toFixed(2);
}
function glslFixed3(n) {
  return n.toFixed(3);
}
function buildF1LiveryShaders() {
  const p = F1_PROJECTION;
  const b = p.bounds;
  const s = p.atlasSize;
  const fw = p.fwEndplate;
  const halo = p.haloInner;
  const rf = p.rearFace;
  const ff = p.frontFace;
  const w = p.weights;
  const c = p.carbon;
  const topRect = p.panels.top;
  const leftRect = p.panels.left;
  const rightRect = p.panels.right;
  const rearRect = p.panels.rear;
  const frontRect = p.panels.front;
  const fwLRect = p.panels.fwEndplateLeft;
  const fwRRect = p.panels.fwEndplateRight;
  const vertexPatch = (
    /* glsl */
    `#include <common>
uniform mat4 uLiveryFrame;
varying vec3 vLivPos;
varying vec3 vLivNrm;`
  );
  const vertexBody = (
    /* glsl */
    `#include <begin_vertex>
vLivPos = ( uLiveryFrame * vec4( position, 1.0 ) ).xyz;
vLivNrm = normalize( mat3( uLiveryFrame ) * normal );`
  );
  const fragmentPatch = (
    /* glsl */
    `#include <common>
uniform sampler2D uLiveryAtlas;
uniform float uLiveryEnabled;
uniform float uLiveryCarbonStrength;
varying vec3 vLivPos;
varying vec3 vLivNrm;

vec2 f1AtlasClamp( vec2 uv, vec2 rectOrigin, vec2 rectSize ) {
	vec2 pad = vec2( ${glslNum(p.padPx)} / ${glslNum(s)} );
	vec2 clamped = clamp( uv, vec2( 0.0 ), vec2( 1.0 ) );
	return rectOrigin + pad + clamped * max( rectSize - pad * 2.0, vec2( 0.0001 ) );
}

float f1CarbonTwill( vec2 p ) {
	vec2 c = floor( p );
	float warp = step( mod( c.x + c.y, 4.0 ), 1.5 );
	return 2.0 * warp - 1.0;
}`
  );
  const fragmentMap = (
    /* glsl */
    `#include <map_fragment>
float f1CarbonMask = 0.0;
if ( uLiveryEnabled > 0.5 ) {
	vec3 lp = vLivPos;
	vec3 ln = normalize( vLivNrm );

	// 1) TOP panel: rect (0, 0, 1, ${topRect.h}/${s})
	vec2 uvTop = vec2( ( lp.z - (${glslFixed2(b.zMin)}) ) / ${glslFixed2(b.zSpan)}, (${glslFixed2(b.xMax)} - lp.x) / ${glslFixed2(b.xSpan)} );
	vec3 colTop = texture2D( uLiveryAtlas, f1AtlasClamp( uvTop, vec2( ${glslNum(topRect.x / s)}, ${glslNum(topRect.y / s)} ), vec2( ${glslNum(topRect.w / s)}, ${glslNum(topRect.h / s)} ) ) ).rgb;

	// 2) SIDE panel: Left (+X), Right (-X), or dedicated Front Wing Endplates (|x|>${glslFixed2(fw.absXMinTrigger)} & z>${glslFixed2(fw.zMinTrigger)})
	vec3 colSide;
	bool isLeftSide = ln.x >= 0.0;
	if ( lp.z > ${glslFixed2(fw.zMinTrigger)} && abs( lp.x ) > ${glslFixed2(fw.absXMinTrigger)} ) {
		float fwU = isLeftSide ? ( ${glslFixed2(fw.zMax)} - lp.z ) / ${glslFixed2(fw.zSpan)} : ( lp.z - ${glslFixed2(fw.zMin)} ) / ${glslFixed2(fw.zSpan)};
		float fwV = ( ${glslFixed2(fw.yMax)} - lp.y ) / ${glslFixed2(fw.ySpan)};
		float fwY0 = isLeftSide ? ${glslNum(fwLRect.y / s)} : ${glslNum(fwRRect.y / s)};
		colSide = texture2D( uLiveryAtlas, f1AtlasClamp( vec2( fwU, fwV ), vec2( ${glslNum(fwLRect.x / s)}, fwY0 ), vec2( ${glslNum(fwLRect.w / s)}, ${glslNum(fwLRect.h / s)} ) ) ).rgb;
	} else if ( isLeftSide ) {
		vec2 uvL = vec2( (${glslFixed2(b.zMax)} - lp.z) / ${glslFixed2(b.zSpan)}, (${glslFixed2(b.yMax)} - lp.y) / ${glslFixed2(b.ySpan)} );
		colSide = texture2D( uLiveryAtlas, f1AtlasClamp( uvL, vec2( ${glslNum(leftRect.x / s)}, ${glslNum(leftRect.y / s)} ), vec2( ${glslNum(leftRect.w / s)}, ${glslNum(leftRect.h / s)} ) ) ).rgb;
	} else {
		vec2 uvR = vec2( ( lp.z - (${glslFixed2(b.zMin)}) ) / ${glslFixed2(b.zSpan)}, (${glslFixed2(b.yMax)} - lp.y) / ${glslFixed2(b.ySpan)} );
		colSide = texture2D( uLiveryAtlas, f1AtlasClamp( uvR, vec2( ${glslNum(rightRect.x / s)}, ${glslNum(rightRect.y / s)} ), vec2( ${glslNum(rightRect.w / s)}, ${glslNum(rightRect.h / s)} ) ) ).rgb;
	}

	// The halo's inner faces (above the cockpit rim, facing the car's centre line) would take the far side's panel and
	// its halo sponsor, squeezed onto the curved tube: they take the top view's colour, like the rest of the hoop
	if ( lp.y > ${glslFixed2(halo.yMin)} && lp.z > ${glslFixed2(halo.zMin)} && lp.z < ${glslFixed2(halo.zMax)} && abs( lp.x ) < ${glslFixed2(halo.absXMax)} && ln.x * lp.x < 0.0 ) {
		colSide = colTop;
	}

	// 3) REAR / FRONT face panel
	vec3 colEnd;
	if ( ln.z < 0.0 ) {
		vec2 uvRear = vec2( ( ${glslFixed2(rf.xMax)} - lp.x ) / ${glslFixed2(rf.xSpan)}, ( ${glslFixed2(rf.yMax)} - lp.y ) / ${glslFixed2(rf.ySpan)} );
		colEnd = texture2D( uLiveryAtlas, f1AtlasClamp( uvRear, vec2( ${glslNum(rearRect.x / s)}, ${glslNum(rearRect.y / s)} ), vec2( ${glslNum(rearRect.w / s)}, ${glslNum(rearRect.h / s)} ) ) ).rgb;
		// The rear panel's upper part is the rear wing's face (its title banner spans y 0.71..0.91): projected along Z it
		// also landed on every rear-facing surface ahead of the gearbox at that height, the halo's front arc above all,
		// where the banner showed as smeared letter slices across the hoop. Those take the top view's colour; lower down
		// the panel is plain carbon and stays
		float midCar = smoothstep( ${glslFixed2(rf.midCarZFrom)}, ${glslFixed2(rf.midCarZTo)}, lp.z ) * smoothstep( ${glslFixed2(rf.midCarYFrom)}, ${glslFixed2(rf.midCarYTo)}, lp.y );
		colEnd = mix( colEnd, colTop, midCar );
	} else {
		vec2 uvFront = vec2( ( lp.x - (${glslFixed2(b.xMin)}) ) / ${glslFixed2(b.xSpan)}, ( ${glslFixed2(ff.yMax)} - lp.y ) / ${glslFixed2(ff.ySpan)} );
		colEnd = texture2D( uLiveryAtlas, f1AtlasClamp( uvFront, vec2( ${glslNum(frontRect.x / s)}, ${glslNum(frontRect.y / s)} ), vec2( ${glslNum(frontRect.w / s)}, ${glslNum(frontRect.h / s)} ) ) ).rgb;
	}

	// Sharp tri-orthographic weights so top/side/rear text stays crisp without ghosting
	float wx = pow( abs( ln.x ), ${glslNum(w.xPower)} );
	float wy = pow( max( ln.y, 0.0 ) + ${glslFixed2(w.yNegScale)} * max( -ln.y, 0.0 ), ${glslNum(w.yPower)} );
	float wz = pow( abs( ln.z ), ${glslNum(w.zPower)} );
	// Ensure the angled rear wing mainplane & DRS flap face shows the crisp chase-cam rear banner
	if ( lp.z < ${glslFixed2(w.rearWingZMax)} && lp.y > ${glslFixed2(w.rearWingYMin)} && abs( lp.x ) < ${glslFixed2(w.rearWingAbsXMax)} && ln.z < ${glslFixed2(w.rearWingNzMax)} ) {
		wz = max( wz, ${glslNum(w.rearWingWzMin)} );
	}
	vec3 livCol = ( colTop * wy + colSide * wx + colEnd * wz ) / max( wx + wy + wz, 1e-4 );
	diffuseColor.rgb = livCol;

	// Detect exposed dark carbon regions (linear max channel < 0.028) for subtle 2x2 twill sheen modulation
	float maxC = max( livCol.r, max( livCol.g, livCol.b ) );
	f1CarbonMask = ( 1.0 - smoothstep( ${glslFixed3(c.smoothFrom)}, ${glslFixed3(c.smoothTo)}, maxC ) ) * uLiveryCarbonStrength;
}`
  );
  const fragmentRoughness = (
    /* glsl */
    `#include <roughnessmap_fragment>
if ( f1CarbonMask > 0.01 ) {
	vec3 cn = abs( normalize( vLivNrm ) );
	vec2 cp = cn.y > 0.6 ? vLivPos.xz : ( cn.x > 0.6 ? vLivPos.zy : vLivPos.xy );
	float invPitch = 190.0;
	vec3 dP = fwidth( vLivPos );
	float towsPerPx = max( dP.x, max( dP.y, dP.z ) ) * invPitch;
	float fade = ( 1.0 - smoothstep( 0.15, 0.32, towsPerPx ) ) * ( 1.0 - smoothstep( 8.0, 24.0, length( vViewPosition ) ) );
	float twill = f1CarbonTwill( cp * invPitch ) * fade * f1CarbonMask;
	roughnessFactor = mix( roughnessFactor, 0.36, f1CarbonMask * 0.7 ) + 0.055 * twill;
	diffuseColor.rgb *= 1.0 + 0.14 * twill;
}`
  );
  return { vertexPatch, vertexBody, fragmentPatch, fragmentMap, fragmentRoughness };
}
var F1_LIVERY_SHADERS = buildF1LiveryShaders();
var PORTED_PROJECTION = {
  atlasSize: 2048,
  padPx: 2,
  panels: {
    top: { x: 0, y: 0, w: 2048, h: 832 },
    left: { x: 0, y: 832, w: 2048, h: 448 },
    right: { x: 0, y: 1280, w: 2048, h: 448 },
    rear: { x: 0, y: 1728, w: 1024, h: 320 },
    front: { x: 1024, y: 1728, w: 1024, h: 320 }
  },
  weights: {
    xPower: 4,
    yPower: 4,
    yNegScale: 0.3,
    zPower: 5,
    hoodNyMin: 0.42,
    hoodWyMul: 2.6,
    gt3HoodWyMul: 2.4,
    wingAbsXMax: 0.86,
    wingRearNzMax: -0.35,
    wingMainMinWeight: 3.5,
    wingEndplateWxMin: 4
  },
  carbon: {
    smoothFrom: 0.014,
    smoothTo: 0.028
  }
};
function buildPortedLiveryShaders() {
  const p = PORTED_PROJECTION;
  const s = p.atlasSize;
  const w = p.weights;
  const c = p.carbon;
  const topRect = p.panels.top;
  const leftRect = p.panels.left;
  const rightRect = p.panels.right;
  const rearRect = p.panels.rear;
  const frontRect = p.panels.front;
  const vertexPatch = (
    /* glsl */
    `#include <common>
uniform mat4 uProcFrame;
varying vec3 vProcPos;
varying vec3 vProcNrm;`
  );
  const vertexBody = (
    /* glsl */
    `#include <begin_vertex>
vProcPos = ( uProcFrame * vec4( position, 1.0 ) ).xyz;
vProcNrm = normalize( mat3( uProcFrame ) * normal );`
  );
  const fragmentPatch = (
    /* glsl */
    `#include <common>
uniform sampler2D uProcAtlas;
uniform float uProcEnabled;
uniform float uProcCarbonStrength;
uniform vec3 uProcMin;
uniform vec3 uProcMax;
uniform float uProcWingRearZ;
uniform float uProcWingMinY;
uniform float uProcHoodStartZ;
uniform float uProcHoodMinY;
uniform float uProcSplitterMaxY;
uniform float uProcSplitterMinZ;
uniform float uProcFlipBackfacing;
varying vec3 vProcPos;
varying vec3 vProcNrm;

vec2 procAtlasClamp( vec2 uv, vec2 rectOrigin, vec2 rectSize ) {
	vec2 pad = vec2( ${glslNum(p.padPx)} / ${glslNum(s)} );
	vec2 clamped = clamp( uv, vec2( 0.0 ), vec2( 1.0 ) );
	return rectOrigin + pad + clamped * max( rectSize - pad * 2.0, vec2( 0.0001 ) );
}

float procCarbonTwill( vec2 p ) {
	vec2 c = floor( p );
	float warp = step( mod( c.x + c.y, 4.0 ), 1.5 );
	return 2.0 * warp - 1.0;
}`
  );
  const fragmentMap = (
    /* glsl */
    `#include <map_fragment>
float procCarbonMask = 0.0;
if ( uProcEnabled > 0.5 ) {
	vec3 lp = vProcPos;
	vec3 ln = normalize( vProcNrm );
	if ( uProcFlipBackfacing > 0.5 && !gl_FrontFacing ) {
		ln = -ln;
	}
	vec3 span = max( uProcMax - uProcMin, vec3( 0.001 ) );

	// 1) TOP panel: rect (0, 0, 1.0, ${topRect.h}/${s} = ${glslNum(topRect.h / s)})
	vec2 uvTop = vec2( ( lp.z - uProcMin.z ) / span.z, ( uProcMax.x - lp.x ) / span.x );
	vec3 colTop = texture2D( uProcAtlas, procAtlasClamp( uvTop, vec2( ${glslNum(topRect.x / s)}, ${glslNum(topRect.y / s)} ), vec2( ${glslNum(topRect.w / s)}, ${glslNum(topRect.h / s)} ) ) ).rgb;

	// 2) LEFT (+X) and RIGHT (-X) SIDE panels
	vec3 colSide;
	float sideV = ( uProcMax.y - lp.y ) / span.y;
	if ( ln.x >= 0.0 ) {
		float leftU = ( uProcMax.z - lp.z ) / span.z;
		colSide = texture2D( uProcAtlas, procAtlasClamp( vec2( leftU, sideV ), vec2( ${glslNum(leftRect.x / s)}, ${glslNum(leftRect.y / s)} ), vec2( ${glslNum(leftRect.w / s)}, ${glslNum(leftRect.h / s)} ) ) ).rgb;
	} else {
		float rightU = ( lp.z - uProcMin.z ) / span.z;
		colSide = texture2D( uProcAtlas, procAtlasClamp( vec2( rightU, sideV ), vec2( ${glslNum(rightRect.x / s)}, ${glslNum(rightRect.y / s)} ), vec2( ${glslNum(rightRect.w / s)}, ${glslNum(rightRect.h / s)} ) ) ).rgb;
	}

	// 3) REAR (-Z) and FRONT (+Z) panels
	vec3 colEnd;
	if ( ln.z < 0.0 ) {
		vec2 uvRear = vec2( ( uProcMax.x - lp.x ) / span.x, sideV );
		colEnd = texture2D( uProcAtlas, procAtlasClamp( uvRear, vec2( ${glslNum(rearRect.x / s)}, ${glslNum(rearRect.y / s)} ), vec2( ${glslNum(rearRect.w / s)}, ${glslNum(rearRect.h / s)} ) ) ).rgb;
	} else {
		vec2 uvFront = vec2( ( lp.x - uProcMin.x ) / span.x, sideV );
		colEnd = texture2D( uProcAtlas, procAtlasClamp( uvFront, vec2( ${glslNum(frontRect.x / s)}, ${glslNum(frontRect.y / s)} ), vec2( ${glslNum(frontRect.w / s)}, ${glslNum(frontRect.h / s)} ) ) ).rgb;
	}

	float wx = pow( abs( ln.x ), ${glslNum(w.xPower)} );
	float wy = pow( max( ln.y, 0.0 ) + ${glslFixed2(w.yNegScale)} * max( -ln.y, 0.0 ), ${glslNum(w.yPower)} );
	float wz = pow( abs( ln.z ), ${glslNum(w.zPower)} );

	// Keep sloped hoods / prototype noses sharp on the TOP projection
	if ( lp.z > uProcHoodStartZ && lp.y > uProcHoodMinY && ln.y > ${glslFixed2(w.hoodNyMin)} ) {
		wy *= ${glslNum(w.hoodWyMul)};
	}
	// Rear wing mainplane top/rear crispness & wing endplate side crispness
	if ( lp.z < uProcWingRearZ && lp.y > uProcWingMinY ) {
		if ( abs( lp.x ) < ${glslFixed2(w.wingAbsXMax)} ) {
			if ( ln.z < ${glslFixed2(w.wingRearNzMax)} ) wz = max( wz, ${glslNum(w.wingMainMinWeight)} );
			else wy = max( wy, ${glslNum(w.wingMainMinWeight)} );
		} else {
			wx = max( wx, ${glslNum(w.wingEndplateWxMin)} );
		}
	}

	vec3 livCol = ( colTop * wy + colSide * wx + colEnd * wz ) / max( wx + wy + wz, 1e-4 );

	// Keep the protruding AMG GT3 Evo front aero splitter tray exposed dark carbon fiber
	if ( uProcSplitterMaxY > 0.0 && lp.y < uProcSplitterMaxY && lp.z > uProcSplitterMinZ ) {
		livCol = vec3( 0.011, 0.012, 0.015 );
	}

	diffuseColor.rgb = livCol;

	float maxC = max( livCol.r, max( livCol.g, livCol.b ) );
	procCarbonMask = ( 1.0 - smoothstep( ${glslFixed3(c.smoothFrom)}, ${glslFixed3(c.smoothTo)}, maxC ) ) * uProcCarbonStrength;
}`
  );
  const fragmentRoughness = (
    /* glsl */
    `#include <roughnessmap_fragment>
if ( procCarbonMask > 0.01 ) {
	vec3 cn = abs( normalize( vProcNrm ) );
	vec2 cp = cn.y > 0.6 ? vProcPos.xz : ( cn.x > 0.6 ? vProcPos.zy : vProcPos.xy );
	float invPitch = 190.0;
	vec3 dP = fwidth( vProcPos );
	float towsPerPx = max( dP.x, max( dP.y, dP.z ) ) * invPitch;
	float fade = ( 1.0 - smoothstep( 0.15, 0.32, towsPerPx ) ) * ( 1.0 - smoothstep( 8.0, 24.0, length( vViewPosition ) ) );
	float twill = procCarbonTwill( cp * invPitch ) * fade * procCarbonMask;
	roughnessFactor = mix( roughnessFactor, 0.36, procCarbonMask * 0.72 ) + 0.055 * twill;
	diffuseColor.rgb *= 1.0 + 0.14 * twill;
}`
  );
  return { vertexPatch, vertexBody, fragmentPatch, fragmentMap, fragmentRoughness };
}
function buildGt3LiveryShaders() {
  const p = PORTED_PROJECTION;
  const s = p.atlasSize;
  const w = p.weights;
  const c = p.carbon;
  const topRect = p.panels.top;
  const leftRect = p.panels.left;
  const rightRect = p.panels.right;
  const rearRect = p.panels.rear;
  const frontRect = p.panels.front;
  const vertexPatch = (
    /* glsl */
    `#include <common>
uniform mat4 uGt3Frame;
varying vec3 vGt3Pos;
varying vec3 vGt3Nrm;`
  );
  const vertexBody = (
    /* glsl */
    `#include <begin_vertex>
vGt3Pos = ( uGt3Frame * vec4( position, 1.0 ) ).xyz;
vGt3Nrm = normalize( mat3( uGt3Frame ) * normal );`
  );
  const fragmentPatch = (
    /* glsl */
    `#include <common>
uniform sampler2D uGt3Atlas;
uniform float uGt3Enabled;
uniform float uGt3CarbonStrength;
uniform vec3 uGt3Min;
uniform vec3 uGt3Max;
uniform float uGt3WingRearZ;
uniform float uGt3HoodStartZ;
uniform float uGt3SplitterMaxY;
uniform float uGt3SplitterMinZ;
varying vec3 vGt3Pos;
varying vec3 vGt3Nrm;

vec2 gt3AtlasClamp( vec2 uv, vec2 rectOrigin, vec2 rectSize ) {
	vec2 pad = vec2( ${glslNum(p.padPx)} / ${glslNum(s)} );
	vec2 clamped = clamp( uv, vec2( 0.0 ), vec2( 1.0 ) );
	return rectOrigin + pad + clamped * max( rectSize - pad * 2.0, vec2( 0.0001 ) );
}

float gt3CarbonTwill( vec2 p ) {
	vec2 c = floor( p );
	float warp = step( mod( c.x + c.y, 4.0 ), 1.5 );
	return 2.0 * warp - 1.0;
}`
  );
  const fragmentMap = (
    /* glsl */
    `#include <map_fragment>
float gt3CarbonMask = 0.0;
if ( uGt3Enabled > 0.5 ) {
	vec3 lp = vGt3Pos;
	vec3 ln = normalize( vGt3Nrm );
	vec3 span = max( uGt3Max - uGt3Min, vec3( 0.001 ) );

	// 1) TOP panel: rect (0, 0, 1.0, ${topRect.h}/${s} = ${glslNum(topRect.h / s)})
	vec2 uvTop = vec2( ( lp.z - uGt3Min.z ) / span.z, ( uGt3Max.x - lp.x ) / span.x );
	vec3 colTop = texture2D( uGt3Atlas, gt3AtlasClamp( uvTop, vec2( ${glslNum(topRect.x / s)}, ${glslNum(topRect.y / s)} ), vec2( ${glslNum(topRect.w / s)}, ${glslNum(topRect.h / s)} ) ) ).rgb;

	// 2) LEFT (+X) and RIGHT (-X) SIDE panels: rects (0, ${glslNum(leftRect.y / s)}, 1.0, ${glslNum(leftRect.h / s)}) and (0, ${glslNum(rightRect.y / s)}, 1.0, ${glslNum(rightRect.h / s)})
	vec3 colSide;
	float sideV = ( uGt3Max.y - lp.y ) / span.y;
	if ( ln.x >= 0.0 ) {
		float leftU = ( uGt3Max.z - lp.z ) / span.z;
		colSide = texture2D( uGt3Atlas, gt3AtlasClamp( vec2( leftU, sideV ), vec2( ${glslNum(leftRect.x / s)}, ${glslNum(leftRect.y / s)} ), vec2( ${glslNum(leftRect.w / s)}, ${glslNum(leftRect.h / s)} ) ) ).rgb;
	} else {
		float rightU = ( lp.z - uGt3Min.z ) / span.z;
		colSide = texture2D( uGt3Atlas, gt3AtlasClamp( vec2( rightU, sideV ), vec2( ${glslNum(rightRect.x / s)}, ${glslNum(rightRect.y / s)} ), vec2( ${glslNum(rightRect.w / s)}, ${glslNum(rightRect.h / s)} ) ) ).rgb;
	}

	// 3) REAR (-Z) and FRONT (+Z) panels: rects (0, ${glslNum(rearRect.y / s)}, ${glslNum(rearRect.w / s)}, ${glslNum(rearRect.h / s)}) and (${glslNum(frontRect.x / s)}, ${glslNum(frontRect.y / s)}, ${glslNum(frontRect.w / s)}, ${glslNum(frontRect.h / s)})
	vec3 colEnd;
	if ( ln.z < 0.0 ) {
		vec2 uvRear = vec2( ( uGt3Max.x - lp.x ) / span.x, sideV );
		colEnd = texture2D( uGt3Atlas, gt3AtlasClamp( uvRear, vec2( ${glslNum(rearRect.x / s)}, ${glslNum(rearRect.y / s)} ), vec2( ${glslNum(rearRect.w / s)}, ${glslNum(rearRect.h / s)} ) ) ).rgb;
	} else {
		vec2 uvFront = vec2( ( lp.x - uGt3Min.x ) / span.x, sideV );
		colEnd = texture2D( uGt3Atlas, gt3AtlasClamp( uvFront, vec2( ${glslNum(frontRect.x / s)}, ${glslNum(frontRect.y / s)} ), vec2( ${glslNum(frontRect.w / s)}, ${glslNum(frontRect.h / s)} ) ) ).rgb;
	}

	// Sharp tri-orthographic weights so hood/door/rear graphics stay crisp with zero ghosting
	float wx = pow( abs( ln.x ), ${glslNum(w.xPower)} );
	float wy = pow( max( ln.y, 0.0 ) + ${glslFixed2(w.yNegScale)} * max( -ln.y, 0.0 ), ${glslNum(w.yPower)} );
	float wz = pow( abs( ln.z ), ${glslNum(w.zPower)} );

	// Keep gently sloped GT3 hoods sharp on the TOP projection
	if ( lp.z > uGt3HoodStartZ && lp.y > 0.50 && ln.y > ${glslFixed2(w.hoodNyMin)} ) {
		wy *= ${glslNum(w.gt3HoodWyMul)};
	}
	// Rear wing mainplane top/rear crispness & wing endplate side crispness
	if ( lp.z < uGt3WingRearZ && lp.y > 1.00 ) {
		if ( abs( lp.x ) < ${glslFixed2(w.wingAbsXMax)} ) {
			if ( ln.z < ${glslFixed2(w.wingRearNzMax)} ) wz = max( wz, ${glslNum(w.wingMainMinWeight)} );
			else wy = max( wy, ${glslNum(w.wingMainMinWeight)} );
		} else {
			wx = max( wx, ${glslNum(w.wingEndplateWxMin)} );
		}
	}

	vec3 livCol = ( colTop * wy + colSide * wx + colEnd * wz ) / max( wx + wy + wz, 1e-4 );

	// Keep the protruding AMG GT3 Evo front aero splitter tray exposed dark carbon fiber
	if ( uGt3SplitterMaxY > 0.0 && lp.y < uGt3SplitterMaxY && lp.z > uGt3SplitterMinZ ) {
		livCol = vec3( 0.011, 0.012, 0.015 );
	}

	diffuseColor.rgb = livCol;

	// Detect exposed dark carbon regions (linear max channel < 0.025) for 2x2 twill weave roughness sheen
	float maxC = max( livCol.r, max( livCol.g, livCol.b ) );
	gt3CarbonMask = ( 1.0 - smoothstep( ${glslFixed3(c.smoothFrom)}, ${glslFixed3(c.smoothTo)}, maxC ) ) * uGt3CarbonStrength;
}`
  );
  const fragmentRoughness = (
    /* glsl */
    `#include <roughnessmap_fragment>
if ( gt3CarbonMask > 0.01 ) {
	vec3 cn = abs( normalize( vGt3Nrm ) );
	vec2 cp = cn.y > 0.6 ? vGt3Pos.xz : ( cn.x > 0.6 ? vGt3Pos.zy : vGt3Pos.xy );
	float invPitch = 190.0;
	vec3 dP = fwidth( vGt3Pos );
	float towsPerPx = max( dP.x, max( dP.y, dP.z ) ) * invPitch;
	float fade = ( 1.0 - smoothstep( 0.15, 0.32, towsPerPx ) ) * ( 1.0 - smoothstep( 8.0, 24.0, length( vViewPosition ) ) );
	float twill = gt3CarbonTwill( cp * invPitch ) * fade * gt3CarbonMask;
	roughnessFactor = mix( roughnessFactor, 0.36, gt3CarbonMask * 0.72 ) + 0.055 * twill;
	diffuseColor.rgb *= 1.0 + 0.14 * twill;
}`
  );
  return { vertexPatch, vertexBody, fragmentPatch, fragmentMap, fragmentRoughness };
}
var PORTED_LIVERY_SHADERS = buildPortedLiveryShaders();
var GT3_LIVERY_SHADERS = buildGt3LiveryShaders();
var F1_UNFOLD = {
  atlasSize: 2048,
  padPx: 2,
  /** Half the body area's height, in metres over the body: centre line across the middle, the car's left (+X) above */
  sMax: 1.6,
  panels: {
    // 2048 px for 5.6 m along the car and 1170 px for 3.2 m across: the same 365.7 px/m both ways
    body: { x: 0, y: 0, w: 2048, h: 1170 },
    // Side views at 242.6 px/m both ways (5.6 m x 1.15 m), for parts that stand above the body
    sideLeft: { x: 0, y: 1170, w: 1359, h: 279 },
    sideRight: { x: 0, y: 1449, w: 1359, h: 279 },
    rear: F1_PROJECTION.panels.rear,
    front: F1_PROJECTION.panels.front,
    fwEndplateLeft: F1_PROJECTION.panels.fwEndplateLeft,
    fwEndplateRight: F1_PROJECTION.panels.fwEndplateRight
  },
  /** Height above the (dilated) envelope over which side-facing parts hand over from the body area to the side views */
  appendageFrom: 0.02,
  appendageTo: 0.06,
  envelope: {
    /** Rows along the car (zMin..zMax of F1_PROJECTION: 12.6 mm apart) */
    nz: 448,
    /** Columns out from the centre line (0..profile xMax) */
    nx: 128,
    /** Morphological opening radius in cells: drops fins, pylons and thin plates from the envelope */
    openCells: 3,
    /** Dilation radius in cells of the height that decides whether a part stands above the body */
    dilateCells: 2,
    /** The envelope is widened by this many cells after the opening, so the body's own walls sit just inside it */
    padCells: 2,
    /** Height stored in the file in units of 0.1 mm */
    heightUnitM: 1e-4,
    /** Subdivision step (m) when sampling triangles into the height grid */
    sampleStepM: 6e-3,
    fileMagic: "LCUE",
    fileVersion: 1
  }
};
var INF = 9;
var F1_UNFOLD_PROFILES = {
  lc26: {
    xMax: 0.95,
    exclude: [
      { z: [-INF, -2], y: [0.5, INF], absX: [0, INF] },
      // rear wing and its pylons
      { z: [-INF, -2.1], y: [-INF, INF], absX: [0.3, INF] },
      // rear wing endplates
      { z: [-0.25, 0.75], y: [0.74, INF], absX: [0, 0.45] },
      // halo
      { z: [0.3, 0.62], y: [0.66, INF], absX: [0.3, INF] },
      // mirrors
      { z: [1.8, INF], y: [-INF, INF], absX: [0.19, INF] },
      // front wing beside the nose
      { z: [1.8, INF], y: [-INF, 0.24], absX: [0, INF] },
      // front wing under the nose
      { z: [-0.65, -0.2], y: [1, INF], absX: [0, INF] }
      // camera pod on the airbox
    ]
  },
  lc25: {
    xMax: 1.1,
    exclude: [
      { z: [-INF, -2], y: [0.5, INF], absX: [0, INF] },
      // rear wing and its pylons
      { z: [-INF, -2.15], y: [-INF, INF], absX: [0.3, INF] },
      // rear wing endplates
      { z: [-0.3, 0.75], y: [0.78, INF], absX: [0, 0.45] },
      // halo
      { z: [0.1, 0.5], y: [0.75, INF], absX: [0.5, INF] },
      // mirrors
      { z: [1.85, INF], y: [-INF, INF], absX: [0.2, INF] },
      // front wing beside the nose
      { z: [1.85, INF], y: [-INF, 0.3], absX: [0, INF] }
      // front wing under the nose
    ]
  }
};
function buildF1UnfoldLiveryShaders() {
  const p = F1_PROJECTION;
  const u = F1_UNFOLD;
  const b = p.bounds;
  const s = u.atlasSize;
  const fw = p.fwEndplate;
  const halo = p.haloInner;
  const rf = p.rearFace;
  const ff = p.frontFace;
  const w = p.weights;
  const c = p.carbon;
  const body = u.panels.body;
  const sl = u.panels.sideLeft;
  const sr = u.panels.sideRight;
  const rearRect = u.panels.rear;
  const frontRect = u.panels.front;
  const fwLRect = u.panels.fwEndplateLeft;
  const fwRRect = u.panels.fwEndplateRight;
  const views = buildF1LiveryShaders();
  const rect = (r) => `vec2( ${glslNum(r.x / s)}, ${glslNum(r.y / s)} ), vec2( ${glslNum(r.w / s)}, ${glslNum(r.h / s)} )`;
  const fragmentPatch = (
    /* glsl */
    `${views.fragmentPatch}
uniform sampler2D uLiveryEnvelope;
// zMin, zMax, xMax of the envelope grid, then its columns (x) and rows (z)
uniform vec3 uLiveryEnvelopeGrid;
uniform vec2 uLiveryEnvelopeSize;

// Arc length beyond |x|, envelope height and dilated height at this point of the floor plan
vec3 f1UnfoldEnvelope( float z, float ax ) {
	vec2 cell = vec2( clamp( ax / uLiveryEnvelopeGrid.z, 0.0, 1.0 ) * ( uLiveryEnvelopeSize.x - 1.0 ), clamp( ( z - uLiveryEnvelopeGrid.x ) / ( uLiveryEnvelopeGrid.y - uLiveryEnvelopeGrid.x ), 0.0, 1.0 ) * ( uLiveryEnvelopeSize.y - 1.0 ) );
	return texture2D( uLiveryEnvelope, ( cell + 0.5 ) / uLiveryEnvelopeSize ).rgb;
}`
  );
  const fragmentMap = (
    /* glsl */
    `#include <map_fragment>
float f1CarbonMask = 0.0;
if ( uLiveryEnabled > 0.5 ) {
	vec3 lp = vLivPos;
	vec3 ln = normalize( vLivNrm );

	// Distance over the body from the centre line: walls below the envelope add their depth under it, undersides don't
	float ax = abs( lp.x );
	float sgn = lp.x >= 0.0 ? 1.0 : -1.0;
	vec3 env = f1UnfoldEnvelope( lp.z, ax );
	float arc = env.r + ax;
	float below = max( env.g - lp.y, 0.0 );
	float sBody = sgn * ( arc + below );
	float sTop = sgn * ( arc + ( ln.y >= 0.0 ? below : 0.0 ) );
	float bodyU = ( lp.z - (${glslFixed2(b.zMin)}) ) / ${glslFixed2(b.zSpan)};

	// 1) BODY area, as the top-facing part sees it
	vec3 colTop = texture2D( uLiveryAtlas, f1AtlasClamp( vec2( bodyU, ( ${glslNum(u.sMax)} - sTop ) / ${glslNum(2 * u.sMax)} ), ${rect(body)} ) ).rgb;

	// 2) Side-facing part: front wing endplates keep their panels; walls take the body area; parts standing above the
	// body (wings, halo, mirrors) hand over to the side views
	vec3 colSide;
	bool isLeftSide = ln.x >= 0.0;
	if ( lp.z > ${glslFixed2(fw.zMinTrigger)} && abs( lp.x ) > ${glslFixed2(fw.absXMinTrigger)} ) {
		float fwU = isLeftSide ? ( ${glslFixed2(fw.zMax)} - lp.z ) / ${glslFixed2(fw.zSpan)} : ( lp.z - ${glslFixed2(fw.zMin)} ) / ${glslFixed2(fw.zSpan)};
		float fwV = ( ${glslFixed2(fw.yMax)} - lp.y ) / ${glslFixed2(fw.ySpan)};
		float fwY0 = isLeftSide ? ${glslNum(fwLRect.y / s)} : ${glslNum(fwRRect.y / s)};
		colSide = texture2D( uLiveryAtlas, f1AtlasClamp( vec2( fwU, fwV ), vec2( ${glslNum(fwLRect.x / s)}, fwY0 ), vec2( ${glslNum(fwLRect.w / s)}, ${glslNum(fwLRect.h / s)} ) ) ).rgb;
	} else {
		vec3 colBody = texture2D( uLiveryAtlas, f1AtlasClamp( vec2( bodyU, ( ${glslNum(u.sMax)} - sBody ) / ${glslNum(2 * u.sMax)} ), ${rect(body)} ) ).rgb;
		vec3 colApp;
		if ( isLeftSide ) {
			colApp = texture2D( uLiveryAtlas, f1AtlasClamp( vec2( ( ${glslFixed2(b.zMax)} - lp.z ) / ${glslFixed2(b.zSpan)}, ( ${glslFixed2(b.yMax)} - lp.y ) / ${glslFixed2(b.ySpan)} ), ${rect(sl)} ) ).rgb;
		} else {
			colApp = texture2D( uLiveryAtlas, f1AtlasClamp( vec2( ( lp.z - (${glslFixed2(b.zMin)}) ) / ${glslFixed2(b.zSpan)}, ( ${glslFixed2(b.yMax)} - lp.y ) / ${glslFixed2(b.ySpan)} ), ${rect(sr)} ) ).rgb;
		}
		colSide = mix( colBody, colApp, smoothstep( ${glslFixed2(u.appendageFrom)}, ${glslFixed2(u.appendageTo)}, lp.y - env.b ) );
	}

	// The halo's inner faces take the body area's colour, like the rest of the hoop
	if ( lp.y > ${glslFixed2(halo.yMin)} && lp.z > ${glslFixed2(halo.zMin)} && lp.z < ${glslFixed2(halo.zMax)} && abs( lp.x ) < ${glslFixed2(halo.absXMax)} && ln.x * lp.x < 0.0 ) {
		colSide = colTop;
	}

	// 3) REAR / FRONT face panel (as in the six-view layout)
	vec3 colEnd;
	if ( ln.z < 0.0 ) {
		vec2 uvRear = vec2( ( ${glslFixed2(rf.xMax)} - lp.x ) / ${glslFixed2(rf.xSpan)}, ( ${glslFixed2(rf.yMax)} - lp.y ) / ${glslFixed2(rf.ySpan)} );
		colEnd = texture2D( uLiveryAtlas, f1AtlasClamp( uvRear, ${rect(rearRect)} ) ).rgb;
		float midCar = smoothstep( ${glslFixed2(rf.midCarZFrom)}, ${glslFixed2(rf.midCarZTo)}, lp.z ) * smoothstep( ${glslFixed2(rf.midCarYFrom)}, ${glslFixed2(rf.midCarYTo)}, lp.y );
		colEnd = mix( colEnd, colTop, midCar );
	} else {
		vec2 uvFront = vec2( ( lp.x - (${glslFixed2(b.xMin)}) ) / ${glslFixed2(b.xSpan)}, ( ${glslFixed2(ff.yMax)} - lp.y ) / ${glslFixed2(ff.ySpan)} );
		colEnd = texture2D( uLiveryAtlas, f1AtlasClamp( uvFront, ${rect(frontRect)} ) ).rgb;
	}

	float wx = pow( abs( ln.x ), ${glslNum(w.xPower)} );
	float wy = pow( max( ln.y, 0.0 ) + ${glslFixed2(w.yNegScale)} * max( -ln.y, 0.0 ), ${glslNum(w.yPower)} );
	float wz = pow( abs( ln.z ), ${glslNum(w.zPower)} );
	if ( lp.z < ${glslFixed2(w.rearWingZMax)} && lp.y > ${glslFixed2(w.rearWingYMin)} && abs( lp.x ) < ${glslFixed2(w.rearWingAbsXMax)} && ln.z < ${glslFixed2(w.rearWingNzMax)} ) {
		wz = max( wz, ${glslNum(w.rearWingWzMin)} );
	}
	vec3 livCol = ( colTop * wy + colSide * wx + colEnd * wz ) / max( wx + wy + wz, 1e-4 );
	diffuseColor.rgb = livCol;

	float maxC = max( livCol.r, max( livCol.g, livCol.b ) );
	f1CarbonMask = ( 1.0 - smoothstep( ${glslFixed3(c.smoothFrom)}, ${glslFixed3(c.smoothTo)}, maxC ) ) * uLiveryCarbonStrength;
}`
  );
  return {
    vertexPatch: views.vertexPatch,
    vertexBody: views.vertexBody,
    fragmentPatch,
    fragmentMap,
    fragmentRoughness: views.fragmentRoughness
  };
}
var F1_UNFOLD_LIVERY_SHADERS = buildF1UnfoldLiveryShaders();

// src/lib/render/lc-gt3-livery-painter.ts
var LC_GT3_ATLAS_SIZE = PORTED_PROJECTION.atlasSize;
var TOP_H = PORTED_PROJECTION.panels.top.h;
var SIDE_H = PORTED_PROJECTION.panels.left.h;
var LEFT_Y = PORTED_PROJECTION.panels.left.y;
var RIGHT_Y = PORTED_PROJECTION.panels.right.y;
var BOTTOM_Y = PORTED_PROJECTION.panels.rear.y;
var BOTTOM_H = PORTED_PROJECTION.panels.rear.h;
var HALF_W = PORTED_PROJECTION.panels.rear.w;
var topX = (zN) => zN * LC_GT3_ATLAS_SIZE;
var topY = (xN) => (0.5 - xN * 0.5) * TOP_H;
var topPts = (coords) => coords.map(([zN, xN]) => [topX(zN), topY(xN)]);
var rearX = (xN) => (0.5 - xN * 0.5) * HALF_W;
var frontX = (xN) => HALF_W + (0.5 + xN * 0.5) * HALF_W;
var endY = (yN) => BOTTOM_Y + (1 - yN) * BOTTOM_H;
function makeSideMapper(isLeft) {
  const y0 = isLeft ? LEFT_Y : RIGHT_Y;
  const x = (zN) => isLeft ? (1 - zN) * LC_GT3_ATLAS_SIZE : zN * LC_GT3_ATLAS_SIZE;
  const y = (yN) => y0 + (1 - yN) * SIDE_H;
  return { isLeft, x, y, pts: (coords) => coords.map(([zN, yN]) => [x(zN), y(yN)]) };
}
function clipRect(ctx, x, y, w, h, draw) {
  ctx.save();
  ctx.beginPath();
  ctx.rect(x, y, w, h);
  ctx.clip();
  draw();
  ctx.restore();
}
function paintTop(ctx, fn) {
  clipRect(ctx, 0, 0, LC_GT3_ATLAS_SIZE, TOP_H, fn);
}
function paintSides(ctx, fn) {
  for (const isLeft of [true, false]) {
    const m = makeSideMapper(isLeft);
    clipRect(ctx, 0, isLeft ? LEFT_Y : RIGHT_Y, LC_GT3_ATLAS_SIZE, SIDE_H, () => fn(m));
  }
}
function paintRear(ctx, fn) {
  clipRect(ctx, 0, BOTTOM_Y, HALF_W, BOTTOM_H, fn);
}
function paintFront(ctx, fn) {
  clipRect(ctx, HALF_W, BOTTOM_Y, HALF_W, BOTTOM_H, fn);
}
function createCarbonFill(ctx) {
  if (typeof document === "undefined" || typeof ctx.createPattern !== "function") return "#11151b";
  const tile = document.createElement("canvas");
  tile.width = 16;
  tile.height = 16;
  const tc = tile.getContext("2d");
  if (!tc || typeof tc.fillRect !== "function") return "#11151b";
  tc.fillStyle = "#10141a";
  tc.fillRect(0, 0, 16, 16);
  for (let y = 0; y < 16; y += 4) {
    for (let x = 0; x < 16; x += 4) {
      const p = (x + y) / 4 % 4;
      tc.fillStyle = p < 2 ? "#1a2029" : "#0c1015";
      tc.fillRect(x, y, 4, 4);
    }
  }
  return ctx.createPattern(tile, "repeat") ?? "#11151b";
}
function fillPoly(ctx, pts, fill) {
  if (pts.length < 3) return;
  ctx.beginPath();
  ctx.moveTo(pts[0][0], pts[0][1]);
  for (let i = 1; i < pts.length; i++) ctx.lineTo(pts[i][0], pts[i][1]);
  ctx.closePath();
  ctx.fillStyle = fill;
  ctx.fill();
}
function strokePolyline(ctx, pts, color, width) {
  if (pts.length < 2) return;
  ctx.beginPath();
  ctx.moveTo(pts[0][0], pts[0][1]);
  for (let i = 1; i < pts.length; i++) ctx.lineTo(pts[i][0], pts[i][1]);
  ctx.strokeStyle = color;
  ctx.lineWidth = width;
  ctx.lineJoin = "round";
  ctx.lineCap = "butt";
  ctx.stroke();
}
function fillTopMirror(ctx, coords, fill) {
  fillPoly(ctx, topPts(coords), fill);
  fillPoly(ctx, topPts(coords.map(([z, x]) => [z, -x])), fill);
}
function strokeTopMirror(ctx, coords, color, width) {
  strokePolyline(ctx, topPts(coords), color, width);
  strokePolyline(ctx, topPts(coords.map(([z, x]) => [z, -x])), color, width);
}
function drawStyledText(ctx, text2, fontPx, color, opts) {
  if (typeof ctx.fillText !== "function") return;
  const weight = opts?.weight ?? 900;
  ctx.font = `${opts?.italic ? "italic " : ""}${weight} ${fontPx}px "Arial Black", Arial, sans-serif`;
  ctx.textAlign = "center";
  ctx.textBaseline = "middle";
  if (opts?.outline && typeof ctx.strokeText === "function") {
    ctx.strokeStyle = opts.outline;
    ctx.lineWidth = opts.outlineW ?? Math.max(3, fontPx * 0.12);
    ctx.lineJoin = "round";
    ctx.strokeText(text2, 0, 0, opts.maxW);
  }
  ctx.fillStyle = color;
  ctx.fillText(text2, 0, 0, opts?.maxW);
}
function drawTopText(ctx, text2, zN, xN, fontPx, color, opts) {
  ctx.save();
  ctx.translate(topX(zN), topY(xN));
  ctx.rotate(-Math.PI / 2);
  drawStyledText(ctx, text2, fontPx, color, opts);
  ctx.restore();
}
function drawSideText(ctx, m, text2, zN, yN, fontPx, color, opts) {
  ctx.save();
  ctx.translate(m.x(zN), m.y(yN));
  drawStyledText(ctx, text2, fontPx, color, opts);
  ctx.restore();
}
function drawEndText(ctx, isRear, text2, xN, yN, fontPx, color, opts) {
  ctx.save();
  ctx.translate(isRear ? rearX(xN) : frontX(xN), endY(yN));
  drawStyledText(ctx, text2, fontPx, color, opts);
  ctx.restore();
}
function drawGt3Plate(ctx, cx, cy, w, h, number, style, rotationRad = 0) {
  ctx.save();
  ctx.translate(cx, cy);
  ctx.rotate(rotationRad);
  const x0 = -w / 2;
  const y0 = -h / 2;
  const headerH = h * 0.25;
  ctx.fillStyle = "rgba(0,0,0,0.34)";
  ctx.fillRect(x0 + 3, y0 + 3, w, h);
  ctx.fillStyle = style.bg;
  ctx.fillRect(x0, y0, w, h);
  ctx.fillStyle = style.headerBg;
  ctx.fillRect(x0, y0, w, headerH);
  if (style.accent) {
    ctx.fillStyle = style.accent;
    ctx.fillRect(x0, y0 + headerH, w, Math.max(3, h * 0.032));
  }
  ctx.strokeStyle = style.border;
  ctx.lineWidth = Math.max(3, w * 0.028);
  ctx.strokeRect(x0, y0, w, h);
  if (typeof ctx.fillText === "function") {
    ctx.fillStyle = style.headerText;
    ctx.font = `900 ${Math.round(headerH * 0.62)}px "Arial Black", Arial, sans-serif`;
    ctx.textAlign = "center";
    ctx.textBaseline = "middle";
    ctx.fillText(style.headerLabel, 0, y0 + headerH * 0.54, w * 0.88);
    const numPx = Math.round(h * (number.length >= 3 ? 0.44 : number.length === 2 ? 0.54 : 0.6));
    ctx.fillStyle = style.text;
    ctx.font = `italic 900 ${numPx}px "Arial Black", Impact, Arial, sans-serif`;
    ctx.fillText(number, -1, y0 + headerH + (h - headerH) * 0.54, w * 0.86);
  }
  ctx.restore();
}
function paintMirrorCaps(ctx, base, stripe) {
  paintTop(ctx, () => {
    fillTopMirror(
      ctx,
      [
        [0.462, 0.84],
        [0.508, 0.84],
        [0.508, 1],
        [0.462, 1]
      ],
      base
    );
    if (stripe) {
      fillTopMirror(
        ctx,
        [
          [0.483, 0.845],
          [0.495, 0.845],
          [0.495, 1],
          [0.483, 1]
        ],
        stripe
      );
    }
  });
  paintRear(ctx, () => {
    const yTop = endY(0.78);
    const h = endY(0.64) - yTop;
    ctx.fillStyle = base;
    ctx.fillRect(0, yTop, HALF_W * 0.11, h);
    ctx.fillRect(HALF_W * 0.89, yTop, HALF_W * 0.11, h);
    if (stripe) {
      ctx.fillStyle = stripe;
      ctx.fillRect(0, endY(0.725), HALF_W * 0.11, 7);
      ctx.fillRect(HALF_W * 0.89, endY(0.725), HALF_W * 0.11, 7);
    }
  });
  paintFront(ctx, () => {
    const yTop = endY(0.78);
    const h = endY(0.64) - yTop;
    ctx.fillStyle = base;
    ctx.fillRect(HALF_W, yTop, HALF_W * 0.11, h);
    ctx.fillRect(HALF_W + HALF_W * 0.89, yTop, HALF_W * 0.11, h);
    if (stripe) {
      ctx.fillStyle = stripe;
      ctx.fillRect(HALF_W, endY(0.725), HALF_W * 0.11, 7);
      ctx.fillRect(HALF_W + HALF_W * 0.89, endY(0.725), HALF_W * 0.11, 7);
    }
  });
}
function paintRaceStencils(ctx, arrowColor, fuelRingColor, frontArrowXN = 0.24) {
  paintTop(ctx, () => {
    fillPoly(
      ctx,
      topPts([
        [0.972, frontArrowXN],
        [0.954, frontArrowXN - 0.018],
        [0.954, frontArrowXN + 0.018]
      ]),
      arrowColor
    );
    fillPoly(
      ctx,
      topPts([
        [0.028, -0.22],
        [0.046, -0.202],
        [0.046, -0.238]
      ]),
      arrowColor
    );
    ctx.save();
    ctx.beginPath();
    ctx.arc(topX(0.175), topY(-0.805), 22, 0, Math.PI * 2);
    ctx.strokeStyle = fuelRingColor;
    ctx.lineWidth = 3.5;
    ctx.stroke();
    ctx.restore();
  });
}
function drawLcHexCrest(ctx, cx, cy, r, fill, accent, stroke, rot = 0) {
  ctx.save();
  ctx.translate(cx, cy);
  ctx.rotate(rot);
  ctx.beginPath();
  ctx.moveTo(-r * 1.15, 0);
  ctx.lineTo(-r * 0.58, -r * 0.72);
  ctx.lineTo(r * 0.58, -r * 0.72);
  ctx.lineTo(r * 1.15, 0);
  ctx.lineTo(r * 0.58, r * 0.72);
  ctx.lineTo(-r * 0.58, r * 0.72);
  ctx.closePath();
  ctx.fillStyle = fill;
  ctx.fill();
  ctx.strokeStyle = stroke;
  ctx.lineWidth = Math.max(2, r * 0.11);
  ctx.stroke();
  ctx.fillStyle = accent;
  ctx.beginPath();
  ctx.moveTo(-r * 0.52, -r * 0.34);
  ctx.lineTo(-r * 0.08, -r * 0.34);
  ctx.lineTo(r * 0.22, 0);
  ctx.lineTo(-r * 0.08, r * 0.34);
  ctx.lineTo(-r * 0.52, r * 0.34);
  ctx.lineTo(-r * 0.22, 0);
  ctx.closePath();
  ctx.fill();
  ctx.fillStyle = stroke;
  ctx.beginPath();
  ctx.moveTo(r * 0.14, -r * 0.34);
  ctx.lineTo(r * 0.42, -r * 0.34);
  ctx.lineTo(r * 0.72, 0);
  ctx.lineTo(r * 0.42, r * 0.34);
  ctx.lineTo(r * 0.14, r * 0.34);
  ctx.lineTo(r * 0.44, 0);
  ctx.closePath();
  ctx.fill();
  ctx.restore();
}
function drawNordCompass(ctx, cx, cy, r, primary, accent, highlight, rot = 0) {
  ctx.save();
  ctx.translate(cx, cy);
  ctx.rotate(rot);
  ctx.beginPath();
  ctx.arc(0, 0, r * 0.94, 0, Math.PI * 2);
  ctx.fillStyle = primary;
  ctx.fill();
  ctx.strokeStyle = highlight;
  ctx.lineWidth = Math.max(2, r * 0.1);
  ctx.stroke();
  ctx.beginPath();
  ctx.moveTo(0, -r * 0.78);
  ctx.lineTo(r * 0.22, -r * 0.22);
  ctx.lineTo(r * 0.78, 0);
  ctx.lineTo(r * 0.22, r * 0.22);
  ctx.lineTo(0, r * 0.78);
  ctx.lineTo(-r * 0.22, r * 0.22);
  ctx.lineTo(-r * 0.78, 0);
  ctx.lineTo(-r * 0.22, -r * 0.22);
  ctx.closePath();
  ctx.fillStyle = accent;
  ctx.fill();
  ctx.beginPath();
  ctx.moveTo(0, -r * 0.32);
  ctx.lineTo(r * 0.32, 0);
  ctx.lineTo(0, r * 0.32);
  ctx.lineTo(-r * 0.32, 0);
  ctx.closePath();
  ctx.fillStyle = highlight;
  ctx.fill();
  ctx.restore();
}
function drawVermigliaShield(ctx, cx, cy, r, red, gold, ivory, rot = 0) {
  ctx.save();
  ctx.translate(cx, cy);
  ctx.rotate(rot);
  ctx.beginPath();
  ctx.moveTo(-r * 0.78, -r * 0.85);
  ctx.lineTo(r * 0.78, -r * 0.85);
  ctx.lineTo(r * 0.78, r * 0.05);
  ctx.quadraticCurveTo(r * 0.72, r * 0.65, 0, r * 0.98);
  ctx.quadraticCurveTo(-r * 0.72, r * 0.65, -r * 0.78, r * 0.05);
  ctx.closePath();
  ctx.fillStyle = red;
  ctx.fill();
  ctx.strokeStyle = gold;
  ctx.lineWidth = Math.max(2.5, r * 0.14);
  ctx.stroke();
  ctx.save();
  ctx.clip();
  ctx.fillStyle = ivory;
  ctx.beginPath();
  ctx.moveTo(-r, -r * 0.25);
  ctx.lineTo(r, -r * 0.25);
  ctx.lineTo(r, r * 0.12);
  ctx.lineTo(-r, r * 0.12);
  ctx.closePath();
  ctx.fill();
  ctx.strokeStyle = gold;
  ctx.lineWidth = Math.max(2, r * 0.11);
  ctx.beginPath();
  ctx.moveTo(-r * 0.45, -r * 0.56);
  ctx.lineTo(0, r * 0.56);
  ctx.lineTo(r * 0.45, -r * 0.56);
  ctx.stroke();
  ctx.restore();
  ctx.restore();
}
function drawHorizonArc(ctx, cx, cy, r, orange, amber, bone, navy, rot = 0) {
  ctx.save();
  ctx.translate(cx, cy);
  ctx.rotate(rot);
  ctx.beginPath();
  ctx.arc(0, 0, r * 0.96, 0, Math.PI * 2);
  ctx.fillStyle = navy;
  ctx.fill();
  ctx.strokeStyle = bone;
  ctx.lineWidth = Math.max(2, r * 0.09);
  ctx.stroke();
  ctx.beginPath();
  ctx.arc(0, r * 0.06, r * 0.64, Math.PI, 0, false);
  ctx.closePath();
  ctx.fillStyle = orange;
  ctx.fill();
  ctx.beginPath();
  ctx.arc(0, r * 0.06, r * 0.36, Math.PI, 0, false);
  ctx.closePath();
  ctx.fillStyle = amber;
  ctx.fill();
  ctx.fillStyle = bone;
  ctx.fillRect(-r * 0.72, r * 0.14, r * 1.44, r * 0.11);
  ctx.fillStyle = orange;
  ctx.fillRect(-r * 0.56, r * 0.34, r * 1.12, r * 0.1);
  ctx.fillStyle = amber;
  ctx.fillRect(-r * 0.36, r * 0.53, r * 0.72, r * 0.09);
  ctx.restore();
}
function drawAlpineCrest(ctx, cx, cy, r, pine, copper, cream, rot = 0) {
  ctx.save();
  ctx.translate(cx, cy);
  ctx.rotate(rot);
  ctx.beginPath();
  ctx.moveTo(0, -r * 0.95);
  ctx.lineTo(r * 0.95, 0);
  ctx.lineTo(0, r * 0.95);
  ctx.lineTo(-r * 0.95, 0);
  ctx.closePath();
  ctx.fillStyle = pine;
  ctx.fill();
  ctx.strokeStyle = copper;
  ctx.lineWidth = Math.max(2.5, r * 0.12);
  ctx.stroke();
  ctx.fillStyle = cream;
  ctx.beginPath();
  ctx.moveTo(-r * 0.58, r * 0.22);
  ctx.lineTo(-r * 0.16, -r * 0.44);
  ctx.lineTo(r * 0.08, -r * 0.04);
  ctx.lineTo(r * 0.28, -r * 0.36);
  ctx.lineTo(r * 0.58, r * 0.22);
  ctx.closePath();
  ctx.fill();
  ctx.fillStyle = copper;
  ctx.fillRect(-r * 0.44, r * 0.32, r * 0.88, r * 0.12);
  ctx.restore();
}
function drawStealthPrism(ctx, cx, cy, r, volt, graphite, dark, rot = 0) {
  ctx.save();
  ctx.translate(cx, cy);
  ctx.rotate(rot);
  ctx.beginPath();
  ctx.moveTo(-r * 0.95, r * 0.45);
  ctx.lineTo(-r * 0.35, -r * 0.72);
  ctx.lineTo(r * 0.95, -r * 0.45);
  ctx.lineTo(r * 0.35, r * 0.72);
  ctx.closePath();
  ctx.fillStyle = dark;
  ctx.fill();
  ctx.strokeStyle = volt;
  ctx.lineWidth = Math.max(2.5, r * 0.11);
  ctx.stroke();
  ctx.fillStyle = volt;
  ctx.beginPath();
  ctx.moveTo(-r * 0.52, r * 0.25);
  ctx.lineTo(-r * 0.02, -r * 0.45);
  ctx.lineTo(r * 0.18, -r * 0.45);
  ctx.lineTo(-r * 0.32, r * 0.25);
  ctx.closePath();
  ctx.fill();
  ctx.fillStyle = graphite;
  ctx.beginPath();
  ctx.moveTo(r * 0.04, r * 0.42);
  ctx.lineTo(r * 0.54, -r * 0.28);
  ctx.lineTo(r * 0.3, -r * 0.28);
  ctx.lineTo(-r * 0.2, r * 0.42);
  ctx.closePath();
  ctx.fill();
  ctx.restore();
}
function paintWorksInverted(ctx) {
  const tealDark = "#004e58";
  const tealMid = "#006d78";
  const tealBright = "#008794";
  const white = "#eef2f5";
  const mint = "#2dd4bf";
  const dark = "#10151b";
  const carbon = createCarbonFill(ctx);
  const plate = {
    bg: white,
    text: "#0b1117",
    headerBg: tealMid,
    headerText: "#ffffff",
    headerLabel: "LC-GT3",
    border: dark,
    accent: mint
  };
  paintTop(ctx, () => {
    const g = ctx.createLinearGradient(0, 0, LC_GT3_ATLAS_SIZE, 0);
    g.addColorStop(0, tealDark);
    g.addColorStop(0.48, tealBright);
    g.addColorStop(1, tealMid);
    ctx.fillStyle = g;
    ctx.fillRect(0, 0, LC_GT3_ATLAS_SIZE, TOP_H);
    fillPoly(
      ctx,
      topPts([
        [0.6, -0.3],
        [0.955, -0.2],
        [0.985, 0],
        [0.955, 0.2],
        [0.6, 0.3]
      ]),
      carbon
    );
    fillTopMirror(
      ctx,
      [
        [0.6, 0.295],
        [0.955, 0.195],
        [0.96, 0.228],
        [0.6, 0.335]
      ],
      white
    );
    strokeTopMirror(
      ctx,
      [
        [0.6, 0.285],
        [0.952, 0.185],
        [0.98, 0]
      ],
      mint,
      5
    );
    fillTopMirror(
      ctx,
      [
        [0.01, 0.56],
        [0.14, 0.64],
        [0.34, 0.72],
        [0.68, 0.8],
        [0.78, 0.86],
        [0.74, 0.94],
        [0.32, 0.88],
        [0.08, 0.84],
        [0.01, 0.78]
      ],
      white
    );
    strokeTopMirror(
      ctx,
      [
        [0.02, 0.555],
        [0.14, 0.635],
        [0.34, 0.715],
        [0.68, 0.795]
      ],
      mint,
      6
    );
    fillPoly(
      ctx,
      topPts([
        [0.27, -0.34],
        [0.47, -0.34],
        [0.47, 0.34],
        [0.27, 0.34]
      ]),
      dark
    );
    fillTopMirror(
      ctx,
      [
        [0.27, 0.34],
        [0.47, 0.34],
        [0.47, 0.42],
        [0.27, 0.42]
      ],
      white
    );
    fillPoly(
      ctx,
      topPts([
        [0, -0.82],
        [0.055, -0.82],
        [0.055, 0.82],
        [0, 0.82]
      ]),
      white
    );
    drawGt3Plate(ctx, topX(0.765), topY(0), 146, 134, "4", plate, -Math.PI / 2);
    drawLcHexCrest(ctx, topX(0.935), topY(0), 25, tealMid, mint, white, -Math.PI / 2);
    drawTopText(ctx, "LIBRECORSA", 0.88, 0, 21, white, { italic: true, maxW: 160, outline: dark, outlineW: 3.5 });
    drawTopText(ctx, "4", 0.37, 0, 118, white, { italic: true, outline: mint, outlineW: 5 });
    drawTopText(ctx, "WORKS", 0.305, 0, 22, mint, { italic: true, maxW: 210 });
  });
  paintSides(ctx, (m) => {
    const y0 = m.isLeft ? LEFT_Y : RIGHT_Y;
    const g = ctx.createLinearGradient(0, y0, 0, y0 + SIDE_H);
    g.addColorStop(0, tealBright);
    g.addColorStop(0.55, tealMid);
    g.addColorStop(1, tealDark);
    ctx.fillStyle = g;
    ctx.fillRect(0, y0, LC_GT3_ATLAS_SIZE, SIDE_H);
    fillPoly(
      ctx,
      m.pts([
        [0, 0],
        [1, 0],
        [1, 0.145],
        [0, 0.145]
      ]),
      carbon
    );
    fillPoly(
      ctx,
      m.pts([
        [0.02, 0.56],
        [0.24, 0.625],
        [0.34, 0.615],
        [0.54, 0.585],
        [0.74, 0.585],
        [0.78, 0.565],
        [0.54, 0.545],
        [0.34, 0.565],
        [0.22, 0.585],
        [0.02, 0.515]
      ]),
      white
    );
    strokePolyline(
      ctx,
      m.pts([
        [0.02, 0.515],
        [0.22, 0.585],
        [0.34, 0.565],
        [0.54, 0.545],
        [0.78, 0.565]
      ]),
      mint,
      4
    );
    fillPoly(
      ctx,
      m.pts([
        [0.23, 0.145],
        [0.64, 0.145],
        [0.61, 0.215],
        [0.36, 0.215],
        [0.31, 0.34],
        [0.29, 0.445],
        [0.22, 0.445]
      ]),
      white
    );
    strokePolyline(
      ctx,
      m.pts([
        [0.635, 0.215],
        [0.36, 0.215],
        [0.31, 0.34],
        [0.29, 0.445]
      ]),
      mint,
      5
    );
    fillPoly(
      ctx,
      m.pts([
        [0.25, 0.72],
        [0.52, 0.72],
        [0.52, 0.96],
        [0.25, 0.96]
      ]),
      dark
    );
    drawGt3Plate(ctx, m.x(0.495), m.y(0.41), 116, 108, "4", plate);
    drawSideText(ctx, m, "LIBRECORSA", 0.388, 0.445, 34, white, {
      italic: true,
      maxW: 235,
      outline: "rgba(0,0,0,0.65)",
      outlineW: 5
    });
    drawSideText(ctx, m, "WORKS V8", 0.388, 0.34, 19, mint, {
      italic: true,
      maxW: 190,
      outline: "rgba(0,0,0,0.7)",
      outlineW: 3.5
    });
    drawSideText(ctx, m, "LC MOTORSPORT", 0.618, 0.455, 16, white, {
      italic: true,
      maxW: 150,
      outline: "rgba(0,0,0,0.65)",
      outlineW: 3
    });
    drawSideText(ctx, m, "LC-GT3", 0.935, 0.23, 14, mint, {
      italic: true,
      maxW: 110,
      outline: "rgba(0,0,0,0.7)",
      outlineW: 3
    });
  });
  paintFront(ctx, () => {
    ctx.fillStyle = tealMid;
    ctx.fillRect(HALF_W, BOTTOM_Y, HALF_W, BOTTOM_H);
    ctx.strokeStyle = white;
    ctx.lineWidth = 10;
    ctx.strokeRect(HALF_W + HALF_W * 0.28, endY(0.35), HALF_W * 0.44, endY(0.25) - endY(0.35));
    ctx.fillStyle = mint;
    ctx.fillRect(HALF_W + HALF_W * 0.12, endY(0.16), HALF_W * 0.76, 8);
  });
  paintRear(ctx, () => {
    ctx.fillStyle = dark;
    ctx.fillRect(0, BOTTOM_Y, HALF_W, BOTTOM_H);
    ctx.fillStyle = white;
    ctx.fillRect(0, endY(0.66), HALF_W, endY(0.57) - endY(0.66));
    ctx.fillStyle = mint;
    ctx.fillRect(0, endY(0.575), HALF_W, 6);
    drawEndText(ctx, true, "LIBRECORSA", 0, 0.624, 18, tealDark, { italic: true, maxW: 380 });
  });
  paintMirrorCaps(ctx, white, mint);
  paintRaceStencils(ctx, "#ef4444", mint, 0.12);
}
function paintSvalbrikCobalt(ctx) {
  const cobaltDark = "#091e4a";
  const cobalt = "#0f2d6b";
  const cobaltBright = "#174299";
  const white = "#f2f5f9";
  const yellow = "#f0c419";
  const cyan = "#38bdf8";
  const dark = "#0c1220";
  const carbon = createCarbonFill(ctx);
  const plate = {
    bg: white,
    text: "#091326",
    headerBg: yellow,
    headerText: "#091326",
    headerLabel: "LC-GT3",
    border: cobalt,
    accent: cyan
  };
  paintTop(ctx, () => {
    ctx.fillStyle = white;
    ctx.fillRect(0, 0, LC_GT3_ATLAS_SIZE, TOP_H);
    fillPoly(
      ctx,
      topPts([
        [0.64, -1],
        [1, -1],
        [1, 1],
        [0.64, 1],
        [0.64, 0.44],
        [0.86, 0.24],
        [0.94, 0],
        [0.86, -0.24],
        [0.64, -0.44]
      ]),
      cobalt
    );
    fillTopMirror(
      ctx,
      [
        [0.61, 0.48],
        [0.86, 0.24],
        [0.94, 0],
        [0.9, 0],
        [0.82, 0.22],
        [0.57, 0.46]
      ],
      yellow
    );
    fillTopMirror(
      ctx,
      [
        [0.57, 0.46],
        [0.82, 0.22],
        [0.9, 0],
        [0.875, 0],
        [0.795, 0.205],
        [0.545, 0.445]
      ],
      cyan
    );
    fillTopMirror(
      ctx,
      [
        [0, 0.48],
        [0.28, 0.56],
        [0.36, 1],
        [0, 1]
      ],
      cobalt
    );
    strokeTopMirror(
      ctx,
      [
        [0, 0.48],
        [0.28, 0.56],
        [0.36, 1]
      ],
      yellow,
      8
    );
    fillPoly(
      ctx,
      topPts([
        [0, -0.22],
        [0.123, -0.22],
        [0.123, 0.22],
        [0, 0.22]
      ]),
      cobaltDark
    );
    fillPoly(
      ctx,
      topPts([
        [0.116, -0.22],
        [0.125, -0.22],
        [0.125, 0.22],
        [0.116, 0.22]
      ]),
      yellow
    );
    drawGt3Plate(ctx, topX(0.755), topY(0), 146, 134, "17", plate, -Math.PI / 2);
    drawNordCompass(ctx, topX(0.862), topY(0), 24, cobaltDark, yellow, white, -Math.PI / 2);
    drawTopText(ctx, "SVALBRIK", 0.948, 0, 23, yellow, { italic: true, maxW: 190, outline: cobaltDark, outlineW: 4 });
    drawTopText(ctx, "17", 0.375, 0, 114, cobalt, { italic: true, outline: yellow, outlineW: 5 });
    drawTopText(ctx, "LUNDVEX AERO", 0.305, 0, 20, cobaltDark, { italic: true, maxW: 230 });
  });
  paintSides(ctx, (m) => {
    const y0 = m.isLeft ? LEFT_Y : RIGHT_Y;
    ctx.fillStyle = white;
    ctx.fillRect(0, y0, LC_GT3_ATLAS_SIZE, SIDE_H);
    const g = ctx.createLinearGradient(0, y0, 0, y0 + SIDE_H);
    g.addColorStop(0, cobaltBright);
    g.addColorStop(1, cobaltDark);
    fillPoly(
      ctx,
      m.pts([
        [0.67, 0],
        [1, 0],
        [1, 0.64],
        [0.755, 0.64],
        [0.625, 0.16],
        [0.67, 0]
      ]),
      g
    );
    fillPoly(
      ctx,
      m.pts([
        [0, 0],
        [1, 0],
        [1, 0.12],
        [0, 0.12]
      ]),
      carbon
    );
    fillPoly(
      ctx,
      m.pts([
        [0, 0.12],
        [0.72, 0.12],
        [0.68, 0.21],
        [0, 0.21]
      ]),
      cobalt
    );
    fillPoly(
      ctx,
      m.pts([
        [0, 0.18],
        [0.34, 0.18],
        [0.24, 0.68],
        [0, 0.68]
      ]),
      g
    );
    fillPoly(
      ctx,
      m.pts([
        [0.625, 0.2],
        [0.66, 0.2],
        [0.785, 0.62],
        [0.75, 0.62]
      ]),
      yellow
    );
    fillPoly(
      ctx,
      m.pts([
        [0.602, 0.2],
        [0.625, 0.2],
        [0.75, 0.62],
        [0.727, 0.62]
      ]),
      cyan
    );
    fillPoly(
      ctx,
      m.pts([
        [0.325, 0.2],
        [0.355, 0.2],
        [0.265, 0.66],
        [0.235, 0.66]
      ]),
      yellow
    );
    fillPoly(
      ctx,
      m.pts([
        [0.355, 0.2],
        [0.375, 0.2],
        [0.285, 0.66],
        [0.265, 0.66]
      ]),
      cyan
    );
    fillPoly(
      ctx,
      m.pts([
        [0.02, 0.205],
        [0.64, 0.205],
        [0.64, 0.222],
        [0.02, 0.222]
      ]),
      yellow
    );
    drawGt3Plate(ctx, m.x(0.495), m.y(0.415), 116, 108, "17", plate);
    drawSideText(ctx, m, "SVALBRIK", 0.39, 0.45, 34, cobaltDark, {
      italic: true,
      maxW: 230,
      outline: "rgba(255,255,255,0.85)",
      outlineW: 4
    });
    drawSideText(ctx, m, "LUNDVEX AERO", 0.39, 0.34, 18, "#0284c7", {
      italic: true,
      maxW: 195
    });
    drawSideText(ctx, m, "KOLDBRIK", 0.605, 0.48, 17, cobaltDark, {
      italic: true,
      maxW: 125
    });
    drawSideText(ctx, m, "FLUIDS", 0.605, 0.415, 12, "#0284c7", { maxW: 115 });
    drawSideText(ctx, m, "LC-GT3", 0.935, 0.23, 14, yellow, { italic: true, maxW: 110, outline: cobaltDark, outlineW: 3 });
  });
  paintFront(ctx, () => {
    ctx.fillStyle = cobalt;
    ctx.fillRect(HALF_W, BOTTOM_Y, HALF_W, BOTTOM_H);
    ctx.strokeStyle = yellow;
    ctx.lineWidth = 10;
    ctx.strokeRect(HALF_W + HALF_W * 0.28, endY(0.35), HALF_W * 0.44, endY(0.25) - endY(0.35));
    ctx.fillStyle = cyan;
    ctx.fillRect(HALF_W + HALF_W * 0.08, endY(0.16), HALF_W * 0.84, 9);
  });
  paintRear(ctx, () => {
    ctx.fillStyle = cobaltDark;
    ctx.fillRect(0, BOTTOM_Y, HALF_W, BOTTOM_H);
    ctx.fillStyle = white;
    ctx.fillRect(0, endY(0.66), HALF_W, endY(0.575) - endY(0.66));
    ctx.fillStyle = yellow;
    ctx.fillRect(0, endY(0.58), HALF_W, 7);
    drawEndText(ctx, true, "SVALBRIK RACING", 0, 0.624, 18, cobaltDark, { italic: true, maxW: 420 });
  });
  paintMirrorCaps(ctx, yellow, cobalt);
  paintRaceStencils(ctx, "#ef4444", yellow, 0.29);
}
function paintRoscorvoVermilion(ctx) {
  const redDark = "#8a0c17";
  const red = "#b91624";
  const redBright = "#d41e2e";
  const ivory = "#f5f0e6";
  const gold = "#d4a64a";
  const dark = "#13151a";
  const carbon = createCarbonFill(ctx);
  const plate = {
    bg: ivory,
    text: "#140c0d",
    headerBg: red,
    headerText: ivory,
    headerLabel: "LC-GT3",
    border: gold,
    accent: gold
  };
  paintTop(ctx, () => {
    const g = ctx.createLinearGradient(0, 0, LC_GT3_ATLAS_SIZE, 0);
    g.addColorStop(0, redDark);
    g.addColorStop(0.5, redBright);
    g.addColorStop(1, red);
    ctx.fillStyle = g;
    ctx.fillRect(0, 0, LC_GT3_ATLAS_SIZE, TOP_H);
    fillTopMirror(
      ctx,
      [
        [0, 0.025],
        [0.48, 0.025],
        [0.985, 0.02],
        [0.985, 0.135],
        [0.48, 0.175],
        [0, 0.175]
      ],
      ivory
    );
    fillTopMirror(
      ctx,
      [
        [0, 0.185],
        [0.48, 0.185],
        [0.985, 0.145],
        [0.985, 0.165],
        [0.48, 0.205],
        [0, 0.205]
      ],
      gold
    );
    fillTopMirror(
      ctx,
      [
        [0.64, 0.56],
        [0.9, 0.6],
        [0.86, 0.69],
        [0.6, 0.64]
      ],
      ivory
    );
    strokeTopMirror(
      ctx,
      [
        [0.64, 0.56],
        [0.9, 0.6],
        [0.86, 0.69]
      ],
      gold,
      5
    );
    fillPoly(
      ctx,
      topPts([
        [0, -0.78],
        [0.06, -0.78],
        [0.06, 0.78],
        [0, 0.78]
      ]),
      dark
    );
    fillPoly(
      ctx,
      topPts([
        [0.056, -0.78],
        [0.072, -0.78],
        [0.072, 0.78],
        [0.056, 0.78]
      ]),
      gold
    );
    drawGt3Plate(ctx, topX(0.765), topY(0), 146, 134, "28", plate, -Math.PI / 2);
    drawVermigliaShield(ctx, topX(0.938), topY(0), 25, redDark, gold, ivory, -Math.PI / 2);
    drawTopText(ctx, "ROSCORVO", 0.88, 0, 20, redDark, { italic: true, maxW: 150, outline: ivory, outlineW: 4.5 });
    drawTopText(ctx, "28", 0.37, 0, 114, redDark, { italic: true, outline: ivory, outlineW: 8 });
    drawTopText(ctx, "BRAMELLO", 0.305, 0, 16, gold, { italic: true, maxW: 160, outline: redDark, outlineW: 3.5 });
  });
  paintSides(ctx, (m) => {
    const y0 = m.isLeft ? LEFT_Y : RIGHT_Y;
    const g = ctx.createLinearGradient(0, y0, 0, y0 + SIDE_H);
    g.addColorStop(0, redBright);
    g.addColorStop(0.6, red);
    g.addColorStop(1, redDark);
    ctx.fillStyle = g;
    ctx.fillRect(0, y0, LC_GT3_ATLAS_SIZE, SIDE_H);
    fillPoly(
      ctx,
      m.pts([
        [0, 0],
        [1, 0],
        [1, 0.155],
        [0, 0.155]
      ]),
      carbon
    );
    fillPoly(
      ctx,
      m.pts([
        [0.02, 0.155],
        [0.98, 0.155],
        [0.98, 0.185],
        [0.02, 0.185]
      ]),
      gold
    );
    fillPoly(
      ctx,
      m.pts([
        [0.04, 0.5],
        [0.24, 0.56],
        [0.36, 0.535],
        [0.64, 0.5],
        [0.69, 0.42],
        [0.6, 0.255],
        [0.33, 0.255],
        [0.22, 0.42],
        [0.04, 0.44]
      ]),
      ivory
    );
    strokePolyline(
      ctx,
      m.pts([
        [0.04, 0.5],
        [0.24, 0.56],
        [0.36, 0.535],
        [0.64, 0.5],
        [0.69, 0.42],
        [0.6, 0.255],
        [0.33, 0.255],
        [0.22, 0.42],
        [0.04, 0.44]
      ]),
      gold,
      6
    );
    drawGt3Plate(ctx, m.x(0.495), m.y(0.41), 116, 108, "28", plate);
    drawSideText(ctx, m, "ROSCORVO", 0.39, 0.445, 33, redDark, {
      italic: true,
      maxW: 225
    });
    drawSideText(ctx, m, "BRAMELLO", 0.39, 0.335, 18, "#2a1f16", {
      italic: true,
      maxW: 195
    });
    drawSideText(ctx, m, "LC FRENI", 0.618, 0.445, 16, redDark, {
      italic: true,
      maxW: 135,
      outline: ivory,
      outlineW: 3
    });
    drawSideText(ctx, m, "GT3 V8", 0.935, 0.24, 14, ivory, {
      italic: true,
      maxW: 110,
      outline: redDark,
      outlineW: 3
    });
  });
  paintFront(ctx, () => {
    ctx.fillStyle = red;
    ctx.fillRect(HALF_W, BOTTOM_Y, HALF_W, BOTTOM_H);
    ctx.fillStyle = ivory;
    ctx.fillRect(frontX(-0.14), BOTTOM_Y, frontX(-0.02) - frontX(-0.14), BOTTOM_H);
    ctx.fillRect(frontX(0.02), BOTTOM_Y, frontX(0.14) - frontX(0.02), BOTTOM_H);
    ctx.strokeStyle = gold;
    ctx.lineWidth = 9;
    ctx.strokeRect(HALF_W + HALF_W * 0.28, endY(0.35), HALF_W * 0.44, endY(0.25) - endY(0.35));
  });
  paintRear(ctx, () => {
    ctx.fillStyle = dark;
    ctx.fillRect(0, BOTTOM_Y, HALF_W, BOTTOM_H);
    ctx.fillStyle = gold;
    ctx.fillRect(0, endY(0.65), HALF_W, 7);
    ctx.fillRect(0, endY(0.57), HALF_W, 7);
    drawEndText(ctx, true, "ROSCORVO GT", 0, 0.62, 18, ivory, { italic: true, maxW: 420 });
  });
  paintMirrorCaps(ctx, ivory, gold);
  paintRaceStencils(ctx, gold, gold);
}
function paintHalvornDusk(ctx) {
  const orange = "#e05319";
  const orangeBright = "#f26a27";
  const amber = "#f59e0b";
  const navy = "#131b2e";
  const navyDeep = "#0b1120";
  const bone = "#f7f4ee";
  const plate = {
    bg: bone,
    text: navyDeep,
    headerBg: orange,
    headerText: "#ffffff",
    headerLabel: "LC-GT3",
    border: navyDeep,
    accent: amber
  };
  paintTop(ctx, () => {
    ctx.fillStyle = navy;
    ctx.fillRect(0, 0, LC_GT3_ATLAS_SIZE, TOP_H);
    fillPoly(
      ctx,
      topPts([
        [0.72, -1],
        [1, -1],
        [1, 1],
        [0.72, 1],
        [0.82, 0]
      ]),
      orange
    );
    fillPoly(
      ctx,
      topPts([
        [0.68, -1],
        [0.72, -1],
        [0.82, 0],
        [0.72, 1],
        [0.68, 1],
        [0.78, 0]
      ]),
      amber
    );
    fillPoly(
      ctx,
      topPts([
        [0.65, -1],
        [0.68, -1],
        [0.78, 0],
        [0.68, 1],
        [0.65, 1],
        [0.75, 0]
      ]),
      bone
    );
    fillPoly(
      ctx,
      topPts([
        [0.61, -1],
        [0.635, -1],
        [0.735, 0],
        [0.635, 1],
        [0.61, 1],
        [0.71, 0]
      ]),
      orange
    );
    fillTopMirror(
      ctx,
      [
        [0.01, 0.5],
        [0.46, 0.44],
        [0.46, 0.48],
        [0.01, 0.56]
      ],
      bone
    );
    fillTopMirror(
      ctx,
      [
        [0.01, 0.57],
        [0.46, 0.49],
        [0.46, 0.53],
        [0.01, 0.62]
      ],
      orange
    );
    fillPoly(
      ctx,
      topPts([
        [0, -0.84],
        [0.045, -0.84],
        [0.045, 0.84],
        [0, 0.84]
      ]),
      orange
    );
    fillPoly(
      ctx,
      topPts([
        [0.045, -0.84],
        [0.062, -0.84],
        [0.062, 0.84],
        [0.045, 0.84]
      ]),
      amber
    );
    drawGt3Plate(ctx, topX(0.765), topY(0), 146, 134, "44", plate, -Math.PI / 2);
    drawHorizonArc(ctx, topX(0.935), topY(0), 25, orangeBright, amber, bone, navyDeep, -Math.PI / 2);
    drawTopText(ctx, "HALVORN", 0.878, 0, 26, bone, { italic: true, maxW: 205, outline: navyDeep, outlineW: 4.5 });
    drawTopText(ctx, "44", 0.37, 0, 118, bone, { italic: true, outline: orange, outlineW: 5 });
    drawTopText(ctx, "ENDURANCE", 0.305, 0, 19, amber, { italic: true, maxW: 215 });
  });
  paintSides(ctx, (m) => {
    const y0 = m.isLeft ? LEFT_Y : RIGHT_Y;
    const g = ctx.createLinearGradient(0, y0, 0, y0 + SIDE_H);
    g.addColorStop(0, "#19243d");
    g.addColorStop(1, navyDeep);
    ctx.fillStyle = g;
    ctx.fillRect(0, y0, LC_GT3_ATLAS_SIZE, SIDE_H);
    fillPoly(
      ctx,
      m.pts([
        [0.675, 0],
        [1, 0],
        [1, 0.65],
        [0.755, 0.65],
        [0.625, 0.14]
      ]),
      orange
    );
    fillPoly(
      ctx,
      m.pts([
        [0.605, 0.14],
        [0.635, 0.14],
        [0.76, 0.64],
        [0.73, 0.64]
      ]),
      amber
    );
    fillPoly(
      ctx,
      m.pts([
        [0.58, 0.14],
        [0.605, 0.14],
        [0.73, 0.64],
        [0.705, 0.64]
      ]),
      bone
    );
    fillPoly(
      ctx,
      m.pts([
        [0.555, 0.14],
        [0.572, 0.14],
        [0.697, 0.64],
        [0.68, 0.64]
      ]),
      orange
    );
    fillPoly(
      ctx,
      m.pts([
        [0, 0.145],
        [0.98, 0.145],
        [0.98, 0.195],
        [0, 0.195]
      ]),
      orange
    );
    fillPoly(
      ctx,
      m.pts([
        [0, 0.195],
        [0.6, 0.195],
        [0.6, 0.215],
        [0, 0.215]
      ]),
      bone
    );
    strokePolyline(
      ctx,
      m.pts([
        [0.02, 0.56],
        [0.24, 0.615],
        [0.56, 0.58]
      ]),
      bone,
      7
    );
    strokePolyline(
      ctx,
      m.pts([
        [0.02, 0.535],
        [0.24, 0.59],
        [0.56, 0.555]
      ]),
      orange,
      5
    );
    drawGt3Plate(ctx, m.x(0.495), m.y(0.41), 116, 108, "44", plate);
    drawSideText(ctx, m, "HALVORN GT", 0.388, 0.445, 32, bone, {
      italic: true,
      maxW: 230,
      outline: navyDeep,
      outlineW: 5
    });
    drawSideText(ctx, m, "BREVORN LABS", 0.388, 0.335, 18, amber, {
      italic: true,
      maxW: 195,
      outline: navyDeep,
      outlineW: 3
    });
    drawSideText(ctx, m, "SOLVRIK", 0.595, 0.475, 16, bone, {
      italic: true,
      maxW: 118,
      outline: navyDeep,
      outlineW: 3.5
    });
    drawSideText(ctx, m, "24H GT3", 0.935, 0.23, 14, bone, {
      italic: true,
      maxW: 110,
      outline: navyDeep,
      outlineW: 3
    });
  });
  paintFront(ctx, () => {
    ctx.fillStyle = orange;
    ctx.fillRect(HALF_W, BOTTOM_Y, HALF_W, BOTTOM_H);
    ctx.strokeStyle = navyDeep;
    ctx.lineWidth = 10;
    ctx.strokeRect(HALF_W + HALF_W * 0.28, endY(0.35), HALF_W * 0.44, endY(0.25) - endY(0.35));
    ctx.fillStyle = bone;
    ctx.fillRect(HALF_W + HALF_W * 0.14, endY(0.16), HALF_W * 0.72, 8);
  });
  paintRear(ctx, () => {
    ctx.fillStyle = navyDeep;
    ctx.fillRect(0, BOTTOM_Y, HALF_W, BOTTOM_H);
    ctx.fillStyle = orange;
    ctx.fillRect(0, endY(0.66), HALF_W, endY(0.58) - endY(0.66));
    ctx.fillStyle = amber;
    ctx.fillRect(0, endY(0.585), HALF_W, 7);
    drawEndText(ctx, true, "HALVORN ENDURANCE", 0, 0.625, 18, bone, {
      italic: true,
      maxW: 430,
      outline: navyDeep,
      outlineW: 3
    });
  });
  paintMirrorCaps(ctx, orangeBright, bone);
  paintRaceStencils(ctx, amber, amber);
}
function paintKeldbergPine(ctx) {
  const pineDark = "#09261c";
  const pine = "#104231";
  const pineBright = "#175943";
  const cream = "#f0e7d5";
  const copper = "#c87d42";
  const dark = "#0e1714";
  const carbon = createCarbonFill(ctx);
  const plate = {
    bg: cream,
    text: pineDark,
    headerBg: pine,
    headerText: cream,
    headerLabel: "LC-GT3",
    border: copper,
    accent: copper
  };
  paintTop(ctx, () => {
    const g = ctx.createLinearGradient(0, 0, LC_GT3_ATLAS_SIZE, 0);
    g.addColorStop(0, pineDark);
    g.addColorStop(0.5, pineBright);
    g.addColorStop(1, pine);
    ctx.fillStyle = g;
    ctx.fillRect(0, 0, LC_GT3_ATLAS_SIZE, TOP_H);
    fillPoly(
      ctx,
      topPts([
        [0, 0.08],
        [1, 0.08],
        [1, 0.23],
        [0, 0.23]
      ]),
      cream
    );
    fillPoly(
      ctx,
      topPts([
        [0, 0.015],
        [1, 0.015],
        [1, 0.06],
        [0, 0.06]
      ]),
      copper
    );
    fillPoly(
      ctx,
      topPts([
        [0, 0.245],
        [1, 0.245],
        [1, 0.268],
        [0, 0.268]
      ]),
      copper
    );
    fillPoly(
      ctx,
      topPts([
        [0.945, -0.58],
        [1, -0.64],
        [1, 0.64],
        [0.945, 0.58]
      ]),
      cream
    );
    strokeTopMirror(
      ctx,
      [
        [0.04, 0.66],
        [0.3, 0.72],
        [0.64, 0.76],
        [0.9, 0.68]
      ],
      copper,
      7
    );
    drawGt3Plate(ctx, topX(0.765), topY(0), 146, 134, "62", plate, -Math.PI / 2);
    drawAlpineCrest(ctx, topX(0.922), topY(-0.09), 24, pineDark, copper, cream, -Math.PI / 2);
    drawTopText(ctx, "KELDBERG", 0.875, 0, 22, cream, { italic: true, maxW: 190, outline: pineDark, outlineW: 5.5 });
    drawTopText(ctx, "62", 0.37, 0, 114, cream, { italic: true, outline: pineDark, outlineW: 6 });
    drawTopText(ctx, "WALDVEK AERO", 0.305, 0, 18, copper, { italic: true, maxW: 195, outline: pineDark, outlineW: 4.5 });
  });
  paintSides(ctx, (m) => {
    const y0 = m.isLeft ? LEFT_Y : RIGHT_Y;
    const g = ctx.createLinearGradient(0, y0, 0, y0 + SIDE_H);
    g.addColorStop(0, pineBright);
    g.addColorStop(0.58, pine);
    g.addColorStop(1, pineDark);
    ctx.fillStyle = g;
    ctx.fillRect(0, y0, LC_GT3_ATLAS_SIZE, SIDE_H);
    fillPoly(
      ctx,
      m.pts([
        [0, 0],
        [1, 0],
        [1, 0.145],
        [0, 0.145]
      ]),
      carbon
    );
    fillPoly(
      ctx,
      m.pts([
        [0.02, 0.145],
        [0.98, 0.145],
        [0.98, 0.178],
        [0.02, 0.178]
      ]),
      copper
    );
    fillPoly(
      ctx,
      m.pts([
        [0.24, 0.185],
        [0.66, 0.185],
        [0.64, 0.22],
        [0.26, 0.22]
      ]),
      cream
    );
    fillPoly(
      ctx,
      m.pts([
        [0.02, 0.51],
        [0.24, 0.59],
        [0.56, 0.56],
        [0.94, 0.49],
        [0.94, 0.54],
        [0.56, 0.61],
        [0.24, 0.64],
        [0.02, 0.565]
      ]),
      cream
    );
    strokePolyline(
      ctx,
      m.pts([
        [0.02, 0.51],
        [0.24, 0.59],
        [0.56, 0.56],
        [0.94, 0.49]
      ]),
      copper,
      6
    );
    fillPoly(
      ctx,
      m.pts([
        [0.935, 0.15],
        [1, 0.15],
        [1, 0.52],
        [0.955, 0.52]
      ]),
      cream
    );
    drawGt3Plate(ctx, m.x(0.495), m.y(0.405), 116, 108, "62", plate);
    drawSideText(ctx, m, "KELDBERG", 0.388, 0.44, 32, cream, {
      italic: true,
      maxW: 230,
      outline: pineDark,
      outlineW: 4.5
    });
    drawSideText(ctx, m, "WALDVEK AERO", 0.388, 0.335, 18, copper, {
      italic: true,
      maxW: 195,
      outline: pineDark,
      outlineW: 3
    });
    drawSideText(ctx, m, "TANNBRIK WORKS", 0.618, 0.445, 15, cream, {
      italic: true,
      maxW: 145,
      outline: pineDark,
      outlineW: 3
    });
    drawSideText(ctx, m, "GT3 V8", 0.918, 0.25, 13, cream, {
      italic: true,
      maxW: 90,
      outline: pineDark,
      outlineW: 3
    });
  });
  paintFront(ctx, () => {
    ctx.fillStyle = cream;
    ctx.fillRect(HALF_W, BOTTOM_Y, HALF_W, BOTTOM_H);
    ctx.fillStyle = pine;
    ctx.fillRect(HALF_W, endY(0.24), HALF_W, endY(0) - endY(0.24));
    ctx.strokeStyle = copper;
    ctx.lineWidth = 10;
    ctx.strokeRect(HALF_W + HALF_W * 0.28, endY(0.35), HALF_W * 0.44, endY(0.25) - endY(0.35));
  });
  paintRear(ctx, () => {
    ctx.fillStyle = dark;
    ctx.fillRect(0, BOTTOM_Y, HALF_W, BOTTOM_H);
    ctx.fillStyle = cream;
    ctx.fillRect(0, endY(0.66), HALF_W, endY(0.575) - endY(0.66));
    ctx.fillStyle = copper;
    ctx.fillRect(0, endY(0.58), HALF_W, 7);
    drawEndText(ctx, true, "KELDBERG GT", 0, 0.624, 18, pineDark, { italic: true, maxW: 400 });
  });
  paintMirrorCaps(ctx, copper, cream);
  paintRaceStencils(ctx, "#d97706", copper);
}
function paintDornvekCarbon(ctx) {
  const dark = "#12161e";
  const gunmetal = "#2c3442";
  const graphite = "#5b6578";
  const volt = "#b8e61e";
  const white = "#f4f7fa";
  const carbon = createCarbonFill(ctx);
  const plate = {
    bg: "#161b24",
    text: white,
    headerBg: volt,
    headerText: "#0d1117",
    headerLabel: "LC-GT3",
    border: volt,
    accent: white
  };
  paintTop(ctx, () => {
    ctx.fillStyle = carbon;
    ctx.fillRect(0, 0, LC_GT3_ATLAS_SIZE, TOP_H);
    fillTopMirror(
      ctx,
      [
        [0.64, 0.22],
        [0.92, 0.48],
        [0.78, 0.86],
        [0.54, 0.62]
      ],
      gunmetal
    );
    fillTopMirror(
      ctx,
      [
        [0.24, 0.46],
        [0.52, 0.56],
        [0.34, 0.94],
        [0.08, 0.78]
      ],
      gunmetal
    );
    fillTopMirror(
      ctx,
      [
        [0.7, 0.54],
        [0.88, 0.66],
        [0.76, 0.92],
        [0.6, 0.76]
      ],
      graphite
    );
    fillTopMirror(
      ctx,
      [
        [0.28, 0.14],
        [0.46, 0.06],
        [0.46, 0.36],
        [0.28, 0.44]
      ],
      gunmetal
    );
    fillTopMirror(
      ctx,
      [
        [0.62, 0.27],
        [0.92, 0.19],
        [0.92, 0.225],
        [0.62, 0.305]
      ],
      volt
    );
    fillPoly(
      ctx,
      topPts([
        [0.982, -0.46],
        [0.996, -0.54],
        [0.996, 0.54],
        [0.982, 0.46]
      ]),
      volt
    );
    fillTopMirror(
      ctx,
      [
        [0.04, 0.52],
        [0.24, 0.64],
        [0.2, 0.7],
        [0.02, 0.58]
      ],
      volt
    );
    fillTopMirror(
      ctx,
      [
        [0.27, 0.42],
        [0.47, 0.38],
        [0.47, 0.42],
        [0.27, 0.46]
      ],
      volt
    );
    drawGt3Plate(ctx, topX(0.765), topY(0), 146, 134, "88", plate, -Math.PI / 2);
    drawStealthPrism(ctx, topX(0.93), topY(0), 24, volt, graphite, dark, -Math.PI / 2);
    drawTopText(ctx, "DORNVEK", 0.875, 0, 26, white, { italic: true, maxW: 210, outline: dark, outlineW: 4.5 });
    drawTopText(ctx, "88", 0.37, 0, 118, volt, { italic: true, outline: dark, outlineW: 6 });
    drawTopText(ctx, "SKORVEK DATA", 0.305, 0, 18, white, { italic: true, maxW: 230 });
  });
  paintSides(ctx, (m) => {
    const y0 = m.isLeft ? LEFT_Y : RIGHT_Y;
    ctx.fillStyle = carbon;
    ctx.fillRect(0, y0, LC_GT3_ATLAS_SIZE, SIDE_H);
    fillPoly(
      ctx,
      m.pts([
        [0.54, 0.18],
        [0.74, 0.18],
        [0.62, 0.6],
        [0.44, 0.56]
      ]),
      gunmetal
    );
    fillPoly(
      ctx,
      m.pts([
        [0.14, 0.18],
        [0.36, 0.18],
        [0.24, 0.66],
        [0.06, 0.58]
      ]),
      gunmetal
    );
    fillPoly(
      ctx,
      m.pts([
        [0.28, 0.18],
        [0.36, 0.18],
        [0.24, 0.66],
        [0.18, 0.64]
      ]),
      graphite
    );
    fillPoly(
      ctx,
      m.pts([
        [0.02, 0.14],
        [0.98, 0.14],
        [0.98, 0.182],
        [0.02, 0.182]
      ]),
      volt
    );
    fillPoly(
      ctx,
      m.pts([
        [0.625, 0.182],
        [0.655, 0.182],
        [0.745, 0.58],
        [0.715, 0.58]
      ]),
      volt
    );
    fillPoly(
      ctx,
      m.pts([
        [0.662, 0.182],
        [0.678, 0.182],
        [0.768, 0.58],
        [0.752, 0.58]
      ]),
      white
    );
    strokePolyline(
      ctx,
      m.pts([
        [0.02, 0.54],
        [0.24, 0.62],
        [0.38, 0.59]
      ]),
      volt,
      7
    );
    drawGt3Plate(ctx, m.x(0.495), m.y(0.415), 116, 108, "88", plate);
    drawSideText(ctx, m, "DORNVEK", 0.388, 0.45, 34, white, {
      italic: true,
      maxW: 230,
      outline: dark,
      outlineW: 5
    });
    drawSideText(ctx, m, "SKORVEK DATA", 0.388, 0.34, 17, volt, {
      italic: true,
      maxW: 210,
      outline: dark,
      outlineW: 3
    });
    drawSideText(ctx, m, "NYKVEK LABS", 0.608, 0.47, 15, white, {
      italic: true,
      maxW: 132,
      outline: dark,
      outlineW: 3.5
    });
    drawSideText(ctx, m, "CARBON V8", 0.935, 0.23, 14, volt, {
      italic: true,
      maxW: 110,
      outline: dark,
      outlineW: 3
    });
  });
  paintFront(ctx, () => {
    ctx.fillStyle = carbon;
    ctx.fillRect(HALF_W, BOTTOM_Y, HALF_W, BOTTOM_H);
    ctx.strokeStyle = volt;
    ctx.lineWidth = 10;
    ctx.strokeRect(HALF_W + HALF_W * 0.28, endY(0.35), HALF_W * 0.44, endY(0.25) - endY(0.35));
    ctx.fillStyle = volt;
    ctx.fillRect(HALF_W + HALF_W * 0.08, endY(0.16), HALF_W * 0.16, 10);
    ctx.fillRect(HALF_W + HALF_W * 0.76, endY(0.16), HALF_W * 0.16, 10);
  });
  paintRear(ctx, () => {
    ctx.fillStyle = carbon;
    ctx.fillRect(0, BOTTOM_Y, HALF_W, BOTTOM_H);
    ctx.fillStyle = volt;
    ctx.fillRect(0, endY(0.655), HALF_W, 7);
    ctx.fillRect(0, endY(0.57), HALF_W, 6);
    drawEndText(ctx, true, "DORNVEK GT", 0, 0.62, 18, white, { italic: true, maxW: 400 });
  });
  paintMirrorCaps(ctx, volt, dark);
  paintRaceStencils(ctx, volt, volt);
}
var LC_GT3_LIVERIES = [
  {
    id: "lc_gt3_works_alt",
    name: "#4 LibreCorsa Works Inverted",
    number: "4",
    finish: "metallic",
    swatch: ["#006d78", "#eef2f5", "#10151b"],
    primary: "#006d78",
    carbonExposure: 0.72,
    paint: paintWorksInverted
  },
  {
    id: "lc_gt3_nord_cobalt",
    name: "#17 Svalbrik Racing",
    number: "17",
    finish: "gloss",
    swatch: ["#0f2d6b", "#f2f5f9", "#f0c419"],
    primary: "#0f2d6b",
    carbonExposure: 0.58,
    paint: paintSvalbrikCobalt
  },
  {
    id: "lc_gt3_vermilion",
    name: "#28 Roscorvo GT",
    number: "28",
    finish: "gloss",
    swatch: ["#b91624", "#f5f0e6", "#d4a64a"],
    primary: "#b91624",
    carbonExposure: 0.65,
    paint: paintRoscorvoVermilion
  },
  {
    id: "lc_gt3_halvorn_dusk",
    name: "#44 Halvorn Endurance",
    number: "44",
    finish: "satin",
    swatch: ["#e05319", "#131b2e", "#f7f4ee"],
    primary: "#e05319",
    carbonExposure: 0.7,
    paint: paintHalvornDusk
  },
  {
    id: "lc_gt3_pine_heritage",
    name: "#62 Keldberg GT",
    number: "62",
    finish: "metallic",
    swatch: ["#104231", "#f0e7d5", "#c87d42"],
    primary: "#104231",
    carbonExposure: 0.55,
    paint: paintKeldbergPine
  },
  {
    id: "lc_gt3_obsidian_volt",
    name: "#88 Dornvek Carbon",
    number: "88",
    finish: "matte",
    swatch: ["#141820", "#b8e61e", "#6b7688"],
    primary: "#141820",
    carbonExposure: 0.88,
    paint: paintDornvekCarbon
  }
];
var BY_ID = new Map(LC_GT3_LIVERIES.map((l) => [l.id, l]));

// src/lib/cars/lc-gt3-skins.ts
var LC_GT3_SKINS = [
  {
    id: "lc_gt3_factory",
    name: "#3 LibreCorsa Factory",
    swatch: ["#e9ecef", "#007f8c", "#14171c"],
    useModelPaint: true
  },
  ...LC_GT3_LIVERIES.map((l) => ({ id: l.id, name: l.name, swatch: l.swatch, procedural: l.id }))
];

// src/lib/cars/car-names.ts
var BUILT_IN_CAR_META = [
  { id: "lc26", physics: "lc26", title: "LC26 Prototype" },
  { id: "lc25", physics: "lc25", title: "LC25 Prototype" },
  { id: "f1-2007", physics: "f1-2007", title: "F1 2007" },
  { id: "cat04", physics: "cat04", title: "ETSEIB Motorsport CAT04" },
  { id: "amg-gt3", physics: "amg-gt3", title: "Mercedes-AMG GT3 Evo" },
  { id: "bmw-m4-gt3", physics: "amg-gt3", title: "BMW M4 GT3 Evo" },
  { id: "bmw-m6-gt3", physics: "bmw-m6-gt3", title: "BMW M6 GT3" },
  { id: "mx5-gt4", physics: "mx5-gt4", title: "Mazda MX-5 NE GT4" },
  { id: "aston-vantage-gte", physics: "aston-vantage-gte", title: "Aston Martin V8 Vantage GTE" },
  { id: "porsche-911-rsr", physics: "porsche-911-rsr", title: "Porsche 911 RSR" },
  { id: "ferrari-488-gte", physics: "ferrari-488-gte", title: "Ferrari 488 GTE Evo" },
  { id: "nissan-gtr-gt1", physics: "nissan-gtr-gt1", title: "Nissan GT-R NISMO GT1" },
  { id: "lc-gt3", physics: "lc-gt3", title: "LC-GT3", preview: true },
  { id: "mtr-496r", physics: "mtr-496r", title: "MTRacing 496R" },
  { id: "zonda-c12r", physics: "zonda-c12r", title: "Pagani Zonda C12R" },
  { id: "ligier-jsp4", physics: "ligier-jsp4", title: "Ligier JS P4" },
  { id: "audi-r8-hit", physics: "audi-r8-hit", title: "Audi R8 Hypercar" },
  { id: "oreca-07", physics: "oreca-07", title: "Oreca 07" },
  { id: "vanwall-680", physics: "vanwall-680", title: "Vanwall Vandervell 680" },
  { id: "lc-lmdh", physics: "lc-lmdh", title: "LC-LMDH" },
  { id: "liana", physics: "liana", title: "Suzuki Liana 1.6" },
  { id: "nissan-r33-jgtc", physics: "nissan-r33-jgtc", title: "Nissan Skyline GT-R R33 JGTC" },
  { id: "nissan-r32-jtcc", physics: "nissan-r32-jtcc", title: "Nissan Skyline GT-R R32 JTCC" },
  { id: "bmw-m1-procar", physics: "bmw-m1-procar", title: "BMW M1 Procar" },
  { id: "vw-scirocco-gtx", physics: "vw-scirocco-gtx", title: "Volkswagen Scirocco GTX 16V" },
  { id: "chaparral-2d", physics: "chaparral-2d", title: "Chaparral 2D" },
  { id: "chaparral-2d-67", physics: "chaparral-2d-67", title: "Chaparral 2D 427" },
  { id: "porsche-934-rsr", physics: "porsche-934-rsr", title: "Porsche 934 Turbo RSR" },
  { id: "copa-montana", physics: "copa-montana", title: "Chevrolet Copa Montana" },
  { id: "ka100", physics: "ka100", title: "KA100 Kart", preview: true }
];
var CAR_META_BY_ID = Object.fromEntries(
  BUILT_IN_CAR_META.map((c) => [c.id, c])
);
var LISTED_CAR_META = BUILT_IN_CAR_META.filter((c) => carListed(c.id) && !c.preview);
var CAR_DISPLAY_NAMES = /* @__PURE__ */ new Map();
for (const c of LISTED_CAR_META) {
  if (!CAR_DISPLAY_NAMES.has(c.physics)) {
    CAR_DISPLAY_NAMES.set(c.physics, c.title);
  }
}

// src/lib/cars/car-registry.ts
var CC_BY = { license: "CC BY 4.0", licenseUrl: "https://creativecommons.org/licenses/by/4.0/" };
var CC_BY_NC_SA = { license: "CC BY-NC-SA 4.0", licenseUrl: "https://creativecommons.org/licenses/by-nc-sa/4.0/" };
var QVIST_F1_2026 = {
  title: "F1 2026 concept (polygon model)",
  author: "Qvist Designs",
  url: "https://qvistdesigns.framer.website/",
  note: "Steering wheel from DeX's AM26 (CC BY 4.0)",
  ...CC_BY
};
var SHUNQI_F1_2025 = {
  title: "F1 2025 McLaren MCL39",
  author: "shunqi",
  url: "https://sketchfab.com/3d-models/f1-2025-mclaren-mcl39-c6194270002b401bb25be7e35ab56e34",
  note: "Steering wheel from DeX's AM26 (CC BY 4.0); repainted in LibreCorsa livery zones",
  ...CC_BY
};
var gregSt = (title, url) => ({
  title,
  author: "gregsediting",
  url,
  authorUrl: "https://www.gtplanet.net/forum/members/greg_st.314907/",
  license: "Used with the author's permission",
  licenseUrl: url
});
var pfalzdriver = (title, url) => ({
  title,
  author: "Pfalzdriver",
  url,
  authorUrl: "https://www.gtplanet.net/forum/members/pfalzdriver.315633/",
  license: "Used with the author's permission",
  licenseUrl: url
});
var NPANIC_CHAPARRAL_URL = "https://www.overtake.gg/downloads/1966-1967-chaparral-2d.79525/";
var npanic = (title) => ({
  title,
  author: "NPanic",
  url: NPANIC_CHAPARRAL_URL,
  authorUrl: "https://www.overtake.gg/members/npanic.761347/",
  note: "3D model by Nugget & NPanic, LoDs by Dodge33, skins by Pasta, physics by Bazza, config by Valentin K, sound by Felix789.",
  license: "Used with the author's permission",
  licenseUrl: NPANIC_CHAPARRAL_URL
});
var CIMMERIAN_ITER_URL = "https://www.gtplanet.net/forum/members/kakauiyt.314068/#resources";
var CIMMERIAN_ITER_F1_2007 = {
  title: "F1 2007",
  author: "Cimmerian Iter",
  url: CIMMERIAN_ITER_URL,
  authorUrl: "https://www.gtplanet.net/forum/members/kakauiyt.314068/",
  license: "Used with the author's permission",
  licenseUrl: CIMMERIAN_ITER_URL
};
var MTR_496R_SKINS = [
  { id: "04_mtrgreen_metallic", name: "#4 MTR Green", swatch: ["#085848", "#081818"] },
  { id: "01_carbon", name: "#1 Carbon", swatch: ["#181818", "#181818"] },
  { id: "02_white", name: "#2 White", swatch: ["#e8e8e8", "#b8b8b8"] },
  { id: "03_blue_metallic", name: "#3 Blue Metallic", swatch: ["#081848", "#081848"] },
  { id: "05_yellow", name: "#5 Yellow", swatch: ["#e8b808", "#a88808"] },
  { id: "06_red", name: "#6 Red", swatch: ["#a80808", "#180818"] },
  { id: "07_mtr_blue", name: "#7 MTR Blue", swatch: ["#080818", "#080818"] },
  { id: "08_green", name: "#8 Green", swatch: ["#38a808", "#184808"] },
  { id: "09_violet", name: "#9 Violet", swatch: ["#280878", "#080818"] },
  { id: "10_dark_purple", name: "#10 Dark Purple", swatch: ["#480818", "#480818"] },
  { id: "h_2_blue", name: "#2 Blue & Black", swatch: ["#0838b8", "#180818"] },
  { id: "h_311_red", name: "#311 Red & Black", swatch: ["#e8e8e8", "#e80808"] },
  { id: "h_35_blue_metallic", name: "#35 Blue Metallic", swatch: ["#180818", "#083868"] },
  { id: "h_36_blue_metallic", name: "#36 Blue Metallic", swatch: ["#180818", "#083868"] },
  { id: "h_3_yellow", name: "#3 Yellow & Black", swatch: ["#e8c808", "#180818"] },
  { id: "h_50_red", name: "#50 Red", swatch: ["#b80808", "#180818"] },
  { id: "h_51_red", name: "#51 Red", swatch: ["#b80808", "#180818"] },
  { id: "h_7_black", name: "#7 Matte Black", swatch: ["#787878", "#180818"] },
  { id: "h_83_yellow", name: "#83 Yellow", swatch: ["#c8a808", "#180818"] },
  { id: "h_8_black", name: "#8 Matte Black", swatch: ["#787878", "#180818"] }
];
var ZONDA_C12R_SKINS = [
  { id: "parmalat_1", name: "#1 Parmalat", swatch: ["#0c1840", "#dfb538"], files: [] },
  { id: "parmalat_2", name: "#2 Parmalat", swatch: ["#0c1840", "#dfb538"], files: ["tex_ext_livery.png"] },
  {
    id: "hsbc_1",
    name: "#1 HSBC",
    swatch: ["#e8e8e8", "#d81010", "#181818"],
    files: ["lips.jpg", "mat_ext_paint_1.jpg", "mat_ext_paint_3.jpg", "mat_int_paint.jpg", "rims.jpg", "tex_ext_livery.png", "tex_ext_misc.png"]
  },
  {
    id: "hsbc_2",
    name: "#2 HSBC",
    swatch: ["#e8e8e8", "#d81010", "#181818"],
    files: ["lips.jpg", "mat_ext_paint_1.jpg", "mat_ext_paint_3.jpg", "mat_int_paint.jpg", "rims.jpg", "tex_ext_livery.png", "tex_ext_misc.png"]
  }
];
var MX5_GT4_SKINS = [
  { id: "00_silver", name: "Silver", swatch: ["#888888", "#585858"], files: [] },
  { id: "00_soul_red_metallic", name: "Soul Red Metallic", swatch: ["#880808", "#180808"], files: ["body.jpg"] },
  { id: "56_mazdaspeed", name: "#56 Mazdaspeed", swatch: ["#f8f8f8", "#0888f8"], files: ["body.jpg", "numplate.png", "rw.jpg"] },
  { id: "5_nerol", name: "#5 Nerol", swatch: ["#f8e808", "#780808"], files: ["body.jpg", "numplate.png", "rw.jpg"] },
  { id: "67_mazdaspeed", name: "#67 Mazdaspeed", swatch: ["#f8f8f8", "#080868"], files: ["body.jpg", "numplate.png", "rw.jpg"] },
  { id: "70_mazdaspeed", name: "#70 Mazdaspeed", swatch: ["#780808", "#f8f8f8"], files: ["body.jpg", "numplate.png", "rw.jpg"] },
  { id: "77_katayama", name: "#77 Katayama", swatch: ["#f8d808", "#08a858"], files: ["body.jpg", "numplate.png", "rw.jpg"] }
];
var ASTON_VANTAGE_GTE_SKINS = [
  { id: "97_amr_2017", name: "2017 AMR #97", swatch: ["#283838", "#d8e8e8"], files: [] },
  { id: "95_amr_2017", name: "2017 AMR #95", swatch: ["#283838", "#d8e8e8"], files: ["int_plate.jpg", "sidelightnumber.png", "vehicle_exterior_mm_ext.jpg"] },
  { id: "98_amr_2017", name: "2017 AMR #98", swatch: ["#283838", "#d8e8e8"], files: ["int_plate.jpg", "sidelightnumber.png", "vehicle_exterior_mm_ext.jpg"] },
  { id: "98_amr_2018", name: "2018 AMR #98", swatch: ["#283838", "#d8e8e8"], files: ["int_plate.jpg", "sidelightnumber.png", "vehicle_exterior_mm_ext.jpg"] },
  { id: "98_amr_2019", name: "2019 AMR #98", swatch: ["#283838", "#d8e8e8"], files: ["int_plate.jpg", "sidelightnumber.png", "vehicle_exterior_mm_ext.jpg"] },
  {
    id: "2016_wec_aston_martin_racing_97_nurburgring",
    name: "2016 WEC Aston Martin Racing #97 (N\xFCrburgring)",
    swatch: ["#181818", "#98a898"],
    files: [
      "2017_astonmartin_gte_sw_ptc.png",
      "badge.jpg",
      "ext_alloy_tow.jpg",
      "int_plate.jpg",
      "sidelightnumber.png",
      "tyre_d.jpg",
      "vehicle_exterior_mm_ext.jpg",
      "vehicle_interior_mm_sw.jpg"
    ]
  },
  { id: "95_amr", name: "AMR #95", swatch: ["#181818", "#484848"], files: ["int_plate.jpg", "sidelightnumber.png", "vehicle_exterior_mm_ext.jpg"] },
  { id: "97_amr", name: "AMR #97", swatch: ["#181818", "#484848"], files: ["int_plate.jpg", "sidelightnumber.png", "vehicle_exterior_mm_ext.jpg"] },
  { id: "98_amr_am", name: "AMR #98 Am", swatch: ["#181818", "#484848"], files: ["int_plate.jpg", "sidelightnumber.png", "tyre_d.jpg", "vehicle_exterior_mm_ext.jpg"] },
  { id: "90_cu_am", name: "TF Sport #90", swatch: ["#082868", "#181818"], files: ["int_plate.jpg", "sidelightnumber.png", "vehicle_exterior_mm_ext.jpg"] },
  {
    id: "92_autemoracing",
    name: "Autemo Racing #92",
    swatch: ["#181818", "#585858"],
    files: [
      "alloy_int_misc.jpg",
      "badge.jpg",
      "bouton1.jpg",
      "bouton2.jpg",
      "bouton3.jpg",
      "bouton4.jpg",
      "bouton5.jpg",
      "ext_alloy.jpg",
      "ext_alloy_tow.jpg",
      "ext_misc1.jpg",
      "int_plate.jpg",
      "interiorao.jpg",
      "interiorao_alloy1.jpg",
      "interiorao_alloy2.jpg",
      "rims.jpg",
      "sidelightnumber.png",
      "vehicle_exterior_mm_ext.jpg"
    ]
  },
  { id: "99_beech_am", name: "Beechdean AMR #99", swatch: ["#181818", "#d8d8d8"], files: ["int_plate.jpg", "sidelightnumber.png", "vehicle_exterior_mm_ext.jpg"] },
  { id: "showcar", name: "Show Car", swatch: ["#182828", "#888888"], files: ["int_plate.jpg", "sidelightnumber.png", "vehicle_exterior_mm_ext.jpg"] }
];
var NISSAN_GTR_GT1_SKINS = [
  { id: "22_jr_motorsports", name: "#22 JR Motorsports", swatch: ["#181818", "#f8f8f8"], files: [] },
  { id: "23_jr_motorsports", name: "#23 JR Motorsports", swatch: ["#181818", "#d82818"], files: ["nis_r35_gt1_paint.jpg"] },
  {
    id: "22_sumo_power_gt",
    name: "#22 Sumo Power GT",
    swatch: ["#888888", "#383838"],
    files: ["nis_r35_gt1_banner.png", "nis_r35_gt1_paint.jpg", "tire_michelin_gt3_diffuse_00.jpg", "tread.jpg"]
  },
  {
    id: "23_sumo_power_gt",
    name: "#23 Sumo Power GT",
    swatch: ["#888888", "#383838"],
    files: ["nis_r35_gt1_banner.png", "nis_r35_gt1_paint.jpg", "tire_michelin_gt3_diffuse_00.jpg", "tread.jpg"]
  },
  { id: "3_swiss_racing_team", name: "#3 Swiss Racing Team", swatch: ["#181818", "#e8d8d8"], files: ["nis_r35_gt1_paint.jpg", "tire_michelin_gt3_diffuse_00.jpg", "tread.jpg"] },
  {
    id: "4_swiss_racing_team",
    name: "#4 Swiss Racing Team",
    swatch: ["#181818", "#484848"],
    files: ["nis_r35_gt1_banner.png", "nis_r35_gt1_paint.jpg", "tire_michelin_gt3_diffuse_00.jpg", "tread.jpg"]
  },
  { id: "test_car", name: "Test Car", swatch: ["#f8f8f8", "#686868"], files: ["nis_r35_gt1_banner.png", "nis_r35_gt1_paint.jpg"] },
  {
    id: "white_base",
    name: "White Base",
    swatch: ["#f8f8f8", "#686868"],
    files: ["nis_r35_gt1_banner.png", "nis_r35_gt1_paint.jpg", "tire_michelin_gt3_diffuse_00.jpg", "tread.jpg"]
  }
];
var COPA_MONTANA_SKINS = [
  { id: "01", name: "#01 Gramacho Costa", swatch: ["#f8f8f8", "#f87808"], files: [] },
  { id: "4", name: "#4 AMD Racing", swatch: ["#e81828", "#380808"], files: ["banner.png", "body_paint.jpg", "carbon.jpg", "rims.jpg"] },
  { id: "6", name: "#6 Nascar Motorsport", swatch: ["#f8f8f8", "#3888e8"], files: ["banner.png", "body_paint.jpg", "rims.jpg"] },
  { id: "07", name: "#07 Max Power Racing", swatch: ["#f8f808", "#1868a8"], files: ["banner.png", "body_paint.jpg", "carbon.jpg"] },
  { id: "08", name: "#08 Gramacho Costa", swatch: ["#f8f8f8", "#f87808"], files: ["banner.png", "body_paint.jpg"] },
  { id: "9", name: "#9 Hot Car Racing", swatch: ["#f8f8f8", "#2878e8"], files: ["banner.png", "body_paint.jpg", "carbon.jpg"] },
  { id: "11", name: "#11 Petropolis Motorsport", swatch: ["#f8f8f8", "#58b888"], files: ["banner.png", "body_paint.jpg", "carbon.jpg"] },
  { id: "14", name: "#14 Motortech Competi\xE7\xF5es", swatch: ["#f8f8f8", "#181818"], files: ["banner.png", "body_paint.jpg", "carbon.jpg"] },
  { id: "18", name: "#18 M4t Motorsport", swatch: ["#0808f8", "#f8f8f8"], files: ["banner.png", "body_paint.jpg", "carbon.jpg"] },
  { id: "21", name: "#21 A.M.G. Motorsport", swatch: ["#f8f808", "#081838"], files: ["banner.png", "body_paint.jpg", "carbon.jpg"] },
  { id: "22", name: "#22 Scuderia 111", swatch: ["#f8f8f8", "#f80808"], files: ["banner.png", "body_paint.jpg", "carbon.jpg"] },
  { id: "28", name: "#28 Carlos Alves Competi\xE7\xF5es", swatch: ["#f8f8f8", "#181818"], files: ["banner.png", "body_paint.jpg", "carbon.jpg"] },
  { id: "29", name: "#29 A.M.G. Motorsport", swatch: ["#2868c8", "#f8f808"], files: ["banner.png", "body_paint.jpg", "carbon.jpg"] },
  { id: "33", name: "#33 M4t Motorsport", swatch: ["#f8f8f8", "#181818"], files: ["banner.png", "body_paint.jpg", "carbon.jpg"] },
  { id: "38", name: "#38 M4t Motorsport", swatch: ["#0808f8", "#f8f8f8"], files: ["banner.png", "body_paint.jpg", "carbon.jpg"] },
  { id: "43", name: "#43 Petr\xF3polis Motor", swatch: ["#f8f8f8", "#48f808"], files: ["banner.png", "body_paint.jpg", "carbon.jpg"] },
  { id: "54", name: "#54 Max Power Racing", swatch: ["#1868a8", "#f8f808"], files: ["banner.png", "body_paint.jpg", "carbon.jpg"] },
  { id: "60", name: "#60 Bazzo Racing", swatch: ["#f8f8f8", "#e84818"], files: ["banner.png", "body_paint.jpg", "carbon.jpg"] },
  { id: "72", name: "#72 A Jardim Motorsport", swatch: ["#f8f8f8", "#b8b8b8"], files: ["banner.png", "body_paint.jpg", "carbon.jpg"] },
  { id: "73", name: "#73 Scuderia 111", swatch: ["#f8f8f8", "#f80808"], files: ["banner.png", "body_paint.jpg", "carbon.jpg"] },
  { id: "89", name: "#89 Max Power Racing", swatch: ["#1868a8", "#f8f808"], files: ["banner.png", "body_paint.jpg", "carbon.jpg"] },
  { id: "90", name: "#90 W2 Racing", swatch: ["#f8f8f8", "#484848"], files: ["banner.png", "body_paint.jpg", "carbon.jpg"] },
  { id: "98", name: "#98 Carlos Alves Competi\xE7\xF5es", swatch: ["#f8f8f8", "#a8a8a8"], files: ["banner.png", "body_paint.jpg", "carbon.jpg", "rims.jpg"] }
];
var LIGIER_JSP4_SKINS = [
  { id: "1_-_team_virage", name: "#1 Team Virage", swatch: ["#f8f8f8", "#484848"], files: [] },
  { id: "4_-_hp_racing_by_monza_garage", name: "#4 HP Racing by Monza Garage", swatch: ["#f8f8f8", "#181818"], files: ["body_paint.jpg", "numplate.png"] },
  { id: "7_-_lr_motorsport", name: "#7 LR Motorsport", swatch: ["#f8f8f8", "#181818"], files: ["body_paint.jpg", "numplate.png"] },
  { id: "11_-_monza_garage", name: "#11 Monza Garage", swatch: ["#f8f8f8", "#181818"], files: ["body_paint.jpg", "numplate.png"] },
  { id: "16_-_pegasus_racing", name: "#16 Pegasus Racing", swatch: ["#f8f8f8", "#0898d8"], files: ["body_paint.jpg", "numplate.png"] },
  { id: "16_-_sylvain", name: "#16 Sylvain", swatch: ["#f8f8f8", "#386868"], files: ["body_paint.jpg", "numplate.png"] },
  { id: "17_-_pegasus_racing", name: "#17 Pegasus Racing", swatch: ["#f8f8f8", "#0898d8"], files: ["body_paint.jpg", "numplate.png"] },
  { id: "43_-_ettiene_moustache", name: "#43 Ettiene Moustache", swatch: ["#f8f8f8", "#78d8b8"], files: ["body_paint.jpg", "ext_carbon.jpg", "numplate.png"] },
  { id: "48_-_team_virage", name: "#48 Team Virage", swatch: ["#f8f8f8", "#484848"], files: ["body_paint.jpg", "numplate.png"] },
  { id: "50_-_les_deux_arbres", name: "#50 Les Deux Arbres", swatch: ["#f8f8f8", "#181818"], files: ["body_paint.jpg", "ext_carbon.jpg", "numplate.png"] },
  { id: "60_-_team_virage", name: "#60 Team Virage", swatch: ["#f8f8f8", "#484848"], files: ["body_paint.jpg", "numplate.png"] },
  { id: "64_-_depielo", name: "#64 Depielo", swatch: ["#08c8f8", "#f8f8f8"], files: ["body_paint.jpg", "ext_carbon.jpg", "numplate.png"] },
  { id: "75_-_rlr_motorsport", name: "#75 RLR Motorsport", swatch: ["#f8f8f8", "#181818"], files: ["body_paint.jpg", "ext_carbon.jpg", "numplate.png"] },
  { id: "94_-_lebouseuh", name: "#94 LeBouseuh", swatch: ["#f8f8f8", "#f8f808"], files: ["body_paint.jpg", "ext_carbon.jpg", "numplate.png"] },
  { id: "bare_carbon", name: "Bare Carbon", swatch: ["#f8f8f8", "#181818"], files: ["body_paint.jpg", "numplate.png"] }
];
var AUDI_R8_HIT_SKINS = [
  { id: "02", name: "#2", swatch: ["#f8f8f8", "#383838"], files: [] },
  { id: "05", name: "#5", swatch: ["#f8f8f8", "#f80808"], files: ["body_paint.jpg", "ext_labels.png", "rim.jpg"] },
  { id: "test_black", name: "Black", swatch: ["#101010", "#101010"], files: ["body_paint.jpg", "ext_labels.png", "rim.jpg"] },
  { id: "test_white", name: "White", swatch: ["#f8f8f8", "#f8f8f8"], files: ["body_paint.jpg", "ext_labels.png", "rim.jpg"] }
];
var VANWALL_680_SKINS = [
  { id: "wec_4_rd1_sebring", name: "#4 Sebring 1000 Kilometres", swatch: ["#081818", "#88d818"], files: [] },
  { id: "wec_4_rd2_portimao", name: "#4 Portimao 6 Hours", swatch: ["#081818", "#88d818"], files: ["car_chassis.jpg"] },
  { id: "wec_4_rd3_spa", name: "#4 Spa-Francorchamps 6 Hours", swatch: ["#081818", "#88d818"], files: ["car_chassis.jpg"] },
  { id: "wec_4_rd4_lm", name: "#4 Le Mans 24 Hours", swatch: ["#081818", "#88d818"], files: ["car_chassis.jpg", "scg_wheel_diffuse.jpg"] },
  { id: "wec_4_rd5_monza", name: "#4 Monza 6 Hours", swatch: ["#081818", "#88d818"], files: ["car_chassis.jpg"] }
];
var CAT04_SKINS = [
  { id: "54_black_cat04_etseibmotorsport", name: "#00 Black", swatch: ["#181818", "#181818"], files: [] },
  { id: "54_racing_cat04_etseibmotorsport", name: "#54 Racing", swatch: ["#f8f8f8", "#f88808"], files: ["bodywork.jpg"] },
  {
    id: "57_cat01_etseibmotorsport",
    name: "#57 CAT01 Hommage",
    swatch: ["#f88808", "#f8f8f8"],
    files: ["bodywork.jpg", "cockpit_belt.jpg", "orange_metal.jpg", "rim.jpg"]
  }
];
var CAR_CLASSES = [
  { id: "f1", get title() {
    return text("game.carClass.f1");
  }, get sub() {
    return text("game.carClass.f1Detail");
  }, color: "#CCFF00" },
  // GT: the GT3s and the GT4s race in one class, under the id `gt3` (saved choices and online rooms keep it)
  { id: "gt3", title: "GT", get sub() {
    return text("game.carClass.gt3Detail");
  }, color: "#00E5FF" },
  // Hypercar: the top class of prototypes (LMDh and LMH); the other prototypes stay Prototypes, under `proto`
  { id: "hypercar", get title() {
    return text("game.carClass.hypercar");
  }, get sub() {
    return text("game.carClass.hypercarDetail");
  }, color: "#4DA6FF" },
  { id: "proto", get title() {
    return text("game.carClass.proto");
  }, get sub() {
    return text("game.carClass.protoDetail");
  }, color: "#B388FF" },
  { id: "stock", get title() {
    return text("game.carClass.stock");
  }, get sub() {
    return text("game.carClass.stockDetail");
  }, color: "#FF2A3C" },
  { id: "classic", get title() {
    return text("game.carClass.classic");
  }, get sub() {
    return text("game.carClass.classicDetail");
  }, color: "#FFD23F" },
  { id: "road", get title() {
    return text("game.carClass.road");
  }, get sub() {
    return text("game.carClass.roadDetail");
  }, color: "#FF8A3D" },
  { id: "fs", get title() {
    return text("game.carClass.fs");
  }, get sub() {
    return text("game.carClass.fsDetail");
  }, color: "#00E676" }
];
var SAGATRON_GT_TYRES = { author: "sagatron918", url: "https://www.paypal.me/SagarNaikB" };
var BUILT_IN_CARS = [
  {
    ...CAR_META_BY_ID["lc26"],
    classId: "f1",
    sub: "2026 model \xB7 active aero",
    badge: "PROTO 26",
    quality: "own",
    credit: QVIST_F1_2026,
    tyreCredit: { author: "Purple Sector", url: "https://www.patreon.com/cw/PurpleSector" },
    // gallagheri's Red Bull Ford F1 26 engine sound plays where the hosted files are listed (F1_2026_SOUND); a plain
    // copy plays the bank in public/cars/f12026/audio/ (CREDITS.md)
    ...HOSTED_CONTENT ? {
      soundCredit: {
        author: "gallagheri",
        url: "https://www.overtake.gg/downloads/red-bull-ford-engine-sound-mod-f1-26.88478/",
        engineSound: "Red Bull Ford [F1 26]"
      }
    } : {},
    year: 2026,
    sound: F1_2026_SOUND
  },
  {
    ...CAR_META_BY_ID["lc25"],
    classId: "f1",
    sub: "2025 model \xB7 MGU-H \xB7 rear DRS",
    badge: "PROTO 25",
    quality: "own",
    credit: SHUNQI_F1_2025,
    tyreCredit: { author: "Purple Sector", url: "https://www.patreon.com/cw/PurpleSector" },
    // hahmad's Red Bull RB21 (Honda RBPT) sound plays where the hosted files are listed (LC25_SOUND); a plain copy
    // plays the project's own (CREDITS.md)
    ...HOSTED_CONTENT ? {
      soundCredit: {
        author: "hahmad",
        url: "https://www.overtake.gg/members/hahmad.2388716/",
        engineSound: "RB21 (Honda RBPT)"
      }
    } : {},
    year: 2025,
    sound: LC25_SOUND
  },
  {
    // The 2007 grid under one entry: each driver's livery brings their team's car (`CarSkin.modelUrl`), all eleven on
    // the one physics the mod gives every team
    ...CAR_META_BY_ID["f1-2007"],
    classId: "f1",
    sub: "2007 season \xB7 2.4 L V8 \xB7 all eleven teams",
    badge: "F1 07",
    quality: "own",
    credit: CIMMERIAN_ITER_F1_2007,
    year: 2007,
    // The champions' Ferrari F2007; the other teams' cars come with their drivers' liveries
    modelUrl: f12007BodyUrl("ferrari"),
    skins: F1_2007_SKINS,
    sound: F12007_SOUND
  },
  {
    ...CAR_META_BY_ID["cat04"],
    classId: "fs",
    // The data names no engine [spec ui_car.json, engine.ini]: its power and its motorcycle's gearbox
    sub: "2011 \xB7 82 bhp \xB7 motorcycle gearbox",
    badge: "CAT04",
    quality: "own",
    // iballobar13's car, model, liveries, sound, physics and gearbox, used with the author's permission (CREDITS.md).
    // The author has no page for it: the credit links their profile
    credit: {
      title: "ETSEIB Motorsport CAT04",
      author: "iballobar13",
      url: "https://www.overtake.gg/members/iballobar13.1550202/",
      authorUrl: "https://www.overtake.gg/members/iballobar13.1550202/",
      license: "Used with the author's permission",
      licenseUrl: "https://www.overtake.gg/members/iballobar13.1550202/",
      note: "Its motorcycle gearbox, neutral between first and second, is iballobar13's Motorcycle Sequential Gearbox."
    },
    // Its last season [spec ui_car.json: restored in 2026, 15 years after its last competition]
    year: 2011,
    modelUrl: "/cars/cat04/model/cat04.glb",
    skins: CAT04_SKINS,
    sound: CAT04_SOUND
  },
  {
    ...CAR_META_BY_ID["amg-gt3"],
    classId: "gt3",
    sub: "GT3 Evo \xB7 6.2L V8 \xB7 Multi-stage ABS / TC",
    badge: "GT3 EVO",
    quality: "own",
    credit: {
      title: "Mercedes-AMG GT3",
      author: "Vecarz",
      url: "https://sketchfab.com/3d-models/mercedes-amg-gt3-wwwvecarzcom-6a3f7e3455064721b74b7f0b66427a07",
      ...CC_BY_NC_SA,
      note: "In the Red Bull Racing livery of toddeppe's and VTX's versions of it."
    },
    tyreCredit: SAGATRON_GT_TYRES,
    // The model's title gives no year: the Evo's homologation year
    year: 2020,
    modelUrl: "/cars/amg-gt3-evo/model/amg-gt3-evo.glb",
    skins: AMG_GT3_SKINS,
    sound: AMG_GT3_SOUND
  },
  {
    ...CAR_META_BY_ID["bmw-m4-gt3"],
    classId: "gt3",
    sub: "G82 GT3 Evo \xB7 AMG GT3 physics \xB7 ABS / TC",
    badge: "M4 GT3",
    quality: "shared",
    credit: {
      title: "2025 BMW M4 GT3 EVO G82",
      author: "Ddiaz Design",
      url: "https://sketchfab.com/3d-models/2025-bmw-m4-gt3-evo-g82-113f83dd87064697a5ec2511d280b9d5",
      ...CC_BY_NC_SA
    },
    tyreCredit: SAGATRON_GT_TYRES,
    year: 2025,
    modelUrl: "/cars/bmw-m4-gt3/model/bmw-m4-gt3.glb",
    skins: BMW_M4_GT3_SKINS,
    // 28 cm longer than the AMG's, its tail 18 cm further back
    bodyPlan: [[0, 2.32], [0.61, 2.24], [0.94, 2.01], [1.02, 1.84], [1.02, 0.8], [1.02, -1.83], [0.87, -2.27], [0.61, -2.46], [0.48, -2.52], [0, -2.52]],
    sound: BMW_M4_GT3_SOUND
  },
  {
    ...CAR_META_BY_ID["bmw-m6-gt3"],
    classId: "gt3",
    sub: "2016 \xB7 4.4 L twin-turbo V8 \xB7 ABS / TC",
    badge: "M6 GT3",
    quality: "own",
    // vityaz's Assetto Corsa car (GTPlanet, "BMW M6 GT3 2016"), model, liveries, sound and physics, used with the
    // author's permission; the credit links vityaz's Boosty, as asked (CREDITS.md)
    credit: {
      title: "BMW M6 GT3 2016",
      author: "vityaz",
      url: "https://boosty.to/9nepe/donate",
      note: "Made by Bonny and vityaz, as the mod credits them.",
      license: "Used with the author's permission",
      licenseUrl: "https://boosty.to/9nepe/donate"
    },
    year: 2016,
    modelUrl: "/cars/bmw-m6-gt3/model/bmw-m6-gt3.glb",
    skins: BMW_M6_GT3_SKINS,
    sound: BMW_M6_GT3_SOUND
  },
  {
    ...CAR_META_BY_ID["mx5-gt4"],
    classId: "gt3",
    sub: "2027 \xB7 2.0 L turbo four \xB7 GT4",
    badge: "MX-5 GT4",
    quality: "own",
    // iballobar13's mod: model, liveries, sound and physics, used with the author's permission (CREDITS.md)
    credit: {
      title: "Mazda MX-5 NE GT4",
      author: "iballobar13",
      url: "https://www.overtake.gg/downloads/mazda-mx-5-ne-gt4-rallygt.87402/",
      authorUrl: "https://www.overtake.gg/members/iballobar13.1550202/",
      license: "Used with the author's permission",
      licenseUrl: "https://www.overtake.gg/downloads/mazda-mx-5-ne-gt4-rallygt.87402/"
    },
    // The mod's year [spec ui_car.json]
    year: 2027,
    modelUrl: "/cars/mx5-gt4/model/mx5-gt4.glb",
    skins: MX5_GT4_SKINS,
    sound: MX5_GT4_SOUND
  },
  {
    ...CAR_META_BY_ID["aston-vantage-gte"],
    classId: "gt3",
    // A naturally aspirated V8 in the front driving the rears [spec ui_car.json, engine.ini (no turbo), drivetrain.ini]
    sub: "2017 \xB7 V8 \xB7 rear-wheel drive",
    badge: "GTE",
    quality: "own",
    // Yezhrod's car: model and car by Yezhrod, sound and data by Mach77 and Kallig, animations by MrDK; used with the
    // author's permission (CREDITS.md, issue #436)
    credit: {
      title: "Aston Martin V8 Vantage GTE",
      author: "Yezhrod",
      url: "https://www.patreon.com/cw/yezhrod",
      authorUrl: "https://www.patreon.com/cw/yezhrod",
      license: "Used with the author's permission",
      licenseUrl: "https://github.com/librecorsa/librecorsa/issues/436"
    },
    // The mod's year [spec ui_car.json]
    year: 2017,
    modelUrl: "/cars/aston-vantage-gte/model/aston-vantage-gte.glb",
    skins: ASTON_VANTAGE_GTE_SKINS,
    sound: ASTON_VANTAGE_GTE_SOUND
  },
  {
    ...CAR_META_BY_ID["porsche-911-rsr"],
    classId: "gt3",
    sub: "2018 \xB7 4.0 L flat-six \xB7 rear-wheel drive",
    badge: "RSR",
    quality: "own",
    // Yezhrod's Assetto Corsa car: model, liveries, sound and physics, used with the author's permission (issue #436,
    // CREDITS.md)
    credit: {
      title: "Porsche 911 RSR GTE 2018",
      author: "Yezhrod",
      url: "https://www.patreon.com/cw/yezhrod",
      authorUrl: "https://www.patreon.com/cw/yezhrod",
      license: "Used with the author's permission",
      licenseUrl: "https://github.com/librecorsa/librecorsa/issues/436"
    },
    year: 2018,
    modelUrl: "/cars/porsche-911-rsr/model/porsche-911-rsr.glb",
    skins: PORSCHE_911_RSR_SKINS,
    sound: PORSCHE_911_RSR_SOUND
  },
  {
    ...CAR_META_BY_ID["ferrari-488-gte"],
    classId: "gt3",
    // [spec ui_car.json]: the 2018 car on its twin-turbo 3.9 L V8
    sub: "2018 \xB7 3.9 L twin-turbo V8 \xB7 rear-wheel drive",
    badge: "GTE",
    quality: "own",
    // Yezhrod's mod: model and car by Yezhrod, data by Kallig, sound by CorsaMode, liveries by RaevnXIII, used with the
    // author's permission (issue #436, CREDITS.md)
    credit: {
      title: "Ferrari 488 GTE Evo",
      author: "Yezhrod",
      url: "https://www.patreon.com/cw/yezhrod",
      authorUrl: "https://www.patreon.com/cw/yezhrod",
      note: "Model and car by Yezhrod, data by Kallig, sound by CorsaMode, liveries by RaevnXIII, as the mod credits them.",
      license: "Used with the author's permission",
      licenseUrl: "https://github.com/librecorsa/librecorsa/issues/436"
    },
    // The mod's year [spec ui_car.json]
    year: 2018,
    modelUrl: "/cars/ferrari-488-gte/model/ferrari-488-gte.glb",
    skins: FERRARI_488_GTE_SKINS,
    sound: FERRARI_488_GTE_SOUND
  },
  {
    ...CAR_META_BY_ID["nissan-gtr-gt1"],
    classId: "gt3",
    // A 5,552 cc naturally aspirated V8 [spec ui_car.json, engine.ini]
    sub: "2010 \xB7 5.6 L V8 \xB7 rear-wheel drive",
    badge: "GT1",
    quality: "own",
    // Yezhrod's car and model rework, liveries, sound and physics, used with the author's permission (issue #436,
    // CREDITS.md)
    credit: {
      title: "Nissan GT-R NISMO GT1 (R35) 2010",
      author: "Yezhrod",
      url: "https://www.patreon.com/cw/yezhrod",
      license: "Used with the author's permission",
      licenseUrl: "https://github.com/librecorsa/librecorsa/issues/436"
    },
    // The mod's year [spec ui_car.json]
    year: 2010,
    modelUrl: "/cars/nissan-gtr-gt1/model/nissan-gtr-gt1.glb",
    skins: NISSAN_GTR_GT1_SKINS,
    sound: NISSAN_GTR_GT1_SOUND
  },
  {
    // Until its body, sound and liveries are in: preview flag lives in CAR_META_BY_ID (reached only by ?car=lc-gt3)
    ...CAR_META_BY_ID["lc-gt3"],
    classId: "gt3",
    sub: "GT3 \xB7 5.4 L V8 \xB7 front-engine, rear-wheel drive",
    badge: "LC-GT3",
    quality: "own",
    // LibreCorsa's own design, body and sound made for the game (docs/cars/lc-gt3.md)
    credit: {
      title: "LC-GT3",
      author: "LibreCorsa",
      url: "https://github.com/librecorsa/librecorsa",
      license: "AGPL-3.0",
      licenseUrl: "https://github.com/librecorsa/librecorsa/blob/main/LICENSE"
    },
    year: 2026,
    modelUrl: "/cars/lc-gt3/model/lc-gt3.glb",
    skins: LC_GT3_SKINS,
    sound: LC_GT3_SOUND
  },
  {
    ...CAR_META_BY_ID["mtr-496r"],
    classId: "proto",
    sub: "2025 \xB7 4.0 L V8 \xB7 rear-wheel drive",
    badge: "496R",
    quality: "own",
    // munyuturbo's own Assetto Corsa car, model, physics and sound, used with their permission (CREDITS.md)
    credit: {
      title: "MTRacing 496R",
      author: "munyuturbo",
      url: "https://www.overtake.gg/members/munyuturbo.1202939/",
      license: "Used with the author's permission",
      licenseUrl: "https://www.overtake.gg/members/munyuturbo.1202939/"
    },
    tyreCredit: SAGATRON_GT_TYRES,
    year: 2025,
    modelUrl: "/cars/mtr-496r/model/mtr-496r.glb",
    skins: MTR_496R_SKINS,
    sound: MTR_496R_SOUND
  },
  {
    ...CAR_META_BY_ID["zonda-c12r"],
    classId: "proto",
    // The data names no displacement [spec ui_car.json, engine.ini], so the card doesn't either
    sub: "2000 \xB7 V12 \xB7 rear-wheel drive",
    badge: "C12R",
    quality: "own",
    // Exzzeria's Assetto Corsa car, model, liveries, sound and physics, used with the author's permission (CREDITS.md)
    credit: {
      title: "Pagani Zonda C12R",
      author: "Exzzeria",
      url: "https://www.overtake.gg/downloads/pagani-zonda-c12r-hyper-car-silhouette-championship.87301/",
      authorUrl: "https://www.overtake.gg/members/e-x-z-z-e-r-i-a.5856289/",
      license: "Used with the author's permission",
      licenseUrl: "https://www.overtake.gg/downloads/pagani-zonda-c12r-hyper-car-silhouette-championship.87301/"
    },
    year: 2e3,
    modelUrl: "/cars/zonda-c12r/model/zonda-c12r.glb",
    skins: ZONDA_C12R_SKINS,
    sound: ZONDA_C12R_SOUND
  },
  {
    ...CAR_META_BY_ID["ligier-jsp4"],
    classId: "proto",
    // The data names no engine, only its 385 hp [spec ui_car.json]
    sub: "2022 \xB7 385 hp \xB7 rear-wheel drive",
    badge: "JS P4",
    quality: "own",
    // iballobar13's car, model, liveries, sound and physics, used with the author's permission (CREDITS.md)
    credit: {
      title: "Ligier JS P4",
      author: "iballobar13",
      url: "https://www.overtake.gg/downloads/ligier-jsp4.75467/",
      authorUrl: "https://www.overtake.gg/members/iballobar13.1550202/",
      license: "Used with the author's permission",
      licenseUrl: "https://www.overtake.gg/downloads/ligier-jsp4.75467/"
    },
    year: 2022,
    modelUrl: "/cars/ligier-jsp4/model/ligier-jsp4.glb",
    skins: LIGIER_JSP4_SKINS,
    sound: LIGIER_JSP4_SOUND
  },
  {
    ...CAR_META_BY_ID["audi-r8-hit"],
    classId: "hypercar",
    // A 2.1 L single-turbo five with a hybrid motor on its gearbox [spec ui_car.json, engine.ini, ers.ini]
    sub: "2025 \xB7 2.1 L turbo five \xB7 hybrid \xB7 rear-wheel drive",
    badge: "R8 HIT",
    quality: "own",
    // iballobar13's car, model, liveries, sound and physics, used with the author's permission (CREDITS.md)
    credit: {
      title: "Audi R8 Hypercar",
      author: "iballobar13",
      url: "https://www.overtake.gg/downloads/audi-r8-hypercar.72950/",
      authorUrl: "https://www.overtake.gg/members/iballobar13.1550202/",
      license: "Used with the author's permission",
      licenseUrl: "https://www.overtake.gg/downloads/audi-r8-hypercar.72950/"
    },
    year: 2025,
    modelUrl: "/cars/audi-r8-hit/model/audi-r8-hit.glb",
    skins: AUDI_R8_HIT_SKINS,
    sound: AUDI_R8_HIT_SOUND
  },
  {
    ...CAR_META_BY_ID["oreca-07"],
    classId: "proto",
    // Its 2022 spec: a naturally aspirated Gibson GK-428 V8 [spec ui_car.json, drivetrain.ini TRACTION_TYPE RWD]
    sub: "2022 \xB7 Gibson V8 \xB7 rear-wheel drive",
    badge: "LMP2",
    quality: "own",
    // Yezhrod's car, model, liveries, sound and physics, used with the author's permission (CREDITS.md, issue #436)
    credit: {
      title: "Oreca 07",
      author: "Yezhrod",
      url: "https://www.patreon.com/cw/yezhrod",
      authorUrl: "https://www.patreon.com/cw/yezhrod",
      license: "Used with the author's permission",
      licenseUrl: "https://github.com/librecorsa/librecorsa/issues/436"
    },
    year: 2022,
    modelUrl: "/cars/oreca-07/model/oreca-07.glb",
    skins: ORECA_07_SKINS,
    sound: ORECA_07_SOUND
  },
  {
    ...CAR_META_BY_ID["vanwall-680"],
    classId: "hypercar",
    // The data names no engine, only its 680 hp [spec ui_car.json]
    sub: "2023 \xB7 680 hp \xB7 rear-wheel drive",
    badge: "680",
    quality: "own",
    // Yezhrod's car, model, liveries, sound and physics, used with the author's permission (issue #436, CREDITS.md)
    credit: {
      title: "Vanwall Vandervell 680",
      author: "Yezhrod",
      url: "https://www.patreon.com/cw/yezhrod",
      authorUrl: "https://www.patreon.com/cw/yezhrod",
      license: "Used with the author's permission",
      licenseUrl: "https://github.com/librecorsa/librecorsa/issues/436"
    },
    year: 2023,
    modelUrl: "/cars/vanwall-680/model/vanwall-680.glb",
    skins: VANWALL_680_SKINS,
    sound: VANWALL_680_SOUND
  },
  {
    ...CAR_META_BY_ID["lc-lmdh"],
    classId: "hypercar",
    sub: "LMDh prototype \xB7 twin-turbo V8 hybrid \xB7 rear-wheel drive",
    badge: "LC-LMDH",
    quality: "own",
    credit: {
      title: "LMDh prototype (3D model)",
      author: "kilianhoffmann13",
      url: "https://sketchfab.com/models/d786aa263a804254aa92543dda11dba0",
      note: "Cut to the simulator's budget, its marks removed and repainted",
      ...CC_BY
    },
    tyreCredit: SAGATRON_GT_TYRES,
    // Its engine sound (on librecorsa.org only) was given to LibreCorsa by its author, credited as they asked (CREDITS.md)
    ...HOSTED_CONTENT ? { soundCredit: { author: "bimbalanch", url: "https://ko-fi.com/bimbalanch", engineSound: "Engine Lab" } } : {},
    year: 2026,
    modelUrl: "/cars/lc-lmdh/model/lc-lmdh.glb",
    skins: LC_LMDH_SKINS,
    sound: LC_LMDH_SOUND
  },
  {
    ...CAR_META_BY_ID["liana"],
    classId: "road",
    sub: "2002 \xB7 1.6 L four \xB7 front-wheel drive",
    badge: "LIANA",
    quality: "own",
    // The credit shown is alekabul, for the physics: he gave permission for them and says the model isn't his
    // (CREDITS.md has where the model comes from)
    credit: {
      label: "Physics by",
      title: "Physics reworked for Top Gear Liana 1.6 GLX",
      author: "alekabul",
      url: "https://www.overtake.gg/downloads/physics-reworked-for-top-gear-liana-1-6-glx.28636/",
      authorUrl: "https://www.overtake.gg/members/alekabul.294399/",
      note: "The physics are alekabul's, used with his permission. The 3D model isn't his: it comes from a 2015 conversion that doesn't name its author.",
      license: "Used with the author's permission",
      licenseUrl: "https://www.overtake.gg/downloads/physics-reworked-for-top-gear-liana-1-6-glx.28636/"
    },
    year: 2002,
    modelUrl: "/cars/liana/model/liana.glb",
    skins: LIANA_SKINS,
    sound: SUZUKI_LIANA_SOUND
  },
  {
    ...CAR_META_BY_ID["nissan-r33-jgtc"],
    classId: "classic",
    sub: "1998 GT500 \xB7 twin-turbo six \xB7 rear-wheel drive",
    badge: "R33 GT500",
    quality: "own",
    credit: gregSt("Nissan Skyline BCNR33 JGTC 1998", "https://www.gtplanet.net/forum/downloads/nissan-skyline-bcnr33-jgtc-1998.7199/"),
    tyreCredit: SAGATRON_GT_TYRES,
    year: 1998,
    modelUrl: "/cars/nissan-r33-jgtc/model/nissan-r33-jgtc.glb",
    skins: NISSAN_R33_SKINS,
    sound: NISSAN_R33_SOUND
  },
  {
    ...CAR_META_BY_ID["nissan-r32-jtcc"],
    classId: "classic",
    sub: "1993 Group A \xB7 twin-turbo six \xB7 four-wheel drive",
    badge: "R32 GR.A",
    quality: "own",
    credit: gregSt("Nissan R32 JTCC (Base 5)", "https://www.gtplanet.net/forum/downloads/nissan-r32-jtcc-base-5.6522/"),
    tyreCredit: SAGATRON_GT_TYRES,
    year: 1993,
    modelUrl: "/cars/nissan-r32-jtcc/model/nissan-r32-jtcc.glb",
    skins: NISSAN_R32_SKINS,
    sound: NISSAN_R32_SOUND
  },
  {
    ...CAR_META_BY_ID["bmw-m1-procar"],
    classId: "classic",
    sub: "1979 Procar \xB7 3.5 L straight six \xB7 rear-wheel drive",
    badge: "M1 PROCAR",
    quality: "own",
    credit: pfalzdriver("BMW M1 Procar 1979", "https://www.gtplanet.net/forum/downloads/bmw-m1-procar-1979.7616/"),
    tyreCredit: SAGATRON_GT_TYRES,
    year: 1979,
    modelUrl: "/cars/bmw-m1-procar/model/bmw-m1-procar.glb",
    skins: BMW_M1_PROCAR_SKINS,
    sound: BMW_M1_PROCAR_SOUND
  },
  {
    ...CAR_META_BY_ID["vw-scirocco-gtx"],
    classId: "road",
    sub: "1985 \xB7 1.8 L 16-valve four \xB7 front-wheel drive",
    badge: "SCIROCCO",
    quality: "own",
    credit: pfalzdriver("Volkswagen Scirocco GTX 16V", "https://www.gtplanet.net/forum/downloads/volkswagen-scirocco-gtx-16v.6763/"),
    year: 1985,
    modelUrl: "/cars/vw-scirocco-gtx/model/vw-scirocco-gtx.glb",
    skins: VW_SCIROCCO_SKINS,
    sound: VW_SCIROCCO_SOUND
  },
  {
    ...CAR_META_BY_ID["chaparral-2d"],
    classId: "classic",
    sub: "1966 \xB7 5.4 L V8 \xB7 two speeds on a torque converter",
    badge: "2D 1966",
    quality: "own",
    credit: npanic("1966-1967 Chaparral 2D"),
    tyreCredit: SAGATRON_GT_TYRES,
    year: 1966,
    modelUrl: "/cars/chaparral-2d/model/chaparral-2d.glb",
    skins: CHAPARRAL_2D_SKINS,
    sound: CHAPARRAL_2D_SOUND
  },
  {
    ...CAR_META_BY_ID["chaparral-2d-67"],
    classId: "classic",
    sub: "1967 \xB7 7.0 L V8 \xB7 three speeds on a torque converter",
    badge: "2D 1967",
    quality: "own",
    credit: npanic("1966-1967 Chaparral 2D"),
    tyreCredit: SAGATRON_GT_TYRES,
    year: 1967,
    modelUrl: "/cars/chaparral-2d-67/model/chaparral-2d-67.glb",
    skins: CHAPARRAL_2D_67_SKINS,
    sound: CHAPARRAL_2D_67_SOUND
  },
  {
    ...CAR_META_BY_ID["porsche-934-rsr"],
    classId: "classic",
    sub: "1976 Group 4 \xB7 3.0 L turbo flat six \xB7 rear-wheel drive",
    badge: "934 RSR",
    quality: "own",
    // The car's GTPlanet page is gone; the mod links its author's channel
    credit: pfalzdriver("Porsche 934 Turbo RSR", "https://www.youtube.com/@Pfalzdriver"),
    tyreCredit: SAGATRON_GT_TYRES,
    year: 1976,
    modelUrl: "/cars/porsche-934-rsr/model/porsche-934-rsr.glb",
    skins: PORSCHE_934_RSR_SKINS,
    sound: PORSCHE_934_RSR_SOUND
  },
  {
    ...CAR_META_BY_ID["copa-montana"],
    classId: "stock",
    // The data names no displacement [spec ui_car.json, engine.ini], so the card doesn't either
    sub: "2010 \xB7 V8 \xB7 rear-wheel drive",
    badge: "Montana",
    quality: "own",
    // iballobar13's Assetto Corsa car, model, liveries, sound and physics, used with the author's permission (CREDITS.md)
    credit: {
      title: "Chevrolet Copa Montana",
      author: "iballobar13",
      url: "https://www.overtake.gg/downloads/chevrolet-copa-montana.79018/",
      authorUrl: "https://www.overtake.gg/members/iballobar13.1550202/",
      license: "Used with the author's permission",
      licenseUrl: "https://www.overtake.gg/downloads/chevrolet-copa-montana.79018/"
    },
    year: 2010,
    modelUrl: "/cars/copa-montana/model/copa-montana.glb",
    skins: COPA_MONTANA_SKINS,
    sound: COPA_MONTANA_SOUND
  },
  // A preview, reached only by its link (`?car=ka100`): no class of its own yet, no online board (lap-types.ts
  // OFF_BOARD_VEHICLES), no liveries (its body's licence allows no changes to it), and the Liana's engine sound as a
  // stand-in. Preview flag lives in CAR_META_BY_ID.
  {
    ...CAR_META_BY_ID["ka100"],
    classId: "road",
    sub: "Senior sprint kart \xB7 100 cc two-stroke \xB7 centrifugal clutch",
    badge: "KA100",
    quality: "own",
    credit: {
      label: "Physics by",
      title: "KA100 kart physics",
      author: "ohyeah2389",
      url: "https://github.com/ohyeah2389/Modular-Kart",
      authorUrl: "https://github.com/ohyeah2389",
      note: "Physics from ohyeah2389's KA100 data (CC BY-NC-SA 4.0), mapped onto this game's vehicle model, with its own figures for the frame's stiffness, the tyres' damping and the brakes. Body: GRIP420's Go Kart (CC BY-NC-ND 4.0), converted to the game's car format. Driver: Cimmerian Iter's, from the F1 2007 mod, sat up for a kart. Sound: a placeholder, from Alpadev's Sodi RT10 kart.",
      ...CC_BY_NC_SA
    },
    modelSource: {
      title: "Go Kart",
      author: "GRIP420",
      url: "https://sketchfab.com/3d-models/go-kart-db54b705c0e546229fb43c55d7e7ad3f",
      license: "CC BY-NC-ND 4.0",
      licenseUrl: "https://creativecommons.org/licenses/by-nc-nd/4.0/"
    },
    year: 2026,
    modelUrl: "/cars/ka100/model/ka100.glb",
    sound: KA100_KART_SOUND
  }
];
var BUILT_IN_CAR_IDS = new Set(BUILT_IN_CARS.map((c) => c.id));
var ALL_CARS = [...BUILT_IN_CARS];
var KNOWN_CARS = ALL_CARS.filter((c) => c.mod || carListed(c.id));
var CARS = KNOWN_CARS.filter((c) => !c.preview);
var BY_ID2 = new Map(KNOWN_CARS.map((c) => [c.id, c]));
var anyCarById = (id) => ALL_CARS.find((c) => c.id === id);
var CLASS_ORDER = new Map(CAR_CLASSES.map((k, i) => [k.id, i]));
var REGISTRY_ORDER = new Map(KNOWN_CARS.map((c, i) => [c.id, i]));

// src/lib/mods/mod-physics.ts
var MOD_PHYSICS_FORMAT = 1;
var OPTIONAL_PROFILE_KEYS = /* @__PURE__ */ new Set([
  "understeerRadPerMs2",
  "fuelFlowKgS",
  "fuelLPerS1000Rpm",
  "steerRatio",
  "setupPressureRefC",
  "aiMaxKerbRiseM"
]);
var positive = (v) => typeof v === "number" && Number.isFinite(v) && v > 0;
var atLeast0 = (v) => typeof v === "number" && Number.isFinite(v) && v >= 0;
var finiteNumber = (v) => typeof v === "number" && Number.isFinite(v);
var shaped = (keys, optional = {}) => Object.assign(
  (v) => isRecord2(v) && Object.entries(keys).every(([k, ok]) => ok(v[k])) && Object.entries(v).every(([k, x]) => (keys[k] ?? optional[k])?.(x) ?? false),
  { optional }
);
var DELIVERY_INPUTS = /* @__PURE__ */ new Set([
  "throttle",
  "brake",
  "gear",
  "speedKmh",
  "rpm",
  "slipRatioMax",
  "slipRatioAvg",
  "latG",
  "steer",
  "oversteer",
  "frontSlipAngleMax",
  "frontSlipAngleAvg",
  "rearSlipAngleMax",
  "rearSlipAngleAvg",
  "rearSpeedRatio",
  "none"
]);
var curve = (max) => (v) => Array.isArray(v) && v.length > 1 && v.length <= max && isRisingCurve(v) && v.every((r) => finiteNumber(r[0]) && finiteNumber(r[1]));
var deliveryControl = (v) => Array.isArray(v) && v.length >= 1 && v.length <= 16 && v.every(
  (st) => shaped(
    {
      input: (x) => typeof x === "string" && DELIVERY_INPUTS.has(x),
      combine: (x) => x === "add" || x === "mult",
      lut: curve(64),
      min: finiteNumber,
      max: finiteNumber
    },
    { filterS: positive }
  )(st) && st.min <= st.max
);
var driveMode = shaped(
  { name: (x) => typeof x === "string" && x.trim().length > 0 && x.length <= 40 },
  { crank: deliveryControl, axle: deliveryControl, engineChargeW: atLeast0, holdCharge: (x) => atLeast0(x) && x <= 1 }
);
var driveAccounting = shaped(
  { crankDischargeS: positive, chargePerJ: atLeast0 },
  {
    axleDischargeS: positive,
    recovery: (x) => atLeast0(x) && x <= 1,
    brakeRearCorrectionNm: atLeast0,
    heatChargePerS: atLeast0,
    buttonOverride: (x) => typeof x === "boolean",
    brakeChargeOnly: (x) => typeof x === "boolean",
    aiButton: (x) => typeof x === "boolean"
  }
);
var OPTIONAL_PATHS = /* @__PURE__ */ new Map([
  ["profile.config.clutch.launchRpm", { ok: positive, what: "an engine speed above 0 (rpm)" }],
  [
    "profile.config.engine.turbo",
    {
      ok: shaped(
        { maxBoost: atLeast0, referenceRpm: positive, gamma: finiteNumber, spoolUpS: positive, spoolRefRpm: positive, spoolDownS: positive, displayMaxBoostBar: atLeast0 },
        { throttleInBoostLaw: (x) => typeof x === "boolean" }
      ),
      what: "a turbo: maxBoost, referenceRpm, gamma, spoolUpS, spoolRefRpm, spoolDownS, displayMaxBoostBar (times and speeds above 0), and throttleInBoostLaw (true or false) if it has one"
    }
  ],
  [
    "profile.config.engine.torqueByGear",
    {
      ok: (v) => Array.isArray(v) && v.length > 1 && v.length <= 32 && isRisingCurve(v) && v.every((r) => atLeast0(r[0]) && atLeast0(r[1])),
      what: "[gear, torque share] points, gears rising, shares 0 or more"
    }
  ],
  ["profile.config.engine.airDensitySensitivity", { ok: atLeast0, what: "a share of 0 or more" }],
  ["profile.config.chassis.fuelTank", { ok: shaped({ y: finiteNumber, z: finiteNumber }), what: "{ y, z } (m from the CG)" }],
  // The rack torque the wheel's full force stands for (VehiclePhysics FFB_REFERENCE_NM, 600, where a base has none):
  // a car's own, fitted to its steering's loads, as the game's ports have theirs
  ["profile.config.chassis.ffbReferenceNm", { ok: positive, what: "a torque above 0 (Nm)" }],
  ["profile.config.suspensions.*.bumpStop.hardStop", { ok: shaped({ range: atLeast0, rate: atLeast0 }), what: "{ range, rate }, 0 or more" }],
  ["profile.config.suspensions.*.rockerProgressivityPerM", { ok: (v) => finiteNumber(v) && Math.abs(v) <= 20, what: "a number from -20 to 20 (per m)" }],
  ["profile.config.tyreCompounds.*.front.radiusGrowthPerRadS", { ok: atLeast0, what: "a growth of 0 or more (m per rad/s)" }],
  ["profile.config.tyreCompounds.*.rear.radiusGrowthPerRadS", { ok: atLeast0, what: "a growth of 0 or more (m per rad/s)" }],
  ["profile.config.tyreCompounds.*.modelData.rollingResistanceSlipGain", { ok: atLeast0, what: "a gain of 0 or more" }],
  ["profile.config.tyreCompounds.*.pressureData.pressureRollingGain", { ok: atLeast0, what: "a gain of 0 or more" }],
  ["profile.config.tyreCompounds.*.thermalData.surfaceHysteresis", { ok: atLeast0, what: "a surface rolling hysteresis of 0 or more (W per N per m/s)" }],
  [
    "profile.config.tyreCompounds.*.wetTraits",
    {
      ok: shaped(
        {
          dryGrip: positive,
          wetGrip: positive,
          clearMm: atLeast0,
          tempShiftC: finiteNumber,
          dryWearScale: positive,
          dryHeatScale: positive,
          wetWearScale: positive
        },
        { treadDepthMm: atLeast0 }
      ),
      what: "{ dryGrip, wetGrip, clearMm, tempShiftC, dryWearScale, dryHeatScale, wetWearScale (rates and grips above 0, clearMm 0 or more), and treadDepthMm (0 or more, mm) if it has one }"
    }
  ],
  [
    "profile.config.tyreCompounds.*.wear",
    {
      ok: shaped(
        { curve: (v) => Array.isArray(v) && v.length > 1 && v.length <= 64 && isRisingCurve(v) && v.every((r) => atLeast0(r[0]) && atLeast0(r[1])) },
        { loadScaled: (x) => typeof x === "boolean", loadRefN: positive }
      ),
      what: "{ curve: [distance, grip] points, rising, 0 or more }, and loadScaled (true or false) and loadRefN (above 0, N) if it has them"
    }
  ],
  ["profile.config.brakes.handbrakeTorqueNm", { ok: positive, what: "a torque above 0 (Nm)" }],
  // The AI's and the HUD's plan of the car, on a base that plans without one (the 2026 F1 car drives the circuit's own
  // guide, made for it): a mod car on it planned on that guide drove the 2026 car's corner speeds, and a 1970s F1 car
  // slid round every slow corner of RISE on the autopilot
  [
    "profile.speedProfile",
    {
      ok: shaped(
        {
          massKg: positive,
          downforceCoef: atLeast0,
          dragCoef: positive,
          rearDownforceShare: (v) => atLeast0(v) && v <= 1,
          rearWeightFraction: (v) => positive(v) && v < 1,
          muLat: positive,
          muLong: positive,
          maxBrakeForceN: positive,
          maxDrivePowerW: positive,
          vMaxMs: positive
        },
        { muLoadExp: atLeast0 }
      ),
      what: "a car's plan: massKg, downforceCoef, dragCoef, rearDownforceShare, rearWeightFraction, muLat, muLong, maxBrakeForceN, maxDrivePowerW, vMaxMs (shares from 0 to 1, the rest above 0), and muLoadExp (0 or more) if it has one"
    }
  ],
  // An electric motor on the axle the engine doesn't drive (a hybrid's electric front axle), on any base
  [
    "profile.config.eAxle",
    {
      ok: shaped(
        {
          torqueLut: (v) => Array.isArray(v) && v.length > 1 && v.length <= 64 && isRisingCurve(v) && v.every((r) => atLeast0(r[0]) && atLeast0(r[1]))
        },
        { battery: shaped({ dischargeS: positive }, { engineChargeW: positive }), vectoring: (x) => atLeast0(x) && x <= 1 }
      ),
      what: "{ torqueLut: [wheel rpm, Nm on the axle] points, rpm rising, both 0 or more; optionally battery: { dischargeS: seconds at the peak power, above 0; optionally engineChargeW: watts, above 0 }; optionally vectoring: 0 to 1 }"
    }
  ],
  // A hybrid's or an electric car's own drive modes and battery (`ElectricDriveData`), on any base
  [
    "profile.config.electricDrive",
    {
      ok: (v) => shaped(
        {
          modes: (m) => Array.isArray(m) && m.length >= 1 && m.length <= 8 && m.every(driveMode),
          defaultMode: (x) => typeof x === "number" && Number.isInteger(x) && x >= 0
        },
        { deployPerLapJ: positive, electricOnly: (x) => typeof x === "boolean", regenMaxG: (x) => positive(x) && x <= 2, accounting: driveAccounting }
      )(v) && v.defaultMode < v.modes.length,
      what: "{ modes: 1 to 8 of { name: up to 40 characters; optionally crank and axle: 1 to 16 stages of { input: throttle, brake, gear, speedKmh, rpm, slipRatioMax, slipRatioAvg, latG, steer, oversteer, frontSlipAngleMax, frontSlipAngleAvg, rearSlipAngleMax, rearSlipAngleAvg, rearSpeedRatio or none; combine: add or mult; lut: [input, value] points, input rising; min, max: min at most max; optionally filterS: seconds above 0 }; optionally engineChargeW: watts, 0 or more, and holdCharge: 0 to 1 }; defaultMode: the index of one of them; optionally deployPerLapJ: joules above 0, electricOnly: true or false, regenMaxG: above 0, at most 2, accounting: { crankDischargeS: seconds above 0; chargePerJ: 0 or more; optionally axleDischargeS: seconds above 0, recovery: 0 to 1, brakeRearCorrectionNm and heatChargePerS: 0 or more, buttonOverride, brakeChargeOnly and aiButton: true or false } }"
    }
  ],
  [
    "profile.config.awd.centre.maxTorqueByGear",
    {
      ok: (v) => Array.isArray(v) && v.length > 1 && v.length <= 32 && isRisingCurve(v) && v.every((r) => atLeast0(r[0]) && atLeast0(r[1])),
      what: "[gear, Nm] points, gears rising, torques 0 or more"
    }
  ]
]);
var optionalPathKey = (path2) => path2.replace(/^(profile\.config\.tyreCompounds)\.[^.]+/, "$1.*").replace(/^(profile\.config\.suspensions)\.[^.]+/, "$1.*");
function optionalValue(path2, key) {
  const own = OPTIONAL_PATHS.get(optionalPathKey(`${path2}.${key}`));
  if (own) return own;
  const holder = OPTIONAL_PATHS.get(optionalPathKey(path2));
  const fields = holder?.ok?.optional;
  return holder && fields && Object.hasOwn(fields, key) ? { ok: fields[key], what: `its ${key} as ${holder.what} gives it` } : void 0;
}
var REAR_OVERRIDE_PARTS = /* @__PURE__ */ new Set(["modelData", "camberData", "pressureData", "thermalData"]);
var LOCKED_PATHS = /* @__PURE__ */ new Set(["profile.id", "profile.model", "profile.bodyPlan", "profile.config.chassis.bodyPlan"]);
var FREE_LENGTH_LISTS = /* @__PURE__ */ new Set(["ratios", "frontRh", "rearRh", "deployStepsKw", "regenStepsKw"]);
var POSITIVE_KEYS = /* @__PURE__ */ new Set([
  "totalMassKg",
  "unsprungMassFront",
  "unsprungMassRear",
  "wheelInertiaFront",
  "wheelInertiaRear",
  "wheelbase",
  "trackWidthFront",
  "trackWidthRear",
  "cgHeight",
  "radius",
  "rimRadius",
  "width",
  "ratios",
  "finalDrive",
  "redline_rpm",
  "upshift_rpm",
  "downshift_rpm",
  "maxRoadWheelDeg",
  // The engine's inertia (the chassis' is an object, `/\.inertia\./` below), a tyre's peak slip ratio, a turbo's spool
  // times and the speed its boost law is referred to
  "inertia",
  "slip_ratio_limit",
  "spoolUpS",
  "spoolDownS",
  "referenceRpm",
  // The fuel burnt for the engine's work divides by these
  "brakeThermalEfficiency",
  "lowerHeatingValueMJPerKg",
  // The battery's charge divides by what it holds
  "ERS_MAX_CHARGE",
  // The wheel's force divides by what its full force stands for
  "ffbReferenceNm"
]);
var mustStayPositive = (path2) => POSITIVE_KEYS.has(keyOf(path2)) || /\.inertia\./.test(path2) || /[Mm]ass(Kg)?$/.test(keyOf(path2));
var MAX_PROBLEMS = 50;
var LOCKED = (path2) => `${path2}: set by the game (a car's outline is mod.json's bodyPlan)`;
var isRecord2 = (v) => typeof v === "object" && v !== null && !Array.isArray(v);
var kindOf = (v) => v === null ? "null" : Array.isArray(v) ? "list" : typeof v;
var keyOf = (path2) => path2.slice(path2.lastIndexOf(".") + 1).replace(/\[\d+\]$/, "");
var isRisingCurve = (v) => v.length > 1 && v.every((row, i) => Array.isArray(row) && row.length === 2 && typeof row[0] === "number" && (i === 0 || row[0] > v[i - 1][0]));
function mergeList(base, patch, path2, problems) {
  if (patch.length === 0 || patch.length > 4096) {
    problems.push(`${path2}: must hold 1 to 4096 values`);
    return base;
  }
  if (base.length === 0) {
    problems.push(`${path2}: is empty in the base model, so there is nothing to change`);
    return base;
  }
  const numbers = base.every((x) => typeof x === "number");
  if (numbers && (base.length === 2 || base.length === 3) && !FREE_LENGTH_LISTS.has(keyOf(path2)) && patch.length !== base.length) {
    problems.push(`${path2}: must hold ${base.length} numbers, as the base model's does`);
    return base;
  }
  const out = patch.map((item, i) => mergeValue(base[i] ?? base[0], item, `${path2}[${i}]`, problems));
  if (isRisingCurve(base) && !isRisingCurve(out)) problems.push(`${path2}: must be [x, y] points with x rising, as the base model's are`);
  return out;
}
function mergeValue(base, patch, path2, problems) {
  if (problems.length >= MAX_PROBLEMS) return base;
  if (LOCKED_PATHS.has(path2)) {
    problems.push(LOCKED(path2));
    return base;
  }
  if (typeof patch === "number") {
    if (!Number.isFinite(patch)) problems.push(`${path2}: must be a finite number`);
    else if (typeof base !== "number") problems.push(`${path2}: is a ${kindOf(base)} in the base model, not a number`);
    else if (base > 0 && patch <= 0 && mustStayPositive(path2)) problems.push(`${path2}: must stay above 0, as the base model's is`);
    else return patch;
    return base;
  }
  if (typeof patch === "boolean" || typeof patch === "string") {
    if (typeof base !== typeof patch) {
      problems.push(`${path2}: is a ${kindOf(base)} in the base model, not a ${typeof patch}`);
      return base;
    }
    return patch;
  }
  if (Array.isArray(patch)) {
    if (!Array.isArray(base)) {
      problems.push(`${path2}: is a ${kindOf(base)} in the base model, not a list`);
      return base;
    }
    return mergeList(base, patch, path2, problems);
  }
  if (isRecord2(patch)) {
    if (!isRecord2(base)) {
      problems.push(`${path2}: is a ${kindOf(base)} in the base model, not an object`);
      return base;
    }
    const out = { ...base };
    const compound = /^profile\.config\.tyreCompounds\.[^.]+$/.test(path2);
    for (const [key, value] of Object.entries(patch)) {
      if (key === "rearOverride" && compound) continue;
      if (!Object.hasOwn(base, key)) {
        const optional = optionalValue(path2, key);
        if (!optional) problems.push(`${path2}.${key}: the base model has no such value`);
        else if (!optional.ok(value)) problems.push(`${path2}.${key}: must be ${optional.what}`);
        else out[key] = value;
        continue;
      }
      out[key] = mergeValue(base[key], value, `${path2}.${key}`, problems);
    }
    if (compound && Object.hasOwn(patch, "rearOverride")) out.rearOverride = mergeRearOverride(out, patch.rearOverride, `${path2}.rearOverride`, problems);
    return out;
  }
  problems.push(`${path2}: ${kindOf(patch)} is not a value a profile holds`);
  return base;
}
function mergeRearOverride(compound, patch, path2, problems) {
  const own = isRecord2(compound.rearOverride) ? compound.rearOverride : {};
  if (!isRecord2(patch)) {
    problems.push(`${path2}: must be an object of the rear tyre's own values`);
    return compound.rearOverride;
  }
  const out = { ...own };
  for (const [part, values] of Object.entries(patch)) {
    const front = compound[part];
    if (!REAR_OVERRIDE_PARTS.has(part) || !isRecord2(front)) {
      problems.push(`${path2}.${part}: the base model has no such value`);
      continue;
    }
    if (!isRecord2(values)) {
      problems.push(`${path2}.${part}: must be an object of the rear tyre's own values`);
      continue;
    }
    const rear = isRecord2(own[part]) ? own[part] : {};
    const merged = { ...rear };
    for (const [key, value] of Object.entries(values)) {
      if (!Object.hasOwn(front, key)) {
        problems.push(`${path2}.${part}.${key}: the base model has no such value`);
        continue;
      }
      merged[key] = mergeValue(Object.hasOwn(rear, key) ? rear[key] : front[key], value, `${path2}.${part}.${key}`, problems);
    }
    out[part] = merged;
  }
  return out;
}
function profileProblems(profile) {
  const problems = [];
  const config = isRecord2(profile.config) ? profile.config : {};
  const chassis = isRecord2(config.chassis) ? config.chassis : {};
  const n = (v) => typeof v === "number" ? v : NaN;
  const front = n(chassis.frontWeightFraction);
  if (!(front > 0 && front < 1)) problems.push("profile.config.chassis.frontWeightFraction: must be between 0 and 1");
  const sprung = n(chassis.totalMassKg) - 2 * n(chassis.unsprungMassFront) - 2 * n(chassis.unsprungMassRear);
  if (!(sprung > 0)) problems.push("profile.config.chassis: totalMassKg must be more than the four wheels' unsprung mass (2 \xD7 front + 2 \xD7 rear)");
  const aero = isRecord2(config.aero) ? config.aero : {};
  const map = isRecord2(aero.rhMap) ? aero.rhMap : null;
  const rising = (v) => v.every((x, i) => typeof x === "number" && (i === 0 || x > v[i - 1]));
  if (map && Array.isArray(map.frontRh) && Array.isArray(map.rearRh)) {
    for (const axis of ["frontRh", "rearRh"]) {
      if (!rising(map[axis])) problems.push(`profile.config.aero.rhMap.${axis}: the heights must rise`);
    }
    for (const grid of ["cl", "cd", "balance"]) {
      const rows = map[grid];
      if (rows === void 0) continue;
      if (!Array.isArray(rows) || rows.length !== map.rearRh.length || !rows.every((r) => Array.isArray(r) && r.length === map.frontRh.length)) {
        problems.push(`profile.config.aero.rhMap.${grid}: must be ${map.rearRh.length} rows (rearRh) of ${map.frontRh.length} values (frontRh)`);
      }
    }
  }
  return problems;
}
function modSimProfile(base, file, id, bodyPlan) {
  if (!isRecord2(file)) return { ok: false, errors: ["physics file: must be a JSON object"] };
  if (file.format !== MOD_PHYSICS_FORMAT) return { ok: false, errors: [`physics file: format must be ${MOD_PHYSICS_FORMAT}`] };
  const patch = file.profile;
  if (!isRecord2(patch)) return { ok: false, errors: ['physics file: "profile" must be an object of the values it changes'] };
  const problems = [];
  const out = { ...base };
  for (const [key, value] of Object.entries(patch)) {
    const path2 = `profile.${key}`;
    if (LOCKED_PATHS.has(path2)) {
      problems.push(LOCKED(path2));
      continue;
    }
    if (!Object.hasOwn(out, key) || key === "speedProfile" && out[key] === void 0) {
      const optional = OPTIONAL_PATHS.get(path2);
      if (optional) {
        if (optional.ok(value)) out[key] = value;
        else problems.push(`${path2}: must be ${optional.what}`);
      } else if (!OPTIONAL_PROFILE_KEYS.has(key)) problems.push(`${path2}: the base model has no such value`);
      else if (typeof value !== "number" || !Number.isFinite(value) || value <= 0) problems.push(`${path2}: must be a number above 0`);
      else out[key] = value;
      continue;
    }
    out[key] = mergeValue(out[key], value, path2, problems);
  }
  if (!problems.length) problems.push(...profileProblems(out));
  if (problems.length) return { ok: false, errors: problems.slice(0, MAX_PROBLEMS) };
  out.id = id;
  out.model = base.model ?? base.id;
  if (bodyPlan) out.bodyPlan = bodyPlan;
  return { ok: true, profile: out };
}

// src/lib/mods/mod-content.ts
var F1_ATLAS_CARS = /* @__PURE__ */ new Set(["lc26", "lc25"]);
var PORTED_ATLAS_CARS = /* @__PURE__ */ new Set(["amg-gt3", "bmw-m4-gt3", "lc-lmdh"]);
var modDefinitions = () => ({
  cars: BUILT_IN_CAR_IDS,
  skinCars: new Set([...BUILT_IN_CAR_IDS].filter((id) => anyCarById(id)?.skins?.length)),
  atlasCars: /* @__PURE__ */ new Set([...F1_ATLAS_CARS, ...PORTED_ATLAS_CARS]),
  unfoldedCars: F1_ATLAS_CARS,
  vehicles: new Set(VEHICLE_MODEL_IDS),
  physicsBases: new Set(VEHICLE_MODEL_IDS.filter((v) => VEHICLE_MODELS[v].simProfile))
});
function modCarProfile(m, c, file, hash) {
  const physics = c.physics;
  if (typeof physics === "string") return { ok: false, errors: [`${c.id}: has no physics file`] };
  const base = VEHICLE_MODELS[physics.base]?.simProfile;
  if (!base) return { ok: false, errors: [`${c.id}: ${physics.base} can't take a physics file`] };
  const id = `${modContentId(m.id, c.id)}@${hash ? hash.slice(0, 12) : m.version}`;
  const result = modSimProfile(base, file, id, c.bodyPlan);
  return result.ok ? result : { ok: false, errors: result.errors.map((e) => `${physics.file}: ${e}`) };
}

// scripts/mods/lib/package-check.ts
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { join, relative, sep } from "node:path";

// src/lib/mods/zip-reader.ts
var ZIP_MAX_TOTAL_BYTES = 2 * 1024 * 1024 * 1024;
var ZIP_MAX_ENTRIES = 2e4;
var EOCD_SIG = 101010256;
var CENTRAL_SIG = 33639248;
var LOCAL_SIG = 67324752;
var EOCD_SIZE = 22;
var CENTRAL_SIZE = 46;
var LOCAL_SIZE = 30;
var ZipError = class extends Error {
  constructor(message, format) {
    super(message);
    this.format = format;
  }
  format;
};
function otherArchiveFormat(head) {
  const starts = (sig) => sig.every((b, i) => head[i] === b);
  if (starts([55, 122, 188, 175, 39, 28])) return "7z";
  if (starts([82, 97, 114, 33, 26, 7])) return "rar";
  return null;
}
var crcTable = null;
function crc32(data, crc = 0) {
  if (!crcTable) {
    crcTable = new Uint32Array(256);
    for (let n = 0; n < 256; n++) {
      let c2 = n;
      for (let k = 0; k < 8; k++) c2 = c2 & 1 ? 3988292384 ^ c2 >>> 1 : c2 >>> 1;
      crcTable[n] = c2 >>> 0;
    }
  }
  let c = (crc ^ 4294967295) >>> 0;
  for (let i = 0; i < data.length; i++) c = crcTable[(c ^ data[i]) & 255] ^ c >>> 8;
  return (c ^ 4294967295) >>> 0;
}
async function inflateRaw(data, expected) {
  const reader = data.stream().pipeThrough(new DecompressionStream("deflate-raw")).getReader();
  const chunks = [];
  let at = 0;
  for (; ; ) {
    let step;
    try {
      step = await reader.read();
    } catch {
      throw new ZipError("damaged compressed data");
    }
    if (step.done) break;
    if (at + step.value.byteLength > expected) {
      await reader.cancel().catch(() => {
      });
      throw new ZipError("an entry inflates past its stated size");
    }
    chunks.push(step.value);
    at += step.value.byteLength;
  }
  if (at !== expected) throw new ZipError("an entry is shorter than its stated size");
  if (chunks.length === 1) return chunks[0];
  const out = new Uint8Array(at);
  let offset = 0;
  for (const c of chunks) {
    out.set(c, offset);
    offset += c.byteLength;
  }
  return out;
}
var isArchiveJunk = (path2) => /(^|\/)__MACOSX\//.test(path2) || /(^|\/)\.DS_Store$/.test(path2) || /(^|\/)Thumbs\.db$/i.test(path2);
var bytesOf = async (blob, start, end) => new Uint8Array(await blob.slice(start, end).arrayBuffer());
async function readZip(archive) {
  const blob = archive instanceof Blob ? archive : new Blob([archive]);
  const length = blob.size;
  const other = otherArchiveFormat(await bytesOf(blob, 0, 8));
  if (other) throw new ZipError(`this is a ${other === "7z" ? "7z" : "RAR"} archive named .zip, not a zip archive`, other);
  if (length < EOCD_SIZE) throw new ZipError("not a zip archive");
  const tailStart = Math.max(0, length - EOCD_SIZE - 65535);
  const tail = await bytesOf(blob, tailStart, length);
  const tailView = new DataView(tail.buffer, tail.byteOffset, tail.byteLength);
  let eocd = -1;
  for (let i = tail.length - EOCD_SIZE; i >= 0; i--) {
    if (tailView.getUint32(i, true) !== EOCD_SIG) continue;
    if (eocd < 0) eocd = i;
    if (tailView.getUint16(i + 20, true) === tail.length - (i + EOCD_SIZE)) {
      eocd = i;
      break;
    }
  }
  if (eocd < 0) throw new ZipError("not a zip archive");
  const disk = tailView.getUint16(eocd + 4, true);
  const cdDisk = tailView.getUint16(eocd + 6, true);
  const diskEntries = tailView.getUint16(eocd + 8, true);
  const count = tailView.getUint16(eocd + 10, true);
  const cdSize = tailView.getUint32(eocd + 12, true);
  const cdOffset = tailView.getUint32(eocd + 16, true);
  if (disk !== 0 || cdDisk !== 0 || diskEntries !== count) throw new ZipError("multi-part archives are not supported");
  if (count === 65535 || cdSize === 4294967295 || cdOffset === 4294967295) throw new ZipError("zip64 archives are not supported: zip the package without zip64");
  if (count > ZIP_MAX_ENTRIES) throw new ZipError(`the archive holds more than ${ZIP_MAX_ENTRIES} entries`);
  const cdEnd = cdOffset + cdSize;
  if (cdEnd > tailStart + eocd) throw new ZipError("the archive's directory is damaged");
  const cd = await bytesOf(blob, cdOffset, cdEnd);
  const view = new DataView(cd.buffer, cd.byteOffset, cd.byteLength);
  const decoder = new TextDecoder();
  const entries = [];
  const seen = /* @__PURE__ */ new Set();
  let total = 0;
  let at = 0;
  for (let n = 0; n < count; n++) {
    if (at + CENTRAL_SIZE > cd.length || view.getUint32(at, true) !== CENTRAL_SIG) throw new ZipError("the archive's directory is damaged");
    const madeBy = view.getUint16(at + 4, true);
    const flags = view.getUint16(at + 8, true);
    const method = view.getUint16(at + 10, true);
    const crc = view.getUint32(at + 16, true);
    const compressed = view.getUint32(at + 20, true);
    const size = view.getUint32(at + 24, true);
    const nameLen = view.getUint16(at + 28, true);
    const extraLen = view.getUint16(at + 30, true);
    const commentLen = view.getUint16(at + 32, true);
    const externalAttrs = view.getUint32(at + 38, true);
    const localOffset = view.getUint32(at + 42, true);
    const next = at + CENTRAL_SIZE + nameLen + extraLen + commentLen;
    if (next > cd.length) throw new ZipError("the archive's directory is damaged");
    const path2 = decoder.decode(cd.subarray(at + CENTRAL_SIZE, at + CENTRAL_SIZE + nameLen));
    at = next;
    if (path2.endsWith("/")) continue;
    if (flags & 1) throw new ZipError(`${path2} is encrypted`);
    if (method !== 0 && method !== 8) throw new ZipError(`${path2} uses compression method ${method}: only stored and deflated entries are read`);
    if (compressed === 4294967295 || size === 4294967295 || localOffset === 4294967295) {
      throw new ZipError("zip64 archives are not supported: zip the package without zip64");
    }
    if (method === 0 && compressed !== size) throw new ZipError(`${path2}: damaged entry (stored, yet its sizes differ)`);
    if (seen.has(path2)) throw new ZipError(`${path2} is in the archive twice`);
    seen.add(path2);
    total += size;
    if (total > ZIP_MAX_TOTAL_BYTES) throw new ZipError("the package is larger than 2 GB uncompressed");
    const symlink = madeBy >>> 8 === 3 && (externalAttrs >>> 16 & 61440) === 40960;
    entries.push({
      path: path2,
      size,
      symlink,
      read: async () => {
        if (localOffset + LOCAL_SIZE > cdOffset) throw new ZipError(`${path2}: damaged entry`);
        const local = await bytesOf(blob, localOffset, localOffset + LOCAL_SIZE);
        const localView = new DataView(local.buffer, local.byteOffset, local.byteLength);
        if (localView.getUint32(0, true) !== LOCAL_SIG) throw new ZipError(`${path2}: damaged entry`);
        const start = localOffset + LOCAL_SIZE + localView.getUint16(26, true) + localView.getUint16(28, true);
        if (start + compressed > cdOffset) throw new ZipError(`${path2}: the archive is cut short`);
        const raw = blob.slice(start, start + compressed);
        let data;
        try {
          data = method === 0 ? new Uint8Array(await raw.arrayBuffer()) : await inflateRaw(raw, size);
        } catch (err) {
          throw new ZipError(`${path2}: ${err instanceof Error ? err.message : String(err)}`);
        }
        if (data.length !== size) throw new ZipError(`${path2}: size does not match the archive's directory`);
        if (crc32(data) !== crc) throw new ZipError(`${path2}: checksum mismatch (the archive is damaged)`);
        return data;
      }
    });
  }
  return entries;
}

// src/lib/mods/mod-store.ts
var INSTALLED_PATH = `${MODS_PATH}/_installed.json`;
var FOLDER_INDEX_PATH = `${MODS_PATH}/_index.json`;
var STAGING_PATH = `${MODS_PATH}/_staging`;
var CONTENT_TYPES = {
  glb: "model/gltf-binary",
  gltf: "model/gltf+json",
  bin: "application/octet-stream",
  json: "application/json",
  webp: "image/webp",
  png: "image/png",
  jpg: "image/jpeg",
  jpeg: "image/jpeg",
  ktx2: "image/ktx2",
  ogg: "audio/ogg",
  wav: "audio/wav",
  mp3: "audio/mpeg",
  txt: "text/plain; charset=utf-8",
  md: "text/markdown; charset=utf-8"
};
var PACKAGE_FILE = new RegExp(`\\.(${Object.keys(CONTENT_TYPES).join("|")})$`, "i");
function packageFileProblems(paths) {
  const errors = [];
  const folded = /* @__PURE__ */ new Map();
  for (const p of paths) {
    if (!isSafeModPath(p)) errors.push(`${p}: not a path a package may use`);
    else if (!PACKAGE_FILE.test(p)) errors.push(`${p}: not a file type a package may carry (${Object.keys(CONTENT_TYPES).join(", ")})`);
    const other = folded.get(p.toLowerCase());
    if (other !== void 0 && other !== p) errors.push(`${p} and ${other}: names that differ only in case`);
    folded.set(p.toLowerCase(), p);
  }
  return errors;
}
function packageRoot(paths) {
  if (paths.includes("mod.json")) return "";
  const roots = paths.filter((p) => /^[^/]+\/mod\.json$/.test(p)).map((p) => p.slice(0, -"mod.json".length)).filter((r) => isSafeModPath(r.slice(0, -1)));
  if (roots.length !== 1) return null;
  return paths.every((p) => p.startsWith(roots[0])) ? roots[0] : null;
}
var storeQueue = Promise.resolve();

// src/lib/mods/mod-urls.ts
var ASSET_FILE = /\.glb$/i;
function resolveModPath(packageId, value) {
  if (typeof value !== "string" || !isSafeModPath(value) || !ASSET_FILE.test(value)) {
    throw new Error(`${JSON.stringify(value)}: a mod circuit names its model and scenery by their path in the package (a .glb file)`);
  }
  return modFileUrl(packageId, value);
}
function resolveModTrackUrls(raw, packageId) {
  const metadata = raw.metadata;
  const mesh = metadata?.mesh;
  if (!mesh || typeof mesh !== "object") return raw;
  const resolved = { ...mesh };
  if (mesh.url !== void 0) resolved.url = resolveModPath(packageId, mesh.url);
  if (mesh.scenery !== void 0) {
    if (!Array.isArray(mesh.scenery)) throw new Error("metadata.mesh.scenery: must be a list of paths in the package");
    resolved.scenery = mesh.scenery.map((f) => resolveModPath(packageId, f));
  }
  return { ...raw, metadata: { ...metadata, mesh: resolved } };
}

// scripts/mods/lib/package-check.ts
function walk(dir, links = []) {
  const files = [];
  for (const e of readdirSync(dir, { withFileTypes: true })) {
    const p = join(dir, e.name);
    if (e.isSymbolicLink()) links.push(p);
    else if (e.isDirectory()) files.push(...walk(p, links).files);
    else if (e.isFile()) files.push(p);
  }
  return { files, links };
}
var relPath = (root, file) => relative(root, file).split(sep).join("/");
var ATLAS_MIN_PX = 1024;
var ATLAS_MAX_PX = 4096;
var ATLAS_RECOMMENDED_PX = 2048;
function readImageDimensions(buf) {
  if (buf.length >= 24 && buf[0] === 137 && buf[1] === 80 && buf[2] === 78 && buf[3] === 71 && buf[4] === 13 && buf[5] === 10 && buf[6] === 26 && buf[7] === 10 && buf.toString("ascii", 12, 16) === "IHDR") {
    const width = buf.readUInt32BE(16);
    const height = buf.readUInt32BE(20);
    return width > 0 && height > 0 ? { width, height } : null;
  }
  if (buf.length >= 26 && buf.toString("ascii", 0, 4) === "RIFF" && buf.toString("ascii", 8, 12) === "WEBP") {
    const chunk = buf.toString("ascii", 12, 16);
    if (chunk === "VP8X" && buf.length >= 30) {
      const width = 1 + (buf[24] | buf[25] << 8 | buf[26] << 16);
      const height = 1 + (buf[27] | buf[28] << 8 | buf[29] << 16);
      return { width, height };
    }
    if (chunk === "VP8L" && buf.length >= 25 && buf[20] === 47) {
      const bits = buf.readUInt32LE(21);
      const width = (bits & 16383) + 1;
      const height = (bits >> 14 & 16383) + 1;
      return { width, height };
    }
    if (chunk === "VP8 " && buf.length >= 30 && buf[23] === 157 && buf[24] === 1 && buf[25] === 42) {
      const width = buf.readUInt16LE(26) & 16383;
      const height = buf.readUInt16LE(28) & 16383;
      return width > 0 && height > 0 ? { width, height } : null;
    }
    return null;
  }
  if (buf.length >= 4 && buf[0] === 255 && buf[1] === 216) {
    let i = 2;
    while (i + 3 < buf.length) {
      while (i < buf.length && buf[i] !== 255) i++;
      while (i < buf.length && buf[i] === 255) i++;
      if (i >= buf.length) break;
      const marker = buf[i++];
      if (marker === 217 || marker === 218) break;
      if (marker === 1 || marker >= 208 && marker <= 216) continue;
      if (i + 1 >= buf.length) break;
      const len = buf.readUInt16BE(i);
      if (len < 2 || i + len > buf.length) break;
      const isSof = marker >= 192 && marker <= 195 || marker >= 197 && marker <= 199 || marker >= 201 && marker <= 203 || marker >= 205 && marker <= 207;
      if (isSof && len >= 7) {
        const height = buf.readUInt16BE(i + 3);
        const width = buf.readUInt16BE(i + 5);
        return width > 0 && height > 0 ? { width, height } : null;
      }
      i += len;
    }
  }
  return null;
}
function checkPackage(folder) {
  const problems = [];
  const warnings = [];
  const manifestPath = join(folder, "mod.json");
  if (!existsSync(manifestPath)) return { ok: false, files: [], problems: ["no mod.json at the top of the folder"] };
  let raw;
  try {
    raw = JSON.parse(readFileSync(manifestPath, "utf8"));
  } catch (err) {
    return { ok: false, files: [], problems: [`mod.json is not valid JSON: ${err.message}`] };
  }
  const result = validateModManifest(raw, modDefinitions());
  if (!result.ok) return { ok: false, files: [], problems: result.errors };
  const tree = walk(folder);
  for (const link of tree.links) problems.push(`${relPath(folder, link)}: a link; put the file itself in the package`);
  const files = tree.files.map((f) => relPath(folder, f)).filter((p) => !isArchiveJunk(p));
  problems.push(...packageFileProblems(files));
  if (files.length > ZIP_MAX_ENTRIES) problems.push(`the package holds more than ${ZIP_MAX_ENTRIES} files`);
  if (files.reduce((n, p) => n + statSync(join(folder, p)).size, 0) > ZIP_MAX_TOTAL_BYTES) problems.push("the package is larger than 2 GB, more than the game imports");
  const present = new Set(files);
  for (const needed of manifestFiles(result.manifest)) if (!present.has(needed)) problems.push(`${needed}: named in mod.json but missing`);
  for (const t of result.manifest.tracks ?? []) {
    if (!present.has(t.data)) continue;
    try {
      const data = JSON.parse(readFileSync(join(folder, t.data), "utf8"));
      const url = data.metadata?.mesh?.url;
      if (typeof url !== "string") problems.push(`${t.data}: metadata.mesh.url (the circuit's model) is missing`);
      try {
        resolveModTrackUrls(data, result.manifest.id);
      } catch (err) {
        problems.push(`${t.data}: ${err.message}`);
      }
      const named = [url, ...Array.isArray(data.metadata?.mesh?.scenery) ? data.metadata.mesh.scenery : []];
      for (const f of named) if (typeof f === "string" && isSafeModPath(f) && !present.has(f)) problems.push(`${t.data}: names ${f}, which is not in the package`);
      if (!Array.isArray(data.samples) || data.samples.length < 10) problems.push(`${t.data}: has no samples (scripts/tracks write them)`);
    } catch (err) {
      problems.push(`${t.data}: not valid JSON (${err.message})`);
    }
  }
  for (const c of result.manifest.cars ?? []) {
    if (typeof c.physics === "string" || !present.has(c.physics.file)) continue;
    let file;
    try {
      file = JSON.parse(readFileSync(join(folder, c.physics.file), "utf8"));
    } catch (err) {
      problems.push(`${c.physics.file}: not valid JSON (${err.message})`);
      continue;
    }
    const physics = modCarProfile(result.manifest, c, file, void 0);
    if (!physics.ok) problems.push(...physics.errors);
  }
  for (const s of result.manifest.skins ?? []) {
    if (!s.atlas) continue;
    const rel = `${modSkinDir(s)}/${s.atlas}`;
    if (!present.has(rel)) continue;
    const dims = readImageDimensions(readFileSync(join(folder, rel)));
    if (!dims) {
      problems.push(`${rel}: not a readable PNG, WebP or JPEG image`);
    } else if (dims.width !== dims.height) {
      problems.push(`${rel}: livery atlas image must be square (got ${dims.width}x${dims.height})`);
    } else if (dims.width < ATLAS_MIN_PX || dims.width > ATLAS_MAX_PX) {
      problems.push(`${rel}: livery atlas image must be ${ATLAS_MIN_PX}..${ATLAS_MAX_PX} px square (got ${dims.width}x${dims.height})`);
    } else if (dims.width !== ATLAS_RECOMMENDED_PX) {
      warnings.push(`${rel}: livery atlas image is ${dims.width}x${dims.height}; ${ATLAS_RECOMMENDED_PX}x${ATLAS_RECOMMENDED_PX} is recommended`);
    }
  }
  return { ok: problems.length === 0, id: result.manifest.id, files, problems, ...warnings.length ? { warnings } : {} };
}
async function hashFolder(folder, files) {
  const hashes = {};
  for (const p of files) hashes[p] = await sha256Hex(readFileSync(join(folder, p)));
  return packageHash(hashes);
}
function report(folder, c) {
  if (c.ok) console.log(`OK    ${c.id} (${c.files.length} files) in ${folder}`);
  else {
    console.log(`FAIL  ${folder}`);
    for (const p of c.problems) console.log(`      ${p}`);
  }
  for (const w of c.warnings ?? []) console.log(`WARN  ${w}`);
}

// scripts/mods/lib/toolchain.ts
import { spawnSync } from "node:child_process";
import { existsSync as existsSync2, mkdtempSync, readFileSync as readFileSync2, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join as join2, resolve } from "node:path";
var __dirname = __lcJoin(__lcRoot, "scripts/mods/lib");
var REPO_ROOT = resolve(__dirname, "..", "..", "..");
var BUILT_TRACKS_DIR = join2(REPO_ROOT, "public", "tracks");
var DEFAULT_MODS_DIR = join2(REPO_ROOT, "public", "mods");
var TEE = `
const { spawn } = require("node:child_process");
const { writeFileSync } = require("node:fs");
const [tail, cmd, ...args] = process.argv.slice(1);
let kept = Buffer.alloc(0);
const child = spawn(cmd, args, { stdio: ["inherit", "inherit", "pipe"] });
child.stderr.on("data", (b) => {
  process.stderr.write(b);
  kept = Buffer.concat([kept, b]);
  if (kept.length > 32768) kept = kept.subarray(kept.length - 32768);
});
child.on("error", (e) => {
  writeFileSync(tail, kept);
  process.stderr.write("could not start " + cmd + ": " + e.message + "\\n");
  process.exitCode = 127;
});
child.on("close", (code) => {
  writeFileSync(tail, kept);
  process.exitCode = code ?? 1;
});
`;
var NOISE = [
  /^(Resolved|Prepared|Installed|Uninstalled|Audited|Downloading|Downloaded|Using|Building|Built|Updated|Creating virtual environment)\b/,
  /^\(node:\d+\)/,
  /^\(Use `node --trace-/,
  /^Node\.js v\d/,
  /^Traceback \(most recent call last\)/,
  /^\s/,
  /^[\^~]+$/
];
var ERROR_LINE = /^(?:[A-Za-z_][\w.]*(?:Error|Exception|Exit)|Error):\s*(.+)$/;
function failureReason(errorOutput) {
  const lines = errorOutput.split(/\r?\n/).map((l) => l.replace(/\x1b\[[0-9;]*[A-Za-z]/g, "").trimEnd());
  const fromEnd = (test) => {
    for (let i = lines.length - 1; i >= 0; i--) {
      const hit = test(lines[i]);
      if (hit) return hit.trim();
    }
    return void 0;
  };
  return fromEnd((l) => /^failed:\s*(.+)$/.exec(l)?.[1]) ?? fromEnd((l) => l.startsWith("refused:") ? l : ERROR_LINE.exec(l)?.[1]) ?? fromEnd((l) => l && !NOISE.some((n) => n.test(l)) ? l : void 0);
}
function run(cmd, args, what) {
  const dir = mkdtempSync(join2(tmpdir(), "librecorsa-run-"));
  const tail = join2(dir, "stderr.txt");
  try {
    const r = spawnSync(process.execPath, ["-e", TEE, "--", tail, cmd, ...args], { cwd: REPO_ROOT, stdio: "inherit", env: process.env });
    if (r.error) throw new Error(`${what}: ${cmd} could not start (${r.error.message})`);
    if (r.status === 0) return;
    const reason = failureReason(existsSync2(tail) ? readFileSync2(tail, "utf8") : "");
    const command = `${what} failed (exit ${r.status ?? r.signal}): ${cmd} ${args.join(" ")}`;
    throw new Error(reason ? `${reason}
(${command})` : command);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}
function runPython(script, args, opts = {}) {
  const requirements = opts.requirements === void 0 ? "scripts/tracks/requirements.txt" : opts.requirements;
  const uvArgs = ["run", "--python", "3.14", "--no-project"];
  if (requirements) uvArgs.push("--with-requirements", requirements);
  for (const p of opts.withPackages ?? []) uvArgs.push("--with", p);
  uvArgs.push("python", "-P", script, ...args);
  run("uv", uvArgs, script);
}
function runTsx(script, args) {
  const bundled = script.replace(/\.ts$/, ".mjs");
  if (!existsSync2(join2(REPO_ROOT, script)) && bundled !== script && existsSync2(join2(REPO_ROOT, bundled))) {
    run(process.execPath, [bundled, ...args], script);
    return;
  }
  run(process.execPath, ["--disable-warning=THREE_CJS_DEPRECATED", "--import", "tsx", script, ...args], script);
}

export {
  MODS_PATH,
  MAX_CAR_LIVERIES,
  MOD_CAR_CLASSES,
  isModPackageId,
  modContentId,
  parseModContentId,
  isSafeModPath,
  validateModManifest,
  isSha256Hex,
  ZIP_MAX_TOTAL_BYTES,
  crc32,
  isArchiveJunk,
  readZip,
  lerpTable,
  BUILT_IN_CAR_IDS,
  anyCarById,
  MOD_PHYSICS_FORMAT,
  modSimProfile,
  modDefinitions,
  modCarProfile,
  PACKAGE_FILE,
  packageFileProblems,
  packageRoot,
  walk,
  relPath,
  checkPackage,
  hashFolder,
  report,
  REPO_ROOT,
  BUILT_TRACKS_DIR,
  DEFAULT_MODS_DIR,
  runPython,
  runTsx
};
