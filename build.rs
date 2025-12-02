//! ビルドスクリプト
//! 
//! リンカスクリプトをビルドディレクトリにコピーする

use std::env;
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;

fn main() {
    // ビルドディレクトリを取得
    let out = &PathBuf::from(env::var_os("OUT_DIR").unwrap());

    // memory.xをリンカに渡す
    File::create(out.join("memory.x"))
        .unwrap()
        .write_all(include_bytes!("memory.x"))
        .unwrap();

    println!("cargo:rustc-link-search={}", out.display());

    // memory.xが変更されたら再ビルド
    println!("cargo:rerun-if-changed=memory.x");
    println!("cargo:rerun-if-changed=build.rs");
}
