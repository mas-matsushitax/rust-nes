use crate::enums::{AddressingMode, CpuFlag};

use super::super::CPU;
use super::helpers::INIT_LOAD_ADDR;
use crate::traits::Mem;

#[test]
fn brk_pushes_pc_and_status_and_loads_irq_vector() {
    let mut cpu = CPU::new();
    cpu.program_counter = 0x8001; // opcode fetch 後を想宁E    cpu.status = CpuFlag::Zero as u8;
    cpu.mem_write(0xFFFE, 0x34);
    cpu.mem_write(0xFFFF, 0x12); // vector = 0x1234

    cpu.brk(&AddressingMode::Implied);

    // return address = PC + 1 = 0x8002
    assert_eq!(cpu.mem_read(0x01FD), 0x80);
    assert_eq!(cpu.mem_read(0x01FC), 0x02);

    // pushed status includes original flags + B + U
    let expected_status = CpuFlag::Zero as u8 | CpuFlag::Break as u8 | CpuFlag::Unused as u8;
    assert_eq!(cpu.mem_read(0x01FB), expected_status);
    assert_eq!(cpu.stack_pointer, 0xFA);

    assert_eq!(cpu.program_counter, 0x1234);
    assert!(cpu.is_set(CpuFlag::InterruptDisable));
    assert!(cpu.is_set(CpuFlag::Break));
}

#[test]
fn run_stops_on_brk_and_pc_is_loaded_from_vector() {
    let mut cpu = CPU::new();
    cpu.load(INIT_LOAD_ADDR, vec![0x00]);
    cpu.mem_write(0xFFFE, 0x00);
    cpu.mem_write(0xFFFF, 0x90); // vector = 0x9000

    cpu.run();

    assert!(cpu.is_set(CpuFlag::Break));
    assert_eq!(cpu.program_counter, 0x9000);
}
