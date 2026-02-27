use crate::rom::Rom;

use super::helpers::build_rom;

#[test]
fn mapper_is_combined_from_flags() {
    let flags6 = 0xA0; // upper nibble 0xA -> lower mapper bits
    let flags7 = 0xB0; // upper nibble 0xB -> upper mapper bits, ines ver bits 0
    let raw = build_rom(1, 1, flags6, flags7, 0, 0, false);
    let rom = Rom::new(&raw).expect("rom should parse");

    assert_eq!(rom.mapper, 0xBA);
}
