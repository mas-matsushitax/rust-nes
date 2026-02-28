use super::super::CPU;
use super::helpers::run_program;

#[test]
fn five_ops_working_together() {
    let mut cpu = CPU::new();
    run_program(&mut cpu, vec![0xA9, 0xC0, 0xAA, 0xE8, 0x00]);

    assert_eq!(cpu.register_x, 0xC1);
}
