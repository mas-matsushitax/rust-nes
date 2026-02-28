use crate::enums::CpuFlag;

use super::super::CPU;
use super::helpers::run_program;

#[test]
fn tya_transfers_y_to_a_and_updates_flags() {
    let mut cpu = CPU::new();
    cpu.register_y = 0x01;

    run_program(&mut cpu, vec![0x98, 0x00]);

    assert_eq!(cpu.register_a, 0x01);
    assert!(!cpu.is_set(CpuFlag::Zero));
    assert!(!cpu.is_set(CpuFlag::Negative));
}

#[test]
fn tya_sets_zero_flag() {
    let mut cpu = CPU::new();
    cpu.register_y = 0x00;

    run_program(&mut cpu, vec![0x98, 0x00]);

    assert_eq!(cpu.register_a, 0x00);
    assert!(cpu.is_set(CpuFlag::Zero));
    assert!(!cpu.is_set(CpuFlag::Negative));
}

#[test]
fn tya_sets_negative_flag() {
    let mut cpu = CPU::new();
    cpu.register_y = 0x80;

    run_program(&mut cpu, vec![0x98, 0x00]);

    assert_eq!(cpu.register_a, 0x80);
    assert!(!cpu.is_set(CpuFlag::Zero));
    assert!(cpu.is_set(CpuFlag::Negative));
}
