# CpuFlag Definition

このドキュメントは `refdocs/temp.html`（NESdev Wiki: Status flags）を基に、  
本プロジェクトの `CpuFlag` 列挙名に合わせて整理したものです。

## Bit Layout (P register)

`P`（Processor Status）のビット割り当て:

```text
7  bit  0
---- ----
NVUB DIZC
|||| ||||
|||| |||+- Carry
|||| ||+-- Zero
|||| |+--- InterruptDisable
|||| +---- Decimal
|||+------ Break (stack push時のB相当)
||+------- Unused (CPU効果なし; push時は1扱い)
|+-------- Overflow
+--------- Negative
```

## CpuFlag 一覧

### `CpuFlag::Carry` (C, bit0)
- ADC 後: 加算のキャリー結果。
- SBC/CMP 後: 借りなしならセット（`>=` 判定として使える）。
- ASL/LSR/ROL/ROR 後: シフトアウトされたビットを保持。
- `SEC`/`CLC` で直接セット/クリア可能。

### `CpuFlag::Zero` (Z, bit1)
- 多くの演算命令で、結果が 0 のときセット。

### `CpuFlag::InterruptDisable` (I, bit2)
- セット時は IRQ を禁止（NMI, BRK, RESET は影響を受けない）。
- `SEI`/`CLI` で直接セット/クリア可能。
- 割り込み進入時に自動セットされ、`RTI` で復帰時に復元される。

### `CpuFlag::Decimal` (D, bit3)
- NES では十進モードは無効（演算への実効影響なし）。
- ただしビット自体は存在し、`SED`/`CLD` で変更可能。

### `CpuFlag::Break` (B, bit4)
- CPU 内部に常駐する通常フラグというより、**push されるステータス値上の意味**として使われる。
- NMI/IRQ で push されるときは 0、BRK/PHP で push されるときは 1。
- IRQ と BRK は同じベクタを使うため、スタック上の B 値で区別する実装がある。

### `CpuFlag::Unused` (U, bit5)
- CPU 動作への直接効果はない。
- スタックへ push されるステータス値では 1 として扱われる。

### `CpuFlag::Overflow` (V, bit6)
- ADC/SBC で、符号付き演算として不正なオーバーフロー時にセット。
- BIT では対象オペランドの bit6 を直接ロード。
- `CLV` でクリア可能（NES CPU に V を直接セットする専用命令はない）。

### `CpuFlag::Negative` (N, bit7)
- 多くの演算命令で、結果の bit7 を保持。
- BIT では対象オペランドの bit7 を直接ロード。

## スタック push/pull の注意

- PHP/PLP は P レジスタをスタック経由で保存/復元する。
- NMI/IRQ/BRK は暗黙にステータスをスタックへ push する。
- RTI は暗黙にステータスを pull する。
- B/U ビットは「CPU内部レジスタそのもの」ではなく、push される値の文脈に依存する。

## Source

- NESdev Wiki: `Status flags`
  - 元HTML: `refdocs/temp.html`
