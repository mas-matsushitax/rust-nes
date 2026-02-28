use super::super::CPU;
use super::helpers::run_program;
use crate::traits::Mem;

#[test]
fn sty_zero_page_stores_y() {
    let mut cpu = CPU::new();
    cpu.register_y = 0x44;

    run_program(&mut cpu, vec![0x84, 0x10, 0x00]);

    assert_eq!(cpu.mem_read(0x0010), 0x44);
}

#[test]
fn sty_zero_page_x_stores_y() {
    let mut cpu = CPU::new();
    cpu.register_y = 0x99;
    cpu.register_x = 0x05;

    run_program(&mut cpu, vec![0x94, 0x10, 0x00]);

    assert_eq!(cpu.mem_read(0x0015), 0x99);
}

#[test]
fn sty_absolute_stores_y() {
    let mut cpu = CPU::new();
    cpu.register_y = 0xAB;

    run_program(&mut cpu, vec![0x8C, 0x00, 0x02, 0x00]);

    assert_eq!(cpu.mem_read(0x0200), 0xAB);
}
