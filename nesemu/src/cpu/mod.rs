#![allow(dead_code)]

use crate::bus::Bus;
use crate::enums::CpuFlag;
use crate::traits::Mem;

mod cpu_opcodes;
mod cpu_opcodes_helper;
mod cpu_call;
mod cpu_flags;
mod cpu_addressing_modes;
mod cpu_stack_pointer;
pub mod cpu_trace;

// 6502/NES エミュレータでは、リセット直後の SP を 0xFD で扱うのが一般的。
// 実機ではリセットシーケンス中にスタック操作相当で 3 回デクリメントされるため、
// 実効的な開始値が 0xFD になる。
const STACK_POINTER_RESET: u8 = 0xFD;

const FLAGS_RESET: u8 = (CpuFlag::Unused as u8) | (CpuFlag::InterruptDisable as u8);

pub struct CPU {
    pub register_a: u8,
    pub register_x: u8,
    pub register_y: u8,
    pub status: u8,
    pub stack_pointer: u8,
    pub program_counter: u16,
    pub ignore_brk: bool, // BRKフラグが立っていてもプログラムを終了しないようにするフラグ（cpuテスト時はfalseのままにする）
    pub bus: Bus
}


impl CPU {
    pub fn new(bus: Bus) -> Self {
        CPU {
            register_a: 0,
            register_x: 0,
            register_y: 0,
            status: FLAGS_RESET,
            stack_pointer: STACK_POINTER_RESET,
            program_counter: 0,
            ignore_brk: false,
            bus: bus,
        }
    }

    pub fn reset(&mut self) {
        self.register_a = 0;
        self.register_x = 0;
        self.register_y = 0;
        self.status = FLAGS_RESET;
        self.stack_pointer = STACK_POINTER_RESET;

        self.program_counter = self.mem_read_u16(0xFFFC)
    }

    pub fn load(&mut self, addr: u16, program: Vec<u8>) {
        for (offset, byte) in program.iter().enumerate() {
            let pos = addr.wrapping_add(offset as u16);
            self.mem_write(pos, *byte);
        }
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

impl Mem for CPU {
    fn mem_read(&mut self, addr: u16) -> u8 {
        self.bus.mem_read(addr)
    }

    fn mem_write(&mut self, addr: u16, data: u8) {
        self.bus.mem_write(addr, data);
    }

    fn mem_read_u16(&mut self, pos: u16) -> u16 {
        self.bus.mem_read_u16(pos)
    }

    fn mem_write_u16(&mut self, pos: u16, data: u16) {
        self.bus.mem_write_u16(pos, data);
    }
}


// テスト時だけ cpu/cpu_tests/mod.rs をモジュールとして読み込む
#[cfg(test)]
mod cpu_tests; 



