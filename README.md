# Monzaire

An open-source PC racing simulator written in Rust with Bevy.

Monzaire's vehicle physics are a Rust translation of [LibreCorsa](https://github.com/librecorsa/librecorsa)'s 500 Hz
vehicle model as it was released under the MIT License (commit `70b4bf7fb`, 15 November 2026). Monzaire is an
independent project: it is based on LibreCorsa's physics, and is not made, approved or sponsored by LibreCorsa.

## Layout

- `crates/monzaire_physics`: the vehicle model, plain Rust with no engine dependency, tested headless
- `game`: the Bevy game (window, rendering, input)
- `reference/librecorsa-mit`: the MIT-licensed TypeScript the physics is translated from (read-only reference)

## Running

```sh
cargo run -p monzaire --release
```

## Licence

MIT. See `LICENSE`, which keeps LibreCorsa's MIT notice for the translated physics.
