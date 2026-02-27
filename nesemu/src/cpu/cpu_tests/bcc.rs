use crate::enums::{AddressingMode, CpuFlag};

use super::super::CPU;
use super::helpers::run_program;
use crate::traits::Mem;

#[test]
fn bcc_taken_sets_pc_to_target_minus_one_for_call_increment() {
    let mut cpu = CPU::new();
    cpu.clear_flag(CpuFlag::Carry);
    cpu.program_counter = 0x8001;
    cpu.mem_write(0x8001, 0x02); // relative +2

    cpu.bcc(&AddressingMode::Relative);

    // target = 0x8004, but call() later adds +1 so bcc stores target-1.
    assert_eq!(cpu.program_counter, 0x8003);
}

#[test]
fn bcc_not_taken_keeps_program_counter() {
    let mut cpu = CPU::new();
    cpu.set_flag(CpuFlag::Carry);
    cpu.program_counter = 0x8001;
    cpu.mem_write(0x8001, 0x20);

    cpu.bcc(&AddressingMode::Relative);

    assert_eq!(cpu.program_counter, 0x8001);
}

#[test]
fn bcc_in_program_skips_instruction_when_carry_is_clear() {
    let mut cpu = CPU::new();
    cpu.clear_flag(CpuFlag::Carry);
    run_program(
        &mut cpu,
        vec![
            0xA9, 0x00, // LDA #$00
            0x90, 0x02, // BCC +2 (skip next LDA)
            0xA9, 0x01, // skipped
            0xA9, 0x02, // taken
            0x00,       // BRK
        ],
    );

    assert_eq!(cpu.register_a, 0x02);
}
