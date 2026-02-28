use super::super::CPU;
use super::helpers::run_program;
use crate::traits::Mem;

#[test]
fn sta_zero_page_stores_a() {
    let mut cpu = CPU::new();
    cpu.register_a = 0x44;

    run_program(&mut cpu, vec![0x85, 0x10, 0x00]);

    assert_eq!(cpu.mem_read(0x0010), 0x44);
}

#[test]
fn sta_zero_page_x_stores_a() {
    let mut cpu = CPU::new();
    cpu.register_a = 0x99;
    cpu.register_x = 0x05;

    run_program(&mut cpu, vec![0x95, 0x10, 0x00]);

    assert_eq!(cpu.mem_read(0x0015), 0x99);
}

#[test]
fn sta_absolute_stores_a() {
    let mut cpu = CPU::new();
    cpu.register_a = 0xAB;

    run_program(&mut cpu, vec![0x8D, 0x00, 0x02, 0x00]);

    assert_eq!(cpu.mem_read(0x0200), 0xAB);
}

#[test]
fn sta_absolute_x_stores_a() {
    let mut cpu = CPU::new();
    cpu.register_a = 0xCD;
    cpu.register_x = 0x01;

    run_program(&mut cpu, vec![0x9D, 0x00, 0x02, 0x00]);

    assert_eq!(cpu.mem_read(0x0201), 0xCD);
}

#[test]
fn sta_absolute_y_stores_a() {
    let mut cpu = CPU::new();
    cpu.register_a = 0xEF;
    cpu.register_y = 0x02;

    run_program(&mut cpu, vec![0x99, 0x00, 0x02, 0x00]);

    assert_eq!(cpu.mem_read(0x0202), 0xEF);
}

#[test]
fn sta_indirect_x_stores_a() {
    let mut cpu = CPU::new();
    cpu.register_a = 0x12;
    cpu.register_x = 0x04;
    cpu.mem_write(0x0024, 0x00);
    cpu.mem_write(0x0025, 0x03);

    run_program(&mut cpu, vec![0x81, 0x20, 0x00]);

    assert_eq!(cpu.mem_read(0x0300), 0x12);
}

#[test]
fn sta_indirect_y_stores_a() {
    let mut cpu = CPU::new();
    cpu.register_a = 0x34;
    cpu.register_y = 0x03;
    cpu.mem_write(0x0020, 0x00);
    cpu.mem_write(0x0021, 0x03);

    run_program(&mut cpu, vec![0x91, 0x20, 0x00]);

    assert_eq!(cpu.mem_read(0x0303), 0x34);
}
