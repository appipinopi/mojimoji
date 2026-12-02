# Contributing to mojimoji

`mojimoji` への貢献に興味を持っていただきありがとうございます！バグ報告、機能提案、ドキュメント改善、コードの PR など、あらゆる貢献を歓迎します。

## 歓迎する貢献

- **カウント方式の追加**（例: プラットフォーム別の文字数換算、読了時間など）
- **macOS / Linux 対応**（`src/platform/macos.rs` / `src/platform/linux.rs` の実装）
- **UI・描画の改善**（配色テーマ、マルチモニタ・DPI 対応の改善など）
- **ドキュメント・翻訳**（README やコメントの多言語化など）

初心者向けのタスクは [docs/good-first-issues.md](docs/good-first-issues.md) にもまとめています。

## 開発環境のセットアップ

1. [rustup](https://rustup.rs/) で最新の stable Rust ツールチェーン（`rustfmt`, `clippy` 含む）を導入します。
2. リポジトリをクローンし、ビルドとテストを実行します：

```powershell
cargo build
cargo test --all-targets
```

### ローカルでのインストーラー生成（Windows）

[Inno Setup 6](https://jrsoftware.org/isinfo.php) がインストールされている環境では、以下の手順でローカルにインストーラー（`dist/mojimoji-<version>-setup.exe`）を生成できます：

```powershell
cargo build --release
iscc tools/installer/mojimoji.iss
```

## PR を出す前のセルフチェックリスト

CI（GitHub Actions）と同じ基準でローカル確認をお願いします：

- [ ] `cargo fmt --all -- --check` が通ること
- [ ] `cargo clippy --all-targets -- -D warnings` が警告ゼロで通ること
- [ ] `cargo test --all-targets` がすべてパスすること
- [ ] `unsafe` を追加した場合は最小範囲に留め、必ず `// SAFETY: ...` コメントを添えていること
- [ ] ネットワーク通信や選択テキストの外部送信・永続保存を行っていないこと

## ブランチ・コミット運用

- `main` ブランチを常にビルド・テストが通る状態に保ちます。
- 作業は `feat/<内容>`、`fix/<内容>`、`docs/<内容>` のようなトピックブランチを切って行ってください。
- コミットメッセージは変更内容が簡潔にわかるように記述してください（例: `feat(counter): add note reading time profile`）。
