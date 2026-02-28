use crate::enums::CpuFlag;

use super::super::CPU;
use super::helpers::run_program;

#[test]
fn inx_increments_x() {
    let mut cpu = CPU::new();
    run_program(&mut cpu, vec![0xE8, 0x00]);

    assert_eq!(cpu.register_x, 1);
    assert!(!cpu.is_set(CpuFlag::Zero));
    assert!(!cpu.is_set(CpuFlag::Negative));
}

#[test]
fn inx_wraps_and_sets_zero_flag() {
    let mut cpu = CPU::new();
    cpu.register_x = 0xFF;
    run_program(&mut cpu, vec![0xE8, 0x00]);

    assert_eq!(cpu.register_x, 0x00);
    assert!(cpu.is_set(CpuFlag::Zero));
    assert!(!cpu.is_set(CpuFlag::Negative));
}

#[test]
fn inx_sets_negative_flag() {
    let mut cpu = CPU::new();
    cpu.register_x = 0x7F;
    run_program(&mut cpu, vec![0xE8, 0x00]);

    assert_eq!(cpu.register_x, 0x80);
    assert!(!cpu.is_set(CpuFlag::Zero));
    assert!(cpu.is_set(CpuFlag::Negative));
}
