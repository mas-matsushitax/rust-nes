use super::CPU;
use crate::traits::Mem;

impl CPU {
    /// 現在のスタックポインタ値から、スタック実アドレスを計算します。
    ///
    /// NES/6502 のスタック領域は常に `0x0100..=0x01FF`（Page 1）固定です。
    /// そのため上位バイトは `0x01`、下位バイトは `stack_pointer` を使います。
    ///
    /// 例:
    /// - `stack_pointer = 0xFD` のとき、実アドレスは `0x01FD`
    pub fn stack_addr(&self) -> u16 {
        0x0100 | (self.stack_pointer as u16)
    }

    /// 1バイトをスタックへプッシュします。
    ///
    /// 6502 は「下降スタック」です。手順は次の通りです。
    /// 1. 現在の `stack_pointer` が指す `0x01xx` へ書き込む
    /// 2. `stack_pointer` を 1 減算する
    ///
    /// `u8` レジスタなので、`0x00` からさらに減算すると `0xFF` にラップします。
    pub fn stack_push(&mut self, data: u8) {
        let addr = self.stack_addr();
        self.mem_write(addr, data);
        self.stack_pointer = self.stack_pointer.wrapping_sub(1);
    }

    /// 1バイトをスタックからポップします。
    ///
    /// 6502 のポップ手順は「先に SP を増やしてから読む」です。
    /// 1. `stack_pointer` を 1 加算する
    /// 2. 新しい `stack_pointer` が指す `0x01xx` から読み込む
    ///
    /// `u8` レジスタなので、`0xFF` からさらに加算すると `0x00` にラップします。
    pub fn stack_pop(&mut self) -> u8 {
        self.stack_pointer = self.stack_pointer.wrapping_add(1);
        let addr = self.stack_addr();
        self.mem_read(addr)
    }

    /// 16ビット値をスタックへプッシュします（上位バイト→下位バイトの順）。
    ///
    /// 6502 の JSR/割り込み系の戻り先退避で使う順序に合わせ、
    /// 先に上位バイト、次に下位バイトを積みます。
    pub fn stack_push_u16(&mut self, data: u16) {
        let hi = (data >> 8) as u8;
        let lo = (data & 0x00ff) as u8;
        self.stack_push(hi);
        self.stack_push(lo);
    }

    /// 16ビット値をスタックからポップします（下位バイト→上位バイトを読む）。
    ///
    /// `stack_push_u16` と対になる読み出し順で復元し、
    /// 返却値は `u16` として `hi << 8 | lo` で構築します。
    pub fn stack_pop_u16(&mut self) -> u16 {
        let lo = self.stack_pop() as u16;
        let hi = self.stack_pop() as u16;
        (hi << 8) | lo
    }
}