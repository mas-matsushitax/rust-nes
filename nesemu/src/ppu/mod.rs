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
}

impl NesPpu {
    fn write_to_ppu_ctrl(&mut self, value: u8) {
        self.ctrl.update(value);
    }

    fn write_to_ppu_addr(&mut self, value: u8) {
        self.addr.update(value);
    }
}

// テストは src/ppu/ppu_tests/mod.rs で管理
#[cfg(test)]
mod ppu_tests;

