import { createRequire as __lcCreateRequire } from "node:module";
import { existsSync as __lcExists } from "node:fs";
import { fileURLToPath as __lcFileURLToPath, pathToFileURL as __lcPathToFileURL } from "node:url";
import { dirname as __lcDirname, join as __lcJoin } from "node:path";
const require = __lcCreateRequire(import.meta.url);
const __lcRoot = (() => { let d = __lcDirname(__lcFileURLToPath(import.meta.url)); while (!__lcExists(__lcJoin(d, "converter.json")) && __lcDirname(d) !== d) d = __lcDirname(d); return d; })();
const __lcUrlOf = (rel) => __lcPathToFileURL(__lcJoin(__lcRoot, rel)).href;
import {
  REPO_ROOT,
  isArchiveJunk,
  readZip
} from "./chunk-MLVZYGDU.mjs";

// scripts/mods/lib/sd-fetch.ts
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, lstatSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, realpathSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { dirname, isAbsolute, join, relative, resolve, sep } from "node:path";
var __dirname = __lcJoin(__lcRoot, "scripts/mods/lib");
var SD_CACHE_DIR = join(REPO_ROOT, "scripts", "mods", ".cache", "speed-dreams");
var SD_DATA_DIR = join(SD_CACHE_DIR, "data");
var DATA_REPO_DIR = join(SD_CACHE_DIR, "speed-dreams-data.git");
var SOURCE_FILE = ".sd-source.json";
var SHARED_TRACK_FILES = ["surfaces.xml", "objects.xml"];
var PINS_FILE = join(__dirname, "..", "..", "cars", "speed-dreams-cars.json");
var readPins = () => JSON.parse(readFileSync(PINS_FILE, "utf8"));
var CIRCUITS_FILE = join(__dirname, "..", "importers", "sd-track.circuits.json");
var circuitCatalogue = () => JSON.parse(readFileSync(CIRCUITS_FILE, "utf8")).circuits;
function isInside(root, p) {
  const real = (x) => {
    try {
      return realpathSync(x);
    } catch {
      return resolve(x);
    }
  };
  const rel = relative(real(root), real(p));
  return rel === "" || rel !== ".." && !rel.startsWith(`..${sep}`) && !isAbsolute(rel);
}
function readSdSource(dir) {
  const p = join(dir, SOURCE_FILE);
  if (!existsSync(p) || !isInside(SD_CACHE_DIR, dir)) return null;
  try {
    return JSON.parse(readFileSync(p, "utf8"));
  } catch {
    return null;
  }
}
var fetchedSource = (carDir) => readSdSource(carDir);
var writeSource = (dir, source) => writeFileSync(join(dir, SOURCE_FILE), `${JSON.stringify(source, null, 2)}
`);
function safeRelative(p) {
  if (!p || p.startsWith("/") || /[\\:\u0000-\u001f\u007f]/.test(p)) return null;
  return p.split("/").every((s) => s !== "" && s !== "." && s !== "..") ? p : null;
}
var plainFileName = (name) => !name.includes("/") && safeRelative(name) !== null;
function under(root, rel) {
  const out = resolve(root, ...rel.split("/"));
  const r = relative(resolve(root), out);
  if (!r || r === ".." || r.startsWith(`..${sep}`) || isAbsolute(r)) throw new Error(`${rel} would land outside ${root}`);
  return out;
}
function writeNew(path, bytes) {
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, bytes, { flag: "wx" });
}
function writeReplacing(path, bytes) {
  mkdirSync(dirname(path), { recursive: true });
  const part = `${path}.${process.pid}.part`;
  writeFileSync(part, bytes);
  renameSync(part, path);
}
function workFolder(parent, name) {
  mkdirSync(parent, { recursive: true });
  return mkdtempSync(join(parent, `.${name}-`));
}
function replaceFolder(from, to) {
  rmSync(to, { recursive: true, force: true });
  renameSync(from, to);
}
var USER_AGENT = "librecorsa-mod-tool";
var sleep = (ms) => new Promise((r) => setTimeout(r, ms));
function retryAfter(res, fallback) {
  const h = res.headers.get("retry-after")?.trim();
  const ms = !h ? Number.NaN : /^\d+$/.test(h) ? Number(h) * 1e3 : Date.parse(h) - Date.now();
  return Math.min(12e4, Number.isFinite(ms) && ms >= 0 ? ms : fallback);
}
async function download(url, what, tries = 6) {
  if (!/^https:\/\//i.test(url)) throw new Error(`${what}: ${url} is not an https link`);
  let last = "";
  for (let attempt = 0; attempt < tries; attempt++) {
    let wait = 1e4 * (attempt + 1);
    try {
      const res = await fetch(url, { headers: { "User-Agent": USER_AGENT } });
      if (res.ok) return new Uint8Array(await res.arrayBuffer());
      last = `HTTP ${res.status}`;
      await res.body?.cancel();
      if (res.status !== 429 && res.status < 500) break;
      wait = retryAfter(res, 2e4 * (attempt + 1));
    } catch (err) {
      const cause = err.cause;
      last = cause?.code ?? err.message;
    }
    if (attempt < tries - 1) {
      console.log(`      ${what}: ${last}, trying again in ${Math.round(wait / 1e3)} s`);
      await sleep(wait);
    }
  }
  throw new Error(`${what}: ${url} answered ${last}. Speed Dreams' servers may be busy or down for a while: try again later`);
}
var sha256 = (bytes) => createHash("sha256").update(bytes).digest("hex");
async function extractZip(bytes, into, what, pick = (p) => p) {
  let n = 0;
  for (const e of await readZip(bytes)) {
    if (isArchiveJunk(e.path)) continue;
    const want = pick(e.path);
    if (want === null) continue;
    const rel = safeRelative(want);
    if (!rel) throw new Error(`${what}: the archive holds an unsafe path (${JSON.stringify(e.path)}): refused`);
    if (e.symlink) throw new Error(`${what}: the archive holds a link (${e.path}): refused`);
    writeNew(under(into, rel), await e.read());
    n++;
  }
  return n;
}
var GIT_SETTINGS = [
  // Never make a link, never run a hook or a file-system monitor
  "core.symlinks=false",
  "core.hooksPath=/dev/null",
  "core.fsmonitor=false",
  // https only (no file://, ssh or ext:: transports); no submodules
  "protocol.allow=never",
  "protocol.https.allow=always",
  "submodule.recurse=false",
  "fetch.recurseSubmodules=false",
  // Every object received checked (malformed trees, `..` or `.git` in a path)
  "transfer.fsckObjects=true",
  // Nothing in the background
  "gc.auto=0",
  "maintenance.auto=false"
];
var GIT_ENV_DROPPED = /^GIT_(DIR|WORK_TREE|INDEX_FILE|OBJECT_DIRECTORY|ALTERNATE_OBJECT_DIRECTORIES|COMMON_DIR|NAMESPACE|CONFIG|CONFIG_PARAMETERS|CONFIG_COUNT|CONFIG_KEY_\d+|CONFIG_VALUE_\d+)$/;
function gitEnv(noLazyFetch) {
  const env = {};
  for (const [k, v] of Object.entries(process.env)) if (!GIT_ENV_DROPPED.test(k)) env[k] = v;
  return {
    ...env,
    GIT_TERMINAL_PROMPT: "0",
    GIT_NO_REPLACE_OBJECTS: "1",
    GIT_LITERAL_PATHSPECS: "1",
    ...noLazyFetch ? { GIT_NO_LAZY_FETCH: "1" } : {}
  };
}
function git(args, opts = {}) {
  const r = spawnSync("git", [...GIT_SETTINGS.flatMap((s) => ["-c", s]), ...args], {
    env: gitEnv(!!opts.noLazyFetch),
    input: opts.input,
    maxBuffer: 1 << 30,
    stdio: ["pipe", "pipe", "pipe"]
  });
  if (r.error) throw new Error(`git could not start (${r.error.message}): fetching from Speed Dreams' repositories needs git`);
  return { status: r.status ?? 1, stdout: r.stdout, stderr: r.stderr.toString() };
}
function gitOk(args, what, opts = {}) {
  const r = git(args, opts);
  if (r.status !== 0) {
    const why = r.stderr.trim().split("\n").filter(Boolean).pop() ?? `exit ${r.status}`;
    throw new Error(`${what}: git ${args.filter((a) => a !== "-q").slice(args[0] === "-C" ? 2 : 0, 4).join(" ")} failed (${why})`);
  }
  return r.stdout;
}
function gitBlobId(bytes, like = "0".repeat(40)) {
  return createHash(like.length === 64 ? "sha256" : "sha1").update(`blob ${bytes.length}\0`).update(bytes).digest("hex");
}
function lsTree(repo, commit, paths, what, opts = {}) {
  const flags = [...opts.recursive ? ["-r"] : [], ...opts.dirsOnly ? ["-d"] : []];
  const out = gitOk(["-C", repo, "ls-tree", "-z", "--full-tree", ...flags, commit, "--", ...paths], what, { noLazyFetch: true }).toString("utf8");
  return out.split("\0").filter(Boolean).map((line) => {
    const m = /^(\d{6}) (\w+) ([0-9a-f]{40,64})\t([\s\S]+)$/.exec(line);
    if (!m) throw new Error(`${what}: git ls-tree gave an unexpected line (${JSON.stringify(line.slice(0, 80))})`);
    return { mode: m[1], type: m[2], oid: m[3], path: m[4] };
  });
}
function assertRegular(e, what) {
  if (e.type === "blob" && (e.mode === "100644" || e.mode === "100755")) return;
  const kind = e.mode === "120000" ? "a link" : e.type === "commit" ? "a submodule" : `${e.type} of mode ${e.mode}`;
  throw new Error(`${what}: ${e.path} is ${kind} in the repository: refused`);
}
function fetchBlobs(repo, oids, what) {
  if (!oids.length) return;
  const have = gitOk(["-C", repo, "cat-file", "--batch-check"], what, { input: `${oids.join("\n")}
`, noLazyFetch: true }).toString("utf8");
  const missing = [...new Set(have.split("\n").filter((l) => / missing$/.test(l)).map((l) => l.split(" ")[0]))];
  for (let i = 0; i < missing.length; i += 400) {
    gitOk(["-C", repo, "fetch", "-q", "--no-tags", "--no-write-fetch-head", "--filter=blob:none", "origin", ...missing.slice(i, i + 400)], what);
  }
}
function readBlob(repo, oid, what) {
  const bytes = gitOk(["-C", repo, "cat-file", "blob", oid], what, { noLazyFetch: true });
  if (gitBlobId(bytes, oid) !== oid) throw new Error(`${what}: object ${oid} doesn't hash to its id`);
  return bytes;
}
function writeTree(repo, commit, prefix, into, what) {
  const entries = lsTree(repo, commit, prefix ? [prefix] : [], what, { recursive: true });
  if (!entries.length) throw new Error(`${what}: nothing at ${prefix || "the root"} in ${commit}`);
  const files = entries.map((e) => {
    assertRegular(e, what);
    const rel = safeRelative(prefix ? e.path.slice(prefix.length + 1) : e.path);
    if (!rel || prefix && !e.path.startsWith(`${prefix}/`)) throw new Error(`${what}: ${JSON.stringify(e.path)} is not a safe path: refused`);
    return { rel, oid: e.oid };
  });
  fetchBlobs(repo, files.map((f) => f.oid), what);
  for (const f of files) writeNew(under(into, f.rel), readBlob(repo, f.oid, what));
  return files.length;
}
function dataRepo() {
  const { repo: url, commit } = readPins().data;
  const what = "speed-dreams-data";
  if (!/^[0-9a-f]{40}$/.test(commit)) throw new Error(`${PINS_FILE}: speed-dreams-data's pin (${commit}) is not a commit id`);
  const repo = DATA_REPO_DIR;
  if (!existsSync(join(repo, "HEAD"))) {
    rmSync(repo, { recursive: true, force: true });
    mkdirSync(repo, { recursive: true });
    gitOk(["init", "-q", "--bare", repo], what);
    gitOk(["-C", repo, "remote", "add", "origin", url], what);
  } else if (gitOk(["-C", repo, "remote", "get-url", "origin"], what).toString("utf8").trim() !== url) {
    gitOk(["-C", repo, "remote", "set-url", "origin", url], what);
  }
  if (git(["-C", repo, "cat-file", "-e", `${commit}^{commit}`], { noLazyFetch: true }).status !== 0) {
    console.log(`      fetching speed-dreams-data's file list at ${commit.slice(0, 12)} from ${url}\u2026`);
    gitOk(["-C", repo, "fetch", "-q", "--no-tags", "--no-write-fetch-head", "--depth", "1", "--filter=blob:none", "origin", commit], what);
  }
  return { repo, url, commit };
}
function dataFolder(url, commit) {
  const recorded = readSdSource(SD_DATA_DIR);
  if (recorded?.commit !== commit || recorded.repository !== url) {
    rmSync(SD_DATA_DIR, { recursive: true, force: true });
    mkdirSync(SD_DATA_DIR, { recursive: true });
    writeSource(SD_DATA_DIR, { from: "speed-dreams-data", repository: url, commit });
  }
  return SD_DATA_DIR;
}
function sdDataFiles(paths, what = "Speed Dreams' shared data") {
  if (!paths.length) return [];
  const rels = paths.map((p) => {
    const rel = safeRelative(p);
    if (!rel) throw new Error(`${what}: ${JSON.stringify(p)} is not a path in the game's data folder`);
    return rel;
  });
  const { repo, url, commit } = dataRepo();
  const dir = dataFolder(url, commit);
  const listed = new Map(lsTree(repo, commit, [...new Set(rels)].map((r) => `data/${r}`), what).map((e) => [e.path, e]));
  const todo = /* @__PURE__ */ new Map();
  const out = rels.map((rel) => {
    const e = listed.get(`data/${rel}`);
    if (!e) return null;
    assertRegular(e, what);
    const file = under(dir, rel);
    const fresh = existsSync(file) && lstatSync(file).isFile() && gitBlobId(readFileSync(file), e.oid) === e.oid;
    if (!fresh) todo.set(file, e.oid);
    return file;
  });
  if (todo.size) {
    console.log(`      fetching ${todo.size} file(s) of Speed Dreams' shared data (speed-dreams-data at ${commit.slice(0, 12)})\u2026`);
    fetchBlobs(repo, [...todo.values()], what);
    for (const [file, oid] of todo) writeReplacing(file, readBlob(repo, oid, what));
  }
  return out;
}
function sdDataListing(folder) {
  const rel = safeRelative(folder);
  if (!rel) throw new Error(`${JSON.stringify(folder)} is not a folder of the game's data folder`);
  const { repo, commit } = dataRepo();
  return lsTree(repo, commit, [`data/${rel}/`], "speed-dreams-data").filter((e) => e.type === "blob").map((e) => e.path.slice(`data/${rel}/`.length));
}
function sdBaseData() {
  sdDataFiles(SHARED_TRACK_FILES.map((f) => `data/tracks/${f}`), "Speed Dreams' default surfaces");
  return SD_DATA_DIR;
}
function fetchSdTextures(names) {
  if (!names.length) return;
  const stem = (n) => n.toLowerCase().replace(/\.[a-z0-9]+$/, "");
  const formats = [".png", ".rgb", ".jpg", ".jpeg", ".sgi", ".bmp", ".tga"];
  const listing = sdDataListing("data/textures");
  const byName = new Map(listing.map((f) => [f.toLowerCase(), f]));
  const files = /* @__PURE__ */ new Set();
  for (const n of names) {
    const hit = byName.get(n.toLowerCase()) ?? formats.map((f) => byName.get(stem(n) + f)).find(Boolean);
    if (hit) files.add(hit);
  }
  if (files.size) sdDataFiles([...files].map((f) => `data/textures/${f}`), "Speed Dreams' shared textures");
}
function sdCategoryFile(category) {
  if (!plainFileName(category)) throw new Error(`the car's category (${JSON.stringify(category)}) is not a plain name`);
  const [file] = sdDataFiles([`cars/categories/${category}.xml`], `category ${category}`);
  if (!file) throw new Error(`category ${category}: speed-dreams-data has no cars/categories/${category}.xml`);
  return file;
}
function sdSharedFile(folder, name) {
  if (!plainFileName(name)) throw new Error(`${JSON.stringify(name)} is not a plain file name`);
  return sdDataFiles([`data/${folder}/${name}`], name)[0];
}
function findCircuitFolder(root, directory) {
  const hits = [];
  const walk = (dir) => {
    for (const f of readdirSync(dir)) {
      const p = join(dir, f);
      const st = lstatSync(p);
      if (st.isDirectory()) walk(p);
      else if (!st.isFile()) continue;
      else if (f.toLowerCase() === `${directory.toLowerCase()}.xml`) hits.unshift(dir);
      else if (f.toLowerCase().endsWith(".xml") && !f.toLowerCase().endsWith(".prj.xml") && /Track Segments/.test(readFileSync(p, "latin1"))) hits.push(dir);
    }
  };
  walk(root);
  return hits[0] ?? null;
}
function fetchDataCircuit(name, dir, cached) {
  const { repo, commit } = dataRepo();
  if (cached?.from === "speed-dreams-data" && cached.commit === commit) return dir;
  const what = `circuit ${name}`;
  const path = lsTree(repo, commit, ["data/tracks"], what, { recursive: true, dirsOnly: true }).map((e) => e.path).find((t) => t.split("/").length === 4 && t.split("/")[3].toLowerCase() === name.toLowerCase());
  if (!path) {
    const names = circuitCatalogue().map((e) => e.directory);
    throw new Error(`no Speed Dreams circuit "${name}": the circuits are ${names.join(", ")}, and jarama`);
  }
  console.log(`      fetching ${path} from speed-dreams-data at ${commit.slice(0, 12)}\u2026`);
  const part = workFolder(dirname(dir), name);
  try {
    writeTree(repo, commit, path, part, what);
    writeSource(part, {
      from: "speed-dreams-data",
      directory: path.split("/")[3],
      repository: readPins().data.repo,
      commit,
      page: `${readPins().data.repo.replace(/\.git$/, "")}/src/commit/${commit}/${path}`
    });
    replaceFolder(part, dir);
  } finally {
    rmSync(part, { recursive: true, force: true });
  }
  return dir;
}
async function fetchSdCircuit(name) {
  if (!plainFileName(name)) throw new Error(`"${name}" is not a circuit's folder name`);
  const entry = circuitCatalogue().find((e) => e.directory.toLowerCase() === name.toLowerCase());
  const directory = entry?.directory ?? name;
  if (!plainFileName(directory)) throw new Error(`${CIRCUITS_FILE}: "${directory}" is not a folder name`);
  const dir = join(SD_CACHE_DIR, "circuits", directory);
  const cached = readSdSource(dir);
  if (!entry) return fetchDataCircuit(name, dir, cached);
  if (cached?.from === "asset-database" && cached.sha256 === entry.sha256 && cached.archive === entry.archive) return dir;
  console.log(`      fetching ${entry.name} (revision ${entry.revision}, ${(entry.bytes / 1e6).toFixed(1)} MB) from ${entry.archive}\u2026`);
  const data = await download(entry.archive, entry.name);
  const sum = sha256(data);
  if (sum !== entry.sha256) {
    throw new Error(
      `${entry.archive} is not the archive this importer pins (sha256 ${sum}, not ${entry.sha256}): Speed Dreams may have published a new revision. Update ${CIRCUITS_FILE} from https://www.speed-dreams.net/assets.json`
    );
  }
  const part = workFolder(dirname(dir), directory);
  try {
    await extractZip(data, part, entry.archive);
    const folder = findCircuitFolder(part, entry.directory);
    if (!folder) throw new Error(`${entry.archive}: no trackdef XML in the archive`);
    writeSource(folder, {
      from: "asset-database",
      directory: entry.directory,
      archive: entry.archive,
      sha256: entry.sha256,
      revision: entry.revision,
      page: entry.page,
      license: entry.license,
      author: entry.author
    });
    replaceFolder(folder, dir);
  } finally {
    rmSync(part, { recursive: true, force: true });
  }
  return dir;
}
var pinKey = (p) => p.commit ? `git ${p.repo} ${p.commit}` : `zip ${p.zip} ${p.sha256}`;
function fetchCarCommit(repoUrl, commit, into, what) {
  if (!/^[0-9a-f]{40}$/.test(commit)) throw new Error(`${what}: its pin (${commit}) is not a commit id`);
  const scratch = workFolder(SD_CACHE_DIR, "git");
  try {
    gitOk(["init", "-q", "--bare", scratch], what);
    gitOk(["-C", scratch, "fetch", "-q", "--no-tags", "--no-write-fetch-head", "--depth", "1", repoUrl, commit], what);
    writeTree(scratch, commit, "", into, what);
  } finally {
    rmSync(scratch, { recursive: true, force: true });
  }
}
async function fetchCarZip(pin, car, into) {
  const bytes = await download(pin.zip, car);
  const sum = sha256(bytes);
  if (sum !== pin.sha256) throw new Error(`${car}: the downloaded zip's sha256 is ${sum}, not the pinned ${pin.sha256}`);
  const n = await extractZip(bytes, into, pin.zip, (p) => p.startsWith(`${car}/`) ? p.slice(car.length + 1) : null);
  if (!n) throw new Error(`${car}: the zip has no ${car}/ folder`);
}
async function fetchSdCar(car) {
  const pins = readPins();
  const pin = Object.hasOwn(pins.cars, car) ? pins.cars[car] : void 0;
  if (!pin) {
    const near = Object.keys(pins.cars).filter((c) => c.includes(car) || car.includes(c.split("-").pop() ?? "\0"));
    throw new Error(`"${car}" is not among the Speed Dreams cars pinned in ${PINS_FILE}${near.length ? ` (did you mean ${near.join(", ")}?)` : ""}`);
  }
  if (!plainFileName(car)) throw new Error(`${PINS_FILE}: "${car}" is not a folder name`);
  const dir = join(SD_CACHE_DIR, "cars", car);
  const recorded = fetchedSource(dir);
  if (recorded && pinKey(recorded.pinned) === pinKey(pin)) {
    console.log(`      ${car}: already in the cache at ${pin.commit ?? pin.sha256}`);
    return dir;
  }
  console.log(`      fetching ${car} (${pin.commit ? `${pin.repo} at ${pin.commit}` : pin.zip})`);
  const part = workFolder(dirname(dir), car);
  try {
    if (pin.commit && pin.repo) fetchCarCommit(pin.repo, pin.commit, part, car);
    else if (pin.zip && pin.sha256) await fetchCarZip(pin, car, part);
    else throw new Error(`${PINS_FILE}: ${car} is pinned to neither a commit nor a zip and its sha256`);
    writeSource(part, { car, pinned: pin, url: pin.commit ? `${pin.repo.replace(/\.git$/, "")}/src/commit/${pin.commit}` : pin.zip });
    replaceFolder(part, dir);
  } finally {
    rmSync(part, { recursive: true, force: true });
  }
  return dir;
}

export {
  SD_DATA_DIR,
  readPins,
  circuitCatalogue,
  readSdSource,
  fetchedSource,
  plainFileName,
  sdBaseData,
  fetchSdTextures,
  sdCategoryFile,
  sdSharedFile,
  fetchSdCircuit,
  fetchSdCar
};
