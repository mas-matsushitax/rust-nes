#![allow(dead_code)]

use crate::{enums::Mirroring, ppu::{ppu_addr_register::AddrRegister, ppu_ctrl_register::ControlRegister}};

mod ppu_addr_register;
mod ppu_ctrl_register;

pub struct NesPpu {
    pub chr_rom: Vec<u8>, // カートリッジに保存されたゲームのビジュアル
    pub palette_table: [u8; 32],  // 画面で使用されるパレットテーブルを保持するための内部メモリ
    pub vram: [u8; 2048],  // 背景情報を保持するための2KiBのスペースバンク
    pub oam_data: [u8; 256],  // スプライトの状態を保持するための内部メモリ

    pub mirroring: Mirroring,  // ミラーリング種別。カートリッジから提供される

    pub ctrl: ControlRegister, // PPUCTRL(0x2000)
    pub addr: AddrRegister, // PPUADDR/PPUDATA(0x2006, 0x2007)

    pub internal_data_buf: u8
}

impl NesPpu {
    fn write_to_ppu_ctrl(&mut self, value: u8) {
        self.ctrl.update(value);
    }

    fn write_to_ppu_addr(&mut self, value: u8) {
        self.addr.update(value);
    }

    fn increment_vram_addr(&mut self) {
        self.addr.increment(self.ctrl.vram_addr_increment());
    }

    fn read_data(&mut self) -> u8 {
        let addr = self.addr.get();
        self.increment_vram_addr();

        match addr {
            // chr_rom (4KB)
            0..=0x1FFF => {
                let result = self.internal_data_buf;
                self.internal_data_buf = self.chr_rom[addr as usize];
                result
            }
            // vram (2KB)
            0x2000..=0x2FFF => todo!("read from RAM"), // 4KB
            // vram (2KB)
            0x3000..=0x3EFF => panic!("addr space 0x3000..0x3EFF is not expected to be used, requested = {addr:#06X}"),
            // palette table (256byte) ※実体は0x3F00..0x3F1Fまでの32byte、後はミラー
            0x3F00..=0x3FFF => {
                self.palette_table[(addr - 0x3F00) as usize]
            }
            _ => panic!("unexpected access to mirrored space {addr:#06X}")
        }
    }
}

// テストは src/ppu/ppu_tests/mod.rs で管理
#[cfg(test)]
mod ppu_tests;

