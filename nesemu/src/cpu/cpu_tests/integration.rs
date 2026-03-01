use super::helpers::{new_cpu, run_program};

#[test]
fn five_ops_working_together() {
    let mut cpu = new_cpu();
    run_program(&mut cpu, vec![0xA9, 0xC0, 0xAA, 0xE8, 0x00]);

    assert_eq!(cpu.register_x, 0xC1);
}



