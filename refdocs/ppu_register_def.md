# PPUレジスタ仕様（NES PPU registers）

出典: https://www.nesdev.org/wiki/PPU_registers

本書はNES PPUのCPU側から見えるレジスタ仕様を、NESdev Wiki「PPU registers」を基に日本語で整理したもの。

## 概要
PPUはCPUアドレス空間に8つのメモリマップトレジスタを公開する。名目上の配置は$2000〜$2007だが、アドレスデコードが不完全なため$2008〜$3FFFの範囲で8バイト毎にミラーされる。例えば$3456への書き込みは$2006への書き込みと等価になる。

電源投入/リセット直後、PPUは描画を開始するが、$2000, $2001, $2005, $2006の書き込みは次のフレームのプレレンダースキャンラインに到達するまで無視される。具体的にはCPU/PPUが同時にリセットされた場合、NTSCで約29658 CPUサイクル、PALで約33132 CPUサイクルの間が対象。

### レジスタ概要表

| 名称 | アドレス | ビット | タイプ | 概要 |
| --- | --- | --- | --- | --- |
| PPUCTRL | $2000 | `VPHB SINN` | W | NMI有効化、PPU master/slave、スプライトサイズ、BG/スプライトのパターンテーブル選択、VRAM増分、ネームテーブル選択（スクロールbit8） |
| PPUMASK | $2001 | `BGRs bMmG` | W | 色強調、スプライト/背景の有効、左端8pxの表示制御、グレースケール |
| PPUSTATUS | $2002 | `VSO- ----` | R | VBlank、Sprite 0 hit、Sprite overflow。読み出しで$2005/$2006の書き込みラッチをリセット |
| OAMADDR | $2003 | `AAAA AAAA` | W | OAMアドレス |
| OAMDATA | $2004 | `DDDD DDDD` | RW | OAMデータの読み書き |
| PPUSCROLL | $2005 | `XXXX XXXX YYYY YYYY` | W×2 | スクロールX,Y（2回書き込み） |
| PPUADDR | $2006 | `..AA AAAA AAAA AAAA` | W×2 | VRAMアドレス（上位→下位の2回書き込み） |
| PPUDATA | $2007 | `DDDD DDDD` | RW | VRAMデータ読み書き |
| OAMDMA | $4014 | `AAAA AAAA` | W | OAM DMAのソースページ |

タイプ:
- R: 読み出し
- W: 書き込み
- W×2: 内部2バイト状態へ2回書き込む

## MMIOとオープンバス
PPUはCPUとの通信に内部データバス（ラッチ）を持つ。どのPPUポートに書き込んでもこのラッチは更新される（本来読み取り専用のPPUSTATUSへの書き込みでも同様）。PPUSTATUS, OAMDATA, PPUDATAの読み取りもラッチを更新する。読み取り専用でないレジスタの未使用ビットはこのラッチ値（オープンバス）を返す。少なくとも1ビットは3〜30msで減衰する。

## PPUCTRL ($2000, 書き込み)

```
7  bit  0
---- ----
VPHB SINN
|||| ||||
|||| ||++- Base nametable address
|||| ||    (0 = $2000; 1 = $2400; 2 = $2800; 3 = $2C00)
|||| |+--- VRAM address increment per CPU read/write of PPUDATA
|||| |     (0: add 1, going across; 1: add 32, going down)
|||| +---- Sprite pattern table address for 8x8 sprites
||||       (0: $0000; 1: $1000; ignored in 8x16 mode)
|||+------ Background pattern table address (0: $0000; 1: $1000)
||+------- Sprite size (0: 8x8 pixels; 1: 8x16 pixels)
|+-------- PPU master/slave select
|          (0: read backdrop from EXT pins; 1: output color on EXT pins)
+--------- Vblank NMI enable (0: off, 1: on)
```

要点:
- NMI有効化: VBlank開始（スキャンライン241, ドット1）でNMIを発生させる。VBlank検出の信頼手段はNMI。
- PPUSTATUSのVBlankフラグが1の間にNMIを0→1にすると即時NMIが発生する。VBlank中にPPUSTATUSを未読だとこの条件が成立することがあるため、NMI有効化前にPPUSTATUS読み出しでVBlankフラグをクリアするのが安全。
- スクロールのbit8: PPUCTRLのbit0/1はスクロールX/Yの9bit目として扱える。PPUSCROLLと合わせて設定する必要がある。

