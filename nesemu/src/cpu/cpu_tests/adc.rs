use crate::enums::CpuFlag;

use super::helpers::{new_cpu, run_program};

#[test]
fn adc_immediate_adds_without_carry_or_overflow() {
    let mut cpu = new_cpu();
    run_program(&mut cpu, vec![0xA9, 0x10, 0x69, 0x05, 0x00]);

    assert_eq!(cpu.register_a, 0x15);
    assert!(!cpu.is_set(CpuFlag::Carry));
    assert!(!cpu.is_set(CpuFlag::Overflow));
    assert!(!cpu.is_set(CpuFlag::Zero));
    assert!(!cpu.is_set(CpuFlag::Negative));
}

#[test]
fn adc_uses_carry_in() {
    let mut cpu = new_cpu();
    cpu.set_flag(CpuFlag::Carry);
    // A=0x00, Carry=1, ADC #$00 => A=0x01
    run_program(&mut cpu, vec![0xA9, 0x00, 0x69, 0x00, 0x00]);

    assert_eq!(cpu.register_a, 0x01);
    assert!(!cpu.is_set(CpuFlag::Carry));
    assert!(!cpu.is_set(CpuFlag::Overflow));
    assert!(!cpu.is_set(CpuFlag::Zero));
}

#[test]
fn adc_sets_carry_on_unsigned_overflow() {
    let mut cpu = new_cpu();
    run_program(&mut cpu, vec![0xA9, 0xFF, 0x69, 0x01, 0x00]);

    assert_eq!(cpu.register_a, 0x00);
    assert!(cpu.is_set(CpuFlag::Carry));
    assert!(!cpu.is_set(CpuFlag::Overflow));
    assert!(cpu.is_set(CpuFlag::Zero));
}

#[test]
fn adc_sets_overflow_on_signed_overflow() {
    let mut cpu = new_cpu();
    // 0x50(+80) + 0x50(+80) = 0xA0(-96) なのでオーバーフロー
    run_program(&mut cpu, vec![0xA9, 0x50, 0x69, 0x50, 0x00]);

    assert_eq!(cpu.register_a, 0xA0);
    assert!(!cpu.is_set(CpuFlag::Carry));
    assert!(cpu.is_set(CpuFlag::Overflow));
    assert!(cpu.is_set(CpuFlag::Negative));
}



