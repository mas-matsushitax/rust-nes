use crate::enums::AddressingMode;

use super::super::CPU;
use super::helpers::run_program;

#[test]
fn rts_pops_return_address_and_sets_pc_plus_one() {
    let mut cpu = CPU::new();
    cpu.stack_pointer = 0xFB;
    cpu.mem_write(0x01FC, 0x02);
    cpu.mem_write(0x01FD, 0x80);

    cpu.rts(&AddressingMode::Implied);

    assert_eq!(cpu.program_counter, 0x8003);
    assert_eq!(cpu.stack_pointer, 0xFD);
}

#[test]
fn jsr_then_rts_returns_to_next_instruction() {
    let mut cpu = CPU::new();
    run_program(&mut cpu, vec![
        0x20, 0x05, 0x80, // JSR $8005
        0x00,             // BRK (return destination)
        0xEA,             // filler
        0x60,             // RTS at $8005
    ]);

    // BRK fetch increments PC once before break handling.
    assert_eq!(cpu.program_counter, 0x8004);
    assert_eq!(cpu.stack_pointer, 0xFD);
}
