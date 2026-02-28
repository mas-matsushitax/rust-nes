use crate::enums::CpuFlag;
use crate::traits::Mem;

use super::super::CPU;
use super::helpers::run_program;

#[test]
fn pla_pulls_value_to_a_and_sets_zero_flag() {
    let mut cpu = CPU::new();
    cpu.stack_pointer = 0xFC;
    cpu.mem_write(0x01FD, 0x00);

    run_program(&mut cpu, vec![0x68, 0x00]);

    assert_eq!(cpu.register_a, 0x00);
    assert!(cpu.is_set(CpuFlag::Zero));
    assert!(!cpu.is_set(CpuFlag::Negative));
}

#[test]
fn pla_pulls_value_to_a_and_sets_negative_flag() {
    let mut cpu = CPU::new();
    cpu.stack_pointer = 0xFC;
    cpu.mem_write(0x01FD, 0x80);

    run_program(&mut cpu, vec![0x68, 0x00]);

    assert_eq!(cpu.register_a, 0x80);
    assert!(!cpu.is_set(CpuFlag::Zero));
    assert!(cpu.is_set(CpuFlag::Negative));
}
