use crate::enums::{AddressingMode, CpuFlag};

use super::super::CPU;
use super::helpers::{attach_rom_with_vectors, write_program, INIT_LOAD_ADDR};
use crate::traits::Mem;

#[test]
fn rts_pops_return_address_and_sets_pc_plus_one() {
    let mut cpu = CPU::new();
    cpu.stack_pointer = 0xFB;
    cpu.mem_write(0x01FC, 0x02);
    cpu.mem_write(0x01FD, (INIT_LOAD_ADDR >> 8) as u8);

    cpu.rts(&AddressingMode::Implied);

    assert_eq!(cpu.program_counter, INIT_LOAD_ADDR + 3);
    assert_eq!(cpu.stack_pointer, 0xFD);
}

#[test]
fn jsr_then_rts_returns_to_next_instruction() {
    let mut cpu = CPU::new();
    let target = INIT_LOAD_ADDR + 5;
    write_program(&mut cpu, &[
        0x20, (target & 0xFF) as u8, (target >> 8) as u8, // JSR target
        0x00, // BRK (return destination)
        0xEA, // filler
        0x60, // RTS at target
    ]);
    attach_rom_with_vectors(&mut cpu, 0x0000, 0x0000, 0x0900);
    cpu.run();

    // JSR -> RTS で BRK へ戻り、その後 BRK ベクタへ遷移する。
    assert_eq!(cpu.program_counter, 0x0900);
    assert!(cpu.is_set(CpuFlag::Break));
    // BRK が return address(u16) + status(u8) を積むため SP は 3 減る。
    assert_eq!(cpu.stack_pointer, 0xFA);
}
