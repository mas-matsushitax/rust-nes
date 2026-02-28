use crate::enums::{AddressingMode, CpuFlag};

use super::super::CPU;
use super::helpers::run_program;
use crate::traits::Mem;
use super::helpers::INIT_LOAD_ADDR;

#[test]
fn bpl_taken_sets_pc_to_target_minus_one_for_call_increment() {
    let mut cpu = CPU::new();
    cpu.clear_flag(CpuFlag::Negative);
    cpu.program_counter = INIT_LOAD_ADDR + 1;
    cpu.mem_write(INIT_LOAD_ADDR + 1, 0x02); // relative +2

    cpu.bpl(&AddressingMode::Relative);

    assert_eq!(cpu.program_counter, INIT_LOAD_ADDR + 3);
}

#[test]
fn bpl_not_taken_keeps_program_counter() {
    let mut cpu = CPU::new();
    cpu.set_flag(CpuFlag::Negative);
    cpu.program_counter = INIT_LOAD_ADDR + 1;
    cpu.mem_write(INIT_LOAD_ADDR + 1, 0x20);

    cpu.bpl(&AddressingMode::Relative);

    assert_eq!(cpu.program_counter, INIT_LOAD_ADDR + 1);
}

#[test]
fn bpl_in_program_skips_instruction_when_negative_is_clear() {
    let mut cpu = CPU::new();
    run_program(
        &mut cpu,
        vec![
            0xA9, 0x01, // LDA #$01 -> Negative clear
            0x10, 0x02, // BPL +2 (skip next LDA)
            0xA9, 0x05, // skipped
            0xA9, 0x02, // taken
            0x00,       // BRK
        ],
    );

    assert_eq!(cpu.register_a, 0x02);
}
