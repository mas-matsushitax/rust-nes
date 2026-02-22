use crate::enums::{AddressingMode, CpuFlag};

use super::CPU;

impl CPU {
    /// 分岐命令（Relative）の共通処理。
    ///
    /// `flag` がセットされている場合のみ分岐を成立させる。
    /// 分岐先アドレスは `get_operand_address(&AddressingMode::Relative)` から取得する。
    ///
    /// このプロジェクトでは `cpu_call.rs` 側が命令実行後に
    /// Relative オペランド分として `program_counter += 1` を行うため、
    /// ここでは `target - 1` を `program_counter` に置いておく。
    /// これにより call 側の +1 と合成して最終的に `target` へ着地する。
    pub fn branch(&mut self, flag: CpuFlag) {
        let target = self.get_operand_address(&AddressingMode::Relative);

        if self.is_set(flag) {
            self.program_counter = target.wrapping_sub(1);
        }
    }
}
