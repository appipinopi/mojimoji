//! アプリケーション設定の読み書きとバリデーション。
//!
//! 設定ファイルは `%APPDATA%/mojimoji/config.json` に保存される。

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::counter::CountProfile;

/// ユーザー設定。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct Config {
    /// ツール自体の有効/無効
    pub enabled: bool,
    /// フキダシの表示時間（ミリ秒）
    pub display_duration_ms: u64,
    /// 表示するカウント方式（複数指定可能）
    pub profiles: Vec<String>,
    /// カーソルからの X オフセット（px）
    pub offset_x: i32,
    /// カーソルからの Y オフセット（px）
    pub offset_y: i32,
    /// 選択判定の最小ドラッグ距離（px）
    pub min_drag_distance: i32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            enabled: true,
            display_duration_ms: 3000,
            profiles: vec!["default".to_string()],
            offset_x: 12,
            offset_y: 12,
            min_drag_distance: 5,
        }
    }
}

impl Config {
    /// 設定ファイルのパス（`APPDATA` → `LOCALAPPDATA` → ホームの順にフォールバック）を返す。
    pub fn config_path() -> Option<PathBuf> {
        let base = std::env::var_os("APPDATA")
            .or_else(|| std::env::var_os("LOCALAPPDATA"))
            .or_else(|| std::env::var_os("USERPROFILE"))
            .or_else(|| std::env::var_os("HOME"))?;
        Some(PathBuf::from(base).join("mojimoji").join("config.json"))
    }

    /// 設定値を安全な範囲にクランプして返す。
    pub fn sanitized(mut self) -> Self {
        self.display_duration_ms = self.display_duration_ms.clamp(500, 60_000);
        self.offset_x = self.offset_x.clamp(-500, 500);
        self.offset_y = self.offset_y.clamp(-500, 500);
        self.min_drag_distance = self.min_drag_distance.clamp(1, 50);
        if self.profiles.is_empty() {
            self.profiles = vec!["default".to_string()];
        }
        self
    }

    /// 設定ファイルを読み込む。存在しない場合はデフォルト値で自動生成する。
    /// パースエラー等の不正値の場合はデフォルト値にフォールバックし、エラーログを出力する。
    pub fn load_or_create() -> (Self, Option<PathBuf>) {
        let Some(path) = Self::config_path() else {
            eprintln!("APPDATA environment variable is not set; using default config");
            return (Self::default(), None);
        };
        let cfg = Self::load_or_create_at(&path);
        (cfg, Some(path))
    }

    /// 指定パスから設定を読み込む（テスト容易性のために分離）。
    pub fn load_or_create_at(path: &Path) -> Self {
        if !path.exists() {
            let default_cfg = Self::default();
            if let Err(err) = default_cfg.save_at(path) {
                eprintln!("Failed to write default config: {err}");
            }
            return default_cfg;
        }

        match fs::read_to_string(path) {
            Ok(content) => match serde_json::from_str::<Self>(&content) {
                Ok(cfg) => cfg.sanitized(),
                Err(err) => {
                    eprintln!(
                        "Invalid config JSON ({}): {err}; falling back to default",
                        path.display()
                    );
                    Self::default()
                }
            },
            Err(err) => {
                eprintln!(
                    "Failed to read config ({}): {err}; falling back to default",
                    path.display()
                );
                Self::default()
            }
        }
    }

    /// 設定を既定パスへアトミックに保存する。
    pub fn save(&self) -> Result<(), String> {
        let Some(path) = Self::config_path() else {
            return Err("Config path could not be resolved".to_string());
        };
        self.save_at(&path)
    }

