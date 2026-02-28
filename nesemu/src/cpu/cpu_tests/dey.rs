use crate::enums::CpuFlag;

use super::super::CPU;
use super::helpers::run_program;

#[test]
fn dey_decrements_y_and_updates_flags() {
    let mut cpu = CPU::new();
    cpu.register_y = 0x02;

    run_program(&mut cpu, vec![0x88, 0x00]);

    assert_eq!(cpu.register_y, 0x01);
    assert!(!cpu.is_set(CpuFlag::Zero));
    assert!(!cpu.is_set(CpuFlag::Negative));
}

#[test]
fn dey_sets_negative_flag_on_wrap() {
    let mut cpu = CPU::new();
    cpu.register_y = 0x00;

    run_program(&mut cpu, vec![0x88, 0x00]);

    assert_eq!(cpu.register_y, 0xFF);
    assert!(!cpu.is_set(CpuFlag::Zero));
    assert!(cpu.is_set(CpuFlag::Negative));
}

#[test]
fn dey_sets_zero_flag() {
    let mut cpu = CPU::new();
    cpu.register_y = 0x01;

    run_program(&mut cpu, vec![0x88, 0x00]);

    assert_eq!(cpu.register_y, 0x00);
    assert!(cpu.is_set(CpuFlag::Zero));
    assert!(!cpu.is_set(CpuFlag::Negative));
}
