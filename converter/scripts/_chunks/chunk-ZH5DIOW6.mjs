import { createRequire as __lcCreateRequire } from "node:module";
import { existsSync as __lcExists } from "node:fs";
import { fileURLToPath as __lcFileURLToPath, pathToFileURL as __lcPathToFileURL } from "node:url";
import { dirname as __lcDirname, join as __lcJoin } from "node:path";
const require = __lcCreateRequire(import.meta.url);
const __lcRoot = (() => { let d = __lcDirname(__lcFileURLToPath(import.meta.url)); while (!__lcExists(__lcJoin(d, "converter.json")) && __lcDirname(d) !== d) d = __lcDirname(d); return d; })();
const __lcUrlOf = (rel) => __lcPathToFileURL(__lcJoin(__lcRoot, rel)).href;

// scripts/lib/mod-data.ts
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { basename, join, resolve } from "node:path";
var stripComment = (line) => line.replace(/(;|\/\/).*$/, "").trim();
function readNumber(text) {
  const n = Number(text);
  if (!Number.isNaN(n)) return n;
  const lead = /^[\s Â]*([+-]?(?:\d+\.?\d*|\.\d+)(?:e[+-]?\d+)?)/i.exec(text);
  return lead ? Number(lead[1]) : NaN;
}
function parseLut(text) {
  const out = [];
  for (const raw of text.split(/\r?\n/)) {
    const line = stripComment(raw);
    if (!line) continue;
    const [x, y] = line.split("|").map((v) => readNumber(v.trim()));
    if (Number.isFinite(x) && Number.isFinite(y)) out.push([x, y]);
  }
  return out;
}
function parseTable2d(text) {
  const lines = text.split(/\r?\n/).map((l) => stripComment(l)).filter(Boolean).map((l) => l.split(/[\s,|;]+/).filter(Boolean).map((v) => readNumber(v)));
  if (lines.length < 2) return null;
  const cols = lines[0];
  const rows = [];
  const values = [];
  for (const line of lines.slice(1)) {
    if (line.length !== cols.length + 1 || !line.every(Number.isFinite)) return null;
    rows.push(line[0]);
    values.push(line.slice(1));
  }
  const rises = (v) => v.length >= 2 && v.every((x, i) => Number.isFinite(x) && (i === 0 || x > v[i - 1]));
  return rises(cols) && rises(rows) ? { cols, rows, values } : null;
}
function parseInlineLut(text) {
  const out = [];
  for (const pair of text.replace(/[()]/g, "").split("|")) {
    const [x, y] = pair.split("=").map((v) => readNumber(v.trim()));
    if (Number.isFinite(x) && Number.isFinite(y)) out.push([x, y]);
  }
  return out;
}
var i32 = (x) => x | 0;
var cdiv = (a, b) => Math.trunc(a / b);
function packedDataKey(folderName) {
  const s = [...folderName.toLowerCase()].map((c) => c.charCodeAt(0));
  const n = s.length;
  const k = [i32(s.reduce((a, b) => a + b, 0)), 0, 0, -125, 66, 101, 171, 171];
  for (let i = 0; i < n - 1; i += 2) k[1] = i32(Math.imul(s[i], k[1]) - s[i + 1]);
  for (let i = 1; i < n - 3; i += 3) k[2] = i32(-27 - s[i - 1] + cdiv(Math.imul(s[i], k[2]), s[i + 1] + 27));
  for (let i = 1; i < n; i++) k[3] = i32(k[3] - s[i]);
  for (let i = 1; i < n - 4; i += 4) k[4] = i32(Math.imul(s[i - 1] + 15, Math.imul(s[i] + 15, k[4])) + 22);
  for (let i = 0; i < n - 2; i += 2) k[5] = i32(k[5] - s[i]);
  for (let i = 0; i < n - 2; i += 2) k[6] = k[6] - cdiv(k[6], s[i]) * s[i];
  for (let i = 0; i < n - 1; i++) k[7] = i32(cdiv(k[7], s[i]) + s[i + 1]);
  return [...k.map((v) => String(v & 255)).join("-")].map((c) => c.charCodeAt(0));
}
function readPackedData(path, folderName) {
  const key = packedDataKey(folderName);
  const d = readFileSync(path);
  const out = /* @__PURE__ */ new Map();
  let o = 0;
  while (o + 4 <= d.length) {
    const nameLen = d.readInt32LE(o);
    o += 4;
    if (nameLen < 0) {
      o += 4;
      continue;
    }
    const name = d.toString("latin1", o, o + nameLen);
    o += nameLen;
    const len = d.readInt32LE(o);
    o += 4;
    let text = "";
    for (let i = 0; i < len; i++) text += String.fromCharCode(d[o + 4 * i] - key[i % key.length] & 255);
    o += 4 * len;
    out.set(name.toLowerCase(), text);
  }
  return out;
}
var readsAsIni = (text) => /^[ \t]*\[[A-Z0-9_]+\][ \t]*\r?$/m.test(text);
var filesOf = (dir) => existsSync(dir) && statSync(dir).isDirectory() ? readdirSync(dir) : [];
function readUnpacked(dir) {
  const out = /* @__PURE__ */ new Map();
  for (const f of filesOf(dir)) if (/\.(ini|lut|2dlut)$/i.test(f)) out.set(f.toLowerCase(), readFileSync(join(dir, f), "latin1"));
  return out;
}
var holdsCarIni = (dir) => filesOf(dir).some((f) => f.toLowerCase() === "car.ini");
function lockedFiles(files) {
  const sealed = (text) => {
    const lines = text.split(/\r?\n/).map((l) => l.trim()).filter(Boolean);
    return lines.length > 0 && lines.every((l) => /^;\s*[\w$+/=-]{64,}$/.test(l));
  };
  const out = ["car.ini", "engine.ini", "drivetrain.ini", "suspensions.ini", "tyres.ini"].filter((f) => files.has(f) && sealed(files.get(f)));
  const cmKey = [...files.keys()].some((f) => f.startsWith("cm_decrypt_key"));
  if (cmKey && !/^\s*\[BASIC\]/im.test(files.get("car.ini") ?? "")) out.unshift("car.ini");
  return [...new Set(out)];
}
function readCarDataWithReason(dir) {
  const none = (missing, locked = false) => ({ files: /* @__PURE__ */ new Map(), missing, locked });
  if (!existsSync(dir) || !statSync(dir).isDirectory()) return none("the folder is not there");
  const unpacked = holdsCarIni(join(dir, "data"));
  const packed = join(dir, "data.acd");
  if (existsSync(packed)) {
    const files = readPackedData(packed, basename(resolve(dir)));
    const carIni = files.get("car.ini");
    const locked = lockedFiles(files);
    if (!locked.length && carIni !== void 0 && readsAsIni(carIni)) return { files, missing: null };
    if (unpacked) return { files: readUnpacked(join(dir, "data")), missing: null };
    if (locked.length) {
      return none(`its physics are locked by its author: ${locked.join(", ")} ${locked.length > 1 ? "hold" : "holds"} only an encrypted line (Content Manager's or an extension's data protection), so there are none to read`, true);
    }
    if (holdsCarIni(dir)) return { files: readUnpacked(dir), missing: null };
    return none(
      carIni === void 0 ? "its data.acd holds no car.ini, so the car has no physics to read" : `its data.acd can't be read: it is locked with a key other than Assetto Corsa's own for a folder named "${basename(resolve(dir))}" (a protected mod, or a car folder that was renamed)`,
      carIni !== void 0
    );
  }
  if (unpacked) return { files: readUnpacked(join(dir, "data")), missing: null };
  if (holdsCarIni(dir)) return { files: readUnpacked(dir), missing: null };
  const names = filesOf(dir).map((f) => f.toLowerCase());
  const folders = names.filter((f) => statSync(join(dir, f)).isDirectory());
  if (names.some((f) => f === "skin.ini" || f === "ui_skin.json" || f === "livery.png")) {
    return none("this folder is a single livery (it holds skin.ini or ui_skin.json), not a car: it belongs in a car's skins/ folder");
  }
  if (folders.length && folders.every((f) => f === "sfx")) return none("this folder holds only a sound folder (sfx/), not a car: it is probably left over from a car that was removed");
  if (folders.length && folders.every((f) => f === "skins")) return none("this folder holds only liveries (skins/), not a car: it is a skin pack whose folder name doesn't match the car it belongs to");
  return none("it has no car data: no data.acd, and no data/ folder holding car.ini");
}
var ModData = class {
  constructor(dir) {
    this.dir = dir;
    const read = readCarDataWithReason(dir);
    this.files = read.files;
    this.missing = this.files.has("car.ini") || this.files.has("tyres.ini") ? null : read.missing ?? "its data holds no car.ini";
    this.locked = this.missing !== null && !!read.locked;
  }
  dir;
  files;
  inis = /* @__PURE__ */ new Map();
  /** `file|SECTION|KEY` of every key asked for */
  asked = /* @__PURE__ */ new Set();
  /** Why the folder has no car data, in a sentence a player follows; null when it has */
  missing;
  /**
   * The car has data, locked so that only its author's tools read it (`missing` says how): a car all the same, which
   * can drive as a base model with none of its own physics
   */
  locked;
  get present() {
    return this.files.has("car.ini") || this.files.has("tyres.ini");
  }
  has(file) {
    return this.files.has(file.toLowerCase());
  }
  /** The names of the ini file's sections, in upper case */
  sections(file) {
    return Object.keys(this.ini(file));
  }
  ini(file) {
    let parsed = this.inis.get(file);
    if (parsed) return parsed;
    parsed = {};
    let section = {};
    let open = "";
    for (const raw of (this.files.get(file.toLowerCase()) ?? "").split(/\r?\n/)) {
      const line = stripComment(raw);
      if (!line) continue;
      const head = /^\[(.+)\]$/.exec(line);
      if (head) {
        section = parsed[head[1].trim().toUpperCase()] ??= {};
        open = "";
        continue;
      }
      const eq = line.indexOf("=");
      if (open) {
        section[open] += line;
        if (line.includes(")")) open = "";
        continue;
      }
      if (eq < 0) continue;
      const key = line.slice(0, eq).trim().toUpperCase();
      const value = line.slice(eq + 1).trim();
      section[key] = value;
      if (value.startsWith("(") && !value.includes(")")) open = key;
    }
    this.inis.set(file, parsed);
    return parsed;
  }
  /** A key's text, `undefined` when the section or key is absent */
  text(file, section, key) {
    this.asked.add(`${file}|${section.toUpperCase()}|${key.toUpperCase()}`);
    return this.ini(file)[section.toUpperCase()]?.[key.toUpperCase()];
  }
  /**
   * What a reader of this data left unread in an ini file: the keys never asked for in the sections it did read
   * (section → keys), and the sections it never opened
   */
  unread(file) {
    const keys = {};
    const sections = [];
    for (const [name, body] of Object.entries(this.ini(file))) {
      const all = Object.keys(body);
      const left = all.filter((k) => !this.asked.has(`${file}|${name}|${k}`));
      if (left.length === all.length) sections.push(name);
      else if (left.length) keys[name] = left;
    }
    return { keys, sections };
  }
  /** A key's number; NaN when absent, so a comparison against it fails */
  num(file, section, key) {
    const v = this.text(file, section, key);
    return v === void 0 || v === "" ? NaN : readNumber(v);
  }
  /** A comma-separated key (`INERTIA=1.9,0.9,4.5`, a hardpoint) */
  vec(file, section, key) {
    return (this.text(file, section, key) ?? "").split(",").map((v) => readNumber(v.trim()));
  }
  /** A table: the file a key names, or the table written inline in its place */
  lut(nameOrInline) {
    if (!nameOrInline) return [];
    if (nameOrInline.startsWith("(")) return parseInlineLut(nameOrInline);
    return parseLut(this.files.get(nameOrInline.toLowerCase()) ?? "");
  }
  /** The table a key points at */
  lutOf(file, section, key) {
    return this.lut(this.text(file, section, key));
  }
  /** A data file's text as it stands (a table of names, which `lut` would drop): undefined when absent */
  fileText(name) {
    return this.files.get(name.toLowerCase());
  }
  /** The two-way table (`.2dlut`) a key names: null when the file is absent or holds no grid */
  table2dOf(file, section, key) {
    const name = this.text(file, section, key);
    const text = name ? this.files.get(name.toLowerCase()) : void 0;
    return text ? parseTable2d(text) : null;
  }
};
function lutAt(lut, x) {
  if (!lut.length) return NaN;
  if (x <= lut[0][0]) return lut[0][1];
  for (let i = 1; i < lut.length; i++) {
    if (x <= lut[i][0]) {
      const [x0, y0] = lut[i - 1];
      const [x1, y1] = lut[i];
      return x1 === x0 ? y1 : y0 + (y1 - y0) * (x - x0) / (x1 - x0);
    }
  }
  return lut[lut.length - 1][1];
}

export {
  readCarDataWithReason,
  ModData,
  lutAt
};
