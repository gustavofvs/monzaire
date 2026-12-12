"""Minimal FSB5 reader standing in for python-fsb5: PCM16 banks directly; Vorbis banks (mode 15) through WAVs decoded
beforehand by dump_vorbis.py + vdec, found in $FSB5_WAV_DIR by sample name."""
import os
import re
import wave
import struct
from types import SimpleNamespace

FREQ = {1: 8000, 2: 11000, 3: 11025, 4: 16000, 5: 22050, 6: 24000, 7: 32000, 8: 44100, 9: 48000}


class FSB5:
    def __init__(self, data):
        if data[:4] != b"FSB5":
            raise ValueError("not FSB5")
        ver, n, shs, nts, ds, mode = struct.unpack("<6I", data[4:28])
        hdr = 0x3C if ver == 1 else 0x40
        self.header = SimpleNamespace(version=ver, mode=mode, numSamples=n)
        p = hdr
        heads = []
        for _ in range(n):
            raw = struct.unpack("<Q", data[p:p + 8])[0]; p += 8
            nxt = raw & 1
            freq = FREQ.get((raw >> 1) & 0xF, 44100)
            ch = ((raw >> 5) & 1) + 1
            off = ((raw >> 6) & 0x0FFFFFFF) * 16
            frames = (raw >> 34) & 0x3FFFFFFF
            while nxt:
                c = struct.unpack("<I", data[p:p + 4])[0]; p += 4
                nxt = c & 1; size = (c >> 1) & 0xFFFFFF; ctype = (c >> 25) & 0x7F
                if ctype == 1:
                    ch = data[p]
                elif ctype == 2:
                    freq = struct.unpack("<I", data[p:p + 4])[0]
                p += size
            heads.append((freq, ch, off, frames))
        nt = hdr + shs
        names = []
        for i in range(n):
            if nts:
                o = struct.unpack("<I", data[nt + 4 * i:nt + 4 * i + 4])[0]
                e = data.index(b"\0", nt + o)
                names.append(data[nt + o:e].decode("latin1"))
            else:
                names.append(f"sample{i}")
        base = nt + nts
        self.samples = []
        for i, (freq, ch, off, frames) in enumerate(heads):
            end = heads[i + 1][2] if i + 1 < n else ds
            self.samples.append(SimpleNamespace(name=names[i], frequency=freq, channels=ch, samples=frames,
                                                data=data[base + off:base + end]))

        if mode == 15:
            wav_dir = os.environ.get("FSB5_WAV_DIR")
            if not wav_dir:
                raise ValueError("Vorbis bank: set FSB5_WAV_DIR to the decoded WAVs")
            for s in self.samples:
                f = os.path.join(wav_dir, re.sub(r"[^A-Za-z0-9_]+", "_", s.name) + ".wav")
                with wave.open(f) as w:
                    s.channels, s.frequency, s.samples = w.getnchannels(), w.getframerate(), w.getnframes()
                    s.data = w.readframes(s.samples)
            self.header.mode = 2

    def rebuild_sample(self, s):
        if self.header.mode != 2:
            raise ValueError("only PCM16 banks are supported")
        pcm = bytes(s.data[:s.samples * s.channels * 2])
        return b"data" + struct.pack("<I", len(pcm)) + pcm
