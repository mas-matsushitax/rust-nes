use crate::enums::AddressingMode;

use super::CPU;

impl CPU {
    pub fn call(&mut self, opcode: u8) {
        match opcode {
            // LAD
            0xA9 => {
                self.lda(&AddressingMode::Immediate);
                self.program_counter += 1;
            }
            0xA5 => {
                self.lda(&AddressingMode::ZeroPage);
                self.program_counter += 1;
            }
            // STA
            0x85 => {
                self.sta(&AddressingMode::ZeroPage);
                self.program_counter += 1;
            }
            0x95 => {
                self.sta(&AddressingMode::ZeroPage_X);
                self.program_counter += 1;
            }
            // TAX
            0xAA => self.tax(&AddressingMode::Implied),
            // INX
            0xE8 => self.inx(&AddressingMode::Implied),

            _ => todo!(),
        }
    }
}