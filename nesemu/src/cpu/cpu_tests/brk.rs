use crate::enums::{AddressingMode, CpuFlag};

use super::super::CPU;
use super::helpers::{attach_rom_with_vectors, write_program, INIT_LOAD_ADDR};
use crate::traits::Mem;

#[test]
fn brk_pushes_pc_and_status_and_loads_irq_vector() {
    let mut cpu = CPU::new();
    cpu.program_counter = INIT_LOAD_ADDR + 1; // opcode fetch 後を想定
    cpu.status = CpuFlag::Zero as u8;
    attach_rom_with_vectors(&mut cpu, 0x0000, 0x0000, 0x1234);

    cpu.brk(&AddressingMode::Implied);

    // return address = PC + 1 = INIT_LOAD_ADDR + 2
    let return_addr = INIT_LOAD_ADDR + 2;
    assert_eq!(cpu.mem_read(0x01FD), (return_addr >> 8) as u8);
    assert_eq!(cpu.mem_read(0x01FC), (return_addr & 0xFF) as u8);

    // pushed status includes original flags + B + U
    let expected_status = CpuFlag::Zero as u8 | CpuFlag::Break as u8 | CpuFlag::Unused as u8;
    assert_eq!(cpu.mem_read(0x01FB), expected_status);
    assert_eq!(cpu.stack_pointer, 0xFA);

    assert_eq!(cpu.program_counter, 0x1234);
    assert!(cpu.is_set(CpuFlag::InterruptDisable));
    assert!(cpu.is_set(CpuFlag::Break));
}

#[test]
fn run_stops_on_brk_and_pc_is_loaded_from_vector() {
    let mut cpu = CPU::new();
    attach_rom_with_vectors(&mut cpu, 0x0000, 0x0000, 0x0900);
    write_program(&mut cpu, &[0x00]);

    cpu.run();

    assert!(cpu.is_set(CpuFlag::Break));
    assert_eq!(cpu.program_counter, 0x0900);
}
