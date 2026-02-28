use crate::enums::CpuFlag;
use crate::traits::Mem;

use super::super::CPU;
use super::helpers::run_program;

#[test]
fn asl_accumulator_sets_carry_and_zero() {
    let mut cpu = CPU::new();
    run_program(&mut cpu, vec![0xA9, 0x80, 0x0A, 0x00]);

    assert_eq!(cpu.register_a, 0x00);
    assert!(cpu.is_set(CpuFlag::Carry));
    assert!(cpu.is_set(CpuFlag::Zero));
    assert!(!cpu.is_set(CpuFlag::Negative));
}

#[test]
fn asl_zero_page_sets_negative_without_carry() {
    let mut cpu = CPU::new();
    cpu.mem_write(0x0010, 0x40);
    run_program(&mut cpu, vec![0x06, 0x10, 0x00]);

    assert_eq!(cpu.mem_read(0x0010), 0x80);
    assert!(!cpu.is_set(CpuFlag::Carry));
    assert!(!cpu.is_set(CpuFlag::Zero));
    assert!(cpu.is_set(CpuFlag::Negative));
}

#[test]
fn asl_zero_page_sets_carry_and_zero_on_wrap() {
    let mut cpu = CPU::new();
    cpu.mem_write(0x0010, 0x80);
    run_program(&mut cpu, vec![0x06, 0x10, 0x00]);

    assert_eq!(cpu.mem_read(0x0010), 0x00);
    assert!(cpu.is_set(CpuFlag::Carry));
    assert!(cpu.is_set(CpuFlag::Zero));
    assert!(!cpu.is_set(CpuFlag::Negative));
}
