use crate::enums::Mirroring;
use crate::rom::Rom;

use super::helpers::build_rom;

#[test]
fn mirroring_four_screen_overrides_vertical() {
    let raw = build_rom(1, 1, 0b0000_1001, 0, 0, 0, false);
    let rom = Rom::new(&raw).expect("rom should parse");
    assert_eq!(rom.screen_mirroring, Mirroring::FourScreen);
}

#[test]
fn mirroring_vertical_when_bit_set() {
    let raw = build_rom(1, 1, 0b0000_0001, 0, 0, 0, false);
    let rom = Rom::new(&raw).expect("rom should parse");
    assert_eq!(rom.screen_mirroring, Mirroring::Vertical);
}

#[test]
fn mirroring_horizontal_when_bit_clear() {
    let raw = build_rom(1, 1, 0b0000_0000, 0, 0, 0, false);
    let rom = Rom::new(&raw).expect("rom should parse");
    assert_eq!(rom.screen_mirroring, Mirroring::Horizontal);
}
