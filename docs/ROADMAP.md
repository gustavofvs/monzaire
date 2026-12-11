# Monzaire: architecture and porting roadmap

Source: LibreCorsa at commit `70b4bf7fb` (MIT), ~121k lines of TypeScript in 412 files under `src/`
(`reference/librecorsa-mit` holds the physics part). Everything is ported as a Rust translation, keeping LibreCorsa's
MIT notice. LibreCorsa's name, logos, hosted cars and circuits are not part of the port.

## Architecture

Cargo workspace, one crate per layer; the lower crates know nothing of the ones above them.

| Crate | Holds | Depends on |
| :-- | :-- | :-- |
| `monzaire_physics` | Vehicle model (500 Hz, 4×2 kHz), tyres, drivetrain, aero, suspension, thermals, wear, wet | `glam` |
| `monzaire_sim` | Race session: laps, sectors, flags, penalties, race order, pit stops, AI drivers, replays, ghosts | physics |
| `monzaire_content` | Car and circuit data (TOML/RON + glTF), liveries, seasons (F1, WEC, IMSA), mod import | physics |
| `monzaire_net` | Multiplayer: deterministic lockstep / client-side prediction over UDP | sim |
| `monzaire` (game) | Bevy app: rendering, audio, input, HUD, menus, settings | all |

Rules that keep it fast on a weak PC:

- The simulation is plain Rust, stepped on a fixed clock, never in Bevy's frame loop: it runs headless for tests,
  AI training, servers and replays.
- No allocation in the 2 kHz loop; structure-of-arrays for many cars; AI cars on a cheaper step when far from the camera.
- Rendering: shared meshes and materials (batched), baked lighting for circuits, three shadow cascades, quality
  presets (Batata / Médio / Alto / Ultra) that turn shadows, MSAA, bloom, SSAO and draw distance on and off.
- Every system is tested headless against LibreCorsa's own validation targets (`verify-*` scripts in the source).

## Phases

| # | Phase | Source in LibreCorsa | State |
| :-: | :-- | :-- | :-- |
| 1 | Core vehicle model, flat track, chase/cockpit/TV cameras, HUD, autopilot | `lib/sim/f12026-car` | done (reduced) |
| 2 | Full physics: 3D wishbone kinematics, tyre thermals/pressure/wear, brake temps, wet, ERS modes, FFB | `lib/sim/*` (105 files) | next |
| 3 | Track system: glTF circuits, collision mesh, surfaces, kerbs, track limits, pit lane | `TrackColliderQuery`, `course-limits` | |
| 4 | Race session: sessions, laps/sectors, flags, penalties, race order, ghosts, replays | `race-*`, `lap-*`, `replay-*` | |
| 5 | AI drivers: racing line, MPC, racecraft, overtaking | `ai-*` | |
| 6 | Menus and settings: main menu, garage/setup, conditions, controls, career, HUD layouts | `components/menu`, `settings`, `hud` | |
| 7 | Rendering: car shaders (paint, carbon, clearcoat), track materials, sky, weather, night lights, quality presets | `lib/render` | |
| 8 | Audio: engine, tyres, contact | `CarAudio`, `lc26-audio` | |
| 9 | Seasons: F1, WEC, IMSA cars, liveries and calendars | new | |
| 10 | Multiplayer | `lib/net` | |
