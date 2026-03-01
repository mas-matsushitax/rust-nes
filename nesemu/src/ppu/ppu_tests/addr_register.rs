use super::super::ppu_addr_register::AddrRegister;

#[test]
fn update_sets_high_then_low_and_toggles() {
    let mut addr = AddrRegister::new();

    addr.update(0x12);
    addr.update(0x34);
    assert_eq!(addr.get(), 0x1234);

    addr.update(0x23);
    addr.update(0x78);
    assert_eq!(addr.get(), 0x2378);
}

#[test]
fn reset_latch_forces_next_write_to_high() {
    let mut addr = AddrRegister::new();

    addr.update(0x12);
    addr.update(0x34);
    assert_eq!(addr.get(), 0x1234);

    addr.reset_latch();
    addr.update(0x3A);
    addr.update(0x78);
    assert_eq!(addr.get(), 0x3A78);
}

#[test]
fn update_masks_to_14_bits() {
    let mut addr = AddrRegister::new();

    addr.update(0xFF);
    addr.update(0xFF);
    assert_eq!(addr.get(), 0x3FFF);

    addr.update(0x40);
    addr.update(0x00);
    assert_eq!(addr.get(), 0x0000);
}

#[test]
fn increment_carries_and_wraps_in_14_bit_space() {
    let mut addr = AddrRegister::new();

    addr.update(0x00);
    addr.update(0xFF);
    addr.increment(1);
    assert_eq!(addr.get(), 0x0100);

    addr.update(0x3F);
    addr.update(0xFF);
    addr.increment(1);
    assert_eq!(addr.get(), 0x0000);
}
