# Required Opcodes For snake_game GAME_CODE

- Source: `nesemu/src/snake_game.rs` (`GAME_CODE`)
- Analysis: static control-flow walk from `0x0600`
- Reachable instructions: 164
- Unique opcode functions: 27

Priority rule:
- `P0`: required to start and keep control flow running
- `P1`: core game-loop logic after startup
- `P2`: auxiliary paths / lower immediate impact

| Priority | Function (`cpu_opcodes.rs`) | AddressingMode in GAME_CODE | Reachable Count | First PC | Status |
| --- | --- | --- | ---: | --- | --- |
| P0 | `jsr` | Absolute | 13 | `0x600` | implemented |
| P0 | `rts` | Implied | 21 | `0x60C` | implemented |
| P0 | `lda` | Immediate, ZeroPage, ZeroPage_X | 32 | `0x60D` | implemented |
| P0 | `sta` | Indirect_X, Indirect_Y, ZeroPage, ZeroPage_X | 20 | `0x60F` | implemented |
| P0 | `jmp` | Absolute | 4 | `0x64A` | implemented |
| P0 | `cmp` | Immediate, ZeroPage | 11 | `0x64F` | implemented |
| P0 | `beq` | Relative | 10 | `0x651` | implemented |
| P0 | `bit` | ZeroPage | 5 | `0x662` | implemented |
| P0 | `bne` | Relative | 8 | `0x664` | implemented |
| P1 | `and` | Immediate | 2 | `0x630` | implemented |
| P1 | `adc` | Immediate | 2 | `0x633` | implemented |
| P1 | `inc` | ZeroPage | 4 | `0x6A0` | implemented |
| P1 | `ldx` | Immediate, ZeroPage | 5 | `0x6A8` | implemented |
| P1 | `inx` | Implied | 2 | `0x6B6` | implemented |
| P1 | `cpx` | ZeroPage | 1 | `0x6B8` | implemented |
| P1 | `dex` | Implied | 3 | `0x6C5` | implemented |
| P1 | `bpl` | Relative | 1 | `0x6CC` | implemented |
| P1 | `lsr` | Accumulator | 4 | `0x6D0` | implemented |
| P1 | `bcs` | Relative | 5 | `0x6D1` | implemented |
| P1 | `sec` | Implied | 1 | `0x6DE` | implemented |
| P1 | `sbc` | Immediate | 1 | `0x6DF` | implemented |
| P1 | `bcc` | Relative | 1 | `0x6E3` | implemented |
| P1 | `dec` | ZeroPage | 2 | `0x6E6` | implemented |
| P2 | `clc` | Implied | 2 | `0x632` | implemented |
| P2 | `txa` | Implied | 1 | `0x6C6` | implemented |
| P2 | `ldy` | Immediate | 1 | `0x719` | implemented |
| P2 | `nop` | Implied | 2 | `0x72F` | implemented |

## Suggested Implementation Order

1. Finish all `P0` entries with `Status = todo`.
2. Then finish `P1` entries with `Status = todo`.
3. Finally finish `P2` entries with `Status = todo`.
