use crate::enums::CpuFlag;

use super::super::CPU;
use super::helpers::run_program;
use crate::traits::Mem;

#[test]
fn ldy_immediate_loads_y_and_updates_flags() {
    let mut cpu = CPU::new();

    run_program(&mut cpu, vec![0xA0, 0x05, 0x00]);
    assert_eq!(cpu.register_y, 0x05);
    assert!(!cpu.is_set(CpuFlag::Zero));
    assert!(!cpu.is_set(CpuFlag::Negative));

    run_program(&mut cpu, vec![0xA0, 0x00, 0x00]);
    assert_eq!(cpu.register_y, 0x00);
    assert!(cpu.is_set(CpuFlag::Zero));
    assert!(!cpu.is_set(CpuFlag::Negative));

    run_program(&mut cpu, vec![0xA0, 0x80, 0x00]);
    assert_eq!(cpu.register_y, 0x80);
    assert!(!cpu.is_set(CpuFlag::Zero));
    assert!(cpu.is_set(CpuFlag::Negative));
}

#[test]
fn ldy_zero_page_x_loads_from_memory() {
    let mut cpu = CPU::new();
    cpu.register_x = 0x03;
    cpu.mem_write(0x0013, 0x66);

    run_program(&mut cpu, vec![0xB4, 0x10, 0x00]);

    assert_eq!(cpu.register_y, 0x66);
}

#[test]
fn ldy_absolute_x_loads_from_memory() {
    let mut cpu = CPU::new();
    cpu.register_x = 0x04;
    cpu.mem_write(0x2004, 0x77);

    run_program(&mut cpu, vec![0xBC, 0x00, 0x20, 0x00]);

    assert_eq!(cpu.register_y, 0x77);
}