スクロールbit8の図:

```
7  bit  0
---- ----
.... ..YX
       ||
       |+- X scroll position bit 8 (add 256 to X)
       +-- Y scroll position bit 8 (add 240 to Y)
```

マスター/スレーブとEXTピン:
- bit6は実機では基本的にセット非推奨。EXTピン経由の出力挙動が変わり、未改造NESでは短絡リスクがある。

ビット0レース条件:
- VBlank外の特定タイミング（ドット257開始の書き込み）で、次のスキャンラインが誤ったネームテーブルから描画されることがある。

## PPUMASK ($2001, 書き込み)

```
7  bit  0
---- ----
BGRs bMmG
|||| ||||
|||| |||+- Greyscale (0: normal color, 1: greyscale)
|||| ||+-- 1: Show background in leftmost 8 pixels, 0: Hide
|||| |+--- 1: Show sprites in leftmost 8 pixels, 0: Hide
|||| +---- 1: Enable background rendering
|||+------ 1: Enable sprite rendering
||+------- Emphasize red (green on PAL/Dendy)
|+-------- Emphasize green (red on PAL/Dendy)
+--------- Emphasize blue
```

要点:
- 背景/スプライトのどちらかが有効ならレンダリングは動作し、無効側は透過扱い。
- 両方無効だと描画停止し、バックドロップ色のみ表示。
- 描画中はVRAM/OAMへのCPUアクセスが制限されるため、更新はVBlank中または描画無効時に行う。
- 左端8px非表示設定でスプライト/背景の縁アーティファクトを抑制可能。

色制御:
- グレースケールは色値と$30のANDで実現され、黒が無い点に注意。
- 強調（emphasis）は選択色成分以外を暗くして相対的に強調する。PAL/Dendyはビット順が異なる。RGB PPUでは挙動が異なる。

## PPUSTATUS ($2002, 読み出し)

```
7  bit  0
---- ----
VSOx xxxx
|||| ||||
|||+-++++- (PPU open bus or 2C05 PPU identifier)
||+------- Sprite overflow flag
|+-------- Sprite 0 hit flag
+--------- Vblank flag, cleared on read
```

要点:
- 読み出しでVBlankフラグがクリアされる。
- 読み出し副作用で内部wレジスタ（$2005/$2006の書き込みトグル）がクリアされる。

VBlankフラグ:
- スキャンライン241ドット1でセット。
- 読み取りは信頼性が低い。設定直前のドットで読み取ると0が返り、その後のVBlankを見逃す可能性がある。NMI推奨。

Sprite 0 hit:
- OAM先頭（Sprite 0）と背景の不透明ピクセルが重なった時に立つ。
- 1フレームに1回のみセットされる。HUDなどのタイミング同期に使われる。
- 背景/スプライト無効の領域（左端8px非表示含む）では検出されない。

Sprite overflow:
- 本来は「1スキャンラインに9個以上」でセットされる想定だが、実装バグで偽陽性/偽陰性がある。

2C05識別:
- アーケードPPU 2C05系はオープンバスの代わりに識別値を返す。

## OAMADDR ($2003, 書き込み)

```
7  bit  0
---- ----
AAAA AAAA
|||| ||||
++++-++++- OAM address
```

要点:
- OAM読み書き位置の指定。多くのゲームは$00を書いてOAMDMAを使う。
- レンダリング中はOAMADDRが強制的に0へ戻されるタイミングがある。
- 2C02GではOAMADDR書き込みでOAM破壊が起こる報告があり、全OAM更新をDMAで行うのが安全。

## OAMDATA ($2004, 読み書き)

```
7  bit  0
---- ----
DDDD DDDD
|||| ||||
++++-++++- OAM data
```

要点:
- 書き込み後にOAMADDRがインクリメントされる。読み出しではインクリメントされない。
- レンダリング中の書き込みはOAMに反映されず、OAMADDRのグリッチ的な増加だけが起きることがある。エミュレーションでは無視が推奨。
- 旧型PPUでは読み出し不可の場合がある。

## PPUSCROLL ($2005, 書き込み×2)

