use crate::enums::CpuFlag;
use crate::traits::Mem;

use super::super::CPU;
use super::helpers::run_program;

#[test]
fn sre_zero_page_shifts_and_xors_into_a() {
    let mut cpu = CPU::new();
    cpu.register_a = 0xFF;
    cpu.mem_write(0x0010, 0x02);

    run_program(&mut cpu, vec![0x47, 0x10, 0x00]);

    // memory shifted right: 0x02 >> 1 = 0x01
    assert_eq!(cpu.mem_read(0x0010), 0x01);
    // A EOR M = 0xFF ^ 0x01 = 0xFE
    assert_eq!(cpu.register_a, 0xFE);
    assert!(!cpu.is_set(CpuFlag::Zero));
    assert!(cpu.is_set(CpuFlag::Negative));
    assert!(!cpu.is_set(CpuFlag::Carry));
}

#[test]
fn sre_sets_zero_flag_when_result_zero() {
    let mut cpu = CPU::new();
    cpu.register_a = 0x01;
    cpu.mem_write(0x0010, 0x02);

    run_program(&mut cpu, vec![0x47, 0x10, 0x00]);

    // memory shifted right: 0x02 >> 1 = 0x01
    assert_eq!(cpu.mem_read(0x0010), 0x01);
    // A EOR M = 0x01 ^ 0x01 = 0x00
    assert_eq!(cpu.register_a, 0x00);
    assert!(cpu.is_set(CpuFlag::Zero));
    assert!(!cpu.is_set(CpuFlag::Negative));
}

#[test]
fn sre_sets_carry_from_bit0() {
    let mut cpu = CPU::new();
    cpu.register_a = 0x00;
    cpu.mem_write(0x0010, 0x01);

    run_program(&mut cpu, vec![0x47, 0x10, 0x00]);

    // memory shifted right: 0x01 >> 1 = 0x00, carry set
    assert_eq!(cpu.mem_read(0x0010), 0x00);
    assert!(cpu.is_set(CpuFlag::Carry));
}
