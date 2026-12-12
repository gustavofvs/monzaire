#!/usr/bin/env node
// Converts a circuit or a car you own from another game (an Assetto Corsa car or circuit, a Speed Dreams one, a
// Blender circuit) and installs it in your local Monzaire, for personal use only. It runs LibreCorsa's converter
// (converter/, AGPL-3.0: `mod-tool import`), exactly as LibreCorsa's launcher does, then puts each circuit and car of
// the package it writes into Monzaire's data folder (~/Library/Application Support/Monzaire/{tracks,cars}), never into
// the repository: they are not Monzaire's to distribute.
//
//   node tools/import_mod.mjs <folder or archive> [--kind auto|ac-car|ac-track|sd-car|sd-track|blender-track]
//                             [--lines quick|normal|best] [--keep]
//
// The converter needs Node, uv and Python 3.14 with its packages: the toolchain LibreCorsa's launcher downloads
// (~/Library/Application Support/LibreCorsa/toolchain), or Monzaire's own in ~/Library/Application Support/Monzaire/toolchain
// with the same layout. Progress goes to stdout, one line at a time; the last line is `MONZAIRE_IMPORTED <kind> <id>`
// for each thing installed, or `MONZAIRE_FAILED <reason>`.
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { spawn, execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const repo = path.resolve(here, '..');
const argv = process.argv.slice(2);
const flag = (name, dflt) => {
  const i = argv.indexOf(`--${name}`);
  return i >= 0 ? argv[i + 1] : dflt;
};
const source = argv.find((a, i) => !a.startsWith('--') && !argv[i - 1]?.startsWith('--'));
const fail = (why) => {
  console.log(`MONZAIRE_FAILED ${why}`);
  process.exit(1);
};
if (!source) fail('usage: node tools/import_mod.mjs <folder or archive> [--kind auto] [--lines quick|normal|best]');
let src = path.resolve(source);
if (!fs.existsSync(src)) fail(`not found: ${src}`);
/** An archive (.zip, .7z, .rar) is unpacked into a temporary folder first, with the system's bsdtar */
let unpacked = null;
if (/\.(zip|7z|rar)$/i.test(src)) {
  unpacked = fs.mkdtempSync(path.join(os.tmpdir(), 'monzaire-unpack-'));
  console.log('unpacking…');
  try {
    execFileSync('/usr/bin/bsdtar', ['-xf', src, '-C', unpacked], { stdio: 'inherit' });
  } catch {
    fail('could not unpack the archive (a password, or split into parts?): unpack it yourself into a folder');
  }
  src = unpacked;
}

const support = path.join(os.homedir(), 'Library/Application Support');
const data = path.join(support, 'Monzaire');

// ---- What it is ----
/** An Assetto Corsa car has data/ (or data.acd) and ui/ui_car.json; a circuit, ui/ui_track.json or a models ini */
function detect(dir) {
  if (!fs.statSync(dir).isDirectory()) return null;
  const has = (p) => fs.existsSync(path.join(dir, p));
  if (has('data.acd') || has('ui/ui_car.json') || (has('data') && fs.readdirSync(dir).some((f) => f.endsWith('.kn5')) && has('sfx'))) return 'ac-car';
  if (has('ui/ui_track.json') || fs.readdirSync(dir).some((f) => /^models.*\.ini$/i.test(f)) || (has('ui') && fs.existsSync(path.join(dir, 'ui')) && fs.readdirSync(path.join(dir, 'ui')).some((f) => fs.existsSync(path.join(dir, 'ui', f, 'ui_track.json'))))) return 'ac-track';
  if (fs.readdirSync(dir).some((f) => f.endsWith('.blend'))) return 'blender-track';
  if (fs.readdirSync(dir).some((f) => f.endsWith('.acc') || f.endsWith('.ac'))) return has('track.xml') || fs.readdirSync(dir).some((f) => f.endsWith('.xml') && !f.includes('car')) ? 'sd-track' : 'sd-car';
  // One folder inside (an unpacked archive): look there
  const kids = fs.readdirSync(dir).filter((f) => !f.startsWith('.') && fs.statSync(path.join(dir, f)).isDirectory());
  if (kids.length === 1) return detect(path.join(dir, kids[0]));
  return null;
}
/** The folder the circuit or car really is in: the source, or the one folder it is wrapped in */
function contentDir(dir) {
  for (;;) {
    const kids = fs.readdirSync(dir).filter((f) => !f.startsWith('.') && !f.startsWith('__MACOSX'));
    const folders = kids.filter((f) => fs.statSync(path.join(dir, f)).isDirectory());
    if (kids.length === 1 && folders.length === 1) dir = path.join(dir, folders[0]);
    else return dir;
  }
}
src = contentDir(src);
let kind = flag('kind', 'auto');
if (kind === 'auto') {
  kind = detect(src);
  if (!kind) fail('could not tell what this is: pass --kind ac-car, ac-track, sd-car, sd-track or blender-track');
}
console.log(`kind: ${kind}`);

// ---- The toolchain ----
function toolchain() {
  for (const dir of [path.join(data, 'toolchain'), path.join(support, 'LibreCorsa/toolchain')]) {
    const manifest = path.join(dir, 'toolchain.json');
    if (!fs.existsSync(manifest)) continue;
    const t = JSON.parse(fs.readFileSync(manifest, 'utf8'));
    const node = path.join(dir, `node-${t.node}`, 'bin', 'node');
    const uv = path.join(dir, `uv-${t.uv}`, 'uv');
    if (fs.existsSync(node) && fs.existsSync(uv)) return { dir, node, uv };
  }
  return null;
}
const tc = toolchain();
if (!tc) fail('the converter toolchain is missing (Node, uv and Python): open the Mods screen to set it up');
const keep = ['HOME', 'USER', 'LOGNAME', 'LANG', 'LC_ALL', 'LC_CTYPE', 'TMPDIR'];
const env = Object.fromEntries(keep.filter((k) => process.env[k]).map((k) => [k, process.env[k]]));
Object.assign(env, {
  PATH: [path.dirname(tc.node), path.dirname(tc.uv), process.env.PATH].join(path.delimiter),
  UV_CACHE_DIR: path.join(tc.dir, 'uv-cache'),
  UV_PYTHON_INSTALL_DIR: path.join(tc.dir, 'python'),
  UV_PYTHON_BIN_DIR: path.join(tc.dir, 'python', 'bin'),
  UV_TOOL_DIR: path.join(tc.dir, 'uv-tools'),
  UV_NO_CONFIG: '1',
  UV_PYTHON_PREFERENCE: 'only-managed',
  UV_NO_PROGRESS: '1',
  UV_PYTHON_INSTALL_REGISTRY: '0',
  UV_PYTHON_INSTALL_BIN: '0',
  PYTHONDONTWRITEBYTECODE: '1',
  PYTHONUTF8: '1',
  PYTHONUNBUFFERED: '1',
  NO_COLOR: '1',
});

// ---- Convert ----
const conv = path.join(repo, 'converter');
const meta = JSON.parse(fs.readFileSync(path.join(conv, 'converter.json'), 'utf8'));
if (!meta.importers.includes(kind)) fail(`the converter has no importer "${kind}"`);
const work = fs.mkdtempSync(path.join(os.tmpdir(), 'monzaire-mod-'));
const lines = flag('lines', 'normal');
const extra = kind.endsWith('track') ? (lines === 'quick' ? ['--no-line-opt'] : lines === 'best' ? ['--best-lines'] : []) : [];
const args = [path.join(conv, meta.modTool), 'import', kind, src, '--out', work, ...extra];
console.log('converting…');
const code = await new Promise((res) => {
  const p = spawn(tc.node, args, { cwd: conv, env, stdio: ['ignore', 'pipe', 'pipe'] });
  const pipe = (s) => s.on('data', (d) => d.toString().split(/\r?\n/).filter(Boolean).forEach((l) => console.log(l)));
  pipe(p.stdout);
  pipe(p.stderr);
  p.on('close', res);
});
if (code !== 0) fail(`the converter stopped (exit ${code})`);

// ---- Install every circuit and car of the package(s) ----
const installed = [];
for (const pkg of fs.readdirSync(work)) {
  const dir = path.join(work, pkg);
  const manifest = path.join(dir, 'mod.json');
  if (!fs.existsSync(manifest)) continue;
  const mod = JSON.parse(fs.readFileSync(manifest, 'utf8'));
  for (const t of mod.tracks ?? []) {
    const id = t.id.replace(/[^a-z0-9_-]/gi, '-').toLowerCase();
    console.log(`installing circuit ${t.name} as ${id}`);
    execFileSync(process.execPath, [path.join(here, 'import_track.mjs'), '--id', id, '--data', path.join(dir, t.data)], { stdio: 'inherit' });
    installed.push(['track', id]);
  }
  for (const c of mod.cars ?? []) {
    const id = c.id.replace(/[^a-z0-9_-]/gi, '-').toLowerCase();
    console.log(`installing car ${c.title} as ${id}`);
    const sound = c.sound && 'dir' in c.sound ? path.join(dir, c.sound.dir) : null;
    execFileSync(process.execPath, [path.join(here, 'import_car.mjs'), '--id', id, '--glb', path.join(dir, c.model), ...(sound ? ['--audio', sound] : [])], { stdio: 'inherit' });
    // What the game's menu and physics read from car.json
    const out = path.join(data, 'cars', id);
    const car = JSON.parse(fs.readFileSync(path.join(out, 'car.json'), 'utf8'));
    car.name = c.title;
    car.sub = c.sub;
    car.class = c.badge || c.classId;
    car.year = c.year;
    car.credit = c.credit?.author ?? mod.credit?.author;
    if (typeof c.physics === 'string') {
      car.physics = c.physics;
      car.base = c.physics;
    } else if (c.physics?.file) {
      fs.copyFileSync(path.join(dir, c.physics.file), path.join(out, 'physics.json'));
      car.physics = { base: c.physics.base, file: 'physics.json' };
      car.base = c.physics.base;
    }
    if (c.bodyPlan) car.bodyPlan = c.bodyPlan;
    if (c.sound && 'limiterRpm' in c.sound) car.limiterRpm = c.sound.limiterRpm;
    fs.writeFileSync(path.join(out, 'car.json'), JSON.stringify(car, null, 2));
    installed.push(['car', id]);
  }
}
if (!argv.includes('--keep')) {
  fs.rmSync(work, { recursive: true, force: true });
  if (unpacked) fs.rmSync(unpacked, { recursive: true, force: true });
}
if (!installed.length) fail('the converter wrote no circuit or car');
for (const [k, id] of installed) console.log(`MONZAIRE_IMPORTED ${k} ${id}`);
