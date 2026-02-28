use crate::enums::{AddressingMode, CpuFlag};

use super::super::CPU;
use super::helpers::{attach_rom_with_vectors, write_program, INIT_LOAD_ADDR};
use crate::traits::Mem;

#[test]
fn dec_decrements_memory_value() {
    let mut cpu = CPU::new();
    cpu.program_counter = INIT_LOAD_ADDR + 1;
    cpu.mem_write(INIT_LOAD_ADDR + 1, 0x10); // operand address (zero page)
    cpu.mem_write(0x0010, 0x05);

    cpu.dec(&AddressingMode::ZeroPage);

    assert_eq!(cpu.mem_read(0x0010), 0x04);
}

#[test]
fn dec_sets_zero_and_clears_negative_when_result_is_zero() {
    let mut cpu = CPU::new();
    cpu.program_counter = INIT_LOAD_ADDR + 1;
    cpu.mem_write(INIT_LOAD_ADDR + 1, 0x20);
    cpu.mem_write(0x0020, 0x01);

    cpu.dec(&AddressingMode::ZeroPage);

    assert_eq!(cpu.mem_read(0x0020), 0x00);
    assert!(cpu.is_set(CpuFlag::Zero));
    assert!(!cpu.is_set(CpuFlag::Negative));
}

#[test]
fn dec_wraps_from_00_to_ff_and_sets_negative() {
    let mut cpu = CPU::new();
    cpu.program_counter = INIT_LOAD_ADDR + 1;
    cpu.mem_write(INIT_LOAD_ADDR + 1, 0x30);
    cpu.mem_write(0x0030, 0x00);

    cpu.dec(&AddressingMode::ZeroPage);

    assert_eq!(cpu.mem_read(0x0030), 0xFF);
    assert!(!cpu.is_set(CpuFlag::Zero));
    assert!(cpu.is_set(CpuFlag::Negative));
}

#[test]
fn dec_opcode_in_program_updates_memory() {
    let mut cpu = CPU::new();
    attach_rom_with_vectors(&mut cpu, 0x0000, 0x0000, 0x0000);
    write_program(
        &mut cpu,
        &[
            0xC6, 0x10, // DEC $10
            0x00,       // BRK
        ],
    );
    cpu.mem_write(0x0010, 0x42);
    cpu.run();

    assert_eq!(cpu.mem_read(0x0010), 0x41);
}
