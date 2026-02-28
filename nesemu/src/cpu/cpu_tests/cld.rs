use crate::enums::CpuFlag;

use super::super::CPU;
use super::helpers::run_program;

#[test]
fn cld_clears_decimal_flag() {
    let mut cpu = CPU::new();
    cpu.set_flag(CpuFlag::Decimal);

    run_program(&mut cpu, vec![0xD8, 0x00]);

    assert!(!cpu.is_set(CpuFlag::Decimal));
}
