use crate::enums::CpuFlag;
use crate::traits::Mem;

use super::super::CPU;
use super::helpers::run_program;

#[test]
fn php_pushes_status_with_break_and_unused_bits_set() {
    let mut cpu = CPU::new();
    let base_status = (CpuFlag::Carry as u8) | (CpuFlag::Zero as u8);
    cpu.status = base_status;

    run_program(&mut cpu, vec![0x08, 0x00]);

    let expected = base_status | (CpuFlag::Break as u8) | (CpuFlag::Unused as u8);
    assert_eq!(cpu.mem_read(0x01FD), expected);
}
