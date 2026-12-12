# Importing a free, unprotected Assetto Corsa car

For personal use only: the converted car stays in `~/Library/Application Support/Monzaire/cars/<id>`, never in this repo.
Never read or decrypt `data.acd`; never convert a model whose kn5 is protected (scrambled triangles).

1. Extract the mod into an empty folder. Make a copy of the car folder **without `data.acd`** (symlinks are fine).
2. Model: `python -I port_car_auto.py <LibreCorsa MIT>/scripts/cars <car folder copy> car.glb --kn5 <name>.kn5`
   (edit the preset in the script: paint, tyre materials, default skin). Cameras fall back to defaults; tune
   `extras.cameras.cockpit` in the GLB if the eye sits badly.
3. Sound: `python -I run_bank.py shim <LibreCorsa MIT>/scripts/audio list <bank>` lists samples; estimate root RPMs from
   pitch, write a config like LibreCorsa's `car_configs.json`, then `python -I port_sound.py shim <...>/scripts/audio
   cfg.json`. The shim reads PCM16 FSB5 only (Vorbis samples need python-fsb5 + ffmpeg) and writes WAV loops.
4. Add a physics profile in `sim-js/src/monzaire/cars/`, a `CarInfo` in `game/src/menu.rs`, and `car.json` + `CREDITS.txt`.
