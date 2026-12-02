//! 文字数カウントのコアロジック。
//!
//! すべての計算はローカルで完結し、外部通信は一切行わない。

use unicode_segmentation::UnicodeSegmentation;

/// 表示を省略する文字数の上限。
pub const MAX_DISPLAY_CHARS: usize = 10_000;

/// X（旧Twitter）換算における URL 1件あたりの固定文字数。
const X_URL_WEIGHT: f64 = 23.0;

/// 文字数カウントのプロファイル。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub enum CountProfile {
    /// 書記素クラスタ数（見た目の文字数）
    Default,
    /// Unicode スカラー値の数 (`chars().count()`)
    Chars,
    /// UTF-8 バイト数
    Bytes,
    /// 空白・改行を除いた文字数
    NoSpace,
    /// X（旧Twitter）換算（半角 0.5、全角 1、URL 一律 23）
    XPost,
    /// 400 字詰め原稿用紙換算
    Genko,
    /// 読了目安時間（日本語 500 字/分、英語 200 語/分）
    Reading,
}

/// 書記素クラスタ数（見た目の文字数）を返す。
pub fn count_default(text: &str) -> usize {
    text.graphemes(true).count()
}

/// Unicode スカラー値の数（`chars().count()`）を返す。
pub fn count_chars(text: &str) -> usize {
    text.chars().count()
}

/// UTF-8 バイト数を返す。
pub fn count_bytes(text: &str) -> usize {
    text.len()
}

/// 空白・改行（全角スペース・タブ・改行を含む）を除いた書記素クラスタ数を返す。
pub fn count_no_space(text: &str) -> usize {
    text.graphemes(true)
        .filter(|g| !g.chars().all(char::is_whitespace))
        .count()
}

/// X（旧Twitter）換算の文字数を返す。
///
/// - `http://` または `https://` で始まる URL は一律 23.0 文字として扱う。
/// - URL 以外の部分は書記素クラスタ単位で判定し、ASCII 文字のみで構成される場合は 0.5、
///   それ以外（全角文字や絵文字など）は 1.0 として加算する。
/// - 合計は切り上げない。
pub fn count_x_post(text: &str) -> f64 {
    let mut total = 0.0;
    let mut rest = text;

    while !rest.is_empty() {
        if let Some(url_start) = find_next_url_start(rest) {
            if url_start > 0 {
                total += count_x_segment(&rest[..url_start]);
            }
            let after_scheme = &rest[url_start..];
            let url_len = after_scheme
                .find(char::is_whitespace)
                .unwrap_or(after_scheme.len());
            total += X_URL_WEIGHT;
            rest = &after_scheme[url_len..];
        } else {
            total += count_x_segment(rest);
            break;
        }
    }

    total
}

fn find_next_url_start(text: &str) -> Option<usize> {
    let http = text.find("http://");
    let https = text.find("https://");
    match (http, https) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (Some(a), None) => Some(a),
        (None, Some(b)) => Some(b),
        (None, None) => None,
    }
}

fn count_x_segment(segment: &str) -> f64 {
    segment
        .graphemes(true)
        .map(|g| if g.is_ascii() { 0.5 } else { 1.0 })
        .sum()
}

/// 400 字詰め原稿用紙での枚数を返す（`書記素クラスタ数 / 400.0`）。
pub fn count_genko(text: &str) -> (f64, usize) {
    let chars = count_default(text);
    (chars as f64 / 400.0, chars)
}

/// 読了目安時間（秒）を概算して返す。
///
/// 日本語文字（非 ASCII の非空白文字）は 500 字/分、
/// 英語（ASCII の英数字を含む単語）は 200 語/分として合算する。
pub fn estimate_reading_seconds(text: &str) -> u64 {
    let mut non_ascii_chars = 0usize;
    let mut ascii_words = 0usize;
    let mut in_ascii_word = false;

    for ch in text.chars() {
        if ch.is_ascii() {
            if ch.is_ascii_alphanumeric() {
                if !in_ascii_word {
                    ascii_words += 1;
                    in_ascii_word = true;
                }
            } else {
                in_ascii_word = false;
            }
        } else {
            in_ascii_word = false;
            if !ch.is_whitespace() {
                non_ascii_chars += 1;
            }
        }
    }

    let minutes = (non_ascii_chars as f64 / 500.0) + (ascii_words as f64 / 200.0);
    (minutes * 60.0).round() as u64
}

