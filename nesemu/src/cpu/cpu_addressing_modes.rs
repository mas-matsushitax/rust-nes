use crate::enums::AddressingMode;

use super::CPU;

impl CPU {
    /// Get the absolute memory address for an instruction based on the Addressing Mode.
    /// アドレッシングモードに基づき、命令の対象となる絶対メモリ番地を取得します。
    ///
    /// # Supported Addressing Modes / サポートされているアドレッシングモード
    ///
    /// * `Immediate`:
    ///   - EN: The operand is a constant 8-bit value. Returns the PC location.
    ///   - JP: オペランドは8ビットの定数です。現在のPCの値を返します。
    /// * `ZeroPage`:
    ///   - EN: Addresses the first 256 bytes ($0000-$00FF).
    ///   - JP: 最初の256バイト($0000-$00FF)を参照します。
    /// * `ZeroPage_X`:
    ///   - EN: Adds X register to the 8-bit ZP address with wrap-around.
    ///   - JP: 8ビットのZP番地にXを加算します。$FFを超えると$00へラップアラウンドします。
    /// * `ZeroPage_Y`:
    ///   - EN: Adds Y register to the 8-bit ZP address with wrap-around.
    ///   - JP: 8ビットのZP番地にYを加算します。$FFを超えると$00へラップアラウンドします。
    /// * `Absolute`:
    ///   - EN: Contains a full 16-bit address to identify the target location.
    ///   - JP: 16ビットのフルアドレスを使用して対象を特定します。
    /// * `Absolute_X`:
    ///   - EN: Adds X register to a 16-bit absolute address.
    ///   - JP: 16ビットの絶対アドレスにXレジスタを加算します。
    /// * `Absolute_Y`:
    ///   - EN: Adds Y register to a 16-bit absolute address.
    ///   - JP: 16ビットの絶対アドレスにYレジスタを加算します。
    /// * `Indirect`:
    ///   - EN: Fetches 16-bit target from a pointer. Includes the 6502 page-boundary bug.
    ///   - JP: ポインタから16ビットの対象アドレスを取得します。6502のページ境界バグを再現します。
    /// * `Indirect_X` (Indexed Indirect):
    ///   - EN: Takes ZP address, adds X, and fetches 16-bit target from ZP (with wrap).
    ///   - JP: ZP番地にXを加算（ラップ有）し、その番地から16ビットの対象アドレスを取得します。
    /// * `Indirect_Y` (Indirect Indexed):
    ///   - EN: Fetches 16-bit pointer from ZP, then adds Y to that address.
    ///   - JP: ZP番地から16ビットポインタを取得し、そのアドレスにYを加算します。
    pub fn get_operand_address(&mut self, mode: &AddressingMode) -> u16 {
        match mode {
            AddressingMode::Immediate => self.program_counter,

            AddressingMode::ZeroPage => self.mem_read(self.program_counter) as u16,

            AddressingMode::Absolute => self.mem_read_u16(self.program_counter),

            AddressingMode::ZeroPage_X => {
                let pos = self.mem_read(self.program_counter);
                pos.wrapping_add(self.register_x) as u16
            }

            AddressingMode::ZeroPage_Y => {
                let pos = self.mem_read(self.program_counter);
                pos.wrapping_add(self.register_y) as u16
            }

            AddressingMode::Absolute_X => {
                let base = self.mem_read_u16(self.program_counter);
                base.wrapping_add(self.register_x as u16)
            }

            AddressingMode::Absolute_Y => {
                let base = self.mem_read_u16(self.program_counter);
                base.wrapping_add(self.register_y as u16)
            }

            AddressingMode::Indirect => {
                let ptr = self.mem_read_u16(self.program_counter);
                
                // 6502 Indirect JMP Bug
                if (ptr & 0x00FF) == 0x00FF {
                    let lo = self.mem_read(ptr);
                    let hi = self.mem_read(ptr & 0xFF00);
                    (hi as u16) << 8 | (lo as u16)
                } else {
                    self.mem_read_u16(ptr)
                }
            }

            AddressingMode::Indirect_X => {
                let base = self.mem_read(self.program_counter);
                let ptr = base.wrapping_add(self.register_x);
                let lo = self.mem_read(ptr as u16);
                let hi = self.mem_read(ptr.wrapping_add(1) as u16);
                (hi as u16) << 8 | (lo as u16)
            }

            AddressingMode::Indirect_Y => {
                let base = self.mem_read(self.program_counter);
                let lo = self.mem_read(base as u16);
                let hi = self.mem_read(base.wrapping_add(1) as u16);
                let deref_base = (hi as u16) << 8 | (lo as u16);
                deref_base.wrapping_add(self.register_y as u16)
            }

            _ => panic!("Addressing mode {:?} is not supported for operand address fetching", mode),
        }
    }
}
