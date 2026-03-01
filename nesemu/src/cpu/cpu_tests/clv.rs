use crate::enums::CpuFlag;

use super::helpers::{new_cpu, run_program};

#[test]
fn clv_clears_overflow_flag() {
    let mut cpu = new_cpu();
    cpu.set_flag(CpuFlag::Overflow);

    run_program(&mut cpu, vec![0xB8, 0x00]);

    assert!(!cpu.is_set(CpuFlag::Overflow));
}



