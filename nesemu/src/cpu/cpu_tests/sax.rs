use crate::traits::Mem;

use super::super::CPU;
use super::helpers::run_program;

#[test]
fn sax_zero_page_stores_a_and_x_anded() {
    let mut cpu = CPU::new();
    cpu.register_a = 0b1010_1010;
    cpu.register_x = 0b1100_1100;

    run_program(&mut cpu, vec![0x87, 0x10, 0x00]);

    assert_eq!(cpu.mem_read(0x0010), 0b1000_1000);
}

#[test]
fn sax_zero_page_y_stores_a_and_x_anded() {
    let mut cpu = CPU::new();
    cpu.register_a = 0b1111_0000;
    cpu.register_x = 0b0011_1111;
    cpu.register_y = 0x05;

    run_program(&mut cpu, vec![0x97, 0x10, 0x00]);

    assert_eq!(cpu.mem_read(0x0015), 0b0011_0000);
}

#[test]
fn sax_indirect_x_stores_a_and_x_anded() {
    let mut cpu = CPU::new();
    cpu.register_a = 0xF0;
    cpu.register_x = 0x04;
    cpu.mem_write(0x0024, 0x00);
    cpu.mem_write(0x0025, 0x03);

    run_program(&mut cpu, vec![0x83, 0x20, 0x00]);

    assert_eq!(cpu.mem_read(0x0300), 0x00);
}
