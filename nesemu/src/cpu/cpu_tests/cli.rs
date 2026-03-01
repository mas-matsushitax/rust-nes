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
fn cli_clears_interrupt_disable_flag() {
    let mut cpu = new_cpu();
    cpu.set_flag(CpuFlag::InterruptDisable);

    run_single_implied(&mut cpu, 0x58);

    assert!(!cpu.is_set(CpuFlag::InterruptDisable));
}




