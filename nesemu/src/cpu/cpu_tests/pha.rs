use super::helpers::{new_cpu, run_program};
use crate::traits::Mem;

#[test]
fn pha_pushes_a_to_stack() {
    let mut cpu = new_cpu();
    cpu.register_a = 0x42;

    run_program(&mut cpu, vec![0x48, 0x00]);

    assert_eq!(cpu.mem_read(0x01FD), 0x42);
}



