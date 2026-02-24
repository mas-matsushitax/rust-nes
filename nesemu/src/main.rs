use crate::cpu::CPU;

mod cpu;
mod enums;
mod snake_game;

use crate::snake_game::GAME_CODE;

fn main() {
    let mut cpu = CPU::new();
    cpu.ignore_brk = true;
    cpu.reset();
    cpu.load(0x0600, GAME_CODE.to_vec());
    cpu.run();
}
