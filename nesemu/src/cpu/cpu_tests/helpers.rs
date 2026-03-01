use super::super::CPU;
use crate::bus::Bus;
use crate::rom::Rom;
use crate::traits::Mem;

pub(super) const INIT_LOAD_ADDR: u16 = 0x0600;

pub(super) fn new_cpu() -> CPU {
    new_cpu_with_vectors(0x0000, 0x0000, 0x0000)
}

pub(super) fn new_cpu_with_vectors(nmi: u16, reset: u16, irq: u16) -> CPU {
    let rom = build_rom_with_vectors(nmi, reset, irq);
    CPU::new(Bus::new(rom))
}

pub(super) fn run_program(cpu: &mut CPU, program: Vec<u8>) {
    write_program(cpu, &program);
    cpu.run();
}

pub(super) fn write_program(cpu: &mut CPU, program: &[u8]) {
    for (offset, byte) in program.iter().enumerate() {
        cpu.mem_write(INIT_LOAD_ADDR + offset as u16, *byte);
    }
    cpu.program_counter = INIT_LOAD_ADDR;
}

fn build_rom_with_vectors(nmi: u16, reset: u16, irq: u16) -> Rom {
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

    let mut prg = vec![0u8; 0x4000];
    // Vectors are at the end of the PRG ROM (0xFFFA-0xFFFF mapped to 0x3FFA-0x3FFF).
    prg[0x3FFA] = (nmi & 0xFF) as u8;
    prg[0x3FFB] = (nmi >> 8) as u8;
    prg[0x3FFC] = (reset & 0xFF) as u8;
    prg[0x3FFD] = (reset >> 8) as u8;
    prg[0x3FFE] = (irq & 0xFF) as u8;
    prg[0x3FFF] = (irq >> 8) as u8;

    let chr = vec![0u8; 0x2000];
    raw.extend_from_slice(&prg);
    raw.extend_from_slice(&chr);

    Rom::new(&raw).expect("rom should parse")
}
