//! GPIOレジスタ定義
//!
//! STM32F401RE General Purpose I/O

use core::ptr::{read_volatile, write_volatile};

/// GPIOAベースアドレス
const GPIOA_BASE: usize = 0x4002_0000;
/// GPIOBベースアドレス
#[allow(dead_code)]
const GPIOB_BASE: usize = 0x4002_0400;

/// GPIOレジスタ構造体
#[repr(C)]
pub struct GpioRegisters {
    pub moder: u32,    // 0x00 モード設定
    pub otyper: u32,   // 0x04 出力タイプ (Push-Pull/Open-drain)
    pub ospeedr: u32,  // 0x08 出力スピード
    pub pupdr: u32,    // 0x0C プルアップ/プルダウン
    pub idr: u32,      // 0x10 入力データ
    pub odr: u32,      // 0x14 出力データ
    pub bsrr: u32,     // 0x18 ビットセット/リセット
    pub lckr: u32,     // 0x1C ロック
    pub afrl: u32,     // 0x20 オルタネート機能 (Low)
    pub afrh: u32,     // 0x24 オルタネート機能 (High)
}

/// GPIOポート
pub struct Gpio {
    base: usize,
}

impl Gpio {
    /// GPIOAを取得
    pub const fn gpioa() -> Self {
        Self { base: GPIOA_BASE }
    }

    /// GPIOBを取得
    pub const fn gpiob() -> Self {
        Self { base: GPIOB_BASE }
    }

    /// レジスタへのポインタ
    #[inline(always)]
    fn ptr(&self) -> *mut GpioRegisters {
        self.base as *mut GpioRegisters
    }

    /// MODERレジスタを読み込み
    #[inline(always)]
    pub fn get_moder(&self) -> u32 {
        unsafe { read_volatile(&(*self.ptr()).moder) }
    }

    /// MODERレジスタに書き込み
    #[inline(always)]
    pub fn set_moder(&self, value: u32) {
        unsafe { write_volatile(&mut (*self.ptr()).moder, value) }
    }

    /// OTYPERレジスタに書き込み
    #[inline(always)]
    pub fn set_otyper(&self, value: u32) {
        unsafe { write_volatile(&mut (*self.ptr()).otyper, value) }
    }

    /// PUPDRレジスタに書き込み
    #[inline(always)]
    pub fn set_pupdr(&self, value: u32) {
        unsafe { write_volatile(&mut (*self.ptr()).pupdr, value) }
    }

    /// ODRレジスタを読み込み
    #[inline(always)]
    pub fn get_odr(&self) -> u32 {
        unsafe { read_volatile(&(*self.ptr()).odr) }
    }

    /// ODRレジスタに書き込み
    #[inline(always)]
    pub fn set_odr(&self, value: u32) {
        unsafe { write_volatile(&mut (*self.ptr()).odr, value) }
    }

    /// ピンを出力モードに設定
    #[inline(always)]
    pub fn set_output(&self, pin: u8) {
        let mut moder = self.get_moder();
        moder |= 0x01 << (pin * 2); // Output mode
        self.set_moder(moder);
    }

    /// ピンをHIGHに設定
    #[inline(always)]
    pub fn set_high(&self, pin: u8) {
        let odr = self.get_odr();
        self.set_odr(odr | (1 << pin));
    }

    /// ピンをLOWに設定
    #[inline(always)]
    pub fn set_low(&self, pin: u8) {
        let odr = self.get_odr();
        self.set_odr(odr & !(1 << pin));
    }

    /// ピンをトグル
    #[inline(always)]
    pub fn toggle(&self, pin: u8) {
        let odr = self.get_odr();
        self.set_odr(odr ^ (1 << pin));
    }
}
