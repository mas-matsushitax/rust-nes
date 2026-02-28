# CpuFlag Definition

## 用語メモ

- `borrow`（ボロー/借り）:
  - 減算で「上位桁から 1 を借りる必要がある状態」を指す。
  - 6502 の `SBC/CMP/CPX/CPY` では Carry の意味が加算時と逆向きになり、  
    **Carry=1 は「borrow なし」**、**Carry=0 は「borrow あり」** を表す。
- `overflow`:
  - ここでの `Overflow` は「符号付き演算として表現範囲を超えたか」の判定。
  - 非符号の桁あふれ（Carry）とは別概念。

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
- SBC/CMP 後: **borrow（借り）なし**ならセット（`>=` 判定として使える）。
- ASL/LSR/ROL/ROR 後: シフトアウトされたビットを保持。
- `SEC`/`CLC` で直接セット/クリア可能。

補足:
- 加算時（ADC）:
  - `A + M + C` の 9bit 目が立ったら Carry=1。
- 減算時（SBC 相当）:
  - `A - M - (1-C)` の結果、borrow が不要なら Carry=1。
  - 直感と逆に見えるが、6502 ではこの定義が仕様。
- 比較命令（CMP/CPX/CPY）:
  - 内部的には減算相当で比較するため、`register >= operand` で Carry=1。

### `CpuFlag::Zero` (Z, bit1)
- 多くの演算命令で、結果が 0 のときセット。

補足:
- 比較命令では「演算結果を書き戻さず」、比較差分が 0 かどうかだけで Zero を更新する。

### `CpuFlag::InterruptDisable` (I, bit2)
- セット時は IRQ を禁止（NMI, BRK, RESET は影響を受けない）。
- `SEI`/`CLI` で直接セット/クリア可能。
- 割り込み進入時に自動セットされ、`RTI` で復帰時に復元される。

### `CpuFlag::Decimal` (D, bit3)
- NES では十進モードは無効（演算への実効影響なし）。
- ただしビット自体は存在し、`SED`/`CLD` で変更可能。

補足:
- 2A03（NES CPU）は BCD 演算を実行しないため、D を変えても ADC/SBC の計算方式は変わらない。

### `CpuFlag::Break` (B, bit4)
- B (Break) は実際のフラグではなく、スタックへ push されるときだけ値が作られる。PLP/RTI で取り出すときは B は無視される（=復元されない）。(masswerk.at (https://www.masswerk.at/6502/6502_instruction_set.html?utm_source=openai))
- CPU 内部に常駐する通常フラグというより、**push されるステータス値上の意味**として使われる。
- NMI/IRQ で push されるときは 0、BRK/PHP で push されるときは 1。
- IRQ と BRK は同じベクタを使うため、スタック上の B 値で区別する実装がある。

### `CpuFlag::Unused` (U, bit5)
- bit5（Unused/Reserved）は常に 1 として扱われる。P をスタックへ保存/復元するときも 1 にするのが前提。
- CPU 動作への直接効果はない。
- スタックへ push されるステータス値では 1 として扱われる。

### `CpuFlag::Overflow` (V, bit6)
- ADC/SBC で、符号付き演算として不正なオーバーフロー時にセット。
- BIT では対象オペランドの bit6 を直接ロード。
- `CLV` でクリア可能（NES CPU に V を直接セットする専用命令はない）。

補足:
- 典型例（8bit 符号付き）:
  - `0x50(+80) + 0x50(+80) = 0xA0(-96)` は符号破綻なので Overflow=1。
  - 一方で `0xFF + 0x01 = 0x00` は Carry=1 でも Overflow=0（符号破綻ではない）。

### `CpuFlag::Negative` (N, bit7)
- 多くの演算命令で、結果の bit7 を保持。
- BIT では対象オペランドの bit7 を直接ロード。

補足:
- 2の補数表現では bit7 は符号ビットなので、N=1 は「負値相当」を示すことが多い。
- ただし N は「符号付きとして妥当か」は示さない（それは Overflow と組み合わせて判断）。

## スタック push/pull の注意

- PHP/PLP は P レジスタをスタック経由で保存/復元する。
- NMI/IRQ/BRK は暗黙にステータスをスタックへ push する。
- RTI は暗黙にステータスを pull する。
- B/U ビットは「CPU内部レジスタそのもの」ではなく、push される値の文脈に依存する。

実装時の注意:
- `Break` は「常時保持される単純な1bitレジスタ」としてではなく、  
  push するタイミングの文脈（BRK/PHP か IRQ/NMI か）で意味が変わる値として扱う。
- テストでは `status` レジスタ値だけでなく、**スタックに積まれた値**を検証すると誤実装を見つけやすい。

## Source

- NESdev Wiki: `Status flags` [https://www.nesdev.org/wiki/Status_flags]
