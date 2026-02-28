use crate::enums::CpuFlag;

use super::super::CPU;
use super::helpers::run_program;

#[test]
fn iny_increments_y_and_updates_flags() {
    let mut cpu = CPU::new();
    cpu.register_y = 0x01;

    run_program(&mut cpu, vec![0xC8, 0x00]);

    assert_eq!(cpu.register_y, 0x02);
    assert!(!cpu.is_set(CpuFlag::Zero));
    assert!(!cpu.is_set(CpuFlag::Negative));
}

#[test]
fn iny_sets_zero_flag_on_wrap() {
    let mut cpu = CPU::new();
    cpu.register_y = 0xFF;

    run_program(&mut cpu, vec![0xC8, 0x00]);

    assert_eq!(cpu.register_y, 0x00);
    assert!(cpu.is_set(CpuFlag::Zero));
    assert!(!cpu.is_set(CpuFlag::Negative));
}

#[test]
fn iny_sets_negative_flag() {
    let mut cpu = CPU::new();
    cpu.register_y = 0x7F;

    run_program(&mut cpu, vec![0xC8, 0x00]);

    assert_eq!(cpu.register_y, 0x80);
    assert!(!cpu.is_set(CpuFlag::Zero));
    assert!(cpu.is_set(CpuFlag::Negative));
}
