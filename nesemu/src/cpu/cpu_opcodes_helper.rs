use crate::enums::AddressingMode;

use super::CPU;

impl CPU {
    /// 分岐命令（Relative）の条件分岐共通処理。
    ///
    /// `condition` が `true` の場合のみ分岐を成立させる。
    /// 分岐先アドレスの取得も `condition == true` の場合にのみ行う。
    ///
    /// このプロジェクトでは `cpu_call.rs` 側が命令実行後に
    /// Relative オペランド分として `program_counter += 1` を行うため、
    /// ここでは `target - 1` を `program_counter` に置いておく。
    /// これにより call 側の +1 と合成して最終的に `target` へ着地する。
    pub fn branch_cond(&mut self, condition: bool) {
        if condition {
            let target = self.get_operand_address(&AddressingMode::Relative);
            self.program_counter = target.wrapping_sub(1);
        }
    }
}
