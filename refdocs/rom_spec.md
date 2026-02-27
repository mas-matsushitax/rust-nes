# ROM（Cartridge）仕様メモ（chapter 5 + iNES YAML）

## 概要
- 初期カートリッジは PRG ROM（CPU用コード）と CHR ROM（PPU用グラフィック）の2バンクを持つ。
- PRG ROM は CPU に、CHR ROM は PPU に直結されるため、CPU は CHR ROM に直接アクセスできず、PPU は PRG ROM に直接アクセスできない。
- 後期カートリッジでは、マッパー（拡張ROMやバンク切替）やバッテリバックアップRAMが追加される。

## ROMダンプ（iNES形式）
- エミュレータはカートリッジ本体ではなく、ROMダンプ（iNES）を扱う。
- iNESファイルは複数セクションで構成される。

### セクション構成（順序）
- ヘッダ（16バイト）
- Trainer（512バイト、任意）
- PRG ROM セクション（16KiB単位）
- CHR ROM セクション（8KiB単位）
- PlayChoice-10 セクション（任意）
- タイトル（任意、EOFまで）

```
+----------------+----------------+----------------+----------------+-----------------+--------------+
| Header (16)    | Trainer (512)  | PRG ROM (N*16K)| CHR ROM (M*8K) | PlayChoice-10   | Title (EOF)  |
+----------------+----------------+----------------+----------------+-----------------+--------------+
```

## ヘッダ（16バイト）
- magic: `NES` + `0x1A`
- len_prg_rom: PRG ROM サイズ（16KiB単位）
- len_chr_rom: CHR ROM サイズ（8KiB単位、0ならCHR RAM使用）
- f6: Flags 6
- f7: Flags 7
- len_prg_ram: PRG RAM サイズ（8KiB単位、0なら互換性のため8KiB扱い）
- f9: Flags 9
- f10: Flags 10（非公式）
- reserved: 5バイト（0）

```
Header (16 bytes)
+----+----+----+----+----+----+----+----+----+-----+-----+-----------------+
|  0 |  1 |  2 |  3 |  4 |  5 |  6 |  7 |  8 |  9  |  10 |  11..15         |
+----+----+----+----+----+----+----+----+----+-----+-----+-----------------+
| 'N'| 'E'| 'S'| 1A | PRG| CHR| f6 | f7 | PRG| f9  | f10 | reserved (0)     |
|    |    |    |    | sz | sz |    |    | RAM|     |     |                 |
+----+----+----+----+----+----+----+----+----+-----+-----+-----------------+
```

## Flags 6（f6）
- lower_mapper: Mapper番号の下位4bit
- four_screen: 1なら4-screen VRAM（ミラーリング無視）
- trainer: 1ならTrainerあり（$7000-$71FFの512バイト）
- has_battery_ram: 1ならバッテリバックアップRAM（$6000-$7FFF）あり
- mirroring: 0=水平、1=垂直

```
Flags 6 (bit7..0)
+----+----+----+----+----+----+----+----+
| M3 | M2 | M1 | M0 | F4 | TR | BT | MR |
+----+----+----+----+----+----+----+----+
M3..M0: lower mapper, F4: four_screen, TR: trainer, BT: battery, MR: mirroring
```

## Flags 7（f7）
- upper_mapper: Mapper番号の上位4bit
- format: 2ならNES 2.0
- playchoice10: 1ならPlayChoice-10
- vs_unisystem: 1ならVS Unisystem

```
Flags 7 (bit7..0)
+----+----+----+----+----+----+----+----+
| M7 | M6 | M5 | M4 | F1 | F0 | PC | VS |
+----+----+----+----+----+----+----+----+
M7..M4: upper mapper, F1..F0: format bits, PC: PlayChoice-10, VS: VS Unisystem
```

## Flags 9（f9）
- tv_system: 0=NTSC、1=PAL

## Flags 10（f10, 非公式）
- bus_conflict: 1ならbus conflictあり
- prg_ram: 0ならPRG RAMあり、1ならなし
- tv_system: 0=NTSC、2=PAL、1/3=両対応

## PlayChoice-10 セクション
- INST-ROM: 8192バイト
- PROM: 16バイト Data + 16バイト CounterOut

## タイトル（任意）
- 一部のROMはファイル末尾にタイトルが付く（128バイト、または127バイトの場合がある）。

## 派生値
- mapper = f6.lower_mapper | (f7.upper_mapper << 4)

## マッピング仕様（Mapper 0）
- Mapper 0 は「マッパー無し」で、PRG/CHRはそのまま読み出される。
- CPUアドレス空間の 0x8000..=0xFFFF はカートリッジの PRG ROM に割り当てられる。
- PRG ROM が 16KiB の場合、0x8000..=0xFFFF の上位16KiBは下位16KiBにミラーされる。

```
CPU Address Space (Mapper 0)
+-------------------------------+-------------------------------+
| 0x8000 ..= 0xBFFF            | PRG ROM (bank 0)              |
| 0xC000 ..= 0xFFFF            | PRG ROM (bank 1 or mirror)    |
+-------------------------------+-------------------------------+
```

## ミラーリング種別（画面）
- Horizontal
- Vertical
- Four Screen

## 補足
- 本仕様は iNES 1.0 を前提とし、NES 2.0 は対象外。