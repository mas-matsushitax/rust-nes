use crate::enums::CpuFlag;

use super::super::CPU;
use super::helpers::run_program;

#[test]
fn dex_decrements_x() {
    let mut cpu = CPU::new();
    cpu.register_x = 0x02;
    run_program(&mut cpu, vec![0xCA, 0x00]);

    assert_eq!(cpu.register_x, 0x01);
    assert!(!cpu.is_set(CpuFlag::Zero));
    assert!(!cpu.is_set(CpuFlag::Negative));
}

#[test]
fn dex_sets_zero_flag_when_result_is_zero() {
    let mut cpu = CPU::new();
    cpu.register_x = 0x01;
    run_program(&mut cpu, vec![0xCA, 0x00]);

    assert_eq!(cpu.register_x, 0x00);
    assert!(cpu.is_set(CpuFlag::Zero));
    assert!(!cpu.is_set(CpuFlag::Negative));
}

#[test]
fn dex_wraps_and_sets_negative_flag() {
    let mut cpu = CPU::new();
    cpu.register_x = 0x00;
    run_program(&mut cpu, vec![0xCA, 0x00]);

    assert_eq!(cpu.register_x, 0xFF);
    assert!(!cpu.is_set(CpuFlag::Zero));
    assert!(cpu.is_set(CpuFlag::Negative));
}
