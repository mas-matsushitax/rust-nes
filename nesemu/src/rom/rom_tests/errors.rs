use crate::rom::Rom;

use super::helpers::build_rom;

#[test]
fn rejects_invalid_header() {
    let mut raw = build_rom(1, 1, 0, 0, 0, 0, false);
    raw[0] = 0x00;

    let err = match Rom::new(&raw) {
        Ok(_) => panic!("expected error, got Ok"),
        Err(err) => err,
    };
    assert_eq!(err, "File is not in iNES file format");
}

#[test]
fn rejects_nes2_format() {
    let flags7 = 0b0000_1000; // ines_ver = 0b10
    let raw = build_rom(1, 1, 0, flags7, 0, 0, false);

    let err = match Rom::new(&raw) {
        Ok(_) => panic!("expected error, got Ok"),
        Err(err) => err,
    };
    assert_eq!(err, "NES2.0 format is not supported");
}
