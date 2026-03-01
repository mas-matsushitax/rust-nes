use crate::bus::Bus;
use crate::traits::Mem;

use super::rom::build_rom;

#[test]
fn ram_read_write_basic() {
    let mut bus = Bus::new(build_rom(0x00));

    bus.mem_write(0x0002, 0xAB);
    assert_eq!(bus.mem_read(0x0002), 0xAB);
}

#[test]
fn ram_is_mirrored_every_0x0800_bytes() {
    let mut bus = Bus::new(build_rom(0x00));

    bus.mem_write(0x0001, 0xCD);

    // 0x0801, 0x1001, 0x1801 are mirrors of 0x0001.
    assert_eq!(bus.mem_read(0x0801), 0xCD);
    assert_eq!(bus.mem_read(0x1001), 0xCD);
    assert_eq!(bus.mem_read(0x1801), 0xCD);
}

#[test]
fn ram_mirror_write_hits_base_ram() {
    let mut bus = Bus::new(build_rom(0x00));

    bus.mem_write(0x17FF, 0xEF); // mirror of 0x07FF
    assert_eq!(bus.mem_read(0x07FF), 0xEF);
}
