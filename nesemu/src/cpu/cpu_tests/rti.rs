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
fn rti_restores_status_and_program_counter() {
    let mut cpu = new_cpu();
    cpu.stack_pointer = 0xFC;
    cpu.mem_write(0x01FD, (CpuFlag::Carry as u8) | (CpuFlag::Break as u8));
    cpu.mem_write(0x01FE, 0x34);
    cpu.mem_write(0x01FF, 0x12);

    run_single_implied(&mut cpu, 0x40);

    assert_eq!(cpu.program_counter, 0x1234);
    assert_eq!(
        cpu.status,
        (CpuFlag::Carry as u8) | (CpuFlag::Unused as u8)
    );
    assert_eq!(cpu.stack_pointer, 0xFF);
}




