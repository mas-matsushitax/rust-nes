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
    cpu.run_with_callback(move |cpu| {
        let _ = cpu;
        // TODO:
        // - ユーザーインプットを読み取って、メモリ[0xFF]に書き込む
        // - 新しいランダムナンバーをメモリ[0xFE]に書き込む
        // - メモリ上にマップされたスクリーンステータスを読み込む
        // - スクリーンステータスに基づいて描画
    });
}
