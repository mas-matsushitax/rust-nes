use super::super::CPU;
use super::helpers::run_program;
use crate::traits::Mem;

#[test]
fn stx_zero_page_stores_x() {
    let mut cpu = CPU::new();
    cpu.register_x = 0x44;

    run_program(&mut cpu, vec![0x86, 0x10, 0x00]);

    assert_eq!(cpu.mem_read(0x0010), 0x44);
}

#[test]
fn stx_zero_page_y_stores_x() {
    let mut cpu = CPU::new();
    cpu.register_x = 0x99;
    cpu.register_y = 0x05;

    run_program(&mut cpu, vec![0x96, 0x10, 0x00]);

    assert_eq!(cpu.mem_read(0x0015), 0x99);
}

#[test]
fn stx_absolute_stores_x() {
    let mut cpu = CPU::new();
    cpu.register_x = 0xAB;

    run_program(&mut cpu, vec![0x8E, 0x00, 0x02, 0x00]);

    assert_eq!(cpu.mem_read(0x0200), 0xAB);
}
