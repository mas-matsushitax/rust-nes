use crate::enums::CpuFlag;
use crate::traits::Mem;

use super::super::CPU;
use super::helpers::run_program;

#[test]
fn isb_zero_page_increments_and_subtracts() {
    let mut cpu = CPU::new();
    cpu.register_a = 0x50;
    cpu.set_flag(CpuFlag::Carry); // no borrow
    cpu.mem_write(0x0010, 0x10);

    run_program(&mut cpu, vec![0xE7, 0x10, 0x00]);

    // memory incremented
    assert_eq!(cpu.mem_read(0x0010), 0x11);
    // A = 0x50 - 0x11 = 0x3F
    assert_eq!(cpu.register_a, 0x3F);
    assert!(cpu.is_set(CpuFlag::Carry));
    assert!(!cpu.is_set(CpuFlag::Zero));
    assert!(!cpu.is_set(CpuFlag::Negative));
}

#[test]
fn isb_zero_page_sets_zero_flag() {
    let mut cpu = CPU::new();
    cpu.register_a = 0x01;
    cpu.set_flag(CpuFlag::Carry);
    cpu.mem_write(0x0010, 0x00);

    run_program(&mut cpu, vec![0xE7, 0x10, 0x00]);

    // memory incremented to 0x01, A = 0x01 - 0x01 = 0x00
    assert_eq!(cpu.mem_read(0x0010), 0x01);
    assert_eq!(cpu.register_a, 0x00);
    assert!(cpu.is_set(CpuFlag::Zero));
    assert!(cpu.is_set(CpuFlag::Carry));
}

#[test]
fn isb_zero_page_sets_negative_flag() {
    let mut cpu = CPU::new();
    cpu.register_a = 0x00;
    cpu.set_flag(CpuFlag::Carry);
    cpu.mem_write(0x0010, 0x7F);

    run_program(&mut cpu, vec![0xE7, 0x10, 0x00]);

    // memory incremented to 0x80, A = 0x00 - 0x80 = 0x80 (negative)
    assert_eq!(cpu.mem_read(0x0010), 0x80);
    assert_eq!(cpu.register_a, 0x80);
    assert!(!cpu.is_set(CpuFlag::Zero));
    assert!(cpu.is_set(CpuFlag::Negative));
}
