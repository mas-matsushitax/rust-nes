use crate::enums::CpuFlag;
use crate::traits::Mem;

use super::helpers::new_cpu;
use crate::cpu::CPU;

fn run_single_implied(cpu: &mut CPU, opcode: u8) {
    let addr = 0x0600;
    cpu.mem_write(addr, opcode);
    cpu.program_counter = addr;
    let fetched = cpu.mem_read(cpu.program_counter);
    cpu.program_counter += 1;
    cpu.call(fetched);
}

#[test]
fn tsx_transfers_sp_to_x_without_popping() {
    let mut cpu = new_cpu();
    cpu.stack_pointer = 0x10;
    cpu.mem_write(0x0111, 0xAA);

    run_single_implied(&mut cpu, 0xBA);

    assert_eq!(cpu.register_x, 0x10);
    assert_eq!(cpu.stack_pointer, 0x10);
}

#[test]
fn tsx_sets_zero_flag() {
    let mut cpu = new_cpu();
    cpu.stack_pointer = 0x00;

    run_single_implied(&mut cpu, 0xBA);

    assert_eq!(cpu.register_x, 0x00);
    assert!(cpu.is_set(CpuFlag::Zero));
    assert!(!cpu.is_set(CpuFlag::Negative));
}

#[test]
fn tsx_sets_negative_flag() {
    let mut cpu = new_cpu();
    cpu.stack_pointer = 0x80;

    run_single_implied(&mut cpu, 0xBA);

    assert_eq!(cpu.register_x, 0x80);
    assert!(!cpu.is_set(CpuFlag::Zero));
    assert!(cpu.is_set(CpuFlag::Negative));
}




