use crate::enums::CpuFlag;

use super::super::CPU;
use super::helpers::run_program;
use crate::traits::Mem;

#[test]
fn cpy_immediate_sets_zero_and_carry_when_equal() {
    let mut cpu = CPU::new();
    cpu.register_y = 0x10;
    run_program(&mut cpu, vec![0xC0, 0x10, 0x00]);

    assert!(cpu.is_set(CpuFlag::Zero));
    assert!(cpu.is_set(CpuFlag::Carry));
    assert!(!cpu.is_set(CpuFlag::Negative));
}

#[test]
fn cpy_zero_page_sets_negative_when_y_is_smaller() {
    let mut cpu = CPU::new();
    cpu.register_y = 0x10;
    cpu.mem_write(0x0010, 0x20);
    run_program(&mut cpu, vec![0xC4, 0x10, 0x00]);

    assert!(!cpu.is_set(CpuFlag::Zero));
    assert!(!cpu.is_set(CpuFlag::Carry));
    assert!(cpu.is_set(CpuFlag::Negative));
}

#[test]
fn cpy_absolute_sets_carry_when_y_is_greater() {
    let mut cpu = CPU::new();
    cpu.register_y = 0x30;
    cpu.mem_write(0x1234, 0x10);
    run_program(&mut cpu, vec![0xCC, 0x34, 0x12, 0x00]);

    assert!(!cpu.is_set(CpuFlag::Zero));
    assert!(cpu.is_set(CpuFlag::Carry));
    assert!(!cpu.is_set(CpuFlag::Negative));
}
