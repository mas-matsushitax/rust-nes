#![allow(dead_code)]

use crate::enums::AddressingMode;

mod cpu_opcodes;
mod cpu_call;

pub struct CPU {
    pub register_a: u8,
    pub register_x: u8,
    pub register_y: u8,
    pub status: u8,
    pub program_counter: u16,
    memory: [u8; 0xFFFF]
}

impl CPU {
    pub fn new() -> Self {
        CPU {
            register_a: 0,
            register_x: 0,
            register_y: 0,
            status: 0,
            program_counter: 0,
            memory: [0; 0xFFFF],
        }
    }

    fn get_operand_address(&mut self, mode: &AddressingMode) -> u16 {
        let addr = self.program_counter;
        match mode {
            AddressingMode::Immediate => addr,
            AddressingMode::ZeroPage => self.mem_read(addr) as u16,
            AddressingMode::ZeroPage_X => {
                let pos = self.mem_read(addr);
                pos.wrapping_add(self.register_x) as u16
            }
            AddressingMode::ZeroPage_Y => {
                let pos = self.mem_read(addr);
                pos.wrapping_add(self.register_y) as u16
            }
            AddressingMode::Absolute => self.mem_read_u16(addr),
            AddressingMode::Absolute_X => {
                let base = self.mem_read_u16(self.program_counter);
                base.wrapping_add(self.register_x as u16)
            }
            AddressingMode::Absolute_Y => {
                let base = self.mem_read_u16(self.program_counter);
                base.wrapping_add(self.register_y as u16)
            }
            AddressingMode::Indirect_X => {
                let base = self.mem_read(addr);
                let ptr = (base as u8).wrapping_add(self.register_x);
                self.mem_read_u16(ptr as u16)

            }
            AddressingMode::Indirect_Y => {
                let base = self.mem_read(addr);
                let ptr = (base as u8).wrapping_add(self.register_y);
                self.mem_read_u16(ptr as u16)
            }
            AddressingMode::Accumulator => {
                todo!();
            }
            AddressingMode::Relative => {
                todo!();
            }
            AddressingMode::Indirect => {
                todo!();
            }
            AddressingMode::Implied => {
                panic!("mode {:?} should not be called.", mode);
            }
            AddressingMode::NoneAddressing => {
                panic!("mode {:?} should not be called.", mode);
            }
        }
    }

    fn mem_read(&self, addr: u16) -> u8 {
        self.memory[addr as usize]
    }

    fn mem_write(&mut self, addr: u16, data: u8) {
        self.memory[addr as usize] = data;
    }

    fn mem_read_u16(&mut self, pos: u16) -> u16 {
        let lo = self.mem_read(pos) as u16;
        let hi = self.mem_read(pos + 1) as u16;
        (hi << 8) | (lo as u16)
    }

    fn mem_write_u16(&mut self, pos: u16, data: u16) {
        let hi = (data >> 8) as u8;
        let lo = (data & 0xff) as u8;
        self.mem_write(pos, lo);
        self.mem_write(pos + 1, hi);
    }

    pub fn reset(&mut self) {
        self.register_a = 0;
        self.register_x = 0;
        self.register_y = 0;
        self.status = 0;

        self.program_counter = self.mem_read_u16(0xFFFC)
    }

    pub fn load(&mut self, addr: u16, program: Vec<u8>) {
        let start = addr as usize;
        let end = start + program.len();
        self.memory[start .. end].copy_from_slice(&program[..]);
        self.mem_write_u16(0xFFFC, addr);
        self.program_counter = addr;
    }

    pub fn run(&mut self) {
        loop {
            let opcode = self.mem_read(self.program_counter);
            self.program_counter += 1;

            if opcode == 0x00 {
                return
            }
            
            self.call(opcode);
        }
    }

    fn update_zero_and_negative_flags(&mut self, result: u8) {
        if result == 0 {
            self.status = self.status | 0b0000_0010;
        } else {
            self.status = self.status & 0b1111_1101;
        }

        if result & 0b1000_0000 != 0 {
            self.status = self.status | 0b1000_0000;
        } else {
            self.status = self.status & 0b0111_1111;
        }
    }
}

// テスト時だけ cpu/cpu_tests.rs をモジュールとして読み込む
#[cfg(test)]
mod cpu_tests; 