"""Dump each Vorbis FSB5 sample of an FMOD bank as: ident header, comment header, setup header (from python-fsb5's
table, read as data with ast.literal_eval) and the raw audio packets, for a lewton decoder."""
import ast, struct, sys, os, re
FREQ = {1: 8000, 2: 11000, 3: 11025, 4: 16000, 5: 22050, 6: 24000, 7: 32000, 8: 44100, 9: 48000}
bank, table_py, out = sys.argv[1:4]
src = open(table_py, encoding='latin1').read()
table = ast.literal_eval(src[src.index('{'):src.rindex('}') + 1])
raw = open(bank, 'rb').read()
os.makedirs(out, exist_ok=True)
pos = 0
while (i := raw.find(b'FSB5', pos)) >= 0:
    pos = i + 4; d = raw[i:]
    ver, n, shs, nts, ds, mode = struct.unpack('<6I', d[4:28])
    if mode != 15: continue
    hdr = 0x3C if ver == 1 else 0x40; p = hdr; heads = []
    for _ in range(n):
        r = struct.unpack('<Q', d[p:p + 8])[0]; p += 8
        nxt = r & 1; freq = FREQ.get((r >> 1) & 0xF, 44100); ch = ((r >> 5) & 1) + 1
        off = ((r >> 6) & 0x0FFFFFFF) * 16; crc = None
        while nxt:
            c = struct.unpack('<I', d[p:p + 4])[0]; p += 4
            nxt = c & 1; size = (c >> 1) & 0xFFFFFF; t = (c >> 25) & 0x7F
            if t == 1: ch = d[p]
            elif t == 2: freq = struct.unpack('<I', d[p:p + 4])[0]
            elif t == 11: crc = struct.unpack('<I', d[p:p + 4])[0]
            p += size
        heads.append((freq, ch, off, crc))
    nt = hdr + shs; base = nt + nts
    for k, (freq, ch, off, crc) in enumerate(heads):
        o = struct.unpack('<I', d[nt + 4 * k:nt + 4 * k + 4])[0]; name = d[nt + o:d.index(b'\0', nt + o)].decode('latin1')
        end = heads[k + 1][2] if k + 1 < n else ds
        data = d[base + off:base + end]
        if crc not in table: print('no setup for', name, crc); continue
        ident = b'\x01vorbis' + struct.pack('<IBIiii', 0, ch, freq, 0, 0, 0) + bytes([8 | (11 << 4), 1])
        comment = b'\x03vorbis' + struct.pack('<II', 0, 0) + b'\x01'
        blob = b''.join(struct.pack('<I', len(x)) + x for x in (ident, comment, table[crc]))
        q = 0; pk = []
        while q + 2 <= len(data):
            sz = struct.unpack('<H', data[q:q + 2])[0]; q += 2
            if sz == 0: break
            pk.append(data[q:q + sz]); q += sz
        blob += b''.join(struct.pack('<I', len(x)) + x for x in pk)
        fn = re.sub(r'[^A-Za-z0-9_]+', '_', name)
        open(os.path.join(out, fn + '.vpk'), 'wb').write(blob)
        print(fn, freq, ch, len(pk))