```
1st write
7  bit  0
---- ----
XXXX XXXX
|||| ||||
++++-++++- X scroll bits 7-0 (bit 8 in PPUCTRL bit 0)

2nd write
7  bit  0
---- ----
YYYY YYYY
|||| ||||
++++-++++- Y scroll bits 7-0 (bit 8 in PPUCTRL bit 1)
```

要点:
- 2回書き込みでX→Yの順。どちらかは内部wレジスタで決まる。
- PPUCTRLのネームテーブルbitと合わせて9bitスクロールを指定する。
- 縦スクロールの240〜255は「無効」領域で、属性テーブルがタイルとして参照される。
- PPUADDRと内部状態を共有するため、PPUADDR書き込み後にPPUSCROLL/PPUCTRLを書き直す必要がある。

## PPUADDR ($2006, 書き込み×2)

```
1st write  2nd write
15 bit  8  7  bit  0
---- ----  ---- ----
..AA AAAA  AAAA AAAA
  || ||||  |||| ||||
  ++-++++--++++-++++- VRAM address
```

要点:
- 上位→下位の2回書き込み。
- PPUADDR/PPUSCROLLは内部wレジスタを共有するため、PPUSTATUS読出しでwをリセットしてから書く。
- PPUアドレス空間は14bit ($0000〜$3FFF)。書き込む16bit値の上位2bitは無視される。
- PPUADDR高バイト書き込み時に内部tレジスタのbit14は0に強制される。

補足:
- 画面描画中のPPUADDR/PPUSCROLL書き換えでラスタ効果が可能。
- パレット書き込み後にアドレスを$3F00等へ戻してから別領域へ移ることでパレット破損を回避できるワークアラウンドが存在。
- 特定タイミングで2回目の書き込みを行うと、スクロール片軸が書き込み値と現在値のANDになるバスコンフリクトが発生。

## PPUDATA ($2007, 読み書き)

```
7  bit  0
---- ----
DDDD DDDD
|||| ||||
++++-++++- VRAM data
```

要点:
- アクセス後、PPUADDRがPPUCTRLの増分設定（+1または+32）で更新される。
- 描画中のアクセスはグリッチやVRAM破壊を起こすため、基本はVBlankまたは描画OFF時のみ。
- VRAMアクセス後はスクロールが乱れるため、PPUSCROLL/PPUCTRLを書き直すのが一般的。

PPUDATAリードバッファ:
- 読み出しは即時データではなく内部バッファの値が返る。
- 実アドレスの値は次の読み出しで返るため、最初の読み出しは捨て読み（バッファのプライム）が必要。
- バッファはPPUDATA読み出しでのみ更新され、描画等では変化しない。

パレットRAM読み出し:
- 後期PPUでは$3F00-$3FFF読み出しが「即時返却」だが、同時に下層の通常VRAM読み出しがバッファへ入る。
- パレット読み出し機能はPPU世代により差があり、信頼してはいけない。

DPCMとの競合:
- APU DPCMサンプルのフェッチと$2007読み出しが衝突すると、余分な読み出しでアドレスが1回余計に進み、1バイト飛ばされる可能性がある。

## OAMDMA ($4014, 書き込み)

```
7  bit  0
---- ----
AAAA AAAA
|||| ||||
++++-++++- Source page (high byte of source address)
```

要点:
- CPUを停止させ、指定ページ（256バイト）をOAMへDMA転送する。
- 転送は常に256バイトで、ソースの下位バイトは$00固定。
- 513または514サイクルを消費し、1バイト読み出し+OAMDATA書き込みを256回行う。
- OAM破壊を避けるため、DMA前にOAMADDRへ0を書いておくのが推奨。
- PALではVBlankが長いため強制リフレッシュ期間があり、OAMDMAできる時間帯が制約される。

## 内部レジスタ
PPUにはCPUから直接アクセスできない内部レジスタが4つある。

- v: 描画中は現在のスクロール位置、描画外は現在のVRAMアドレス。
- t: 描画中は次のスキャンラインのスクロール開始位置。描画外はスクロール/VRAMアドレスの一時保持。
- x: fine Xスクロール（描画中）。
- w: PPUSCROLL/PPUADDRへの書き込み順を示すトグル。PPUSTATUS読み出しでクリア。

