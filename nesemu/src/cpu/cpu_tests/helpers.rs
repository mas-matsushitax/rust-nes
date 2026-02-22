use super::super::CPU;

pub(super) const INIT_LOAD_ADDR: u16 = 0x8000;

pub(super) fn run_program(cpu: &mut CPU, program: Vec<u8>) {
    cpu.load(INIT_LOAD_ADDR, program);
    cpu.run();
}
