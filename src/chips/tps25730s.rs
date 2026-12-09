//! TPS25730S-specific register map and driver.

#[allow(
    dead_code,
    unsafe_code,
    clippy::doc_markdown,
    reason = "this module includes generated code"
)]
mod regs {
    include!(concat!(env!("OUT_DIR"), "/tps25730s.rs"));
}
