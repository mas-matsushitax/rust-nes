use crate::enums::CpuFlag;

use super::super::CPU;
use super::helpers::run_program;
use crate::traits::Mem;

#[test]
fn cmp_immediate_sets_zero_and_carry_when_equal() {
    let mut cpu = CPU::new();
    run_program(&mut cpu, vec![0xA9, 0x10, 0xC9, 0x10, 0x00]);

    assert_eq!(cpu.register_a, 0x10);
    assert!(cpu.is_set(CpuFlag::Zero));
    assert!(cpu.is_set(CpuFlag::Carry));
    assert!(!cpu.is_set(CpuFlag::Negative));
}

#[test]
fn cmp_immediate_sets_negative_when_a_is_smaller() {
    let mut cpu = CPU::new();
    run_program(&mut cpu, vec![0xA9, 0x10, 0xC9, 0x20, 0x00]);

    assert_eq!(cpu.register_a, 0x10);
    assert!(!cpu.is_set(CpuFlag::Zero));
    assert!(!cpu.is_set(CpuFlag::Carry));
    assert!(cpu.is_set(CpuFlag::Negative));
}

#[test]
fn cmp_zero_page_sets_carry_when_a_is_greater() {
    let mut cpu = CPU::new();
    cpu.mem_write(0x0010, 0x0F);
    run_program(&mut cpu, vec![0xA9, 0x20, 0xC5, 0x10, 0x00]);

    assert_eq!(cpu.register_a, 0x20);
    assert!(!cpu.is_set(CpuFlag::Zero));
    assert!(cpu.is_set(CpuFlag::Carry));
    assert!(!cpu.is_set(CpuFlag::Negative));
}