/// 単一プロファイルの表示文字列を生成する。
pub fn format_profile(text: &str, profile: CountProfile) -> String {
    match profile {
        CountProfile::Default => format!("{} 文字", count_default(text)),
        CountProfile::Chars => format!("{} chars", count_chars(text)),
        CountProfile::Bytes => format!("{} bytes", count_bytes(text)),
        CountProfile::NoSpace => format!("{} 文字 (空白除く)", count_no_space(text)),
        CountProfile::XPost => format!("{:.1} (X換算)", count_x_post(text)),
        CountProfile::Genko => {
            let (sheets, chars) = count_genko(text);
            format!("{sheets:.1} 枚 ({chars}字)")
        }
        CountProfile::Reading => {
            let secs = estimate_reading_seconds(text);
            if secs < 60 {
                format!("約 {secs} 秒")
            } else {
                let mins = (secs as f64 / 60.0).round() as u64;
                format!("約 {mins} 分")
            }
        }
    }
}

/// 複数プロファイルを同時表示するためのフォーマット済み文字列を返す。
///
/// - 選択文字数（書記素クラスタ数）が 0 の場合は `None` を返す。
/// - 10,000 文字を超える場合は描画負荷を避けるため `"10,000+ 文字"` を返す。
pub fn format_display(text: &str, profiles: &[CountProfile]) -> Option<String> {
    let default_count = count_default(text);
    if default_count == 0 {
        return None;
    }

    if default_count > MAX_DISPLAY_CHARS {
        return Some("10,000+ 文字".to_string());
    }

    let active_profiles = if profiles.is_empty() {
        &[CountProfile::Default][..]
    } else {
        profiles
    };

    let parts: Vec<String> = active_profiles
        .iter()
        .map(|&p| format_profile(text, p))
        .collect();

    Some(parts.join(" / "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty_and_zero_display() {
        assert_eq!(count_default(""), 0);
        assert_eq!(format_display("", &[CountProfile::Default]), None);
    }

    #[test]
    fn test_japanese_and_ascii_default() {
        assert_eq!(count_default("こんにちは世界"), 7);
        assert_eq!(count_default("Hello, 世界!"), 10);
    }

    #[test]
    fn test_surrogate_pair_and_zwj_emoji() {
        // サロゲートペア相当の絵文字（U+1F600）
        assert_eq!(count_default("😀"), 1);
        assert_eq!(count_chars("😀"), 1);
        assert_eq!(count_bytes("😀"), 4);

        // ZWJ 結合絵文字（家族絵文字: 👨 + ZWJ + 👩 + ZWJ + 👧）
        let family = "👨‍👩‍👧";
        assert_eq!(count_default(family), 1);
        assert!(count_chars(family) > 1);
    }

    #[test]
    fn test_variation_selector_and_combining_marks() {
        // 異体字セレクタ付き（葛 + U+E0100）
        let ivs = "葛\u{E0100}";
        assert_eq!(count_default(ivs), 1);
        assert_eq!(count_chars(ivs), 2);

        // 結合文字（e + U+0301）
        let combining = "e\u{0301}";
        assert_eq!(count_default(combining), 1);
        assert_eq!(count_chars(combining), 2);
    }

    #[test]
    fn test_no_space_with_fullwidth_tab_newline() {
        let text = "あ い\u{3000}う\tえ\nお\r\n";
        assert_eq!(count_no_space(text), 5);
    }

    #[test]
    fn test_x_post_counts_and_urls() {
        assert!((count_x_post("abc") - 1.5).abs() < f64::EPSILON);
        assert!((count_x_post("あいう") - 3.0).abs() < f64::EPSILON);
        assert!((count_x_post("https://example.com/very/long/path") - 23.0).abs() < f64::EPSILON);
        assert!((count_x_post("見て https://example.com !") - 26.5).abs() < f64::EPSILON);
    }

    #[test]
    fn test_genko_format() {
        assert_eq!(
            format_profile(&"あ".repeat(520), CountProfile::Genko),
            "1.3 枚 (520字)"
        );
    }

    #[test]
    fn test_reading_time() {
        // 日本語 500 字 -> 約 1 分
        assert_eq!(estimate_reading_seconds(&"あ".repeat(500)), 60);
        // 英語 200 語 -> 約 1 分
        let words = std::iter::repeat_n("word", 200)
            .collect::<Vec<_>>()
            .join(" ");
        assert_eq!(estimate_reading_seconds(&words), 60);
    }

    #[test]
    fn test_multiple_profiles_display() {
        let text = "あ".repeat(142);
        let formatted = format_display(&text, &[CountProfile::Default, CountProfile::XPost]);
        assert_eq!(formatted.as_deref(), Some("142 文字 / 142.0 (X換算)"));
    }

    #[test]
    fn test_over_max_display_chars() {
        let long_text = "a".repeat(MAX_DISPLAY_CHARS + 1);
        assert_eq!(
            format_display(&long_text, &[CountProfile::Default]),
            Some("10,000+ 文字".to_string())
        );
    }
}
