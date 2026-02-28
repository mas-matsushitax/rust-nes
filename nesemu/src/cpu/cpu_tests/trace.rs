use crate::cpu::cpu_trace::trace;
use crate::traits::Mem;

use super::helpers::attach_rom_with_vectors;
use super::super::CPU;

#[test]
fn test_format_trace() {
    let mut cpu = CPU::new();
    attach_rom_with_vectors(&mut cpu, 0x0000, 0x0000, 0x0000);

    cpu.mem_write(0x0064, 0xA2);
    cpu.mem_write(0x0065, 0x01);
    cpu.mem_write(0x0066, 0xCA);
    cpu.mem_write(0x0067, 0x88);
    cpu.mem_write(0x0068, 0x00);

    cpu.program_counter = 0x0064;
    cpu.register_a = 1;
    cpu.register_x = 2;
    cpu.register_y = 3;
    cpu.status = 0x24;

    let line0 = trace(&cpu);
    assert_eq!(
        "0064  A2 01     LDX #$01                        A:01 X:02 Y:03 P:24 SP:FD",
        line0
    );

    cpu.program_counter = 0x0066;
    cpu.register_x = 1;
    cpu.status = 0x24;
    let line1 = trace(&cpu);
    assert_eq!(
        "0066  CA        DEX                             A:01 X:01 Y:03 P:24 SP:FD",
        line1
    );

    cpu.program_counter = 0x0067;
    cpu.register_x = 0;
    cpu.status = 0x26;
    let line2 = trace(&cpu);
    assert_eq!(
        "0067  88        DEY                             A:01 X:00 Y:03 P:26 SP:FD",
        line2
    );
}

#[test]
fn test_format_mem_access() {
    let mut cpu = CPU::new();
    attach_rom_with_vectors(&mut cpu, 0x0000, 0x0000, 0x0000);

    // ORA ($33),Y
    cpu.mem_write(0x0064, 0x11);
    cpu.mem_write(0x0065, 0x33);

    // data
    cpu.mem_write(0x0033, 0x00);
    cpu.mem_write(0x0034, 0x04);

    // target cell
    cpu.mem_write(0x0400, 0xAA);

    cpu.program_counter = 0x0064;
    cpu.register_y = 0;
    cpu.status = 0x24;

    let line0 = trace(&cpu);
    assert_eq!(
        "0064  11 33     ORA ($33),Y = 0400 @ 0400 = AA  A:00 X:00 Y:00 P:24 SP:FD",
        line0
    );
}
