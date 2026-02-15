use crate::enums::AddressingMode;

use super::CPU;

impl CPU {
    pub fn lda(&mut self, mode: &AddressingMode) {
        let addr = self.get_operand_address(mode);
        self.register_a = self.mem_read(addr);
        self.update_zero_and_negative_flags(self.register_a);
    }

    pub fn sta(&mut self, mode: &AddressingMode) {
        let addr = self.get_operand_address(mode);
        self.mem_write(addr, self.register_a);
    }

    pub fn tax(&mut self, _mode: &AddressingMode) {
        self.register_x = self.register_a;
        self.update_zero_and_negative_flags(self.register_x);
    }

    pub fn inx(&mut self, _mode: &AddressingMode) {
        self.register_x += 1;
        self.update_zero_and_negative_flags(self.register_x);
    }
}