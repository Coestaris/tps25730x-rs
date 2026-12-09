//! Verify generated register addresses, sizes, and byte layouts.

#![allow(
    clippy::panic_in_result_fn,
    reason = "test assertions report mismatches"
)]

use device_driver::{FieldsetMetadata, RegisterInterface, RegisterInterfaceBase};

struct TestInterface;

impl RegisterInterfaceBase for TestInterface {
    type Error = &'static str;
    type AddressType = u8;
}

impl RegisterInterface for TestInterface {
    fn read_register(
        &mut self,
        address: u8,
        data: &mut [u8],
        _metadata: &FieldsetMetadata,
    ) -> Result<(), Self::Error> {
        match address {
            0x30 | 0x31 => data.copy_from_slice(&[
                2, 0x78, 0x56, 0x34, 0x12, 0xef, 0xcd, 0xab, 0x90, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                0, 0, 0, 0, 0, 0x44, 0x33, 0x22, 0x11,
            ]),
            0x34 => data.copy_from_slice(&[0x78, 0x56, 0x34, 0x12, 0xaa, 0x02]),
            0x35 => data.copy_from_slice(&[0x34, 0x12, 0x80, 0x35]),
            _ => return Err("unexpected register address"),
        }
        Ok(())
    }

    fn write_register(
        &mut self,
        address: u8,
        data: &mut [u8],
        _metadata: &FieldsetMetadata,
    ) -> Result<(), Self::Error> {
        match address {
            0x08 => assert_eq!(data, b"GSrC"),
            0x33 => assert_eq!(
                data,
                &[
                    1, 0x78, 0x56, 0x34, 0x12, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                    0, 0, 0, 0, 0, 0, 0,
                ]
            ),
            _ => return Err("unexpected register address"),
        }
        Ok(())
    }
}

#[test]
fn register_addresses_and_payloads() -> Result<(), &'static str> {
    let mut device = super::TestDevice::new(TestInterface);
    for caps in [
        device.rx_source_caps().read()?,
        device.rx_sink_caps().read()?,
    ] {
        assert_eq!(caps.num_valid_pdos(), 2);
        assert_eq!(caps.pdo_1(), 0x1234_5678);
        assert_eq!(caps.pdo_2(), 0x90ab_cdef);
        assert_eq!(caps.pdo_7(), 0x1122_3344);
    }
    let pdo = device.active_contract_pdo().read()?;
    assert_eq!(pdo.active_pdo(), 0x1234_5678);
    assert_eq!(pdo.first_pdo_control_bits(), 0x2aa);
    let rdo = device.active_contract_rdo().read()?;
    assert_eq!(rdo.max_min_operating(), 0x234);
    assert_eq!(rdo.operating(), 4);
    assert!(rdo.unchunked_supported());
    assert!(rdo.no_usb_suspend());
    assert!(rdo.capability_mismatch());
    assert_eq!(rdo.object_position(), 3);
    device
        .command()
        .write(|command| command.set_command(u32::from_le_bytes(*b"GSrC")))?;
    device.tx_sink_caps().write(|caps| {
        caps.set_num_valid_pdos(1);
        caps.set_pdo_1(0x1234_5678);
    })?;
    Ok(())
}
