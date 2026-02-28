use super::super::CPU;
use super::helpers::{attach_rom_with_vectors, INIT_LOAD_ADDR};
use crate::traits::Mem;

#[test]
fn stack_pointer_is_initialized_and_reset_to_fd() {
    let mut cpu = CPU::new();
    assert_eq!(cpu.stack_pointer, 0xFD);

    cpu.stack_pointer = 0x80;
    attach_rom_with_vectors(&mut cpu, INIT_LOAD_ADDR, INIT_LOAD_ADDR, INIT_LOAD_ADDR);
    cpu.reset();

    assert_eq!(cpu.stack_pointer, 0xFD);
}

#[test]
fn stack_push_writes_then_decrements_sp() {
    let mut cpu = CPU::new();
    cpu.stack_pointer = 0xFF;

    cpu.stack_push(0xAB);

    assert_eq!(cpu.mem_read(0x01FF), 0xAB);
    assert_eq!(cpu.stack_pointer, 0xFE);
}

#[test]
fn stack_pop_increments_then_reads() {
    let mut cpu = CPU::new();
    cpu.stack_pointer = 0xFE;
    cpu.mem_write(0x01FF, 0xCD);

    let value = cpu.stack_pop();

    assert_eq!(value, 0xCD);
    assert_eq!(cpu.stack_pointer, 0xFF);
}

#[test]
fn stack_push_and_pop_wrap_around() {
    let mut cpu = CPU::new();
    cpu.stack_pointer = 0x00;

    cpu.stack_push(0x11);
    assert_eq!(cpu.mem_read(0x0100), 0x11);
    assert_eq!(cpu.stack_pointer, 0xFF);

    let value = cpu.stack_pop();
    assert_eq!(value, 0x11);
    assert_eq!(cpu.stack_pointer, 0x00);
}

#[test]
fn stack_push_u16_and_pop_u16_round_trip() {
    let mut cpu = CPU::new();
    cpu.stack_pointer = 0xFF;

    cpu.stack_push_u16(0xABCD);

    assert_eq!(cpu.mem_read(0x01FF), 0xAB);
    assert_eq!(cpu.mem_read(0x01FE), 0xCD);
    assert_eq!(cpu.stack_pointer, 0xFD);

    let value = cpu.stack_pop_u16();
    assert_eq!(value, 0xABCD);
    assert_eq!(cpu.stack_pointer, 0xFF);
}
