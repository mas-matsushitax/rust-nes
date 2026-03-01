use crate::enums::CpuFlag;

use super::helpers::{new_cpu, run_program};

#[test]
fn cld_clears_decimal_flag() {
    let mut cpu = new_cpu();
    cpu.set_flag(CpuFlag::Decimal);

    run_program(&mut cpu, vec![0xD8, 0x00]);

    assert!(!cpu.is_set(CpuFlag::Decimal));
}



