//! Shared TPS25730S and TPS25730D register map and driver.

#[allow(
    dead_code,
    unsafe_code,
    clippy::doc_markdown,
    clippy::cast_lossless,
    clippy::double_must_use,
    clippy::explicit_iter_loop,
    clippy::identity_op,
    clippy::let_and_return,
    clippy::missing_errors_doc,
    clippy::semicolon_if_nothing_returned,
    clippy::trivially_copy_pass_by_ref,
    clippy::unnecessary_cast,
    clippy::unnecessary_fallible_conversions,
    reason = "this module includes generated code"
)]
mod regs {
    include!(concat!(env!("OUT_DIR"), "/tps25730.rs"));
}

#[cfg(test)]
use regs::Tps25730 as TestDevice;

#[cfg(test)]
#[path = "register_tests.rs"]
mod tests;

/// TPS25730S or TPS25730D controller on an I2C bus.
///
/// Register access and high-level controls have not yet been implemented.
pub struct TPS25730<I2C> {
    i2c: I2C,
    address: u8,
}

impl<I2C> TPS25730<I2C> {
    /// Create a driver with the controller's configured 7-bit I2C address.
    /// This does not communicate with the device.
    pub const fn new(i2c: I2C, address: u8) -> Self {
        Self { i2c, address }
    }

    /// Return the configured 7-bit I2C address.
    pub const fn address(&self) -> u8 {
        self.address
    }

    /// Return the owned I2C bus.
    pub fn release(self) -> I2C {
        self.i2c
    }
}
