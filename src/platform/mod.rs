//! プラットフォーム固有機能の抽象化レイヤー。
//!
//! 各 OS 実装はサブモジュールとして分離し、共通の trait を通じて利用する。

#[cfg(target_os = "windows")]
pub mod windows;

#[cfg(target_os = "macos")]
pub mod macos;

#[cfg(target_os = "linux")]
pub mod linux;

/// 選択テキスト取得やトレイ・ポップアップ制御など、OS 依存操作の抽象化 trait。
pub trait PlatformBackend {
    /// トレイ常駐およびイベントループを開始する（終了までブロックする）。
    fn run_event_loop(&mut self) -> Result<(), String>;

    /// 指定座標付近にフキダシ（ツールチップ）を表示する。
    #[allow(dead_code)]
    fn show_tooltip(&self, text: &str, x: i32, y: i32);

    /// 現在フォーカス中のアプリから選択されているテキストを取得する。
    #[allow(dead_code)]
    fn get_selected_text(&self) -> Option<String>;
}

/// 現在の OS に対応したデフォルトバックエンドを生成する。
pub fn create_backend() -> Box<dyn PlatformBackend> {
    #[cfg(target_os = "windows")]
    {
        Box::new(windows::WindowsBackend)
    }
    #[cfg(target_os = "macos")]
    {
        Box::new(macos::MacosBackend::default())
    }
    #[cfg(target_os = "linux")]
    {
        Box::new(linux::LinuxBackend::default())
    }
}
