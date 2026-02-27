use crate::enums::CpuFlag;

use super::super::CPU;
use super::helpers::run_program;
use crate::traits::Mem;

#[test]
fn inc_zero_page_increments_memory() {
    let mut cpu = CPU::new();
    cpu.mem_write(0x0010, 0x0F);
    run_program(&mut cpu, vec![0xE6, 0x10, 0x00]);

    assert_eq!(cpu.mem_read(0x0010), 0x10);
    assert!(!cpu.is_set(CpuFlag::Zero));
    assert!(!cpu.is_set(CpuFlag::Negative));
}

#[test]
fn inc_wraps_to_zero_and_sets_zero_flag() {
    let mut cpu = CPU::new();
    cpu.mem_write(0x0010, 0xFF);
    run_program(&mut cpu, vec![0xE6, 0x10, 0x00]);

    assert_eq!(cpu.mem_read(0x0010), 0x00);
    assert!(cpu.is_set(CpuFlag::Zero));
    assert!(!cpu.is_set(CpuFlag::Negative));
}

#[test]
fn inc_sets_negative_flag_when_bit7_becomes_one() {
    let mut cpu = CPU::new();
    cpu.mem_write(0x0010, 0x7F);
    run_program(&mut cpu, vec![0xE6, 0x10, 0x00]);

    assert_eq!(cpu.mem_read(0x0010), 0x80);
    assert!(!cpu.is_set(CpuFlag::Zero));
    assert!(cpu.is_set(CpuFlag::Negative));
}
