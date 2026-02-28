use crate::enums::CpuFlag;

use super::super::CPU;
use super::helpers::run_program;

#[test]
fn sei_sets_interrupt_disable_flag() {
    let mut cpu = CPU::new();
    cpu.clear_flag(CpuFlag::InterruptDisable);

    run_program(&mut cpu, vec![0x78, 0x00]);

    assert!(cpu.is_set(CpuFlag::InterruptDisable));
}
