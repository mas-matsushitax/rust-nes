use crate::enums::CpuFlag;

use super::helpers::{new_cpu, run_program};

#[test]
fn sei_sets_interrupt_disable_flag() {
    let mut cpu = new_cpu();
    cpu.clear_flag(CpuFlag::InterruptDisable);

    run_program(&mut cpu, vec![0x78, 0x00]);

    assert!(cpu.is_set(CpuFlag::InterruptDisable));
}



