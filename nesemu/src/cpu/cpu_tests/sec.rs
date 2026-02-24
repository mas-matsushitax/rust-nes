use crate::enums::CpuFlag;

use super::super::CPU;
use super::helpers::run_program;

#[test]
fn sec_sets_carry_flag() {
    let mut cpu = CPU::new();
    cpu.clear_flag(CpuFlag::Carry);

    run_program(&mut cpu, vec![0x38, 0x00]);

    assert!(cpu.is_set(CpuFlag::Carry));
}

#[test]
fn sec_does_not_change_other_flags() {
    let mut cpu = CPU::new();
    cpu.clear_flag(CpuFlag::Carry);
    cpu.set_flag(CpuFlag::Zero);
    cpu.set_flag(CpuFlag::Negative);

    run_program(&mut cpu, vec![0x38, 0x00]);

    assert!(cpu.is_set(CpuFlag::Carry));
    assert!(cpu.is_set(CpuFlag::Zero));
    assert!(cpu.is_set(CpuFlag::Negative));
}
