use crate::enums::CpuFlag;

use super::super::CPU;
use super::helpers::run_program;
use crate::traits::Mem;
use super::helpers::INIT_LOAD_ADDR;

#[test]
fn nop_implied_has_no_side_effects() {
    let mut cpu = CPU::new();
    cpu.register_a = 0x12;
    cpu.register_x = 0x34;
    cpu.register_y = 0x56;
    cpu.set_flag(CpuFlag::Break); // 1命令実行後にrunループを止める

    run_program(&mut cpu, vec![0xEA]); // NOP (Implied)

    assert_eq!(cpu.register_a, 0x12);
    assert_eq!(cpu.register_x, 0x34);
    assert_eq!(cpu.register_y, 0x56);
    assert!(cpu.is_set(CpuFlag::Break));
    assert_eq!(cpu.program_counter, INIT_LOAD_ADDR + 1);
}

#[test]
fn nop_zeropage_advances_pc_by_operand_size_only() {
    let mut cpu = CPU::new();
    cpu.set_flag(CpuFlag::Break);
    cpu.mem_write(0x0010, 0xAB);

    run_program(&mut cpu, vec![0x04, 0x10]); // NOP $10

    assert_eq!(cpu.mem_read(0x0010), 0xAB);
    assert_eq!(cpu.program_counter, INIT_LOAD_ADDR + 2);
}

#[test]
fn nop_absolute_advances_pc_by_operand_size_only() {
    let mut cpu = CPU::new();
    cpu.set_flag(CpuFlag::Break);
    cpu.mem_write(0x1234, 0xCD);

    run_program(&mut cpu, vec![0x0C, 0x34, 0x12]); // NOP $1234

    assert_eq!(cpu.mem_read(0x1234), 0xCD);
    assert_eq!(cpu.program_counter, INIT_LOAD_ADDR + 3);
}