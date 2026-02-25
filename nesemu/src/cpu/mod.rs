#![allow(dead_code)]

use crate::enums::CpuFlag;

mod cpu_opcodes;
mod cpu_opcodes_helper;
mod cpu_call;
mod cpu_flags;
mod cpu_addressing_modes;
mod cpu_stack_pointer;

// 6502/NES エミュレータでは、リセット直後の SP を 0xFD で扱うのが一般的。
// 実機ではリセットシーケンス中にスタック操作相当で 3 回デクリメントされるため、
// 実効的な開始値が 0xFD になる。
const STACK_POINTER_RESET: u8 = 0xFD;

pub struct CPU {
    pub register_a: u8,
    pub register_x: u8,
    pub register_y: u8,
    pub status: u8,
    pub stack_pointer: u8,
    pub program_counter: u16,
    pub ignore_brk: bool, // BRKフラグが立っていてもプログラムを終了しないようにするフラグ（cpuテスト時はfalseのままにする）
    memory: [u8; 0x10000]
}

impl CPU {
    pub fn new() -> Self {
        CPU {
            register_a: 0,
            register_x: 0,
            register_y: 0,
            status: 0,
            stack_pointer: STACK_POINTER_RESET,
            program_counter: 0,
            ignore_brk: false,
            memory: [0; 0x10000],
        }
    }

    pub fn mem_read(&self, addr: u16) -> u8 {
        self.memory[addr as usize]
    }

    pub fn mem_write(&mut self, addr: u16, data: u8) {
        self.memory[addr as usize] = data;
    }

    pub fn mem_read_u16(&mut self, pos: u16) -> u16 {
        let lo = self.mem_read(pos) as u16;
        let hi = self.mem_read(pos + 1) as u16;
        (hi << 8) | (lo as u16)
    }

    pub fn mem_write_u16(&mut self, pos: u16, data: u16) {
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
        self.stack_pointer = STACK_POINTER_RESET;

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
        self.run_with_callback(|_| {});
    }

    pub fn run_with_callback<F>(&mut self, mut callback: F) where F: FnMut(&mut CPU), {
        loop {
            callback(self);
            
            let opcode = self.mem_read(self.program_counter);
            self.program_counter += 1;

            //println!("opcode: {:#04X}", opcode);
            self.call(opcode);

            if !self.ignore_brk {
                // CPU開発時を想定
                // BRK(0x00)により、Breakフラグがセットされていれば終了する
                if self.is_set(CpuFlag::Break) {
                    break
                }
            }
        }
    }
}

// テスト時だけ cpu/cpu_tests/mod.rs をモジュールとして読み込む
#[cfg(test)]
mod cpu_tests; 
