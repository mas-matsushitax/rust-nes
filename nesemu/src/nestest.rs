#![allow(unused)]

use crate::bus::Bus;
use crate::{cpu::CPU, rom::utils::create_rom_from_file};
use crate::cpu::cpu_trace::trace;

pub fn run() {
    let rom = create_rom_from_file(get_rom_path())
        .unwrap_or_else(|err| panic!("failed to load ROM: {}", err));
    let mut cpu = CPU::new(Bus::new(rom));
    cpu.ignore_brk = true;
    cpu.reset();
    cpu.program_counter = 0xC000;

    cpu.run_with_callback(move |cpu| {
        println!("{}", trace(cpu));
    })
}

fn get_rom_path() -> String {
    let mut path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    path.push("ines_files");
    path.push("nestest.nes");
    path.to_string_lossy().to_string()
}
