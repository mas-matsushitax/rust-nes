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
fn txs_transfers_x_to_sp_without_affecting_flags() {
    let mut cpu = new_cpu();
    cpu.register_x = 0x10;
    cpu.status = 0b1010_0101;

    run_single_implied(&mut cpu, 0x9A);

    assert_eq!(cpu.stack_pointer, 0x10);
    assert_eq!(cpu.status, 0b1010_0101);
}




