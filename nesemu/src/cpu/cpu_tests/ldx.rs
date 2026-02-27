use crate::enums::CpuFlag;

use super::super::CPU;
use super::helpers::run_program;
use crate::traits::Mem;

#[test]
fn ldx_immediate_loads_x_and_updates_flags() {
    let mut cpu = CPU::new();

    run_program(&mut cpu, vec![0xA2, 0x05, 0x00]);
    assert_eq!(cpu.register_x, 0x05);
    assert!(!cpu.is_set(CpuFlag::Zero));
    assert!(!cpu.is_set(CpuFlag::Negative));

    run_program(&mut cpu, vec![0xA2, 0x00, 0x00]);
    assert_eq!(cpu.register_x, 0x00);
    assert!(cpu.is_set(CpuFlag::Zero));
    assert!(!cpu.is_set(CpuFlag::Negative));

    run_program(&mut cpu, vec![0xA2, 0x80, 0x00]);
    assert_eq!(cpu.register_x, 0x80);
    assert!(!cpu.is_set(CpuFlag::Zero));
    assert!(cpu.is_set(CpuFlag::Negative));
}

#[test]
fn ldx_zero_page_y_loads_from_memory() {
    let mut cpu = CPU::new();
    cpu.register_y = 0x03;
    cpu.mem_write(0x0013, 0x66);

    run_program(&mut cpu, vec![0xB6, 0x10, 0x00]);

    assert_eq!(cpu.register_x, 0x66);
}

#[test]
fn ldx_absolute_y_loads_from_memory() {
    let mut cpu = CPU::new();
    cpu.register_y = 0x04;
    cpu.mem_write(0x2004, 0x77);

    run_program(&mut cpu, vec![0xBE, 0x00, 0x20, 0x00]);

    assert_eq!(cpu.register_x, 0x77);
}
