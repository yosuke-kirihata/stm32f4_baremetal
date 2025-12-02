//! STM32F4 ベアメタル Rust プロジェクト
//!
//! STM32F401RE向けのベアメタルアプリケーション
//! PA5のLEDを点滅させる (Nucleo-F401RE搭載LED)

#![no_std]
#![no_main]

mod gpio;
mod rcc;

use cortex_m_rt::entry;
use panic_rtt_target as _;
use rtt_target::{rprintln, rtt_init_print};

use gpio::Gpio;
use rcc::Rcc;

/// 簡易ディレイ関数
/// 
/// volatileアクセスを使用して最適化による削除を防止
#[inline(never)]
fn delay(count: u32) {
    for _ in 0..count {
        // volatile read で最適化を防止
        cortex_m::asm::nop();
    }
    // コンパイラバリアで確実に待機
    cortex_m::asm::dmb();
}

/// メイン関数
///
/// リセット後に実行されるエントリーポイント
/// PA5のLEDを点滅させる
#[entry]
fn main() -> ! {
    // RTT初期化
    rtt_init_print!();
    rprintln!("STM32F4 Baremetal Rust - Starting...");

    // GPIOAへクロックを供給 (AHB1ENR)
    Rcc::enable_gpioa();
    rprintln!("GPIOA clock enabled");

    // GPIOAを取得
    let gpioa = Gpio::gpioa();

    // PA5の初期設定
    gpioa.set_output(5);      // 出力モード
    gpioa.set_otyper(0x0000); // プッシュプル
    gpioa.set_pupdr(0x0000);  // プルアップ/ダウンなし
    gpioa.set_odr(0x0000);    // 出力OFF
    rprintln!("PA5 configured as output");

    // LEDブリンクループ
    let mut count: u32 = 0;
    rprintln!("Starting LED blink loop");
    loop {
        delay(100_000);       // 時間待ち
        gpioa.set_high(5);    // PA5点灯
        delay(100_000);       // 時間待ち
        gpioa.set_low(5);     // PA5消灯
        count += 1;
        rprintln!("Blink count: {}", count);
    }
}
