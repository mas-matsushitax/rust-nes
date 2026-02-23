use crate::enums::{AddressingMode, CpuFlag};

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

    /// CMP/CPX/CPY 共通の比較処理。
    ///
    /// 比較対象 `operand` と `register_val` を比較して
    /// `Carry/Zero/Negative` を更新する。
    ///
    /// - Carry: `register_val >= operand` ならセット
    /// - Zero: `register_val == operand` ならセット
    /// - Negative: `register_val - operand` の bit7 を反映
    pub fn compare(&mut self, operand: u8, register_val: u8) {
        self.set_flag_cond(CpuFlag::Carry, register_val >= operand);
        self.set_flag_cond(CpuFlag::Zero, register_val == operand);

        // 8bit 減算結果（A or X or Y - M）の bit7 をそのまま反映する。
        // wrapping_sub を使い、6502 と同じ 8bit ラップアラウンド結果を得る。
        let result = register_val.wrapping_sub(operand);
        self.set_flag_cond(CpuFlag::Negative, (result & 0x80) != 0);
    }
}
