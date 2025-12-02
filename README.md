# STM32F4 Baremetal (Rust)

STM32F401RE (Nucleo-F401RE) 向けのベアメタルRustプロジェクト。  
PA5のLEDを点滅させるサンプルアプリケーション。

## 機能

- PA5 LED点滅 (Nucleoボード搭載LED)
- RTTログ出力 (リアルタイムデバッグ)
- OpenOCDによるブレークポイントデバッグ

## 開発環境

| 項目 | 内容 |
|------|------|
| 言語 | Rust (stable) |
| ターゲット | thumbv7em-none-eabihf (Cortex-M4F) |
| 書き込み | probe-rs または OpenOCD |
| デバッガ | OpenOCD + arm-none-eabi-gdb |
| エディタ | VSCode |
| 拡張機能 | rust-analyzer, Cortex-Debug |

### 動作確認済み環境

| ツール | バージョン |
|--------|-----------|
| macOS | 26.1 (Tahoe) |
| Rust | 1.91.1 |
| Cargo | 1.91.1 |
| OpenOCD | 0.12.0 |
| arm-none-eabi-gdb | 16.3 |
| probe-rs | 0.30.0 |

## 実行環境

- STMicro STM32F401RE (Cortex-M4, 84MHz)
- Nucleo-F401RE ボード
- ST-Link V2-1 (ボード内蔵)

## 開発環境の構築 (macOS)

### 1. Rustのインストール

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

### 2. ターゲットの追加

```sh
rustup target add thumbv7em-none-eabihf
```

### 3. probe-rsのインストール

```sh
cargo install probe-rs-tools
```

### 4. OpenOCDとGDBのインストール (デバッグ用)

```sh
brew install openocd arm-none-eabi-gdb
```

### 5. VSCode拡張機能のインストール

- [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer)
- [Cortex-Debug](https://marketplace.visualstudio.com/items?itemName=marus25.cortex-debug)

## ビルド

```sh
# デバッグビルド
cargo build

# リリースビルド
cargo build --release
```

## フラッシュ書き込み

### probe-rsを使用する場合

```sh
cargo run --release
```

実行後、RTTログがターミナルに表示されます：
```
STM32F4 Baremetal Rust - Starting...
GPIOA clock enabled
PA5 configured as output
Starting LED blink loop
Blink count: 1
Blink count: 2
...
```

`Ctrl+C` で終了します。

### OpenOCDを使用する場合

```sh
openocd -f interface/stlink-v2-1.cfg -f target/stm32f4x.cfg -c "program target/thumbv7em-none-eabihf/release/stm32f4_baremetal verify reset exit"
```

## デバッグ (ブレークポイント)

### VSCodeでのデバッグ手順

1. `src/main.rs` を開く
2. 行番号の左をクリックしてブレークポイントを設置（赤い丸）
3. **F5キー** を押してデバッグ開始
4. 「Cortex Debug」を選択

### デバッグ操作

| キー | 操作 |
|------|------|
| F5 | 続行 |
| F10 | ステップオーバー |
| F11 | ステップイン |
| Shift+F11 | ステップアウト |
| Shift+F5 | デバッグ停止 |

### デバッグ機能

- **変数ウォッチ**: 左パネルで変数の値を確認
- **レジスタビュー**: GPIO, RCC等の周辺レジスタを確認 (SVDファイル使用)
- **コールスタック**: 関数呼び出し履歴を確認

## プロジェクト構造

```
.
├── Cargo.toml          # パッケージ設定・依存関係
├── build.rs            # ビルドスクリプト（リンカ設定）
├── memory.x            # メモリレイアウト (FLASH/RAM)
├── STM32F401.svd       # レジスタ定義 (デバッグ用)
├── src/
│   ├── main.rs         # メインプログラム
│   ├── gpio.rs         # GPIOレジスタ定義
│   └── rcc.rs          # RCCレジスタ定義
└── .vscode/
    ├── launch.json     # デバッグ設定
    └── tasks.json      # ビルドタスク
```

## 依存クレート

| クレート | 用途 |
|----------|------|
| cortex-m | Cortex-M向け低レベルAPI |
| cortex-m-rt | スタートアップ・ベクターテーブル |
| rtt-target | RTTログ出力 |
| panic-rtt-target | パニック時RTT出力 |

## RTTログについて

RTT (Real-Time Transfer) は追加配線なしでデバッグログを出力する仕組みです。

- UARTより高速
- SWD接続のみで動作
- `rprintln!` マクロで出力

```rust
use rtt_target::{rprintln, rtt_init_print};

rtt_init_print!();
rprintln!("Hello from STM32!");
rprintln!("count = {}", count);
```

## トラブルシューティング

### probe-rs: デバイスが見つからない

```sh
# 接続確認
probe-rs list
```

### OpenOCD: 接続エラー

```sh
# ST-Link接続確認
openocd -f interface/stlink-v2-1.cfg -f target/stm32f4x.cfg
```

### ビルドエラー: ターゲットが見つからない

```sh
rustup target add thumbv7em-none-eabihf
```

## ライセンス

MIT License
