use crate::enums::CpuFlag;
use crate::traits::Mem;

use super::super::CPU;
use super::helpers::run_program;

#[test]
fn rra_zero_page_rotates_and_adds() {
    let mut cpu = CPU::new();
    cpu.set_flag(CpuFlag::Carry);
    cpu.register_a = 0x10;
    cpu.mem_write(0x0010, 0x40);

    run_program(&mut cpu, vec![0x67, 0x10, 0x00]);

    // memory: 0x40 ROR with carry-in => 0xA0
    assert_eq!(cpu.mem_read(0x0010), 0xA0);
    // carry is updated by ROR (bit0 was 0), so A = 0x10 + 0xA0 + 0 = 0xB0
    assert_eq!(cpu.register_a, 0xB0);
    assert!(cpu.is_set(CpuFlag::Negative));
    assert!(!cpu.is_set(CpuFlag::Zero));
}

#[test]
fn rra_sets_carry_when_overflow_bit7() {
    let mut cpu = CPU::new();
    cpu.set_flag(CpuFlag::Carry);
    cpu.register_a = 0xFF;
    cpu.mem_write(0x0010, 0x01);

    run_program(&mut cpu, vec![0x67, 0x10, 0x00]);

    // memory: 0x01 ROR with carry-in => 0x80
    assert_eq!(cpu.mem_read(0x0010), 0x80);
    // A = 0xFF + 0x80 + 1 = 0x80 (carry out)
    assert_eq!(cpu.register_a, 0x80);
    assert!(cpu.is_set(CpuFlag::Carry));
}
