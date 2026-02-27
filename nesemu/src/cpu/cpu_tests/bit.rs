use crate::enums::CpuFlag;

use super::super::CPU;
use super::helpers::run_program;
use crate::traits::Mem;

#[test]
fn bit_zero_page_sets_zero_from_and_result() {
    let mut cpu = CPU::new();
    cpu.mem_write(0x0010, 0b0100_0000);
    run_program(&mut cpu, vec![0xA9, 0b0011_1111, 0x24, 0x10, 0x00]);

    // A & M = 0 なので Zero がセットされる。
    assert!(cpu.is_set(CpuFlag::Zero));
    // V は operand bit6 を反映。
    assert!(cpu.is_set(CpuFlag::Overflow));
    // N は operand bit7 を反映（このケースでは 0）。
    assert!(!cpu.is_set(CpuFlag::Negative));
}

#[test]
fn bit_absolute_sets_negative_and_clears_zero_when_and_nonzero() {
    let mut cpu = CPU::new();
    cpu.mem_write(0x1234, 0b1000_0001);
    run_program(&mut cpu, vec![0xA9, 0b0000_0001, 0x2C, 0x34, 0x12, 0x00]);

    // A & M = 1 なので Zero はクリア。
    assert!(!cpu.is_set(CpuFlag::Zero));
    // operand bit7 = 1 を N が反映。
    assert!(cpu.is_set(CpuFlag::Negative));
    // operand bit6 = 0 を V が反映。
    assert!(!cpu.is_set(CpuFlag::Overflow));
}

#[test]
fn bit_v_and_n_follow_operand_not_and_result() {
    let mut cpu = CPU::new();
    cpu.mem_write(0x0010, 0b1100_0000); // bit7/bit6 は 1
    run_program(&mut cpu, vec![0xA9, 0b0000_0001, 0x24, 0x10, 0x00]);

    // A & M = 0 なので Zero はセットされるが、
    // V/N は AND結果ではなく operand の bit6/bit7 を反映してセットされる。
    assert!(cpu.is_set(CpuFlag::Zero));
    assert!(cpu.is_set(CpuFlag::Overflow));
    assert!(cpu.is_set(CpuFlag::Negative));
}