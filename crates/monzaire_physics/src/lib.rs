//! Monzaire's vehicle physics. Plain Rust with no engine dependency, so it runs and is tested headless.
//!
//! Derived from LibreCorsa's vehicle model (MIT License, commit 70b4bf7fb, Copyright (c) 2026 KhazP).

pub mod brush;
pub mod config;
pub mod drivetrain;
pub mod kinematics;
pub mod lut;
pub mod thermal;
pub mod tyre;
pub mod vehicle;
pub mod wet;

pub use config::{CarConfig, Compound, Lc26};
pub use vehicle::{FlatGround, Ground, GroundHit, Inputs, Telemetry, Vehicle, FIXED_DT};
