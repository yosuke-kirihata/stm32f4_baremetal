//! RCCレジスタ定義
//!
//! STM32F401RE Reset and Clock Control

use core::ptr::{read_volatile, write_volatile};

/// RCCベースアドレス
const RCC_BASE: usize = 0x4002_3800;

/// RCCレジスタ構造体
#[repr(C)]
pub struct RccRegisters {
    pub cr: u32,         // 0x00
    pub pllcfgr: u32,    // 0x04
    pub cfgr: u32,       // 0x08
    pub cir: u32,        // 0x0C
    pub ahb1rstr: u32,   // 0x10
    pub ahb2rstr: u32,   // 0x14
    _reserved0: [u32; 2], // 0x18-0x1C
    pub apb1rstr: u32,   // 0x20
    pub apb2rstr: u32,   // 0x24
    _reserved1: [u32; 2], // 0x28-0x2C
    pub ahb1enr: u32,    // 0x30
    pub ahb2enr: u32,    // 0x34
    _reserved2: [u32; 2], // 0x38-0x3C
    pub apb1enr: u32,    // 0x40
    pub apb2enr: u32,    // 0x44
    _reserved3: [u32; 2], // 0x48-0x4C
    pub ahb1lpenr: u32,  // 0x50
    pub ahb2lpenr: u32,  // 0x54
    _reserved4: [u32; 2], // 0x58-0x5C
    pub apb1lpenr: u32,  // 0x60
    pub apb2lpenr: u32,  // 0x64
    _reserved5: [u32; 2], // 0x68-0x6C
    pub bdcr: u32,       // 0x70
    pub csr: u32,        // 0x74
    _reserved6: [u32; 2], // 0x78-0x7C
    pub sscgr: u32,      // 0x80
    pub plli2scfgr: u32, // 0x84
    _reserved7: [u32; 2], // 0x88-0x8C
    pub dckcfgr: u32,    // 0x90
}

/// RCCペリフェラル
pub struct Rcc;

impl Rcc {
    /// RCCレジスタへのポインタを取得
    #[inline(always)]
    fn ptr() -> *mut RccRegisters {
        RCC_BASE as *mut RccRegisters
    }

    /// AHB1ENRレジスタに書き込み
    #[inline(always)]
    pub fn set_ahb1enr(value: u32) {
        unsafe {
            write_volatile(&mut (*Self::ptr()).ahb1enr, value);
        }
    }

    /// AHB1ENRレジスタを読み込み
    #[inline(always)]
    pub fn get_ahb1enr() -> u32 {
        unsafe { read_volatile(&(*Self::ptr()).ahb1enr) }
    }

    /// GPIOAクロックを有効化
    #[inline(always)]
    pub fn enable_gpioa() {
        let val = Self::get_ahb1enr();
        Self::set_ahb1enr(val | 0x0001);
    }
}
