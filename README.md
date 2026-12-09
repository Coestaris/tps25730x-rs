# tps25730x-rs

`tps25730x` is a platform-agnostic Rust driver project for TI's TPS25730S and
TPS25730D USB Type-C and USB Power Delivery sink controllers. The crate is
`#![no_std]` and is intended for embedded systems.

This project is at the scaffolding stage. Neither device has a usable driver or
register definitions yet. Cargo and `device-driver` assemble the register maps
from [`registers/manifest.ddsl`](registers/manifest.ddsl), the shared definitions,
and the per-device files. Those definitions are currently empty.

## Device support

| Target device | Power path | Datasheet | Support |
| --- | --- | --- | --- |
| TPS25730S | External | [TI TPS25730 datasheet](https://www.ti.com/lit/ds/symlink/tps25730.pdf) | Planned |
| TPS25730D | Integrated | [TI TPS25730 datasheet](https://www.ti.com/lit/ds/symlink/tps25730.pdf) | Planned |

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
- Declarative register generation with [device-driver](https://crates.io/crates/device-driver).
- Related TI charger driver [bq2573x-rs](https://github.com/Coestaris/bq2573x-rs).

## License

[MIT](LICENSE)
