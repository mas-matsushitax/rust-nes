use crate::bus::Bus;
use crate::traits::Mem;

#[test]
fn mem_read_write_u16_uses_little_endian() {
    let mut bus = Bus::new();

    bus.mem_write_u16(0x0004, 0xBEEF);

    assert_eq!(bus.mem_read(0x0004), 0xEF);
    assert_eq!(bus.mem_read(0x0005), 0xBE);
    assert_eq!(bus.mem_read_u16(0x0004), 0xBEEF);
}
