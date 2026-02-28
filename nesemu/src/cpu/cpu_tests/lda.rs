use crate::enums::CpuFlag;

use super::super::CPU;
use super::helpers::run_program;
use crate::traits::Mem;

#[test]
fn lda_immediate_sets_register_and_flags() {
    let mut cpu = CPU::new();

    run_program(&mut cpu, vec![0xA9, 0x05, 0x00]);
    assert_eq!(cpu.register_a, 0x05);
    assert!(!cpu.is_set(CpuFlag::Zero));
    assert!(!cpu.is_set(CpuFlag::Negative));

    run_program(&mut cpu, vec![0xA9, 0x00, 0x00]);
    assert_eq!(cpu.register_a, 0x00);
    assert!(cpu.is_set(CpuFlag::Zero));
    assert!(!cpu.is_set(CpuFlag::Negative));

    run_program(&mut cpu, vec![0xA9, 0xF0, 0x00]);
    assert_eq!(cpu.register_a, 0xF0);
    assert!(!cpu.is_set(CpuFlag::Zero));
    assert!(cpu.is_set(CpuFlag::Negative));
}

#[test]
fn lda_zero_page_loads_from_memory() {
    let mut cpu = CPU::new();
    cpu.mem_write(0x0010, 0x55);

    run_program(&mut cpu, vec![0xA5, 0x10, 0x00]);

    assert_eq!(cpu.register_a, 0x55);
}

#[test]
fn lda_zero_page_x_loads_from_memory() {
    let mut cpu = CPU::new();
    cpu.register_x = 0x05;
    cpu.mem_write(0x0015, 0x66);

    run_program(&mut cpu, vec![0xB5, 0x10, 0x00]);

    assert_eq!(cpu.register_a, 0x66);
}

#[test]
fn lda_absolute_loads_from_memory() {
    let mut cpu = CPU::new();
    cpu.mem_write(0x1234, 0x77);

    run_program(&mut cpu, vec![0xAD, 0x34, 0x12, 0x00]);

    assert_eq!(cpu.register_a, 0x77);
}

#[test]
fn lda_absolute_x_loads_from_memory() {
    let mut cpu = CPU::new();
    cpu.register_x = 0x03;
    cpu.mem_write(0x0203, 0x88);

    run_program(&mut cpu, vec![0xBD, 0x00, 0x02, 0x00]);

    assert_eq!(cpu.register_a, 0x88);
}

#[test]
fn lda_absolute_y_loads_from_memory() {
    let mut cpu = CPU::new();
    cpu.register_y = 0x04;
    cpu.mem_write(0x0304, 0x99);

    run_program(&mut cpu, vec![0xB9, 0x00, 0x03, 0x00]);

    assert_eq!(cpu.register_a, 0x99);
}

#[test]
fn lda_indirect_x_loads_from_memory() {
    let mut cpu = CPU::new();
    cpu.register_x = 0x04;
    cpu.mem_write(0x0024, 0x34);
    cpu.mem_write(0x0025, 0x12);
    cpu.mem_write(0x1234, 0xAA);

    run_program(&mut cpu, vec![0xA1, 0x20, 0x00]);

    assert_eq!(cpu.register_a, 0xAA);
}

#[test]
fn lda_indirect_y_loads_from_memory() {
    let mut cpu = CPU::new();
    cpu.register_y = 0x03;
    cpu.mem_write(0x0030, 0x00);
    cpu.mem_write(0x0031, 0x02);
    cpu.mem_write(0x0203, 0xBB);

    run_program(&mut cpu, vec![0xB1, 0x30, 0x00]);

    assert_eq!(cpu.register_a, 0xBB);
}
