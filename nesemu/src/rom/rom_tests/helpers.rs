pub(super) fn build_rom(
    prg_pages: u8,
    chr_pages: u8,
    flags6: u8,
    flags7: u8,
    prg_fill: u8,
    chr_fill: u8,
    with_trainer: bool,
) -> Vec<u8> {
    let mut raw = Vec::new();
    raw.extend_from_slice(&[0x4E, 0x45, 0x53, 0x1A]); // NES<EOF>
    raw.push(prg_pages);
    raw.push(chr_pages);

    let mut f6 = flags6;
    if with_trainer {
        f6 |= 0b0000_0100;
    }
    raw.push(f6);
    raw.push(flags7);

    raw.push(0); // PRG RAM size
    raw.push(0); // f9
    raw.push(0); // f10
    raw.extend_from_slice(&[0, 0, 0, 0, 0]); // reserved

    if with_trainer {
        raw.extend(std::iter::repeat(0xEE).take(512));
    }

    let prg_size = prg_pages as usize * 0x4000;
    let chr_size = chr_pages as usize * 0x2000;
    raw.extend(std::iter::repeat(prg_fill).take(prg_size));
    raw.extend(std::iter::repeat(chr_fill).take(chr_size));

    raw
}
