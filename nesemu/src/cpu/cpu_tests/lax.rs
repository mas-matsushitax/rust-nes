use crate::enums::CpuFlag;
use crate::traits::Mem;

use super::super::CPU;
use super::helpers::run_program;

#[test]
fn lax_zero_page_loads_a_and_x_and_sets_flags() {
    let mut cpu = CPU::new();
    cpu.mem_write(0x0010, 0x80);

    run_program(&mut cpu, vec![0xA7, 0x10, 0x00]);

    assert_eq!(cpu.register_a, 0x80);
    assert_eq!(cpu.register_x, 0x80);
    assert!(!cpu.is_set(CpuFlag::Zero));
    assert!(cpu.is_set(CpuFlag::Negative));
}

#[test]
fn lax_absolute_y_can_set_zero_flag() {
    let mut cpu = CPU::new();
    cpu.register_y = 0x01;
    cpu.mem_write(0x0201, 0x00);

    run_program(&mut cpu, vec![0xBF, 0x00, 0x02, 0x00]);

    assert_eq!(cpu.register_a, 0x00);
    assert_eq!(cpu.register_x, 0x00);
    assert!(cpu.is_set(CpuFlag::Zero));
    assert!(!cpu.is_set(CpuFlag::Negative));
}

#[test]
fn lax_indirect_x_loads_a_and_x() {
    let mut cpu = CPU::new();
    cpu.register_x = 0x04;
    cpu.mem_write(0x0024, 0x00);
    cpu.mem_write(0x0025, 0x03);
    cpu.mem_write(0x0300, 0x77);

    run_program(&mut cpu, vec![0xA3, 0x20, 0x00]);

    assert_eq!(cpu.register_a, 0x77);
    assert_eq!(cpu.register_x, 0x77);
}
