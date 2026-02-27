use crate::rom::Rom;

use super::helpers::build_rom;

#[test]
fn trainer_is_skipped_when_flag_set() {
    let raw = build_rom(1, 1, 0, 0, 0x11, 0x22, true);
    let rom = Rom::new(&raw).expect("rom should parse");

    assert_eq!(rom.prg_rom[0], 0x11);
    assert_eq!(rom.chr_rom[0], 0x22);
}
