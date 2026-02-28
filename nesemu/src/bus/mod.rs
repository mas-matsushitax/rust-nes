use crate::{rom::Rom, traits::Mem};

pub struct Bus {
    cpu_vram: [u8; 2048],
    rom: Option<Rom>,
}

impl Bus {
    pub fn new() -> Self {
        Bus {
            cpu_vram: [0; 2048],
            rom: None,
        }
    }

    pub fn set_rom(&mut self, rom: Rom) {
        self.rom = Some(rom);
    }

    fn read_prg_rom(&self, mut addr: u16) -> u8 {
        let rom = self.rom.as_ref().expect("ROM is not set");
        addr -= 0x8000;
        if rom.prg_rom.len() == 0x4000 && addr >= 0x4000 {
            // mirror if needed
            addr = addr % 0x4000;
        }
        rom.prg_rom[addr as usize]
    }
}

const RAM: u16 = 0x0000;
const RAM_MIRRORS_END: u16 = 0x1FFF;
const PPU_REGISTERS: u16 = 0x2000;
const PPU_REGISTERS_MIRRORS_END: u16 = 0x3FFF;

impl Mem for Bus {
    fn mem_read(&self, addr: u16) -> u8 {
        match addr {
            RAM ..= RAM_MIRRORS_END => {
                // NESのRAMの実質有効範囲は11bit(2kb)
                let mirror_down_addr = addr & 0b00000111_11111111;
                self.cpu_vram[mirror_down_addr as usize]
            }
            PPU_REGISTERS ..= PPU_REGISTERS_MIRRORS_END => {
                // PPUのレジスタの実質有効範囲は0x2000～0x2007
                let _mirror_down_addr = addr & 0b00100000_00000111;
                todo!("PPU is not supported yet")
            }
            0x8000..=0xFFFF => self.read_prg_rom(addr),
            _ => {
                println!("Ignoreing mem access at {:#06X}", addr);
                0
            }
        }
    }

    fn mem_write(&mut self, addr: u16, data: u8) {
        match addr {
            RAM ..= RAM_MIRRORS_END => {
                // NESのRAMの実質有効範囲は11bit(2kb)
                let mirror_down_addr = addr & 0b00000111_11111111;
                self.cpu_vram[mirror_down_addr as usize] = data;
            }
            PPU_REGISTERS ..= PPU_REGISTERS_MIRRORS_END => {
                // PPUのレジスタの実質有効範囲は0x2000～0x2007
                let _mirror_down_addr = addr & 0b00100000_00000111;
                todo!("PPU is not supported yet")
            }
            0x8000..=0xFFFF => {
                panic!("Attempt to write to Cartridge ROM space")                
            },
            _ => {
                println!("Ignoreing mem write-access at {:#06X}", addr);
            }
        }
    }
}

// テストは src/bus/bus_tests/mod.rs で管理
#[cfg(test)]
mod bus_tests;
