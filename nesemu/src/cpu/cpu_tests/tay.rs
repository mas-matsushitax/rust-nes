use crate::enums::CpuFlag;

use super::super::CPU;
use super::helpers::run_program;

#[test]
fn tay_transfers_a_to_y_and_updates_flags() {
    let mut cpu = CPU::new();
    cpu.register_a = 0x01;

    run_program(&mut cpu, vec![0xA8, 0x00]);

    assert_eq!(cpu.register_y, 0x01);
    assert!(!cpu.is_set(CpuFlag::Zero));
    assert!(!cpu.is_set(CpuFlag::Negative));
}

#[test]
fn tay_sets_zero_flag() {
    let mut cpu = CPU::new();
    cpu.register_a = 0x00;

    run_program(&mut cpu, vec![0xA8, 0x00]);

    assert_eq!(cpu.register_y, 0x00);
    assert!(cpu.is_set(CpuFlag::Zero));
    assert!(!cpu.is_set(CpuFlag::Negative));
}

#[test]
fn tay_sets_negative_flag() {
    let mut cpu = CPU::new();
    cpu.register_a = 0x80;

    run_program(&mut cpu, vec![0xA8, 0x00]);

    assert_eq!(cpu.register_y, 0x80);
    assert!(!cpu.is_set(CpuFlag::Zero));
    assert!(cpu.is_set(CpuFlag::Negative));
}
