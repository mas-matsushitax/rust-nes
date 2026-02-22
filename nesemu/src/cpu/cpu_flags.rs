use crate::enums::CpuFlag;

use super::CPU;

impl CPU {
    /// 指定したフラグをセット（1）にする
    pub fn set_flag(&mut self, flag: CpuFlag) {
        self.status |= flag as u8;
    }

    /// 指定したフラグをクリア（0）にする
    pub fn clear_flag(&mut self, flag: CpuFlag) {
        self.status &= !(flag as u8);
    }

    /// 条件に応じてフラグをセットまたはクリアする
    pub fn set_flag_cond(&mut self, flag: CpuFlag, condition: bool) {
        if condition {
            self.set_flag(flag);
        } else {
            self.clear_flag(flag);
        }
    }

    /// 指定したフラグがセットされているか確認する
    pub fn is_set(&self, flag: CpuFlag) -> bool {
        (self.status & (flag as u8)) != 0
    }

    /// 演算結果に基づき、ZeroフラグとNegativeフラグを更新する
    /// (LDA, LDX, LDY, ADC, SBC, ASL, LSR, ROL, ROR, AND, EOR, ORAなど多くの命令で使用)
    pub fn update_zero_and_negative_flags(&mut self, result: u8) {
        // Zero Flag: 結果が0なら1、それ以外は0
        self.set_flag_cond(CpuFlag::Zero, result == 0);

        // Negative Flag: 結果のBit 7が1なら1、それ以外は0
        self.set_flag_cond(CpuFlag::Negative, (result & 0x80) != 0);
    }
}
