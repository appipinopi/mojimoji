//! mojimoji の文字数カウントロジックを WebAssembly (Chrome 拡張) 向けに公開する。

use wasm_bindgen::prelude::*;

#[path = "../../../src/counter.rs"]
#[allow(dead_code)]
mod counter;

use counter::{format_display, CountProfile};

/// 選択テキストとカンマ区切りのプロファイル名を受け取り、表示用文字列を返す。
/// 0 文字の場合は空文字を返す。
#[wasm_bindgen]
pub fn format_count(text: &str, profiles_csv: &str) -> String {
    let profiles: Vec<CountProfile> = profiles_csv
        .split(',')
        .filter_map(|s| match s.trim().to_ascii_lowercase().as_str() {
            "default" => Some(CountProfile::Default),
            "chars" => Some(CountProfile::Chars),
            "bytes" => Some(CountProfile::Bytes),
            "no_space" => Some(CountProfile::NoSpace),
            "x_post" => Some(CountProfile::XPost),
            "genko" => Some(CountProfile::Genko),
            "reading" => Some(CountProfile::Reading),
            _ => None,
        })
        .collect();

    format_display(text, &profiles).unwrap_or_default()
}
