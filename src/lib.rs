#![no_std]

//! Platform-agnostic, `no_std` driver project for TI USB Type-C and USB Power
//! Delivery sink controllers.
//!
//! | Target device | Power path | Datasheet | Support |
//! | --- | --- | --- | --- |
//! | TPS25730S | External power path | [TI TPS25730 datasheet](https://www.ti.com/lit/ds/symlink/tps25730.pdf) | Partial register map |
//! | TPS25730D | Integrated power path | [TI TPS25730 datasheet](https://www.ti.com/lit/ds/symlink/tps25730.pdf) | Partial register map |
//!
//! Shared register definitions are generated from the TPS25730 technical
//! reference and TI examples. Construct a [`TPS25730`] for either variant; I2C
//! transport and device controls have not yet been implemented. The generated
//! register map is internal.
//!
//! # Cargo features
//!
//! - `defmt`: enables `defmt` support for generated register types.

mod chips;
pub mod driver;
mod interface;

pub use chips::TPS25730;
