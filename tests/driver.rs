//! Tests for the common TPS25730 driver.

use tps25730x::TPS25730;

#[test]
fn construct_and_release_bus() {
    let bus = [1_u8, 2, 3];
    let device = TPS25730::new(bus, 0x21);
    assert_eq!(device.address(), 0x21);
    assert_eq!(device.release(), bus);
}
