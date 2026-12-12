#!/usr/bin/env node
// Rewrites a GLB's EXT_texture_webp textures as plain `source` references (the image keeps its image/webp mime type),
// so Bevy's glTF loader, which doesn't know the extension but decodes WebP images, reads it.
//   node tools/glb_webp_plain.mjs <file.glb>     (in place)
import fs from 'node:fs';
const file = process.argv[2];
const buf = fs.readFileSync(file);
if (buf.readUInt32LE(0) !== 0x46546c67) throw new Error('not a GLB');
const jsonLen = buf.readUInt32LE(12);
const json = JSON.parse(buf.subarray(20, 20 + jsonLen).toString('utf8').replace(/\0+$/, ''));
const rest = buf.subarray(20 + jsonLen);
let n = 0;
for (const t of json.textures ?? []) {
  const w = t.extensions?.EXT_texture_webp;
  if (w) {
    t.source = w.source;
    delete t.extensions.EXT_texture_webp;
    if (!Object.keys(t.extensions).length) delete t.extensions;
    n++;
  }
}
for (const k of ['extensionsUsed', 'extensionsRequired']) {
  if (json[k]) {
    json[k] = json[k].filter((e) => e !== 'EXT_texture_webp');
    if (!json[k].length) delete json[k];
  }
}
let text = Buffer.from(JSON.stringify(json), 'utf8');
const pad = (4 - (text.length % 4)) % 4;
text = Buffer.concat([text, Buffer.alloc(pad, 0x20)]);
const header = Buffer.alloc(20);
header.writeUInt32LE(0x46546c67, 0);
header.writeUInt32LE(2, 4);
header.writeUInt32LE(20 + text.length + rest.length, 8);
header.writeUInt32LE(text.length, 12);
header.writeUInt32LE(0x4e4f534a, 16);
fs.writeFileSync(file, Buffer.concat([header, text, rest]));
console.log(`${n} WebP textures made plain in ${file}`);
