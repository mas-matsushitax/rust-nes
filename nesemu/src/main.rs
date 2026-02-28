mod cpu;
mod enums;
mod snake_game;
mod snake_game_in_ines;
mod traits;
mod bus;
mod rom;

fn main() {
    snake_game_in_ines::run();
}
