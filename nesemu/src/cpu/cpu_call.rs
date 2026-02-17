use crate::enums::AddressingMode;

use super::CPU;

impl CPU {
    pub fn call(&mut self, opcode: u8) {
        match opcode {
            // ADC
            0x69 => {
                self.adc(&AddressingMode::Immediate);
                self.program_counter += 1;
            }
            0x65 => {
                self.adc(&AddressingMode::ZeroPage);
                self.program_counter += 1;
            }
            0x75 => {
                self.adc(&AddressingMode::ZeroPage_X);
                self.program_counter += 1;
            }
            0x6D => {
                self.adc(&AddressingMode::Absolute);
                self.program_counter += 2;
            }
            0x7D => {
                self.adc(&AddressingMode::Absolute_X);
                self.program_counter += 2;
            }
            0x79 => {
                self.adc(&AddressingMode::Absolute_Y);
                self.program_counter += 2;
            }
            0x61 => {
                self.adc(&AddressingMode::Indirect_X);
                self.program_counter += 1;
            }
            0x71 => {
                self.adc(&AddressingMode::Indirect_Y);
                self.program_counter += 1;
            }
            // AND
            0x29 => {
                self.and(&AddressingMode::Immediate);
                self.program_counter += 1;
            }
            0x25 => {
                self.and(&AddressingMode::ZeroPage);
                self.program_counter += 1;
            }
            0x35 => {
                self.and(&AddressingMode::ZeroPage_X);
                self.program_counter += 1;
            }
            0x2D => {
                self.and(&AddressingMode::Absolute);
                self.program_counter += 2;
            }
            0x3D => {
                self.and(&AddressingMode::Absolute_X);
                self.program_counter += 2;
            }
            0x39 => {
                self.and(&AddressingMode::Absolute_Y);
                self.program_counter += 2;
            }
            0x21 => {
                self.and(&AddressingMode::Indirect_X);
                self.program_counter += 1;
            }
            0x31 => {
                self.and(&AddressingMode::Indirect_Y);
                self.program_counter += 1;
            }
            // ASL
            0x0A => self.asl(&AddressingMode::Accumulator),
            0x06 => {
                self.asl(&AddressingMode::ZeroPage);
                self.program_counter += 1;
            }
            0x16 => {
                self.asl(&AddressingMode::ZeroPage_X);
                self.program_counter += 1;
            }
            0x0E => {
                self.asl(&AddressingMode::Absolute);
                self.program_counter += 2;
            }
            0x1E => {
                self.asl(&AddressingMode::Absolute_X);
                self.program_counter += 2;
            }
            // BCC
            0x90 => {
                self.bcc(&AddressingMode::Relative);
                self.program_counter += 1;
            }
            // BCS
            0xB0 => {
                self.bcs(&AddressingMode::Relative);
                self.program_counter += 1;
            }
            // BEQ
            0xF0 => {
                self.beq(&AddressingMode::Relative);
                self.program_counter += 1;
            }
            // BIT
            0x24 => {
                self.bit(&AddressingMode::ZeroPage);
                self.program_counter += 1;
            }
            0x2C => {
                self.bit(&AddressingMode::Absolute);
                self.program_counter += 2;
            }
            // BMI
            0x30 => {
                self.bmi(&AddressingMode::Relative);
                self.program_counter += 1;
            }
            // BNE
            0xD0 => {
                self.bne(&AddressingMode::Relative);
                self.program_counter += 1;
            }
            // BPL
            0x10 => {
                self.bpl(&AddressingMode::Relative);
                self.program_counter += 1;
            }
            // BRK
            0x00 => self.brk(&AddressingMode::Implied),
            // BVC
            0x50 => {
                self.bvc(&AddressingMode::Relative);
                self.program_counter += 1;
            }
            // BVS
            0x70 => {
                self.bvs(&AddressingMode::Relative);
                self.program_counter += 1;
            }
            // CLC
            0x18 => self.clc(&AddressingMode::Implied),
            // CLD
            0xD8 => self.cld(&AddressingMode::Implied),
            // CLI
            0x58 => self.cli(&AddressingMode::Implied),
            // CLV
            0xB8 => self.clv(&AddressingMode::Implied),
            // CMP
            0xC9 => {
                self.cmp(&AddressingMode::Immediate);
                self.program_counter += 1;
            }
            0xC5 => {
                self.cmp(&AddressingMode::ZeroPage);
                self.program_counter += 1;
            }
            0xD5 => {
                self.cmp(&AddressingMode::ZeroPage_X);
                self.program_counter += 1;
            }
            0xCD => {
                self.cmp(&AddressingMode::Absolute);
                self.program_counter += 2;
            }
            0xDD => {
                self.cmp(&AddressingMode::Absolute_X);
                self.program_counter += 2;
            }
            0xD9 => {
                self.cmp(&AddressingMode::Absolute_Y);
                self.program_counter += 2;
            }
            0xC1 => {
                self.cmp(&AddressingMode::Indirect_X);
                self.program_counter += 1;
            }
            0xD1 => {
                self.cmp(&AddressingMode::Indirect_Y);
                self.program_counter += 1;
            }
            // CPX
            0xE0 => {
                self.cpx(&AddressingMode::Immediate);
                self.program_counter += 1;
            }
            0xE4 => {
                self.cpx(&AddressingMode::ZeroPage);
                self.program_counter += 1;
            }
            0xEC => {
                self.cpx(&AddressingMode::Absolute);
                self.program_counter += 2;
            }
            // CPY
            0xC0 => {
                self.cpy(&AddressingMode::Immediate);
                self.program_counter += 1;
            }
            0xC4 => {
                self.cpy(&AddressingMode::ZeroPage);
                self.program_counter += 1;
            }
            0xCC => {
                self.cpy(&AddressingMode::Absolute);
                self.program_counter += 2;
            }
            // DEC
            0xC6 => {
                self.dec(&AddressingMode::ZeroPage);
                self.program_counter += 1;
            }
            0xD6 => {
                self.dec(&AddressingMode::ZeroPage_X);
                self.program_counter += 1;
            }
            0xCE => {
                self.dec(&AddressingMode::Absolute);
                self.program_counter += 2;
            }
            0xDE => {
                self.dec(&AddressingMode::Absolute_X);
                self.program_counter += 2;
            }
            // DEX
            0xCA => self.dex(&AddressingMode::Implied),
            // DEY
            0x88 => self.dey(&AddressingMode::Implied),
            // EOR
            0x49 => {
                self.eor(&AddressingMode::Immediate);
                self.program_counter += 1;
            }
            0x45 => {
                self.eor(&AddressingMode::ZeroPage);
                self.program_counter += 1;
            }
            0x55 => {
                self.eor(&AddressingMode::ZeroPage_X);
                self.program_counter += 1;
            }
            0x4D => {
                self.eor(&AddressingMode::Absolute);
                self.program_counter += 2;
            }
            0x5D => {
                self.eor(&AddressingMode::Absolute_X);
                self.program_counter += 2;
            }
            0x59 => {
                self.eor(&AddressingMode::Absolute_Y);
                self.program_counter += 2;
            }
            0x41 => {
                self.eor(&AddressingMode::Indirect_X);
                self.program_counter += 1;
            }
            0x51 => {
                self.eor(&AddressingMode::Indirect_Y);
                self.program_counter += 1;
            }
            // INC
            0xE6 => {
                self.inc(&AddressingMode::ZeroPage);
                self.program_counter += 1;
            }
            0xF6 => {
                self.inc(&AddressingMode::ZeroPage_X);
                self.program_counter += 1;
            }
            0xEE => {
                self.inc(&AddressingMode::Absolute);
                self.program_counter += 2;
            }
            0xFE => {
                self.inc(&AddressingMode::Absolute_X);
                self.program_counter += 2;
            }
            // INX
            0xE8 => self.inx(&AddressingMode::Implied),
            // INY
            0xC8 => self.iny(&AddressingMode::Implied),
            // JMP
            0x4C => {
                self.jmp(&AddressingMode::Absolute);
                self.program_counter += 2;
            }
            0x6C => {
                self.jmp(&AddressingMode::Indirect);
                self.program_counter += 2;
            }
            // JSR
            0x20 => {
                self.jsr(&AddressingMode::Absolute);
                self.program_counter += 2;
            }
            // LDA
            0xA9 => {
                self.lda(&AddressingMode::Immediate);
                self.program_counter += 1;
            }
            0xA5 => {
                self.lda(&AddressingMode::ZeroPage);
                self.program_counter += 1;
            }
            0xB5 => {
                self.lda(&AddressingMode::ZeroPage_X);
                self.program_counter += 1;
            }
            0xAD => {
                self.lda(&AddressingMode::Absolute);
                self.program_counter += 2;
            }
            0xBD => {
                self.lda(&AddressingMode::Absolute_X);
                self.program_counter += 2;
            }
            0xB9 => {
                self.lda(&AddressingMode::Absolute_Y);
                self.program_counter += 2;
            }
            0xA1 => {
                self.lda(&AddressingMode::Indirect_X);
                self.program_counter += 1;
            }
            0xB1 => {
                self.lda(&AddressingMode::Indirect_Y);
                self.program_counter += 1;
            }
            // LDX
            0xA2 => {
                self.ldx(&AddressingMode::Immediate);
                self.program_counter += 1;
            }
            0xA6 => {
                self.ldx(&AddressingMode::ZeroPage);
                self.program_counter += 1;
            }
            0xB6 => {
                self.ldx(&AddressingMode::ZeroPage_Y);
                self.program_counter += 1;
            }
            0xAE => {
                self.ldx(&AddressingMode::Absolute);
                self.program_counter += 2;
            }
            0xBE => {
                self.ldx(&AddressingMode::Absolute_Y);
                self.program_counter += 2;
            }
            // LDY
            0xA0 => {
                self.ldy(&AddressingMode::Immediate);
                self.program_counter += 1;
            }
            0xA4 => {
                self.ldy(&AddressingMode::ZeroPage);
                self.program_counter += 1;
            }
            0xB4 => {
                self.ldy(&AddressingMode::ZeroPage_X);
                self.program_counter += 1;
            }
            0xAC => {
                self.ldy(&AddressingMode::Absolute);
                self.program_counter += 2;
            }
            0xBC => {
                self.ldy(&AddressingMode::Absolute_X);
                self.program_counter += 2;
            }
            // LSR
            0x4A => self.lsr(&AddressingMode::Accumulator),
            0x46 => {
                self.lsr(&AddressingMode::ZeroPage);
                self.program_counter += 1;
            }
            0x56 => {
                self.lsr(&AddressingMode::ZeroPage_X);
                self.program_counter += 1;
            }
            0x4E => {
                self.lsr(&AddressingMode::Absolute);
                self.program_counter += 2;
            }
            0x5E => {
                self.lsr(&AddressingMode::Absolute_X);
                self.program_counter += 2;
            }
            // NOP
            0xEA => self.nop(&AddressingMode::Implied),
            // ORA
            0x09 => {
                self.ora(&AddressingMode::Immediate);
                self.program_counter += 1;
            }
            0x05 => {
                self.ora(&AddressingMode::ZeroPage);
                self.program_counter += 1;
            }
            0x15 => {
                self.ora(&AddressingMode::ZeroPage_X);
                self.program_counter += 1;
            }
            0x0D => {
                self.ora(&AddressingMode::Absolute);
                self.program_counter += 2;
            }
            0x1D => {
                self.ora(&AddressingMode::Absolute_X);
                self.program_counter += 2;
            }
            0x19 => {
                self.ora(&AddressingMode::Absolute_Y);
                self.program_counter += 2;
            }
            0x01 => {
                self.ora(&AddressingMode::Indirect_X);
                self.program_counter += 1;
            }
            0x11 => {
                self.ora(&AddressingMode::Indirect_Y);
                self.program_counter += 1;
            }
            // PHA
            0x48 => self.pha(&AddressingMode::Implied),
            // PHP
            0x08 => self.php(&AddressingMode::Implied),
            // PLA
            0x68 => self.pla(&AddressingMode::Implied),
            // PLP
            0x28 => self.plp(&AddressingMode::Implied),
            // ROL
            0x2A => self.rol(&AddressingMode::Accumulator),
            0x26 => {
                self.rol(&AddressingMode::ZeroPage);
                self.program_counter += 1;
            }
            0x36 => {
                self.rol(&AddressingMode::ZeroPage_X);
                self.program_counter += 1;
            }
            0x2E => {
                self.rol(&AddressingMode::Absolute);
                self.program_counter += 2;
            }
            0x3E => {
                self.rol(&AddressingMode::Absolute_X);
                self.program_counter += 2;
            }
            // ROR
            0x6A => self.ror(&AddressingMode::Accumulator),
            0x66 => {
                self.ror(&AddressingMode::ZeroPage);
                self.program_counter += 1;
            }
            0x76 => {
                self.ror(&AddressingMode::ZeroPage_X);
                self.program_counter += 1;
            }
            0x6E => {
                self.ror(&AddressingMode::Absolute);
                self.program_counter += 2;
            }
            0x7E => {
                self.ror(&AddressingMode::Absolute_X);
                self.program_counter += 2;
            }
            // RTI
            0x40 => self.rti(&AddressingMode::Implied),
            // RTS
            0x60 => self.rts(&AddressingMode::Implied),
            // SBC
            0xE9 => {
                self.sbc(&AddressingMode::Immediate);
                self.program_counter += 1;
            }
            0xE5 => {
                self.sbc(&AddressingMode::ZeroPage);
                self.program_counter += 1;
            }
            0xF5 => {
                self.sbc(&AddressingMode::ZeroPage_X);
                self.program_counter += 1;
            }
            0xED => {
                self.sbc(&AddressingMode::Absolute);
                self.program_counter += 2;
            }
            0xFD => {
                self.sbc(&AddressingMode::Absolute_X);
                self.program_counter += 2;
            }
            0xF9 => {
                self.sbc(&AddressingMode::Absolute_Y);
                self.program_counter += 2;
            }
            0xE1 => {
                self.sbc(&AddressingMode::Indirect_X);
                self.program_counter += 1;
            }
            0xF1 => {
                self.sbc(&AddressingMode::Indirect_Y);
                self.program_counter += 1;
            }
            // SEC
            0x38 => self.sec(&AddressingMode::Implied),
            // SED
            0xF8 => self.sed(&AddressingMode::Implied),
            // SEI
            0x78 => self.sei(&AddressingMode::Implied),
            // STA
            0x85 => {
                self.sta(&AddressingMode::ZeroPage);
                self.program_counter += 1;
            }
            0x95 => {
                self.sta(&AddressingMode::ZeroPage_X);
                self.program_counter += 1;
            }
            0x8D => {
                self.sta(&AddressingMode::Absolute);
                self.program_counter += 2;
            }
            0x9D => {
                self.sta(&AddressingMode::Absolute_X);
                self.program_counter += 2;
            }
            0x99 => {
                self.sta(&AddressingMode::Absolute_Y);
                self.program_counter += 2;
            }
            0x81 => {
                self.sta(&AddressingMode::Indirect_X);
                self.program_counter += 1;
            }
            0x91 => {
                self.sta(&AddressingMode::Indirect_Y);
                self.program_counter += 1;
            }
            // STX
            0x86 => {
                self.stx(&AddressingMode::ZeroPage);
                self.program_counter += 1;
            }
            0x96 => {
                self.stx(&AddressingMode::ZeroPage_Y);
                self.program_counter += 1;
            }
            0x8E => {
                self.stx(&AddressingMode::Absolute);
                self.program_counter += 2;
            }
            // STY
            0x84 => {
                self.sty(&AddressingMode::ZeroPage);
                self.program_counter += 1;
            }
            0x94 => {
                self.sty(&AddressingMode::ZeroPage_X);
                self.program_counter += 1;
            }
            0x8C => {
                self.sty(&AddressingMode::Absolute);
                self.program_counter += 2;
            }
            // TAX
            0xAA => self.tax(&AddressingMode::Implied),
            // TAY
            0xA8 => self.tay(&AddressingMode::Implied),
            // TSX
            0xBA => self.tsx(&AddressingMode::Implied),
            // TXA
            0x8A => self.txa(&AddressingMode::Implied),
            // TXS
            0x9A => self.txs(&AddressingMode::Implied),
            // TYA
            0x98 => self.tya(&AddressingMode::Implied),
            // ANC
            0x0B => {
                self.anc(&AddressingMode::Immediate);
                self.program_counter += 1;
            }
            0x2B => {
                self.anc(&AddressingMode::Immediate);
                self.program_counter += 1;
            }
            // SAX
            0x87 => {
                self.sax(&AddressingMode::ZeroPage);
                self.program_counter += 1;
            }
            0x97 => {
                self.sax(&AddressingMode::ZeroPage_Y);
                self.program_counter += 1;
            }
            0x83 => {
                self.sax(&AddressingMode::Indirect_X);
                self.program_counter += 1;
            }
            0x8F => {
                self.sax(&AddressingMode::Absolute);
                self.program_counter += 2;
            }
            // ARR
            0x6B => {
                self.arr(&AddressingMode::Immediate);
                self.program_counter += 1;
            }
            // ASR
            0x4B => {
                self.asr(&AddressingMode::Immediate);
                self.program_counter += 1;
            }
            // LXA
            0xAB => {
                self.lxa(&AddressingMode::Immediate);
                self.program_counter += 1;
            }
            // SHA
            0x9F => {
                self.sha(&AddressingMode::Absolute_Y);
                self.program_counter += 2;
            }
            0x93 => {
                self.sha(&AddressingMode::Indirect_Y);
                self.program_counter += 1;
            }
            // SBX
            0xCB => {
                self.sbx(&AddressingMode::Immediate);
                self.program_counter += 1;
            }
            // DCP
            0xC7 => {
                self.dcp(&AddressingMode::ZeroPage);
                self.program_counter += 1;
            }
            0xD7 => {
                self.dcp(&AddressingMode::ZeroPage_X);
                self.program_counter += 1;
            }
            0xCF => {
                self.dcp(&AddressingMode::Absolute);
                self.program_counter += 2;
            }
            0xDF => {
                self.dcp(&AddressingMode::Absolute_X);
                self.program_counter += 2;
            }
            0xDB => {
                self.dcp(&AddressingMode::Absolute_Y);
                self.program_counter += 2;
            }
            0xC3 => {
                self.dcp(&AddressingMode::Indirect_X);
                self.program_counter += 1;
            }
            0xD3 => {
                self.dcp(&AddressingMode::Indirect_Y);
                self.program_counter += 1;
            }
            // NOP
            0x04 => {
                self.nop(&AddressingMode::ZeroPage);
                self.program_counter += 1;
            }
            0x14 => {
                self.nop(&AddressingMode::ZeroPage_X);
                self.program_counter += 1;
            }
            0x34 => {
                self.nop(&AddressingMode::ZeroPage_X);
                self.program_counter += 1;
            }
            0x44 => {
                self.nop(&AddressingMode::ZeroPage);
                self.program_counter += 1;
            }
            0x54 => {
                self.nop(&AddressingMode::ZeroPage_X);
                self.program_counter += 1;
            }
            0x64 => {
                self.nop(&AddressingMode::ZeroPage);
                self.program_counter += 1;
            }
            0x74 => {
                self.nop(&AddressingMode::ZeroPage_X);
                self.program_counter += 1;
            }
            0x80 => {
                self.nop(&AddressingMode::Immediate);
                self.program_counter += 1;
            }
            0x82 => {
                self.nop(&AddressingMode::Immediate);
                self.program_counter += 1;
            }
            0x89 => {
                self.nop(&AddressingMode::Immediate);
                self.program_counter += 1;
            }
            0xC2 => {
                self.nop(&AddressingMode::Immediate);
                self.program_counter += 1;
            }
            0xD4 => {
                self.nop(&AddressingMode::ZeroPage_X);
                self.program_counter += 1;
            }
            0xE2 => {
                self.nop(&AddressingMode::Immediate);
                self.program_counter += 1;
            }
            0xF4 => {
                self.nop(&AddressingMode::ZeroPage_X);
                self.program_counter += 1;
            }
            // ISB
            0xE7 => {
                self.isb(&AddressingMode::ZeroPage);
                self.program_counter += 1;
            }
            0xF7 => {
                self.isb(&AddressingMode::ZeroPage_X);
                self.program_counter += 1;
            }
            0xEF => {
                self.isb(&AddressingMode::Absolute);
                self.program_counter += 2;
            }
            0xFF => {
                self.isb(&AddressingMode::Absolute_X);
                self.program_counter += 2;
            }
            0xFB => {
                self.isb(&AddressingMode::Absolute_Y);
                self.program_counter += 2;
            }
            0xE3 => {
                self.isb(&AddressingMode::Indirect_X);
                self.program_counter += 1;
            }
            0xF3 => {
                self.isb(&AddressingMode::Indirect_Y);
                self.program_counter += 1;
            }
            // JAM
            0x02 => self.jam(&AddressingMode::Implied),
            0x12 => self.jam(&AddressingMode::Implied),
            0x22 => self.jam(&AddressingMode::Implied),
            0x32 => self.jam(&AddressingMode::Implied),
            0x42 => self.jam(&AddressingMode::Implied),
            0x52 => self.jam(&AddressingMode::Implied),
            0x62 => self.jam(&AddressingMode::Implied),
            0x72 => self.jam(&AddressingMode::Implied),
            0x92 => self.jam(&AddressingMode::Implied),
            0xB2 => self.jam(&AddressingMode::Implied),
            0xD2 => self.jam(&AddressingMode::Implied),
            0xF2 => self.jam(&AddressingMode::Implied),
            // LAE
            0xBB => {
                self.lae(&AddressingMode::Absolute_Y);
                self.program_counter += 2;
            }
            // LAX
            0xA7 => {
                self.lax(&AddressingMode::ZeroPage);
                self.program_counter += 1;
            }
            0xB7 => {
                self.lax(&AddressingMode::ZeroPage_Y);
                self.program_counter += 1;
            }
            0xAF => {
                self.lax(&AddressingMode::Absolute);
                self.program_counter += 2;
            }
            0xBF => {
                self.lax(&AddressingMode::Absolute_Y);
                self.program_counter += 2;
            }
            0xA3 => {
                self.lax(&AddressingMode::Indirect_X);
                self.program_counter += 1;
            }
            0xB3 => {
                self.lax(&AddressingMode::Indirect_Y);
                self.program_counter += 1;
            }
            // NOP
            0x1A => self.nop(&AddressingMode::Implied),
            0x3A => self.nop(&AddressingMode::Implied),
            0x5A => self.nop(&AddressingMode::Implied),
            0x7A => self.nop(&AddressingMode::Implied),
            0xDA => self.nop(&AddressingMode::Implied),
            0xFA => self.nop(&AddressingMode::Implied),
            // RLA
            0x27 => {
                self.rla(&AddressingMode::ZeroPage);
                self.program_counter += 1;
            }
            0x37 => {
                self.rla(&AddressingMode::ZeroPage_X);
                self.program_counter += 1;
            }
            0x2F => {
                self.rla(&AddressingMode::Absolute);
                self.program_counter += 2;
            }
            0x3F => {
                self.rla(&AddressingMode::Absolute_X);
                self.program_counter += 2;
            }
            0x3B => {
                self.rla(&AddressingMode::Absolute_Y);
                self.program_counter += 2;
            }
            0x23 => {
                self.rla(&AddressingMode::Indirect_X);
                self.program_counter += 1;
            }
            0x33 => {
                self.rla(&AddressingMode::Indirect_Y);
                self.program_counter += 1;
            }
            // RRA
            0x67 => {
                self.rra(&AddressingMode::ZeroPage);
                self.program_counter += 1;
            }
            0x77 => {
                self.rra(&AddressingMode::ZeroPage_X);
                self.program_counter += 1;
            }
            0x6F => {
                self.rra(&AddressingMode::Absolute);
                self.program_counter += 2;
            }
            0x7F => {
                self.rra(&AddressingMode::Absolute_X);
                self.program_counter += 2;
            }
            0x7B => {
                self.rra(&AddressingMode::Absolute_Y);
                self.program_counter += 2;
            }
            0x63 => {
                self.rra(&AddressingMode::Indirect_X);
                self.program_counter += 1;
            }
            0x73 => {
                self.rra(&AddressingMode::Indirect_Y);
                self.program_counter += 1;
            }
            // SBC
            0xEB => {
                self.sbc(&AddressingMode::Immediate);
                self.program_counter += 1;
            }
            // SLO
            0x07 => {
                self.slo(&AddressingMode::ZeroPage);
                self.program_counter += 1;
            }
            0x17 => {
                self.slo(&AddressingMode::ZeroPage_X);
                self.program_counter += 1;
            }
            0x0F => {
                self.slo(&AddressingMode::Absolute);
                self.program_counter += 2;
            }
            0x1F => {
                self.slo(&AddressingMode::Absolute_X);
                self.program_counter += 2;
            }
            0x1B => {
                self.slo(&AddressingMode::Absolute_Y);
                self.program_counter += 2;
            }
            0x03 => {
                self.slo(&AddressingMode::Indirect_X);
                self.program_counter += 1;
            }
            0x13 => {
                self.slo(&AddressingMode::Indirect_Y);
                self.program_counter += 1;
            }
            // SRE
            0x47 => {
                self.sre(&AddressingMode::ZeroPage);
                self.program_counter += 1;
            }
            0x57 => {
                self.sre(&AddressingMode::ZeroPage_X);
                self.program_counter += 1;
            }
            0x4F => {
                self.sre(&AddressingMode::Absolute);
                self.program_counter += 2;
            }
            0x5F => {
                self.sre(&AddressingMode::Absolute_X);
                self.program_counter += 2;
            }
            0x5B => {
                self.sre(&AddressingMode::Absolute_Y);
                self.program_counter += 2;
            }
            0x43 => {
                self.sre(&AddressingMode::Indirect_X);
                self.program_counter += 1;
            }
            0x53 => {
                self.sre(&AddressingMode::Indirect_Y);
                self.program_counter += 1;
            }
            // SHX
            0x9E => {
                self.shx(&AddressingMode::Absolute_Y);
                self.program_counter += 2;
            }
            // SHY
            0x9C => {
                self.shy(&AddressingMode::Absolute_X);
                self.program_counter += 2;
            }
            // NOP
            0x0C => {
                self.nop(&AddressingMode::Absolute);
                self.program_counter += 2;
            }
            0x1C => {
                self.nop(&AddressingMode::Absolute_X);
                self.program_counter += 2;
            }
            0x3C => {
                self.nop(&AddressingMode::Absolute_X);
                self.program_counter += 2;
            }
            0x5C => {
                self.nop(&AddressingMode::Absolute_X);
                self.program_counter += 2;
            }
            0x7C => {
                self.nop(&AddressingMode::Absolute_X);
                self.program_counter += 2;
            }
            0xDC => {
                self.nop(&AddressingMode::Absolute_X);
                self.program_counter += 2;
            }
            0xFC => {
                self.nop(&AddressingMode::Absolute_X);
                self.program_counter += 2;
            }
            // ANE
            0x8B => {
                self.ane(&AddressingMode::Immediate);
                self.program_counter += 1;
            }
            // SHS
            0x9B => {
                self.shs(&AddressingMode::Absolute_Y);
                self.program_counter += 2;
            }

            _ => todo!(),
        }
    }
}
