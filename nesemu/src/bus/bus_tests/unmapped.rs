use crate::bus::Bus;
use crate::traits::Mem;

#[test]
fn unmapped_read_returns_zero() {
    let mut bus = Bus::new();

    // Set RAM to a non-zero value so the expectation is unambiguous.
    bus.mem_write(0x0000, 0x7F);

    // 0x4000 is outside RAM and PPU ranges in this implementation.
    assert_eq!(bus.mem_read(0x4000), 0x00);
}
