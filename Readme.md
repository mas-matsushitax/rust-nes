## 環境構築

### rustのインストール
以下から、rustup-init.exe（x64）をダウンロードしてインストール
https://rust-lang.org/ja/tools/install/

```shell
rustup-init.exe

refreshenv

rustc --version
```

### vscodeに拡張機能「rust-analyzer」をインストール


### SDL2をインストール

- 以下からSDL2-devel-2.32.2-VC.zipをダウンロードして、SDL2-2.32.2\lib\x64配下を全部、rustupのカレントツールチェーンのlib配下にコピー

https://github.com/libsdl-org/SDL/releases/tag/release-2.32.2

- rustupのカレントツールチェーンのlibの例（ユーザーがAdministrator, カレントツールチェーンがstable-x86_64-pc-windows-msvc）
C:\Users\Administrator\.rustup\toolchains\stable-x86_64-pc-windows-msvc\lib\rustlib\x86_64-pc-windows-msvc\lib

- もしくは、SDL2.dllとSDL2.libをcargo.tomlと同じフォルダにコピー

### 注意

- 作成したexeを配布する際は、SDL2.dllがexeと同一フォルダに必要

## プロジェクトフォルダを作成する

```shell
# プロジェクト名のフォルダを作成する（.gitフォルダは作らない）
cargo new {プロジェクト名} --vcs none
```
