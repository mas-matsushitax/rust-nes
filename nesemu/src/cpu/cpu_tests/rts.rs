use crate::enums::{AddressingMode, CpuFlag};

use super::super::CPU;
use super::helpers::INIT_LOAD_ADDR;
use crate::traits::Mem;

#[test]
fn rts_pops_return_address_and_sets_pc_plus_one() {
    let mut cpu = CPU::new();
    cpu.stack_pointer = 0xFB;
    cpu.mem_write(0x01FC, 0x02);
    cpu.mem_write(0x01FD, 0x80);

    cpu.rts(&AddressingMode::Implied);

    assert_eq!(cpu.program_counter, 0x8003);
    assert_eq!(cpu.stack_pointer, 0xFD);
}

#[test]
fn jsr_then_rts_returns_to_next_instruction() {
    let mut cpu = CPU::new();
    cpu.load(INIT_LOAD_ADDR, vec![
        0x20, 0x05, 0x80, // JSR $8005
        0x00,             // BRK (return destination)
        0xEA,             // filler
        0x60,             // RTS at $8005
    ]);
    cpu.mem_write(0xFFFE, 0x00);
    cpu.mem_write(0xFFFF, 0x90); // BRK vector = 0x9000
    cpu.run();

    // JSR -> RTS で BRK へ戻り、その後 BRK ベクタへ遷移する。
    assert_eq!(cpu.program_counter, 0x9000);
    assert!(cpu.is_set(CpuFlag::Break));
    // BRK が return address(u16) + status(u8) を積むため SP は 3 減る。
    assert_eq!(cpu.stack_pointer, 0xFA);
}