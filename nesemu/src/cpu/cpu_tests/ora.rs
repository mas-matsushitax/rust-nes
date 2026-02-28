use crate::enums::CpuFlag;
use crate::traits::Mem;

use super::super::CPU;
use super::helpers::run_program;

#[test]
fn ora_immediate_updates_a_and_flags() {
    let mut cpu = CPU::new();
    run_program(&mut cpu, vec![0xA9, 0b0000_1100, 0x09, 0b0011_0000, 0x00]);

    assert_eq!(cpu.register_a, 0b0011_1100);
    assert!(!cpu.is_set(CpuFlag::Zero));
    assert!(!cpu.is_set(CpuFlag::Negative));
}

#[test]
fn ora_zero_page_can_set_zero_flag() {
    let mut cpu = CPU::new();
    cpu.mem_write(0x0010, 0x00);
    run_program(&mut cpu, vec![0xA9, 0x00, 0x05, 0x10, 0x00]);

    assert_eq!(cpu.register_a, 0x00);
    assert!(cpu.is_set(CpuFlag::Zero));
    assert!(!cpu.is_set(CpuFlag::Negative));
}

#[test]
fn ora_absolute_x_can_set_negative_flag() {
    let mut cpu = CPU::new();
    cpu.register_x = 0x03;
    cpu.mem_write(0x0203, 0x80);
    run_program(&mut cpu, vec![0xA9, 0x01, 0x1D, 0x00, 0x02, 0x00]);

    assert_eq!(cpu.register_a, 0x81);
    assert!(!cpu.is_set(CpuFlag::Zero));
    assert!(cpu.is_set(CpuFlag::Negative));
}
