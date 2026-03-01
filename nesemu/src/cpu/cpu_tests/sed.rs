use crate::enums::CpuFlag;

use super::helpers::{new_cpu, run_program};

#[test]
fn sed_sets_decimal_flag() {
    let mut cpu = new_cpu();
    cpu.clear_flag(CpuFlag::Decimal);

    run_program(&mut cpu, vec![0xF8, 0x00]);

    assert!(cpu.is_set(CpuFlag::Decimal));
}



