#!/usr/bin/env node
// Pure-Node 512x512 RGBA PNG icon generator for Monzaire Launcher (Apple-style dark squircle + blue/volt racing glyph).
import fs from 'node:fs';
import zlib from 'node:zlib';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const S = 512;
const raw = Buffer.alloc(S * (1 + S * 4));

const clamp = (x, a = 0, b = 1) => Math.max(a, Math.min(b, x));

for (let y = 0; y < S; y++) {
  const row = y * (1 + S * 4);
  raw[row] = 0;
  for (let x = 0; x < S; x++) {
    const nx = (x + 0.5 - S / 2) / (S * 0.44);
    const ny = (y + 0.5 - S / 2) / (S * 0.44);
    // Superellipse Apple-style squircle mask
    const d = Math.pow(Math.abs(nx), 4.2) + Math.pow(Math.abs(ny), 4.2);
    const alpha = clamp((1.0 - Math.pow(d, 0.25)) * 120);
    // Deep obsidian gradient with subtle cobalt glow
    const bgGlow = Math.exp(-((nx + 0.2) ** 2 + (ny + 0.35) ** 2) * 1.4);
    const voltGlow = Math.exp(-((nx - 0.35) ** 2 + (ny - 0.45) ** 2) * 2.2);
    let r = 12 + bgGlow * 14 + voltGlow * 40;
    let g = 14 + bgGlow * 38 + voltGlow * 55;
    let b = 22 + bgGlow * 95 + voltGlow * 10;

    // Three sleek slanted racing chevrons (/// inspired)
    const u = nx + ny * 0.28;
    const inBandY = Math.abs(ny) < 0.48;
    if (inBandY) {
      const s1 = Math.abs(u + 0.36) < 0.085;
      const s2 = Math.abs(u + 0.06) < 0.085;
      const s3 = Math.abs(u - 0.24) < 0.085;
      if (s1 || s2) { r = 245; g = 248; b = 255; }
      else if (s3) { r = 204; g = 255; b = 0; }
    }

    const i = row + 1 + x * 4;
    raw[i] = clamp(r, 0, 255);
    raw[i + 1] = clamp(g, 0, 255);
    raw[i + 2] = clamp(b, 0, 255);
    raw[i + 3] = Math.round(alpha * 255);
  }
}

function crc32(buf) {
  let c = 0xffffffff;
  for (let i = 0; i < buf.length; i++) {
    c ^= buf[i];
    for (let k = 0; k < 8; k++) c = (c >>> 1) ^ (0xedb88320 & -(c & 1));
  }
  return (c ^ 0xffffffff) >>> 0;
}

function chunk(type, data) {
  const t = Buffer.from(type, 'ascii');
  const len = Buffer.alloc(4); len.writeUInt32BE(data.length, 0);
  const crc = Buffer.alloc(4); crc.writeUInt32BE(crc32(Buffer.concat([t, data])), 0);
  return Buffer.concat([len, t, data, crc]);
}

const ihdr = Buffer.alloc(13);
ihdr.writeUInt32BE(S, 0); ihdr.writeUInt32BE(S, 4);
ihdr[8] = 8; ihdr[9] = 6; // 8-bit RGBA
const png = Buffer.concat([
  Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]),
  chunk('IHDR', ihdr),
  chunk('IDAT', zlib.deflateSync(raw)),
  chunk('IEND', Buffer.alloc(0)),
]);
const out = path.join(ROOT, 'launcher/app-icon.png');
fs.writeFileSync(out, png);
console.log('Generated icon:', out, png.length, 'bytes');
