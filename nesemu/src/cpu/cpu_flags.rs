use super::CPU;

/// C: Carry Flag (Bit 0)
/// - EN: Set if the last operation caused an overflow from bit 7 or a borrow during subtraction.
/// - JP: 最後の演算でビット7からのキャリー（繰り上がり）が発生した場合、または減算時にボロー（借り）が発生しなかった場合にセットされます。
pub const FLAG_CARRY: u8             = 0b0000_0001;

/// Z: Zero Flag (Bit 1)
/// - EN: Set if the result of the last operation was zero.
/// - JP: 最後の演算結果が0であった場合にセットされます。
pub const FLAG_ZERO: u8              = 0b0000_0010;

/// I: Interrupt Disable (Bit 2)
/// - EN: When set, IRQ interrupts are inhibited. NMI and BRK are not affected.
/// - JP: セットされている間、IRQ割り込みが禁止されます。NMI、BRK、リセットには影響しません。
pub const FLAG_INTERRUPT_DISABLE: u8 = 0b0000_0100;

/// D: Decimal Mode (Bit 3)
/// - EN: On the NES, this flag has no effect on arithmetic, but can be set and cleared.
/// - JP: NESでは算術演算に影響を与えませんが、フラグのセット・クリア自体は可能です。
pub const FLAG_DECIMAL: u8           = 0b0000_1000;

/// B: Break Command (Bit 4)
/// - EN: Not a physical register. Pushed as 1 by BRK/PHP, and 0 by IRQ/NMI.
/// - JP: 物理的なレジスタではありません。BRK命令やPHP命令でスタックに積まれる時は1、IRQ/NMI時は0となります。
pub const FLAG_BREAK: u8             = 0b0001_0000;

/// U: Unused / Reserved (Bit 5)
/// - EN: No CPU effect. Always pushed to the stack as 1.
/// - JP: CPUへの影響はありません。スタックにプッシュされる際は常に1として扱われます。
pub const FLAG_UNUSED: u8            = 0b0010_0000;

/// V: Overflow Flag (Bit 6)
/// - EN: Set if the last operation resulted in an invalid signed arithmetic overflow.
/// - JP: 最後の演算で符号付き算術オーバーフローが発生した場合にセットされます。
pub const FLAG_OVERFLOW: u8          = 0b0100_0000;

/// N: Negative Flag (Bit 7)
/// - EN: Set if the last operation resulted in a value with bit 7 set.
/// - JP: 最後の演算結果のビット7（最上位ビット）が1である場合にセットされます。
pub const FLAG_NEGATIVE: u8          = 0b1000_0000;

impl CPU {
    /// 指定したフラグをセット（1）にする
    pub fn set_flag(&mut self, flag: u8) {
        self.status |= flag;
    }

    /// 指定したフラグをクリア（0）にする
    pub fn clear_flag(&mut self, flag: u8) {
        self.status &= !flag;
    }

    /// 条件に応じてフラグをセットまたはクリアする
    pub fn set_flag_cond(&mut self, flag: u8, condition: bool) {
        if condition {
            self.set_flag(flag);
        } else {
            self.clear_flag(flag);
        }
    }

    /// 指定したフラグがセットされているか確認する
    pub fn get_flag(&self, flag: u8) -> bool {
        (self.status & flag) != 0
    }

    /// 演算結果に基づき、ZeroフラグとNegativeフラグを更新する
    /// (LDA, LDX, LDY, ADC, SBC, ASL, LSR, ROL, ROR, AND, EOR, ORAなど多くの命令で使用)
    pub fn update_zero_and_negative_flags(&mut self, result: u8) {
        // Zero Flag: 結果が0なら1、それ以外は0
        self.set_flag_cond(FLAG_ZERO, result == 0);

        // Negative Flag: 結果のBit 7が1なら1、それ以外は0
        self.set_flag_cond(FLAG_NEGATIVE, (result & 0x80) != 0);
    }
}