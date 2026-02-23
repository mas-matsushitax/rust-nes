use crate::enums::CpuFlag;

use super::super::CPU;
use super::helpers::run_program;

#[test]
fn txa_copies_x_to_a() {
    let mut cpu = CPU::new();
    cpu.register_x = 0x2A;
    run_program(&mut cpu, vec![0x8A, 0x00]);

    assert_eq!(cpu.register_a, 0x2A);
    assert!(!cpu.is_set(CpuFlag::Zero));
    assert!(!cpu.is_set(CpuFlag::Negative));
}

#[test]
fn txa_sets_zero_flag_when_x_is_zero() {
    let mut cpu = CPU::new();
    cpu.register_x = 0x00;
    run_program(&mut cpu, vec![0x8A, 0x00]);

    assert_eq!(cpu.register_a, 0x00);
    assert!(cpu.is_set(CpuFlag::Zero));
    assert!(!cpu.is_set(CpuFlag::Negative));
}

#[test]
fn txa_sets_negative_flag_when_bit7_is_set() {
    let mut cpu = CPU::new();
    cpu.register_x = 0x80;
    run_program(&mut cpu, vec![0x8A, 0x00]);

    assert_eq!(cpu.register_a, 0x80);
    assert!(!cpu.is_set(CpuFlag::Zero));
    assert!(cpu.is_set(CpuFlag::Negative));
}
