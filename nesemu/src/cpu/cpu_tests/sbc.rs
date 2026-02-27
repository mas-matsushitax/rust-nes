use crate::enums::CpuFlag;

use super::super::CPU;
use super::helpers::run_program;
use crate::traits::Mem;

#[test]
fn sbc_immediate_subtracts_without_borrow() {
    let mut cpu = CPU::new();
    run_program(&mut cpu, vec![0xA9, 0x10, 0x38, 0xE9, 0x01, 0x00]); // SEC; SBC #$01

    assert_eq!(cpu.register_a, 0x0F);
    assert!(cpu.is_set(CpuFlag::Carry));
    assert!(!cpu.is_set(CpuFlag::Overflow));
    assert!(!cpu.is_set(CpuFlag::Zero));
    assert!(!cpu.is_set(CpuFlag::Negative));
}

#[test]
fn sbc_sets_carry_zero_when_result_is_zero() {
    let mut cpu = CPU::new();
    run_program(&mut cpu, vec![0xA9, 0x01, 0x38, 0xE9, 0x01, 0x00]);

    assert_eq!(cpu.register_a, 0x00);
    assert!(cpu.is_set(CpuFlag::Carry));
    assert!(!cpu.is_set(CpuFlag::Overflow));
    assert!(cpu.is_set(CpuFlag::Zero));
    assert!(!cpu.is_set(CpuFlag::Negative));
}

#[test]
fn sbc_sets_negative_and_clears_carry_on_borrow() {
    let mut cpu = CPU::new();
    run_program(&mut cpu, vec![0xA9, 0x00, 0x38, 0xE9, 0x01, 0x00]);

    assert_eq!(cpu.register_a, 0xFF);
    assert!(!cpu.is_set(CpuFlag::Carry));
    assert!(!cpu.is_set(CpuFlag::Overflow));
    assert!(!cpu.is_set(CpuFlag::Zero));
    assert!(cpu.is_set(CpuFlag::Negative));
}

#[test]
fn sbc_sets_overflow_on_signed_overflow() {
    let mut cpu = CPU::new();
    // -128 (0x80) - 1 => +127 (0x7F): 符号付きでオーバーフロー
    run_program(&mut cpu, vec![0xA9, 0x80, 0x38, 0xE9, 0x01, 0x00]);

    assert_eq!(cpu.register_a, 0x7F);
    assert!(cpu.is_set(CpuFlag::Carry));
    assert!(cpu.is_set(CpuFlag::Overflow));
    assert!(!cpu.is_set(CpuFlag::Zero));
    assert!(!cpu.is_set(CpuFlag::Negative));
}

#[test]
fn sbc_zero_page_uses_memory_operand() {
    let mut cpu = CPU::new();
    cpu.mem_write(0x0010, 0x05);
    run_program(&mut cpu, vec![0xA9, 0x0A, 0x38, 0xE5, 0x10, 0x00]);

    assert_eq!(cpu.register_a, 0x05);
    assert!(cpu.is_set(CpuFlag::Carry));
}