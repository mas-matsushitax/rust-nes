use crate::enums::CpuFlag;

use super::super::CPU;
use super::helpers::run_program;
use crate::traits::Mem;

#[test]
fn lsr_accumulator_shifts_and_sets_carry() {
    let mut cpu = CPU::new();
    run_program(&mut cpu, vec![0xA9, 0x05, 0x4A, 0x00]); // 0b0000_0101 >> 1 = 0b0000_0010

    assert_eq!(cpu.register_a, 0x02);
    assert!(cpu.is_set(CpuFlag::Carry));
    assert!(!cpu.is_set(CpuFlag::Zero));
    assert!(!cpu.is_set(CpuFlag::Negative));
}

#[test]
fn lsr_accumulator_sets_zero_when_result_is_zero() {
    let mut cpu = CPU::new();
    run_program(&mut cpu, vec![0xA9, 0x01, 0x4A, 0x00]); // 0x01 >> 1 = 0x00

    assert_eq!(cpu.register_a, 0x00);
    assert!(cpu.is_set(CpuFlag::Carry));
    assert!(cpu.is_set(CpuFlag::Zero));
    assert!(!cpu.is_set(CpuFlag::Negative));
}

#[test]
fn lsr_zero_page_updates_memory_and_flags() {
    let mut cpu = CPU::new();
    cpu.mem_write(0x0010, 0x80); // bit0=0
    run_program(&mut cpu, vec![0x46, 0x10, 0x00]); // LSR $10

    assert_eq!(cpu.mem_read(0x0010), 0x40);
    assert!(!cpu.is_set(CpuFlag::Carry));
    assert!(!cpu.is_set(CpuFlag::Zero));
    assert!(!cpu.is_set(CpuFlag::Negative));
}
