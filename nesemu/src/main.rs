mod cpu;
mod enums;
mod snake_game;
mod snake_game_in_ines;
mod nestest;
mod traits;
mod bus;
mod rom;
mod ppu;

fn main() {
    //nestest::run();
    snake_game_in_ines::run();
}
