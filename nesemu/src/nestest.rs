use crate::{cpu::CPU, rom::utils::create_rom_from_file};

pub fn run() {
    let mut cpu = CPU::new();
    cpu.ignore_brk = true;
    let rom = create_rom_from_file(get_rom_path())
        .unwrap_or_else(|err| panic!("failed to load ROM: {}", err));
    cpu.bus.set_rom(rom);
    cpu.reset();

    cpu.run_with_callback(|_| {});
}

fn get_rom_path() -> String {
    let mut path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    path.push("ines_files");
    path.push("nestest.nes");
    path.to_string_lossy().to_string()
}