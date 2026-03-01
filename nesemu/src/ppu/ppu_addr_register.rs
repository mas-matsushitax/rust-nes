pub struct AddrRegister {
    value: (u8, u8),
    hi_ptr: bool,
}

// PPU readのフロー図（PPUADDR(0x2006)に要求アドレス(以下の場合0x0600)を書き込み、PPUDATA(0x2007)をリードしてデータ取得）
//
//    CPU                PPU               CHR ROM
//     |                  |                   |
//     | write [0x2006]=0x06                  |
//     |----------------->|                   |
//     |                  |                   |
//     | write [0x2006]=0x00                  |
//     |----------------->|                   |
//     |                  |                   |
//     |  read [0x2007]   |                   |
//     |----------------->|                   |
//     |                  |                   |
//     | return internal buffer               |
//     |< - - - - - - - - |                   |
//     |                  |                   |
//     |                  |   read [0x0600]   |
//     |                  |------------------>|
//     |                  |                   |
//     |                  |       data        |
//     |                  |< - - - - - - - - -|
//     |                  |                   |
//     |                  |--+ Store data in  |
//     |                  |  | internal buffer|
//     |                  |<-+                |
//     |                  |                   |
//     |                  |--+ Increment Addr |
//     |                  |  | reg (0x2006)   |
//     |                  |<-+                |
//     |                  |                   |
//     |  read [0x2007]   |                   |
//     |----------------->|                   |
//     |                  |                   |
//     | return internal buffer               |
//     |< - - - - - - - - |                   |
//     |                  |                   |
impl AddrRegister {
    pub fn new() -> Self {
        AddrRegister { 
            value: (0, 0), // hi byte first, lo byte second.
            hi_ptr: true,
        }
    }

    // PPUSTATUS読出しなどで書き込みラッチを初期化するために使う。
    // 次のPPUADDR書き込みを「上位バイト」として扱う。
    pub fn reset_latch(&mut self) {
        self.hi_ptr = true;
    }

    fn set(&mut self, data: u16) {
        self.value.0 = (data >> 8) as u8;
        self.value.1 = (data & 0xFF) as u8;
    }

    pub fn update(&mut self, data: u8) {
        if self.hi_ptr {
            self.value.0 = data;
        } else {
            self.value.1 = data;
        }

        // PPUアドレス空間は14bit ($0000〜$3FFF)。そのため、0x3FFFより高いアドレスの場合は、アドレス16bit値の上位2bitは無視する。
        if self.get() > 0x3FFF {
            self.set(self.get() & 0x3FFF);
        }
        self.hi_ptr = !self.hi_ptr;
    }

    pub fn increment(&mut self, inc: u8) {
        // PPUDATAにアクセス後、PPUADDRがPPUCTRLの増分設定（+1または+32）でインクリメントされる。
        let lo = self.value.1;
        self.value.1 = self.value.1.wrapping_add(inc);
        if lo > self.value.1 {
            self.value.0 = self.value.0.wrapping_add(1);
        }
        // PPUアドレス空間は14bit ($0000〜$3FFF)。そのため、0x3FFFより高いアドレスの場合は、アドレス16bit値の上位2bitは無視する。
        if self.get() > 0x3FFF {
            self.set(self.get() & 0x3FFF);
        }
    }

    pub fn get(&self) -> u16 {
        // 現在のアドレスを返す。
        ((self.value.0 as u16) << 8) | (self.value.1 as u16)
    }
}
