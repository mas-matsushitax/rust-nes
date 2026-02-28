use crate::enums::CpuFlag;
use crate::traits::Mem;

use super::super::CPU;
use super::helpers::run_program;

#[test]
fn rla_zero_page_rotates_and_ands() {
    let mut cpu = CPU::new();
    cpu.set_flag(CpuFlag::Carry);
    cpu.register_a = 0xFF;
    cpu.mem_write(0x0010, 0x40);

    run_program(&mut cpu, vec![0x27, 0x10, 0x00]);

    // memory: 0x40 << 1 with carry-in => 0x81
    assert_eq!(cpu.mem_read(0x0010), 0x81);
    // A = 0xFF & 0x81 = 0x81
    assert_eq!(cpu.register_a, 0x81);
    assert!(cpu.is_set(CpuFlag::Negative));
    assert!(!cpu.is_set(CpuFlag::Zero));
}

#[test]
fn rla_sets_carry_from_bit7() {
    let mut cpu = CPU::new();
    cpu.clear_flag(CpuFlag::Carry);
    cpu.register_a = 0x01;
    cpu.mem_write(0x0010, 0x80);

    run_program(&mut cpu, vec![0x27, 0x10, 0x00]);

    // memory: 0x80 << 1 => 0x00, carry set
    assert_eq!(cpu.mem_read(0x0010), 0x00);
    assert!(cpu.is_set(CpuFlag::Carry));
    assert!(cpu.is_set(CpuFlag::Zero));
    assert!(!cpu.is_set(CpuFlag::Negative));
}
