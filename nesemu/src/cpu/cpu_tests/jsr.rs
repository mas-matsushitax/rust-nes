use crate::enums::AddressingMode;

use super::super::CPU;
use crate::traits::Mem;
use super::helpers::INIT_LOAD_ADDR;

#[test]
fn jsr_pushes_return_address_and_jumps_to_target() {
    let mut cpu = CPU::new();

    // JSR operand at PC=INIT_LOAD_ADDR + 1 (runtime state just after opcode fetch)
    cpu.program_counter = INIT_LOAD_ADDR + 1;
    cpu.mem_write(INIT_LOAD_ADDR + 1, 0x34);
    cpu.mem_write(INIT_LOAD_ADDR + 2, 0x12);
    cpu.stack_pointer = 0xFD;

    cpu.jsr(&AddressingMode::Absolute);

    // Return address is address of JSR operand high byte (INIT_LOAD_ADDR + 2)
    let return_addr = INIT_LOAD_ADDR + 2;
    assert_eq!(cpu.mem_read(0x01FD), (return_addr >> 8) as u8);
    assert_eq!(cpu.mem_read(0x01FC), (return_addr & 0xFF) as u8);
    assert_eq!(cpu.stack_pointer, 0xFB);

    // cpu_call.rs increments PC by +2 after jsr() for 3-byte opcodes.
    assert_eq!(cpu.program_counter, 0x1232);
    cpu.program_counter = cpu.program_counter.wrapping_add(2);
    assert_eq!(cpu.program_counter, 0x1234);
}
