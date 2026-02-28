use crate::enums::CpuFlag;
use crate::traits::Mem;

use super::super::CPU;
use super::helpers::run_program;

#[test]
fn dcp_zero_page_decrements_and_compares() {
    let mut cpu = CPU::new();
    cpu.register_a = 0x05;
    cpu.mem_write(0x0010, 0x05);

    run_program(&mut cpu, vec![0xC7, 0x10, 0x00]);

    // memory was decremented
    assert_eq!(cpu.mem_read(0x0010), 0x04);
    // compare A(0x05) >= M(0x04) => Carry set, Zero clear, Negative clear
    assert!(cpu.is_set(CpuFlag::Carry));
    assert!(!cpu.is_set(CpuFlag::Zero));
    assert!(!cpu.is_set(CpuFlag::Negative));
}

#[test]
fn dcp_zero_page_sets_zero_and_carry_when_equal() {
    let mut cpu = CPU::new();
    cpu.register_a = 0x03;
    cpu.mem_write(0x0010, 0x04);

    run_program(&mut cpu, vec![0xC7, 0x10, 0x00]);

    // memory was decremented to 0x03
    assert_eq!(cpu.mem_read(0x0010), 0x03);
    // compare A(0x03) == M(0x03) => Carry set, Zero set
    assert!(cpu.is_set(CpuFlag::Carry));
    assert!(cpu.is_set(CpuFlag::Zero));
    assert!(!cpu.is_set(CpuFlag::Negative));
}

#[test]
fn dcp_zero_page_sets_negative_when_a_less_than_m() {
    let mut cpu = CPU::new();
    cpu.register_a = 0x00;
    cpu.mem_write(0x0010, 0x02);

    run_program(&mut cpu, vec![0xC7, 0x10, 0x00]);

    // memory was decremented to 0x01
    assert_eq!(cpu.mem_read(0x0010), 0x01);
    // compare A(0x00) < M(0x01) => Carry clear, Negative set
    assert!(!cpu.is_set(CpuFlag::Carry));
    assert!(!cpu.is_set(CpuFlag::Zero));
    assert!(cpu.is_set(CpuFlag::Negative));
}
