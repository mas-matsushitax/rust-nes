use crate::enums::AddressingMode;
use super::CPU;
use crate::traits::Mem;

impl CPU {

    /// Returns the effective memory address according to the specified 6502 addressing mode.
    ///
    /// 指定された 6502 Addressing Mode に基づき、有効アドレス（effective address）を計算して返します。
    ///
    /// ---
    ///
    /// # EN: 6502 Addressing Modes (Detailed Specification)
    ///
    /// The 6502 CPU supports multiple addressing modes. This function resolves
    /// the effective address from which an instruction will read or write data.
    ///
    /// ---
    ///
    /// ## Immediate
    /// - EN: The operand is an 8-bit constant embedded directly after the opcode.
    ///       The returned address is the current program counter.
    /// - JP: オペランドは命令直後に埋め込まれた8bit即値。
    ///       現在のプログラムカウンタをそのまま返す。
    ///
    /// Example:
    ///     LDA #$10
    ///
    /// ---
    ///
    /// ## Zero Page
    /// - EN: Uses a single byte address ($00–$FF). High byte is always $00.
    /// - JP: 1バイトアドレスのみを使用（$0000–$00FF）。
    ///
    /// Example:
    ///     LDA $00
    ///
    /// ---
    ///
    /// ## Zero Page,X
    /// - EN: Zero page address + X register (8-bit wraparound).
    ///       If overflow exceeds $FF, it wraps within zero page.
    /// - JP: ZeroPageアドレスにXを加算（8bitでラップ）。
    ///
    /// Example:
    ///     LDA $80,X
    ///
    /// ---
    ///
    /// ## Zero Page,Y
    /// - EN: Zero page address + Y register (8-bit wraparound).
    ///       Used only by LDX/STX.
    /// - JP: ZeroPageアドレスにYを加算（8bitラップ）。
    ///
    /// ---
    ///
    /// ## Absolute
    /// - EN: Full 16-bit address operand.
    /// - JP: 16bit完全アドレス。
    ///
    /// Example:
    ///     JMP $1234
    ///
    /// ---
    ///
    /// ## Absolute,X
    /// - EN: 16-bit base + X register.
    /// - JP: 16bitアドレス + Xレジスタ。
    ///
    /// ---
    ///
    /// ## Absolute,Y
    /// - EN: 16-bit base + Y register.
    /// - JP: 16bitアドレス + Yレジスタ。
    ///
    /// ---
    ///
    /// ## Relative
    /// - EN: Signed 8-bit offset (-128 to +127) added to program counter.
    ///       Used by branch instructions (BEQ, BNE, etc.).
    /// - JP: 符号付き8bitオフセットをPCに加算。
    ///
    /// Effective range: PC ± 127 bytes.
    ///
    /// ---
    ///
    /// ## Indirect
    /// - EN: Used only by JMP.
    ///       Reads a 16-bit pointer from memory.
    ///       Emulates 6502 page boundary hardware bug.
    /// - JP: JMP専用。メモリ上の16bitポインタを間接参照。
    ///       ページ境界バグを再現。
    ///
    /// ---
    ///
            /// ## Indexed Indirect (Indirect,X)
            /// - EN: (ZeroPage + X) → 16-bit pointer (wraps within zero page).
            ///       The high byte is read from (ptr + 1) in zero page.
            /// - JP: (ZeroPage + X) をポインタとして16bit取得（ZeroPage内でラップ）。
            ///       上位バイトは (ptr + 1) を ZeroPage 内で読んで構成する。
    ///
    /// Example:
    ///     LDA ($40,X)
    ///
    /// ---
    ///
            /// ## Indirect Indexed (Indirect),Y
            /// - EN: ZeroPage pointer → add Y to resulting 16-bit address.
            ///       The high byte is read from (base + 1) within zero page (wraps).
            /// - JP: ZeroPageポインタ取得後、Yを加算。
            ///       上位バイトは (base + 1) を ZeroPage 内で読んで構成する。
    ///
    /// Example:
    ///     LDA ($40),Y
    ///
    /// ---
    ///
    /// ## Accumulator
    /// - EN: Operation applies directly to register A.
    ///       No memory address is used.
    /// - JP: アキュムレータAを直接操作。
    ///
    /// ---
    ///
    /// ## Implied
    /// - EN: Operand is implied by instruction.
    ///       No effective address.
    /// - JP: オペランドは命令に内包。
    ///
    pub fn get_operand_address(&mut self, mode: &AddressingMode) -> u16 {
        let addr = self.program_counter;

        match mode {

            AddressingMode::Immediate => addr,

            AddressingMode::ZeroPage => {
                self.mem_read(addr) as u16
            }

            AddressingMode::ZeroPage_X => {
                let base = self.mem_read(addr);
                base.wrapping_add(self.register_x) as u16
            }

            AddressingMode::ZeroPage_Y => {
                let base = self.mem_read(addr);
                base.wrapping_add(self.register_y) as u16
            }

            AddressingMode::Absolute => {
                self.mem_read_u16(addr)
            }

            AddressingMode::Absolute_X => {
                let base = self.mem_read_u16(addr);
                base.wrapping_add(self.register_x as u16)
            }

            AddressingMode::Absolute_Y => {
                let base = self.mem_read_u16(addr);
                base.wrapping_add(self.register_y as u16)
            }

            AddressingMode::Relative => {
                let offset = self.mem_read(addr) as i8;
                let next_pc = self.program_counter.wrapping_add(1);
                next_pc.wrapping_add(offset as u16)
            }

            AddressingMode::Indirect => {
                let ptr = self.mem_read_u16(addr);

                // 6502 page boundary hardware bug emulation
                let lo = self.mem_read(ptr);
                let hi = if ptr & 0x00FF == 0x00FF {
                    self.mem_read(ptr & 0xFF00)
                } else {
                    self.mem_read(ptr + 1)
                };

                ((hi as u16) << 8) | lo as u16
            }

            AddressingMode::Indirect_X => {
                let base = self.mem_read(addr);
                let ptr = base.wrapping_add(self.register_x);
                let lo = self.mem_read(ptr as u16);
                let hi = self.mem_read(ptr.wrapping_add(1) as u16);
                ((hi as u16) << 8) | lo as u16
            }

            AddressingMode::Indirect_Y => {
                let base = self.mem_read(addr);
                let lo = self.mem_read(base as u16);
                let hi = self.mem_read(base.wrapping_add(1) as u16);
                let deref_base = ((hi as u16) << 8) | lo as u16;
                deref_base.wrapping_add(self.register_y as u16)
            }

            AddressingMode::Accumulator => {
                0 // Not a memory address
            }

            AddressingMode::Implied => {
                panic!("Implied mode does not use operand address")
            }
        }
    }
}