    /// 設定を指定パスへ一時ファイル + rename でアトミックに保存する。
    pub fn save_at(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create config directory: {e}"))?;
        }
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| format!("Failed to serialize config: {e}"))?;
        let tmp_path = path.with_extension("json.tmp");
        fs::write(&tmp_path, json).map_err(|e| format!("Failed to write temp config: {e}"))?;
        if let Err(err) = fs::rename(&tmp_path, path) {
            let _ = fs::remove_file(&tmp_path);
            return Err(format!("Failed to rename temp config: {err}"));
        }
        let meta = fs::metadata(path).map_err(|e| format!("Failed to stat saved config: {e}"))?;
        if meta.len() == 0 {
            return Err("Saved config file is empty (0 bytes)".to_string());
        }
        Ok(())
    }

    /// 設定文字列の配列を `CountProfile` の配列へ変換する。
    pub fn parsed_profiles(&self) -> Vec<CountProfile> {
        let parsed: Vec<CountProfile> = self
            .profiles
            .iter()
            .filter_map(|name| match name.trim().to_ascii_lowercase().as_str() {
                "default" => Some(CountProfile::Default),
                "chars" => Some(CountProfile::Chars),
                "bytes" => Some(CountProfile::Bytes),
                "no_space" => Some(CountProfile::NoSpace),
                "x_post" => Some(CountProfile::XPost),
                "genko" => Some(CountProfile::Genko),
                "reading" => Some(CountProfile::Reading),
                other => {
                    eprintln!("Unknown count profile '{other}' ignored");
                    None
                }
            })
            .collect();

        if parsed.is_empty() {
            vec![CountProfile::Default]
        } else {
            parsed
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config_values() {
        let cfg = Config::default();
        assert!(cfg.enabled);
        assert_eq!(cfg.display_duration_ms, 3000);
        assert_eq!(cfg.profiles, vec!["default"]);
        assert_eq!(cfg.offset_x, 12);
        assert_eq!(cfg.offset_y, 12);
        assert_eq!(cfg.min_drag_distance, 5);
    }

    #[test]
    fn test_load_or_create_creates_default_and_reads_back() {
        let dir = std::env::temp_dir().join(format!("mojimoji_test_{}", std::process::id()));
        let path = dir.join("config.json");
        let _ = fs::remove_dir_all(&dir);

        let cfg = Config::load_or_create_at(&path);
        assert_eq!(cfg, Config::default());
        assert!(path.exists());

        let cfg2 = Config::load_or_create_at(&path);
        assert_eq!(cfg2, Config::default());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_invalid_json_falls_back_to_default() {
        let dir = std::env::temp_dir().join(format!("mojimoji_bad_test_{}", std::process::id()));
        let path = dir.join("config.json");
        let _ = fs::create_dir_all(&dir);
        fs::write(&path, "{ invalid json }").unwrap();

        let cfg = Config::load_or_create_at(&path);
        assert_eq!(cfg, Config::default());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_parsed_profiles_multiple_and_fallback() {
        let cfg = Config {
            profiles: vec!["default".into(), "x_post".into(), "unknown".into()],
            ..Default::default()
        };
        assert_eq!(
            cfg.parsed_profiles(),
            vec![CountProfile::Default, CountProfile::XPost]
        );

        let empty_cfg = Config {
            profiles: vec!["invalid_only".into()],
            ..Default::default()
        };
        assert_eq!(empty_cfg.parsed_profiles(), vec![CountProfile::Default]);
    }

    #[test]
    fn test_sanitized_clamps_out_of_range_values() {
        let cfg = Config {
            enabled: true,
            display_duration_ms: 10,
            profiles: vec![],
            offset_x: -9999,
            offset_y: 9999,
            min_drag_distance: 0,
        }
        .sanitized();

        assert_eq!(cfg.display_duration_ms, 500);
        assert_eq!(cfg.offset_x, -500);
        assert_eq!(cfg.offset_y, 500);
        assert_eq!(cfg.min_drag_distance, 1);
        assert_eq!(cfg.profiles, vec!["default"]);
    }

    #[test]
    fn test_partial_json_uses_default_for_missing_fields() {
        let dir =
            std::env::temp_dir().join(format!("mojimoji_partial_test_{}", std::process::id()));
        let path = dir.join("config.json");
        let _ = fs::create_dir_all(&dir);
        fs::write(&path, r#"{"offset_x": 24, "unknown_field": 123}"#).unwrap();

        let cfg = Config::load_or_create_at(&path);
        assert!(cfg.enabled);
        assert_eq!(cfg.display_duration_ms, 3000);
        assert_eq!(cfg.offset_x, 24);
        assert_eq!(cfg.offset_y, 12);

        let _ = fs::remove_dir_all(&dir);
    }
}
