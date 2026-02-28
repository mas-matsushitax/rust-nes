# CPU 未実装オプコード一覧

`nesemu/src/cpu/cpu_opcodes.rs` の `todo!("...")` を基に、`refdocs/opscode_defs.json` から名称・対応オプコード・アドレッシングモードを抽出。

| Name | Opcodes | Addressing Modes | Bytes | Status |
| --- | --- | --- | --- | --- |
| ANC | 0x0B, 0x2B | Immediate | 2 | unimplemented |
| ANE | 0x8B | Immediate | 2 | unimplemented |
| ARR | 0x6B | Immediate | 2 | unimplemented |
| ASL | 0x06, 0x0A, 0x0E, 0x16, 0x1E | Absolute, Absolute_X, Accumulator, ZeroPage, ZeroPage_X | 1, 2, 3 | unimplemented |
| ASR | 0x4B | Immediate | 2 | unimplemented |
| CLD | 0xD8 | Implied | 1 | unimplemented |
| CLI | 0x58 | Implied | 1 | unimplemented |
| CLV | 0xB8 | Implied | 1 | unimplemented |
| DCP | 0xC3, 0xC7, 0xCF, 0xD3, 0xD7, 0xDB, 0xDF | Absolute, Absolute_X, Absolute_Y, Indirect_X, Indirect_Y, ZeroPage, ZeroPage_X | 2, 3 | unimplemented |
| DEY | 0x88 | Implied | 1 | unimplemented |
| EOR | 0x41, 0x45, 0x49, 0x4D, 0x51, 0x55, 0x59, 0x5D | Absolute, Absolute_X, Absolute_Y, Immediate, Indirect_X, Indirect_Y, ZeroPage, ZeroPage_X | 2, 3 | unimplemented |
| INY | 0xC8 | Implied | 1 | unimplemented |
| ISB | 0xE3, 0xE7, 0xEF, 0xF3, 0xF7, 0xFB, 0xFF | Absolute, Absolute_X, Absolute_Y, Indirect_X, Indirect_Y, ZeroPage, ZeroPage_X | 2, 3 | unimplemented |
| JAM | 0x02, 0x12, 0x22, 0x32, 0x42, 0x52, 0x62, 0x72, 0x92, 0xB2, 0xD2, 0xF2 | Implied | 1 | unimplemented |
| LAE | 0xBB | Absolute_Y | 3 | unimplemented |
| LAX | 0xA3, 0xA7, 0xAF, 0xB3, 0xB7, 0xBF | Absolute, Absolute_Y, Indirect_X, Indirect_Y, ZeroPage, ZeroPage_Y | 2, 3 | unimplemented |
| LXA | 0xAB | Immediate | 2 | unimplemented |
| ORA | 0x01, 0x05, 0x09, 0x0D, 0x11, 0x15, 0x19, 0x1D | Absolute, Absolute_X, Absolute_Y, Immediate, Indirect_X, Indirect_Y, ZeroPage, ZeroPage_X | 2, 3 | unimplemented |
| PHA | 0x48 | Implied | 1 | unimplemented |
| PHP | 0x08 | Implied | 1 | unimplemented |
| PLA | 0x68 | Implied | 1 | unimplemented |
| PLP | 0x28 | Implied | 1 | unimplemented |
| RLA | 0x23, 0x27, 0x2F, 0x33, 0x37, 0x3B, 0x3F | Absolute, Absolute_X, Absolute_Y, Indirect_X, Indirect_Y, ZeroPage, ZeroPage_X | 2, 3 | unimplemented |
| ROL | 0x26, 0x2A, 0x2E, 0x36, 0x3E | Absolute, Absolute_X, Accumulator, ZeroPage, ZeroPage_X | 1, 2, 3 | unimplemented |
| ROR | 0x66, 0x6A, 0x6E, 0x76, 0x7E | Absolute, Absolute_X, Accumulator, ZeroPage, ZeroPage_X | 1, 2, 3 | unimplemented |
| RRA | 0x63, 0x67, 0x6F, 0x73, 0x77, 0x7B, 0x7F | Absolute, Absolute_X, Absolute_Y, Indirect_X, Indirect_Y, ZeroPage, ZeroPage_X | 2, 3 | unimplemented |
| RTI | 0x40 | Implied | 1 | unimplemented |
| SAX | 0x83, 0x87, 0x8F, 0x97 | Absolute, Indirect_X, ZeroPage, ZeroPage_Y | 2, 3 | unimplemented |
| SBX | 0xCB | Immediate | 2 | unimplemented |
| SED | 0xF8 | Implied | 1 | unimplemented |
| SEI | 0x78 | Implied | 1 | unimplemented |
| SHA | 0x93, 0x9F | Absolute_Y, Indirect_Y | 2, 3 | unimplemented |
| SHS | 0x9B | Absolute_Y | 3 | unimplemented |
| SHX | 0x9E | Absolute_Y | 3 | unimplemented |
| SHY | 0x9C | Absolute_X | 3 | unimplemented |
| SLO | 0x03, 0x07, 0x0F, 0x13, 0x17, 0x1B, 0x1F | Absolute, Absolute_X, Absolute_Y, Indirect_X, Indirect_Y, ZeroPage, ZeroPage_X | 2, 3 | unimplemented |
| SRE | 0x43, 0x47, 0x4F, 0x53, 0x57, 0x5B, 0x5F | Absolute, Absolute_X, Absolute_Y, Indirect_X, Indirect_Y, ZeroPage, ZeroPage_X | 2, 3 | unimplemented |
| STX | 0x86, 0x8E, 0x96 | Absolute, ZeroPage, ZeroPage_Y | 2, 3 | implemented |
| STY | 0x84, 0x8C, 0x94 | Absolute, ZeroPage, ZeroPage_X | 2, 3 | implemented |
| TAY | 0xA8 | Implied | 1 | unimplemented |
| TSX | 0xBA | Implied | 1 | unimplemented |
| TXS | 0x9A | Implied | 1 | unimplemented |
| TYA | 0x98 | Implied | 1 | unimplemented |
