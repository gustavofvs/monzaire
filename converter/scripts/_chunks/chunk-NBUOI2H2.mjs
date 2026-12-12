import { createRequire as __lcCreateRequire } from "node:module";
import { existsSync as __lcExists } from "node:fs";
import { fileURLToPath as __lcFileURLToPath, pathToFileURL as __lcPathToFileURL } from "node:url";
import { dirname as __lcDirname, join as __lcJoin } from "node:path";
const require = __lcCreateRequire(import.meta.url);
const __lcRoot = (() => { let d = __lcDirname(__lcFileURLToPath(import.meta.url)); while (!__lcExists(__lcJoin(d, "converter.json")) && __lcDirname(d) !== d) d = __lcDirname(d); return d; })();
const __lcUrlOf = (rel) => __lcPathToFileURL(__lcJoin(__lcRoot, rel)).href;
import {
  REPO_ROOT
} from "./chunk-MLVZYGDU.mjs";

// scripts/mods/lib/licences.ts
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { basename, extname, join } from "node:path";
var LICENCES_DIR = join(REPO_ROOT, "scripts", "mods", "licences");
var text = (f) => join(LICENCES_DIR, f);
var GPL2_URL = "https://www.gnu.org/licenses/old-licenses/gpl-2.0.html";
var GPL3_URL = "https://www.gnu.org/licenses/gpl-3.0.html";
var LICENCES = {
  "FAL-1.3": { id: "FAL-1.3", name: "Free Art License 1.3", url: "https://artlibre.org/licence/lal/en/", textFile: text("FAL-1.3.txt") },
  "CC-BY-3.0": { id: "CC-BY-3.0", name: "CC BY 3.0", url: "https://creativecommons.org/licenses/by/3.0/", textFile: text("CC-BY-3.0.txt") },
  "CC-BY-4.0": { id: "CC-BY-4.0", name: "CC BY 4.0", url: "https://creativecommons.org/licenses/by/4.0/", textFile: text("CC-BY-4.0.txt") },
  "CC-BY-SA-3.0": { id: "CC-BY-SA-3.0", name: "CC BY-SA 3.0", url: "https://creativecommons.org/licenses/by-sa/3.0/", textFile: text("CC-BY-SA-3.0.txt") },
  "CC-BY-SA-4.0": { id: "CC-BY-SA-4.0", name: "CC BY-SA 4.0", url: "https://creativecommons.org/licenses/by-sa/4.0/", textFile: text("CC-BY-SA-4.0.txt") },
  "CC0-1.0": { id: "CC0-1.0", name: "CC0 1.0", url: "https://creativecommons.org/publicdomain/zero/1.0/", textFile: text("CC0-1.0.txt") },
  "GPL-2.0-only": { id: "GPL-2.0-only", name: "GNU GPL 2.0", url: GPL2_URL, textFile: text("GPL-2.0.txt") },
  "GPL-2.0-or-later": { id: "GPL-2.0-or-later", name: "GNU GPL 2.0 or later", url: GPL2_URL, textFile: text("GPL-2.0.txt") },
  "GPL-3.0-only": { id: "GPL-3.0-only", name: "GNU GPL 3.0", url: GPL3_URL, textFile: text("GPL-3.0.txt") },
  "GPL-3.0-or-later": { id: "GPL-3.0-or-later", name: "GNU GPL 3.0 or later", url: GPL3_URL, textFile: text("GPL-3.0.txt") }
};
var PERSONAL_USE_NOTE = "For personal use only: the author's permission is needed to share it";
var isShareable = (r) => r.licences.length > 0 && r.problems.length === 0;
function mergeReadings(readings) {
  const uniq = (xs) => [...new Set(xs)];
  return {
    licences: uniq(readings.flatMap((r) => r.licences)),
    problems: uniq(readings.flatMap((r) => r.problems)),
    holders: uniq(readings.flatMap((r) => r.holders))
  };
}
var VERBS = String.raw`(?:re-?)?(?:distribut\w*|upload\w*|shar(?:e|es|ed|ing)|publish\w*|convert\w*|port(?:s|ed|ing)?\b|sell\w*|sold|cop(?:y|ies|ied|ying)|modif\w*|reproduc\w*|post(?:s|ed|ing)?\b|host\w*|mirror\w*)`;
var RESTRICTIONS = [
  [/\ball\s+rights\s+reserved\b/gi, "it keeps all rights reserved"],
  [/\b(?:personal|private|own|non-?public)\s+use\b|\bprivate\s+purposes?\b/gi, "it is for personal use only"],
  [new RegExp(String.raw`\b(?:do\s+not|don'?t|doesn'?t|must\s+not|mustn'?t|may\s+not|cannot|can'?t|can\s+not|shall\s+not|never|(?:is|are|it'?s)?\s*not\s+(?:allowed|permitted)\s+to)\s+(?:be\s+)?${VERBS}`, "gi"), "it forbids passing it on or changing it"],
  [/\bnot\s+(?:be\s+|to\s+be\s+)?(?:re-?)?(?:distribut|upload|shar|publish|sold|for\s+(?:re-?)?distribution|for\s+sale)\w*/gi, "it forbids passing it on"],
  [/\bno\s+(?:re-?)?(?:distribution|uploads?|uploading|sharing|reposts?|reposting|conversions?|ports?|modifications?|mirrors?)\b/gi, "it forbids passing it on or changing it"],
  [/\b(?:prohibited|forbidden|not\s+permitted|disallowed)\b/gi, "it forbids passing it on or changing it"],
  [/\bwithout\s+(?:(?:my|our|his|her|their|the\s+authors?'?s?|the\s+creators?'?s?|the\s+owners?'?s?|written|prior|express|explicit)\s+){1,3}(?:permission|consent|approval|authori[sz]ation)/gi, "it needs the author's permission"],
  [/\b(?:prior|written)\s+(?:written\s+)?(?:permission|consent|approval)\b|\bpermission\s+(?:is\s+)?(?:needed|required)\b|\bask\s+(?:me|us|the\s+authors?)\s+(?:first|before|for\s+permission)\b|\bonly\s+with\s+(?:my|our|the\s+authors?'?s?)\s+permission\b/gi, "it needs the author's permission"],
  [/\bproperty\s+of\s+(?:their|its|the(?:ir)?)\s+(?:respective\s+)?owners?\b|\b(?:logos?|brands?|trademarks?|sponsors?)\b[^.;\n]{0,60}?\b(?:belong|property|owned|copyrighted|registered)\b/gi, "parts of it belong to others, under no licence it states"],
  [/\bnon-?free\b|\bproprietary\b|\bpayware\b|\bpaid\s+(?:mod|content|version|release|car|track)s?\b/gi, "it is not free to share"],
  [/\bripped\b|\b(?:extracted|taken|converted|ported)\s+from\s+(?:the\s+(?:game\s+)?)?(?:forza|gran\s+turismo|gt\s?sport|gt[67]\b|project\s+cars|iracing|rfactor|raceroom|automobilista|assetto\s+corsa\s+competizione|f1\s?20\d\d|f1\s?2\d\b|need\s+for\s+speed|nfs|grid|dirt|codemasters|kunos)/gi, "it holds content taken from another game"],
  [/\brestricted\b|\brestrictions\s+apply\b/gi, "it says parts of it are restricted"]
];
var NON_COMMERCIAL = [/\bnon[\s-]*commercial\w*|\bby(?:-[a-z]{2})*-nc\b/gi, /(?<![A-Za-z0-9])NC(?![A-Za-z])/g];
var NO_DERIVATIVES = [/\bno[\s-]*deriv\w*|\bno\s+derivative\s+works?\b|\bby(?:-[a-z]{2})*-nd\b/gi, /(?<![A-Za-z0-9])ND(?![A-Za-z])/g];
var CC_CONTEXT = /creative\s*commons|creativecommons\.org|\bCC\b|\bCC[\s-]*BY|\bBY[\s-](?:SA|NC|ND)\b|\battribution\b/i;
var quote = (s) => `"${s.trim().slice(0, 80)}"`;
var LATER = String.raw`(?:\s*\+|,?\s*or\s*(?:\(\s*at\s*your\s*option\s*\)\s*)?(?:any\s*)?later(?:\s*version)?|[\s-]*or[\s-]*later)`;
function freeArt(flat) {
  const out = [];
  const version = String.raw`(?:[\s,(]*(?:v(?:ersion)?\.?\s*)?(\d\.(?:\d+|x)|\d(?![\d.]))(${LATER})?)?`;
  const named = new RegExp(String.raw`\b(?:free\s*art\s*licen[cs]e|licen[cs]e\s*art\s*libre)${version}`, "gi");
  const short = new RegExp(String.raw`(?<![A-Za-z])FAL[\s-]*(?:v(?:ersion)?\.?\s*)?(\d\.(?:\d+|x)|\d(?![\d.]))(${LATER})?`, "g");
  for (const re of [named, short]) {
    for (const m of flat.matchAll(re)) {
      const v = m[1];
      const later = !!m[2];
      const at = { words: m[0], index: m.index, end: m.index + m[0].length };
      if (!v || v === "1.3" || later && /^1(?:\.|$)/.test(v)) out.push({ ...at, id: "FAL-1.3" });
      else out.push({ ...at, problem: `${quote(m[0])}: a Free Art License version this tool carries no text for (1.3, or an older one "or later")` });
    }
  }
  for (const m of flat.matchAll(/artlibre\.org\/licen[cs]e\/lal\b/gi)) out.push({ words: m[0], index: m.index, end: m.index + m[0].length, id: "FAL-1.3" });
  return out;
}
var CC_MODIFIER = String.raw`(?:SA|NC|ND|share[\s-]?alike|non[\s-]?commercial|no[\s-]?deriv(?:ative)?s?|no\s+derivative\s+works)`;
function ccLicence(words, index, end, modifiers, version) {
  const at = { words, index, end };
  const sa = /\bSA\b|share[\s-]?alike/i.test(modifiers);
  if (/\bNC\b|non[\s-]?commercial/i.test(modifiers)) return { ...at, problem: `${quote(words)}: non-commercial only, which a shared package can't hold anyone to` };
  if (/\bND\b|no[\s-]?deriv/i.test(modifiers)) return { ...at, problem: `${quote(words)}: no derivatives, and a conversion is one` };
  if (!version) return { ...at, problem: `${quote(words)} without a version` };
  const v = version.includes(".") ? version : `${version}.0`;
  const id = `CC-BY${sa ? "-SA" : ""}-${v}`;
  return id in LICENCES ? { ...at, id } : { ...at, problem: `${quote(words)}: a Creative Commons version this tool carries no text for (3.0 or 4.0)` };
}
function creativeCommons(flat) {
  const out = [];
  for (const m of flat.matchAll(/creativecommons\.org\/licenses\/([a-z-]+)\/(\d\.\d)/gi)) {
    const code = m[1].toLowerCase();
    if (!/^by(?:-(?:sa|nc|nd))*$/.test(code)) out.push({ words: m[0], index: m.index, end: m.index + m[0].length, problem: `${quote(m[0])}: a Creative Commons licence this tool doesn't know` });
    else out.push(ccLicence(m[0], m.index, m.index + m[0].length, code.slice(2).replace(/-/g, " ").toUpperCase(), m[2]));
  }
  const short = new RegExp(String.raw`(?:(?<![A-Za-z])CC|creative\s*commons)[\s-]*(?:licen[cs]es?[\s:,-]*)?(?:\(\s*)?BY\b((?:[\s-]*${CC_MODIFIER})*)(?:[\s-]*(?:v(?:ersion)?\.?\s*)?(\d(?:\.\d)?)(?![\d.]*\d))?`, "gi");
  for (const m of flat.matchAll(short)) out.push(ccLicence(m[0], m.index, m.index + m[0].length, m[1], m[2]));
  const words = new RegExp(String.raw`(?:(?<![A-Za-z])CC|creative\s*commons)[\s-]*(?:licen[cs]es?[\s:,-]*)?(?:\(\s*)?attribution((?:[\s,\-–]*(?:and\s+)?${CC_MODIFIER})*)(?:[\s,\-–]*(?:v(?:ersion)?\.?\s*)?(\d\.\d))?`, "gi");
  for (const m of flat.matchAll(words)) out.push(ccLicence(m[0], m.index, m.index + m[0].length, m[1], m[2]));
  for (const m of flat.matchAll(/(?<![A-Za-z])CC0(?![A-Za-z0-9])(?:[\s-]*(?:v\s*)?1\.0)?|\bCC[\s-]*zero\b|creativecommons\.org\/publicdomain\/zero\/1\.0/gi)) {
    out.push({ words: m[0], index: m.index, end: m.index + m[0].length, id: "CC0-1.0" });
  }
  return { mentions: out, named: /creative\s*commons|creativecommons\.org/i.test(flat) };
}
function gnuGpl(flat, field) {
  const out = [];
  const versioned = new RegExp(String.raw`(?<![A-Za-z])(L|A)?GPL(?:[\s-]*\(?\s*v?(\d)(?:\.\d)?(?![\d.]*\d))?(${LATER}|[\s-]*only)?`, "g");
  for (const m of flat.matchAll(versioned)) {
    const at = { words: m[0], index: m.index, end: m.index + m[0].length };
    if (m[1]) out.push({ ...at, problem: `${quote(m[0])}: a licence this tool carries no text for` });
    else if (m[2] === "2" || m[2] === "3") out.push({ ...at, id: `GPL-${m[2]}.0-${m[3] && !/only/i.test(m[3]) ? "or-later" : "only"}` });
    else if (m[2]) out.push({ ...at, problem: `${quote(m[0])}: a GPL version this tool carries no text for` });
    else if (field || /\b(?:licen[cs]\w*|under|terms\s+of)\s+(?:the\s+)?$/i.test(flat.slice(Math.max(0, m.index - 30), m.index))) {
      out.push({ ...at, problem: `${quote(m[0])} without a version` });
    } else out.push({ ...at });
  }
  const named = /(?:\b(lesser|library|affero)\s+(?:GNU\s+)?)?(?:\bGNU\s+(?:general\s+)?|\bgeneral\s+)public\s+licen[cs]e/gi;
  const versions = /* @__PURE__ */ new Set();
  let later = false;
  const mentions = [];
  for (const m of flat.matchAll(named)) {
    const at = { words: m[0], index: m.index, end: m.index + m[0].length };
    if (m[1]) {
      out.push({ ...at, problem: `${quote(m[0])}: a licence this tool carries no text for` });
      continue;
    }
    mentions.push(at);
    const after = flat.slice(at.end, at.end + 200);
    const before = flat.slice(Math.max(0, at.index - 60), at.index);
    const v = /^[\s,;:(]*(?:v(?:ersion)?\.?\s*)?(\d)(?:\.\d)?\b/i.exec(after) ?? /\bversion\s*(\d)(?:\.\d)?\b/i.exec(after) ?? /\bversion\s*(\d)(?:\.\d)?\s*of\s*(?:the\s*)?$/i.exec(before);
    if (v) {
      versions.add(v[1]);
      if (new RegExp(`^.{0,120}?${LATER}`, "i").test(after.slice(v.index))) later = true;
    }
  }
  for (const at of mentions) {
    if (!versions.size) out.push({ ...at, problem: `${quote(at.words)} without a version` });
    for (const v of versions) {
      out.push(v === "2" || v === "3" ? { ...at, id: `GPL-${v}.0-${later ? "or-later" : "only"}` } : { ...at, problem: `${quote(at.words)} version ${v}: a version this tool carries no text for` });
    }
  }
  return out;
}
var OTHER_LICENCES = [
  /\b(?:MIT|Apache|BSD|Mozilla\s+Public|Artistic|(?:SIL\s+)?Open\s+Font|ISC|zlib|Boost\s+Software|Eclipse\s+Public|Open\s+Game|Microsoft\s+Public)\s+licen[cs]e\b|\bunlicen[cs]e\b|\bWTFPL\b/gi,
  /(?<![A-Za-z])(?:MPL|OFL|EPL)(?:[\s-]*v?\d(?:\.\d)?)?(?![A-Za-z])|(?<![A-Za-z])MIT(?![A-Za-z])(?=\s*(?:$|[,;)]))/g
];
function negated(flat, index) {
  const clause = flat.slice(Math.max(0, index - 48), index).split(/[.;!?]\s/).pop() ?? "";
  return /\b(?:not|never|nor|neither|isn'?t|aren'?t|wasn'?t|no\s+longer)\b/i.test(clause);
}
var unsure = (flat, end) => /^[\s)\]"'’”]{0,3}[?*]/.test(flat.slice(end, end + 6));
var FULL_TEXTS = [
  [/^\s*GNU GENERAL PUBLIC LICENSE\s+Version 2, June 1991\b/i, "GPL-2.0-only"],
  [/^\s*GNU GENERAL PUBLIC LICENSE\s+Version 3, 29 June 2007\b/i, "GPL-3.0-only"],
  [/^\s*(?:Creative Commons Legal Code\s+)?Attribution 4\.0 International\s+=+/i, "CC-BY-4.0"],
  [/^\s*(?:Creative Commons Legal Code\s+)?Attribution-ShareAlike 4\.0 International\s+=+/i, "CC-BY-SA-4.0"],
  [/^\s*Creative Commons Legal Code\s+Attribution 3\.0 Unported\b/i, "CC-BY-3.0"],
  [/^\s*Creative Commons Legal Code\s+Attribution-ShareAlike 3\.0 Unported\b/i, "CC-BY-SA-3.0"],
  [/^\s*Creative Commons Legal Code\s+CC0 1\.0 Universal\b/i, "CC0-1.0"],
  [/^\s*Free Art License 1\.3\b/i, "FAL-1.3"]
];
var wordsOf = (s) => s.toLowerCase().replace(/[^a-z0-9]+/g, " ").trim().split(" ").filter(Boolean);
var triples = (w) => w.slice(0, Math.max(0, w.length - 2)).map((_, i) => `${w[i]} ${w[i + 1]} ${w[i + 2]}`);
var ownTriples = /* @__PURE__ */ new Map();
function fullLicenceText(t) {
  const hit = FULL_TEXTS.find(([title]) => title.test(t));
  if (!hit) return null;
  const id = hit[1];
  if (!ownTriples.has(id)) ownTriples.set(id, new Set(triples(wordsOf(readFileSync(LICENCES[id].textFile, "utf8")))));
  const own = ownTriples.get(id);
  let theirs = 0;
  let total = 0;
  const rest = [];
  for (const sentence of t.replace(/\s+/g, " ").split(/(?<=[.;:!?])\s+/)) {
    const w = wordsOf(sentence);
    if (!w.length) continue;
    total += w.length;
    const runs = triples(w);
    if (runs.length && runs.filter((r) => own.has(r)).length >= 0.6 * runs.length) theirs += w.length;
    else rest.push(sentence);
  }
  return theirs >= 0.9 * total ? { id, rest: rest.join(" ") } : null;
}
function readLicenceText(statement, opts = {}) {
  const t = statement.replace(/\r\n?/g, "\n");
  const full = fullLicenceText(t);
  if (full) {
    const added = full.rest ? readLicenceText(full.rest, opts) : { licences: [], problems: [], holders: [] };
    return { licences: [.../* @__PURE__ */ new Set([full.id, ...added.licences])], problems: added.problems, holders: [] };
  }
  const flat = t.replace(/\s+/g, " ");
  const found = /* @__PURE__ */ new Set();
  const problems = [];
  const problem = (p) => {
    if (!problems.includes(p)) problems.push(p);
  };
  const cc = creativeCommons(flat);
  const mentions = [...freeArt(flat), ...cc.mentions, ...gnuGpl(flat, !!opts.field)];
  for (const m of mentions) {
    if (negated(flat, m.index)) problem(`${quote(flat.slice(Math.max(0, m.index - 30), m.end).split(/[.;!?]\s/).pop() ?? m.words)}: a licence it says doesn't apply`);
    else if (unsure(flat, m.end)) problem(`${quote(flat.slice(m.index, m.end + 2))}: a licence it isn't sure of, or qualifies`);
    else if (m.problem) problem(m.problem);
    else if (m.id) found.add(m.id);
  }
  if (cc.named && !cc.mentions.length) problem('"Creative Commons" without saying which licence');
  for (const re of OTHER_LICENCES) for (const m of flat.matchAll(re)) problem(`${quote(m[0])}: a licence this tool carries no text for`);
  const ccContext = CC_CONTEXT.test(flat);
  for (const [[words, letters], why] of [
    [NON_COMMERCIAL, "non-commercial only, which a shared package can't hold anyone to"],
    [NO_DERIVATIVES, "no derivatives, and a conversion is one"]
  ]) {
    const m = [...flat.matchAll(words)][0] ?? (ccContext ? [...flat.matchAll(letters)][0] : void 0);
    if (m) problem(`${quote(flat.slice(Math.max(0, m.index - 20), m.index + m[0].length + 10))}: ${why}`);
  }
  const pd = [...flat.matchAll(/\bpublic\s+domain\b/gi)].find((m) => !negated(flat, m.index));
  if (pd && !found.has("CC0-1.0")) problem(`${quote(pd[0])} without CC0 1.0: no licence text to carry`);
  for (const [re, why] of RESTRICTIONS) {
    const m = [...flat.matchAll(re)][0];
    if (m) problem(`${quote(m[0])}: ${why}`);
  }
  return { licences: [...found], problems, holders: copyrightHolders(t) };
}
function readLicenceEntry(entry) {
  const r = readLicenceText(entry, { field: true });
  if (/[?*]/.test(entry)) r.problems.push(`${quote(entry)}: a "?" or "*" leaves it unclear`);
  if (!r.licences.length && !r.problems.length) r.problems.push(`${quote(entry)} is no licence this tool knows`);
  return { ...r, problems: [...new Set(r.problems)] };
}
var STATEMENT_WORDS = /read[\s_-]*me|licen[cs]es?|copying|copyright|credits?|authors?|terms|eula|permissions?/i;
var TEXT_EXT = /^(?:|\.txt|\.md|\.markdown|\.rtf|\.nfo|\.html?|\.1st|\.me)$/i;
var UNREADABLE_EXT = /^\.(?:pdf|docx?|odt|pages)$/i;
var MAX_STATEMENT_BYTES = 1 << 20;
var isStatementFile = (name) => {
  const ext = extname(name);
  return (TEXT_EXT.test(ext) || UNREADABLE_EXT.test(ext)) && STATEMENT_WORDS.test(basename(name, ext));
};
function decodeText(raw) {
  if (raw[0] === 255 && raw[1] === 254) return raw.subarray(2).toString("utf16le");
  if (raw[0] === 254 && raw[1] === 255) return Buffer.from(raw.subarray(2)).swap16().toString("utf16le");
  const body = raw[0] === 239 && raw[1] === 187 && raw[2] === 191 ? raw.subarray(3) : raw;
  try {
    return new TextDecoder("utf-8", { fatal: true }).decode(body);
  } catch {
    return new TextDecoder("windows-1252").decode(body);
  }
}
function readStatement(path, file) {
  const unreadable = (why) => ({ file, path, text: "", readable: false, reading: { licences: [], problems: [`${file}: ${why}, so its terms can't be checked`], holders: [] } });
  if (UNREADABLE_EXT.test(extname(file))) return unreadable("a document this tool can't read");
  if (statSync(path).size > MAX_STATEMENT_BYTES) return unreadable("too long to read");
  const raw = readFileSync(path);
  const t = decodeText(raw);
  if (t.includes("\0")) return unreadable("not text");
  return { file, path, text: t, readable: true, reading: readLicenceText(t) };
}
function statementFiles(folder, opts = {}) {
  const out = [];
  if (!existsSync(folder)) return out;
  for (const f of readdirSync(folder).sort()) {
    const path = join(folder, f);
    const st = statSync(path);
    const text2 = opts.anyText && /^\.(?:txt|md|rtf|nfo)$/i.test(extname(f));
    if (st.isFile() && (isStatementFile(f) || text2)) out.push(readStatement(path, f));
    else if (st.isDirectory() && STATEMENT_WORDS.test(f) && !f.startsWith(".")) {
      for (const g of readdirSync(path).sort()) {
        const p = join(path, g);
        if (statSync(p).isFile() && (TEXT_EXT.test(extname(g)) || UNREADABLE_EXT.test(extname(g)))) out.push(readStatement(p, `${f}/${g}`));
      }
    }
  }
  return out;
}
function statementParts(file, owner, parts) {
  const words = (s) => s.toLowerCase().split(/[^a-z0-9]+/).filter(Boolean);
  let name = words(basename(file, extname(file)));
  const own = words(owner);
  if (own.length && own.every((w, i) => name[i] === w)) name = name.slice(own.length);
  else while (name.length > 1 && own.includes(name[0])) name = name.slice(1);
  name = name.filter((w) => !/^(?:read|me|readme|licen[cs]es?|copying|copyright|credits?|authors?|terms|eula|permissions?)$/.test(w));
  const holds = (p) => p.length > 0 && name.some((_, i) => p.every((w, j) => name[i + j] === w));
  const hits = parts.map((p) => ({ p, w: words(p) })).filter((x) => holds(x.w));
  const most = Math.max(0, ...hits.map((x) => x.w.length));
  return hits.filter((x) => x.w.length === most).map((x) => x.p);
}
function copyrightHolders(statement) {
  const names = [];
  const line = /copyright\s*:?\s*(?:\(c\)|©|�|Â©)?\s*(?:\d{4}(?:\s*[-–,]\s*\d{4})*,?\s*)?(?:by\s+)?([^\n(<]+)/gi;
  for (const m of statement.matchAll(line)) {
    const said = m[1].split(new RegExp("(?<=\\p{L}{2,})\\.\\s|\\s{2,}|\\t|;|\\s[-\u2013]\\s", "u"))[0];
    for (const part of said.split(/,|\band\b|&/)) {
      const name = part.replace(/\b(?:19|20)\d{2}\b/g, "").replace(/\s+/g, " ").replace(/^[\s.:]+|[\s.,;:]+$/g, "").trim();
      if (!new RegExp("\\p{L}", "u").test(name) || name.length < 2 || name.length > 60) continue;
      if (/^(?:attitude|notice|holders?|law|owners?|inc|ltd|the\s+authors?|all\s+rights|free\s+software\s+foundation|licen[cs]e|info|information|statement)\b/i.test(name)) continue;
      if (!names.some((n) => n.toLowerCase() === name.toLowerCase())) names.push(name);
    }
  }
  return names;
}
function mergeNames(own, listed) {
  const key = (n) => {
    const w = n.toLowerCase().split(/\s+/);
    return `${w[0]}|${(w[w.length - 1] ?? "").slice(0, 2)}`;
  };
  const out = [...own];
  const have = new Set(own.map(key));
  for (const n of listed) {
    if (!have.has(key(n))) {
      out.push(n);
      have.add(key(n));
    }
  }
  return out;
}
function authorLine(names, max = 80) {
  const all = names.join(", ");
  if (all.length <= max) return all;
  let out = "";
  for (const n of names) {
    if (`${out}${out ? ", " : ""}${n} and others`.length > max) break;
    out = `${out}${out ? ", " : ""}${n}`;
  }
  return `${out || names[0].slice(0, max - 14)} and others`;
}
function creditLicence(r) {
  if (!isShareable(r)) return { license: "unknown", note: PERSONAL_USE_NOTE, personal: true };
  return { license: r.licences.map((id) => LICENCES[id].name).join(", "), licenseUrl: LICENCES[r.licences[0]].url, personal: false };
}
function licenceTextFiles(r) {
  return isShareable(r) ? r.licences.map((id) => ({ from: LICENCES[id].textFile, name: `LICENSE-${id}.txt` })) : [];
}
function xmlLeadingComments(xml) {
  const first = /<(?![?!])[A-Za-z]/.exec(xml);
  const head = first ? xml.slice(0, first.index) : xml;
  return [...head.matchAll(/<!--([\s\S]*?)-->/g)].map((m) => m[1]).join("\n");
}
var carriedName = (prefix, file) => `${prefix}-${file.toLowerCase().replace(/[^a-z0-9.]+/g, "-").replace(/^-+|-+$/g, "")}${/\.(txt|md)$/i.test(file) ? "" : ".txt"}`;

export {
  PERSONAL_USE_NOTE,
  isShareable,
  mergeReadings,
  readLicenceText,
  readLicenceEntry,
  decodeText,
  statementFiles,
  statementParts,
  mergeNames,
  authorLine,
  creditLicence,
  licenceTextFiles,
  xmlLeadingComments,
  carriedName
};
