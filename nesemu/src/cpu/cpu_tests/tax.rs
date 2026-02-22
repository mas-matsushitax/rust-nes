use crate::enums::CpuFlag;

use super::super::CPU;
use super::helpers::run_program;

#[test]
fn tax_moves_a_to_x() {
    let mut cpu = CPU::new();
    run_program(&mut cpu, vec![0xA9, 0x0A, 0xAA, 0x00]);

    assert_eq!(cpu.register_a, 0x0A);
    assert_eq!(cpu.register_x, 0x0A);
    assert!(!cpu.is_set(CpuFlag::Zero));
    assert!(!cpu.is_set(CpuFlag::Negative));
}

#[test]
fn tax_sets_zero_flag() {
    let mut cpu = CPU::new();
    run_program(&mut cpu, vec![0xA9, 0x00, 0xAA, 0x00]);

    assert_eq!(cpu.register_x, 0x00);
    assert!(cpu.is_set(CpuFlag::Zero));
    assert!(!cpu.is_set(CpuFlag::Negative));
}

#[test]
fn tax_sets_negative_flag() {
    let mut cpu = CPU::new();
    run_program(&mut cpu, vec![0xA9, 0x80, 0xAA, 0x00]);

    assert_eq!(cpu.register_x, 0x80);
    assert!(!cpu.is_set(CpuFlag::Zero));
    assert!(cpu.is_set(CpuFlag::Negative));
}
