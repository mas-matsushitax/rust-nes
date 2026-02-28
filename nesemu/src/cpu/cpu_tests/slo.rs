use crate::enums::CpuFlag;
use crate::traits::Mem;

use super::super::CPU;
use super::helpers::run_program;

#[test]
fn slo_zero_page_shifts_and_ors_into_a() {
    let mut cpu = CPU::new();
    cpu.register_a = 0x01;
    cpu.mem_write(0x0010, 0x40);

    run_program(&mut cpu, vec![0x07, 0x10, 0x00]);

    // memory shifted left: 0x40 << 1 = 0x80
    assert_eq!(cpu.mem_read(0x0010), 0x80);
    // A OR M = 0x01 | 0x80 = 0x81
    assert_eq!(cpu.register_a, 0x81);
    assert!(!cpu.is_set(CpuFlag::Carry));
    assert!(!cpu.is_set(CpuFlag::Zero));
    assert!(cpu.is_set(CpuFlag::Negative));
}

#[test]
fn slo_sets_zero_flag_when_result_zero() {
    let mut cpu = CPU::new();
    cpu.register_a = 0x00;
    cpu.mem_write(0x0010, 0x00);

    run_program(&mut cpu, vec![0x07, 0x10, 0x00]);

    assert_eq!(cpu.mem_read(0x0010), 0x00);
    assert_eq!(cpu.register_a, 0x00);
    assert!(!cpu.is_set(CpuFlag::Carry));
    assert!(cpu.is_set(CpuFlag::Zero));
    assert!(!cpu.is_set(CpuFlag::Negative));
}

#[test]
fn slo_sets_carry_from_bit7() {
    let mut cpu = CPU::new();
    cpu.register_a = 0x00;
    cpu.mem_write(0x0010, 0x80);

    run_program(&mut cpu, vec![0x07, 0x10, 0x00]);

    // memory shifted left: 0x80 << 1 = 0x00
    assert_eq!(cpu.mem_read(0x0010), 0x00);
    assert_eq!(cpu.register_a, 0x00);
    assert!(cpu.is_set(CpuFlag::Carry));
    assert!(cpu.is_set(CpuFlag::Zero));
}
