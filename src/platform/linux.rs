//! Linux 向けプラットフォーム実装（スタブ）。

use super::PlatformBackend;

/// Linux 用バックエンド。
#[derive(Debug, Default)]
pub struct LinuxBackend;

impl PlatformBackend for LinuxBackend {
    fn run_event_loop(&mut self) -> Result<(), String> {
        // TODO(Linux): StatusNotifierItem / GTK 等のイベントループを実装する。
        Err("Linux backend is not implemented yet".to_string())
    }

    fn show_tooltip(&self, _text: &str, _x: i32, _y: i32) {
        // TODO(Linux): X11 / Wayland 向けのオーバーレイ表示を実装する。
    }

    fn get_selected_text(&self) -> Option<String> {
        // TODO(Linux): X11 (PRIMARY selection) / Wayland 向けの選択テキスト取得を実装する。
        None
    }
}
