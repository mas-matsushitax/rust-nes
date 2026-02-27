use crate::rom::Rom;

use super::helpers::build_rom;

#[test]
fn parses_prg_and_chr_rom_sizes() {
    let raw = build_rom(1, 1, 0, 0, 0xAA, 0xBB, false);
    let rom = Rom::new(&raw).expect("rom should parse");

    assert_eq!(rom.prg_rom.len(), 0x4000);
    assert_eq!(rom.chr_rom.len(), 0x2000);
    assert_eq!(rom.prg_rom[0], 0xAA);
    assert_eq!(rom.chr_rom[0], 0xBB);
}
