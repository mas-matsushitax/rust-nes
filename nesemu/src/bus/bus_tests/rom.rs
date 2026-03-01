use crate::bus::Bus;
use crate::rom::Rom;
use crate::traits::Mem;

pub(super) fn build_rom(prg_fill: u8) -> Rom {
    let mut raw = Vec::new();
    raw.extend_from_slice(&[0x4E, 0x45, 0x53, 0x1A]); // NES<EOF>
    raw.push(1); // PRG pages
    raw.push(1); // CHR pages
    raw.push(0); // flags6
    raw.push(0); // flags7
    raw.push(0); // PRG RAM size
    raw.push(0); // f9
    raw.push(0); // f10
    raw.extend_from_slice(&[0, 0, 0, 0, 0]); // reserved
    raw.extend(std::iter::repeat(prg_fill).take(0x4000));
    raw.extend(std::iter::repeat(0x00).take(0x2000));

    Rom::new(&raw).expect("rom should parse")
}

#[test]
fn prg_rom_read_works_after_setting_rom() {
    let rom = build_rom(0xAB);
    let mut bus = Bus::new(rom);

    assert_eq!(bus.mem_read(0x8000), 0xAB);
}


