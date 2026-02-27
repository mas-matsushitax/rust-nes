use crate::enums::AddressingMode;

use super::super::CPU;
use crate::traits::Mem;

#[test]
fn jsr_pushes_return_address_and_jumps_to_target() {
    let mut cpu = CPU::new();

    // JSR operand at PC=0x8001 (runtime state just after opcode fetch)
    cpu.program_counter = 0x8001;
    cpu.mem_write(0x8001, 0x34);
    cpu.mem_write(0x8002, 0x12);
    cpu.stack_pointer = 0xFD;

    cpu.jsr(&AddressingMode::Absolute);

    // Return address is address of JSR operand high byte (0x8002)
    assert_eq!(cpu.mem_read(0x01FD), 0x80);
    assert_eq!(cpu.mem_read(0x01FC), 0x02);
    assert_eq!(cpu.stack_pointer, 0xFB);

    // cpu_call.rs increments PC by +2 after jsr() for 3-byte opcodes.
    assert_eq!(cpu.program_counter, 0x1232);
    cpu.program_counter = cpu.program_counter.wrapping_add(2);
    assert_eq!(cpu.program_counter, 0x1234);
}
