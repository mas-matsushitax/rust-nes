use crate::bus::Bus;
use crate::traits::Mem;

use super::rom::build_rom;

#[test]
fn unmapped_reads_return_zero() {
    let mut bus = Bus::new(build_rom(0x00));

    assert_eq!(bus.mem_read(0x4020), 0);
}


