use std::path::PathBuf;

use crate::rom::utils::create_rom_from_file;

fn test_file(name: &str) -> PathBuf {
    let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    path.push("ines_files");
    path.push(name);
    path
}

#[test]
fn create_rom_from_file_parses_rom() {
    let path = test_file("test_ok.nes");
    let rom = create_rom_from_file(path).expect("rom should parse");

    assert_eq!(rom.prg_rom.len(), 0x4000);
    assert_eq!(rom.chr_rom.len(), 0x2000);
    assert_eq!(rom.prg_rom[0], 0xAA);
    assert_eq!(rom.chr_rom[0], 0xBB);
}

#[test]
fn create_rom_from_file_rejects_invalid_header() {
    let path = test_file("test_bad_magic.nes");
    let err = match create_rom_from_file(path) {
        Ok(_) => panic!("expected error, got Ok"),
        Err(err) => err,
    };
    assert_eq!(err, "File is not in iNES file format");
}
