# tps25730x-rs

`tps25730x` is a platform-agnostic Rust driver project for TI's TPS25730S and
TPS25730D USB Type-C and USB Power Delivery sink controllers. The crate is
`#![no_std]` and is intended for embedded systems.

This project is at the scaffolding stage. Both variants use the common
`TPS25730` type, which stores the I2C bus and configured 7-bit address. I2C
transport and high-level controls are not implemented yet.

Cargo and `device-driver` generate the shared register map from
[`registers/tps25730.ddsl`](registers/tps25730.ddsl). It covers registers
documented in the TPS25730 technical reference and TI's TPS25730 example.
The source-capabilities layout is inferred and has not been verified on hardware.

## Device support

| Target device | Power path | Datasheet | Support |
| --- | --- | --- | --- |
| TPS25730S | External | [TI TPS25730 datasheet](https://www.ti.com/lit/ds/symlink/tps25730.pdf) | Partial register map |
| TPS25730D | Integrated | [TI TPS25730 datasheet](https://www.ti.com/lit/ds/symlink/tps25730.pdf) | Partial register map |

## Cargo features

- `defmt`: enables `defmt` support for generated register types.

## Development

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-features
cargo build --locked --lib --target thumbv6m-none-eabi
RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps --all-features
```

## References

- [TI TPS25730 product page](https://www.ti.com/product/TPS25730).
- [TI TPS25730 technical reference manual](https://www.ti.com/lit/ug/slvucj7/slvucj7.pdf).
- [Texas Instruments USB PD examples](https://github.com/TexasInstruments/usb-pd), including TPS25730 examples in C.
- [OpenDevicePartnership TPS6699x Rust driver](https://github.com/OpenDevicePartnership/tps6699x), an architectural reference.
- [Linux TI PD driver](https://github.com/torvalds/linux/tree/master/drivers/usb/typec/tipd), a related controller implementation.
- Declarative register generation with [device-driver](https://crates.io/crates/device-driver).
- Related TI charger driver [bq2573x-rs](https://github.com/Coestaris/bq2573x-rs).

## License

[MIT](LICENSE)
