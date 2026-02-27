use crate::enums::AddressingMode;

use super::super::CPU;
use super::helpers::run_program;
use crate::traits::Mem;

#[test]
fn jmp_absolute_sets_pc_to_target_minus_two_for_call_increment() {
    let mut cpu = CPU::new();
    cpu.program_counter = 0x8001;
    cpu.mem_write(0x8001, 0x34);
    cpu.mem_write(0x8002, 0x12);

    cpu.jmp(&AddressingMode::Absolute);

    assert_eq!(cpu.program_counter, 0x1232);
}

#[test]
fn jmp_indirect_sets_pc_to_target_minus_two_for_call_increment() {
    let mut cpu = CPU::new();
    cpu.program_counter = 0x8001;
    cpu.mem_write(0x8001, 0x00);
    cpu.mem_write(0x8002, 0x20); // pointer = 0x2000
    cpu.mem_write(0x2000, 0x78);
    cpu.mem_write(0x2001, 0x56); // target = 0x5678

    cpu.jmp(&AddressingMode::Indirect);

    assert_eq!(cpu.program_counter, 0x5676);
}

#[test]
fn jmp_indirect_emulates_6502_page_boundary_bug() {
    let mut cpu = CPU::new();
    cpu.program_counter = 0x8001;
    cpu.mem_write(0x8001, 0xFF);
    cpu.mem_write(0x8002, 0x12); // pointer = 0x12FF

    cpu.mem_write(0x12FF, 0x34); // lo
    cpu.mem_write(0x1200, 0x56); // hi used by bug
    cpu.mem_write(0x1300, 0x78); // hi if bug not emulated (must be ignored)

    cpu.jmp(&AddressingMode::Indirect);

    assert_eq!(cpu.program_counter, 0x5632);
}

#[test]
fn jmp_in_program_skips_next_instruction() {
    let mut cpu = CPU::new();
    run_program(
        &mut cpu,
        vec![
            0x4C, 0x05, 0x80, // JMP $8005
            0xA9, 0x01,       // skipped
            0xA9, 0x02,       // target
            0x00,             // BRK
        ],
    );

    assert_eq!(cpu.register_a, 0x02);
}
