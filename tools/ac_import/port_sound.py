import sys, json, wave, re
from pathlib import Path
sys.path.insert(0, sys.argv[1]); sys.path.insert(0, sys.argv[2])
import numpy as np, port_ac_bank as p

def encode_wav(ffmpeg, x, out_path, force_mono=None, quality=4):
    x = p.ensure_2d(x)
    mono = force_mono if force_mono is not None else p.is_effectively_mono(x)
    if mono and x.shape[1] > 1: x = x.mean(axis=1, keepdims=True)
    pcm = (np.clip(x, -1, 1) * 32767).astype('<i2')
    out = Path(out_path).with_suffix('.wav'); out.parent.mkdir(parents=True, exist_ok=True)
    with wave.open(str(out), 'wb') as w:
        w.setnchannels(pcm.shape[1]); w.setsampwidth(2); w.setframerate(p.RATE); w.writeframes(pcm.tobytes())
    return int(pcm.shape[1])
p.encode_ogg = encode_wav
cfg = json.load(open(sys.argv[3]))
p.port_car('sr3-xxr', cfg, 'none')
m = Path(cfg['outDir']) / 'manifest.json'
m.write_text(re.sub(r'\.ogg"', '.wav"', m.read_text()))
print(m.read_text()[:600])
