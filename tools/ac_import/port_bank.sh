#!/bin/sh
# Converts an Assetto Corsa car's FMOD sound bank (sfx/<car>.bank, unencrypted) into the car's sound folder, the way
# LibreCorsa's car importer does (scripts/mods/importers/ac-car.ts): `port_ac_bank.py --auto`, which reads the bank's
# own engine events (each loop's gain over rpm and throttle, its pitch) and writes Ogg loops, one-shots and a
# manifest.json that game/src/engine_audio.rs plays. For personal use only: the output stays in your user data folder.
#
#   tools/ac_import/port_bank.sh <car id> <bank> <limiter rpm> [idle rpm] [turbo 0|1]
#
# Python and its packages come from LibreCorsa's offline toolchain (uv), so nothing is downloaded.
set -eu
id="$1"; bank="$2"; limiter="$3"; idle="${4:-1000}"; turbo="${5:-0}"
here="$(cd "$(dirname "$0")/../.." && pwd)"
tc="$HOME/Library/Application Support/LibreCorsa/toolchain"
uv="$(ls -d "$tc"/uv-*/uv | tail -1)"
out="$HOME/Library/Application Support/Monzaire/cars/$id/audio"
work="$(mktemp -d)"
export UV_CACHE_DIR="$tc/uv-cache" UV_PYTHON_INSTALL_DIR="$tc/python" UV_OFFLINE=1 UV_PYTHON_DOWNLOADS=never
cd "$work"
"$uv" run --python 3.14 --no-project --with numpy==2.4.3 --with scipy==1.18.1 --with fsb5==1.0 --with soundfile==0.14.0 \
  python -I -P "$here/converter/scripts/audio/port_ac_bank.py" --auto "$bank" --out "$work/audio" \
  --limiter "$limiter" --idle "$idle" --boost "$turbo" --source "$(basename "$bank")" --ffmpeg none
if [ -d "$out" ]; then mv "$out" "$out.old-$(date +%s)"; fi
mkdir -p "$out" && cp "$work/audio/"* "$out/" && rm -rf "$work"
echo "sound bank written to $out"
