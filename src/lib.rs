#![no_std]

//! Platform-agnostic, `no_std` driver project for TI USB Type-C and USB Power
//! Delivery sink controllers.
//!
//! | Target device | Power path | Datasheet | Support |
//! | --- | --- | --- | --- |
//! | TPS25730S | External power path | [TI TPS25730 datasheet](https://www.ti.com/lit/ds/symlink/tps25730.pdf) | Planned |
//! | TPS25730D | Integrated power path | [TI TPS25730 datasheet](https://www.ti.com/lit/ds/symlink/tps25730.pdf) | Planned |
//!
//! This crate currently contains project scaffolding only. Register definitions,
//! I2C transport, and public device controls have not yet been implemented.
//!
//! # Cargo features
//!
//! - `defmt`: enables `defmt` support for generated register types.

mod chips;
pub mod driver;
mod interface;
