use crate::enums::CpuFlag;
use crate::traits::Mem;

use super::super::CPU;
use super::helpers::run_program;

#[test]
fn rol_accumulator_rotates_in_carry() {
    let mut cpu = CPU::new();
    cpu.set_flag(CpuFlag::Carry);
    run_program(&mut cpu, vec![0xA9, 0x40, 0x2A, 0x00]);

    assert_eq!(cpu.register_a, 0x81);
    assert!(!cpu.is_set(CpuFlag::Zero));
    assert!(cpu.is_set(CpuFlag::Negative));
}

#[test]
fn rol_accumulator_sets_carry_from_bit7() {
    let mut cpu = CPU::new();
    cpu.clear_flag(CpuFlag::Carry);
    run_program(&mut cpu, vec![0xA9, 0x80, 0x2A, 0x00]);

    assert_eq!(cpu.register_a, 0x00);
    assert!(cpu.is_set(CpuFlag::Carry));
    assert!(cpu.is_set(CpuFlag::Zero));
    assert!(!cpu.is_set(CpuFlag::Negative));
}

#[test]
fn rol_zero_page_rotates_memory() {
    let mut cpu = CPU::new();
    cpu.set_flag(CpuFlag::Carry);
    cpu.mem_write(0x0010, 0x40);
    run_program(&mut cpu, vec![0x26, 0x10, 0x00]);

    assert_eq!(cpu.mem_read(0x0010), 0x81);
    assert!(!cpu.is_set(CpuFlag::Zero));
    assert!(cpu.is_set(CpuFlag::Negative));
}
