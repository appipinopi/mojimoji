//! macOS 向けプラットフォーム実装（スタブ）。

use super::PlatformBackend;

/// macOS 用バックエンド。
#[derive(Debug, Default)]
pub struct MacosBackend;

impl PlatformBackend for MacosBackend {
    fn run_event_loop(&mut self) -> Result<(), String> {
        // TODO(macOS): NSApplication / NSStatusBar による常駐イベントループを実装する。
        Err("macOS backend is not implemented yet".to_string())
    }

    fn show_tooltip(&self, _text: &str, _x: i32, _y: i32) {
        // TODO(macOS): NSPanel (non-activating, floating) によるフキダシ表示を実装する。
    }

    fn get_selected_text(&self) -> Option<String> {
        // TODO(macOS): Accessibility API (AXUIElement) を用いた選択テキスト取得を実装する。
        None
    }
}
