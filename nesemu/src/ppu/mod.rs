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
    pub fn new(chr_rom: Vec<u8>, mirroring: Mirroring) -> Self {
        NesPpu {
            chr_rom,
            mirroring,
            vram: [0; 2048],
            oam_data: [0; 64 * 4],
            palette_table: [0; 32],
            ctrl: ControlRegister::new(),
            addr: AddrRegister::new(),
            internal_data_buf: 0,
        }
    }
    
    pub fn write_to_ppu_ctrl(&mut self, value: u8) {
        self.ctrl.update(value);
    }

    pub fn write_to_ppu_addr(&mut self, value: u8) {
        self.addr.update(value);
    }

    pub fn increment_vram_addr(&mut self) {
        self.addr.increment(self.ctrl.vram_addr_increment());
    }

    pub fn read_data(&mut self) -> u8 {
        let addr = self.addr.get();
        self.increment_vram_addr();

        match addr {
            // chr_rom (8KB)
            0..=0x1FFF => {
                let result = self.internal_data_buf;
                self.internal_data_buf = self.chr_rom[addr as usize];
                result
            }
            // vram (4KB)
            0x2000..=0x2FFF => {
                let result = self.internal_data_buf;
                self.internal_data_buf = self.vram[self.mirror_vram_addr(addr) as usize];
                result
            }
            // unused (0x2000..=0x2EFF からのミラー)
            0x3000..=0x3EFF => panic!("addr space 0x3000..0x3EFF is not expected to be used, requested = {addr:#06X}"),
            // palette table (256byte) ※実体は0x3F00..0x3F1Fまでの32byte、後はミラー
            0x3F00..=0x3FFF => {
                self.palette_table[(addr - 0x3F00) as usize]
            }
            _ => panic!("unexpected access to mirrored space {addr:#06X}")
        }
    }

    pub fn write_to_data(&mut self, value: u8) {
        let addr = self.addr.get();

        match addr {
            // chr_rom (8KB)
            0..=0x1fff => println!("Attempt to write to chr rom space {addr:#06X}"), 
            // vram (4KB)
            0x2000..=0x2FFF => {
                self.vram[self.mirror_vram_addr(addr) as usize] = value;
            }
            // unused (0x2000..=0x2EFF からのミラー)
            0x3000..=0x3EFF => panic!("addr space 0x3000..0x3EFF is not expected to be used, requested = {addr:#06X}"),
            // palette table (256byte) ※実体は0x3F00..0x3F1Fまでの32byte、後はミラー
            0x3F00..=0x3FFF => {
                self.palette_table[(addr - 0x3F00) as usize] = value
            }
            _ => panic!("unexpected access to mirrored space {addr:#06X}")
        }
        
        // 書き込み時もアドレスレジスタをインクリメントする
        self.increment_vram_addr();
    }

    // VRAMの実体は1KB+1KBの合計2KB。それをミラーリングして4KBのアドレス空間を確保している。
    // ミラーリングは2種類（Horizontal, Vertical）。図示すると以下のようになる。
    //
    // VRAM実体アドレス:
    //   A:0x0000-0x03FF (1KB)
    //   B:0x0400-0x07FF (1KB)
    //
    // VRAM仮想アドレス(name table index : address):
    //   [0:0x2000] [1:0x2400]
    //   [2:0x2800] [3:0x2C00]
    //
    // Horizontal:
    //   [ A ] [ a ]
    //   [ B ] [ b ]
    //
    // Vertical:
    //   [ A ] [ B ]
    //   [ a ] [ b ]
    //
    pub fn mirror_vram_addr(&self, addr: u16) -> u16 {
        let mirrored_vram = addr & 0x2FFF; // mirror down 0x3000-0x3EFF to 0x2000-0x2EFF
        let vram_index = mirrored_vram - 0x2000; // to vram vector
        let name_table = vram_index / 0x400; // to the name table index
        match (&self.mirroring, name_table) {
            (Mirroring::Horizontal, 1) => vram_index - 0x400,
            (Mirroring::Horizontal, 2) => vram_index - 0x400,
            (Mirroring::Horizontal, 3) => vram_index - 0x800,
            (Mirroring::Vertical, 2) => vram_index - 0x800,
            (Mirroring::Vertical, 3) => vram_index - 0x800,
            _ => vram_index,
        }
    }
}

// テストは src/ppu/ppu_tests/mod.rs で管理
#[cfg(test)]
mod ppu_tests;

