# mojimoji

> **ドラッグするだけで、文字数がわかる。**

テキストをマウスでドラッグ選択した瞬間に、カーソル付近の小さなフキダシに文字数を表示する軽量な常駐デスクトップツールです。コピーもペーストも右クリックも不要で、手数ゼロで文字数を確認できます。

## スクリーンショット

<!-- TODO: 実際の動作スクリーンショットまたは GIF を配置してください -->
![mojimoji screenshot](docs/screenshot-placeholder.png)

## 特徴

- **手数ゼロ**: ドラッグ選択するだけでカーソル右下にフキダシを即時表示（クリック透過・非フォーカス）。
- **極小フットプリント**: Rust 製・外部ランタイム不要の単体バイナリ。常駐メモリ数十 MB 以下、イベント駆動によりアイドル時 CPU 使用率は実質 0% を目指しています。
- **完全ローカル・プライバシー最優先**: 選択したテキストの外部送信やテレメトリは一切行いません。ネットワーク通信コードを含まず、すべてローカルで完結します。
- **多彩なカウント方式**: Unicode 書記素クラスタ数（見た目の文字数）をデフォルトに、X（旧 Twitter）換算・400 字詰め原稿用紙換算・読了目安時間などを複数同時に表示できます。

## 対応環境

- **Windows 10 / 11 (x64)**: 対応済み
- **macOS / Linux**: 骨組み（スタブ）のみ配置済み。コントリビューター募集中です！

## インストール方法

### 1. インストーラー版（Windows・推奨）

[Releases](../../releases) ページから `mojimoji-<version>-setup.exe` をダウンロードして実行してください。
ユーザー単位で `%LOCALAPPDATA%\Programs\mojimoji` にインストールされ、管理者権限は不要です。

> **winget について**: 将来的に `winget install mojimoji.mojimoji` でのインストールに対応予定です（現在はマニフェストテンプレートのみ `tools/winget/` に配置済みで、winget-pkgs へは未提出です）。

### 2. ポータブル版（Windows）

[Releases](../../releases) ページから `mojimoji-<version>-windows-x86_64.zip` をダウンロードして任意のフォルダに展開し、`mojimoji.exe` を実行してください。
（※ インストーラー版・ポータブル版のどちらの配布形態でも `LICENSE-MIT` と `LICENSE-APACHE` を同梱しています）

### 3. ソースからビルド

```powershell
cargo install --path .
```

または：

```powershell
cargo build --release
```

## 自動起動のオン / オフ

- **オンにする**: インストーラー実行時に「Windows 起動時に自動起動する」にチェックを入れます（既定 OFF）。
- **手動でオン / オフする**: Windows の「設定」→「アプリ」→「スタートアップ」から `mojimoji` を切り替えるか、レジストリ `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` の `mojimoji` エントリを追加・削除してください。

## アンインストール方法

1. Windows の「設定」→「アプリ」→「インストールされているアプリ」から `mojimoji` を選択し、「アンインストール」を実行します。
2. アンインストール完了時に `%APPDATA%\mojimoji` 内の設定ファイルを削除するか尋ねるダイアログが表示されます。**設定を残したい場合は「いいえ」（既定）を選択**してください。
3. ポータブル版の場合は、展開したフォルダを削除し、必要に応じて `%APPDATA%\mojimoji` を削除してください。

## 使い方

1. `mojimoji` を起動するとタスクトレイに常駐します（タスクバーには表示されません）。
2. メモ帳・ブラウザ・エディタなどで文章をマウスでドラッグ選択すると、カーソル右下にフキダシが表示されます。
3. フキダシは設定時間（デフォルト 3 秒）で自動的に消えます。`Esc` キーを押すことで即座に消すこともできます（`Esc` キーの入力自体は他アプリへ通過します）。
4. タスクトレイアイコンを右クリック（または左クリック）すると、以下のメニューが表示されます：
   - **一時停止 / 再開**
   - **設定ファイルを開く**
   - **終了**

## 設定方法

初回起動時に `%APPDATA%/mojimoji/config.json`（フォールバック: `LOCALAPPDATA` / ホームディレクトリ）が自動生成されます。トレイメニューの「設定ファイルを開く」から直接編集できます。

```json
{
  "enabled": true,
  "display_duration_ms": 3000,
  "profiles": ["default"],
  "offset_x": 12,
  "offset_y": 12,
  "min_drag_distance": 5
}
```

| キー | 型 | デフォルト | 説明 |
| --- | --- | --- | --- |
| `enabled` | `bool` | `true` | 起動時の初期有効状態。トレイメニューの「一時停止 / 再開」は現在のセッション限りの切り替えであり、`config.json` は書き換えません。 |
| `display_duration_ms` | `u64` | `3000` | フキダシの表示時間（ミリ秒、`500`〜`60000` にクランプ）。 |
| `profiles` | `Vec<string>` | `["default"]` | 表示するカウント方式（複数指定可）。`default`, `chars`, `bytes`, `no_space`, `x_post`, `genko`, `reading` を指定可能。 |
| `offset_x` | `i32` | `12` | カーソル位置からの X オフセット（px、`-500`〜`500`）。 |
| `offset_y` | `i32` | `12` | カーソル位置からの Y オフセット（px、`-500`〜`500`）。 |
| `min_drag_distance` | `i32` | `5` | ドラッグ選択と判定する最小移動距離（px、`1`〜`50`）。 |

## ライセンス

Dual-licensed under [MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE).

---

## English Summary

**mojimoji** is a lightweight, privacy-first desktop utility written in Rust that displays the character count of selected text in a small, click-through tooltip near your cursor—just by dragging.

- **Zero friction**: No copy, paste, or right-click required.
- **Tiny footprint**: Single native binary with no external runtime (Electron/Python/.NET) and near-zero idle CPU usage.
- **100% local**: No network requests, no telemetry, and selected text is never stored or transmitted.
- **Multiple profiles**: Unicode grapheme clusters (`default`), `chars`, `bytes`, `no_space`, `x_post`, `genko` (400-char manuscript paper), and `reading` time.
- **Platforms**: Windows 10/11 (x64) is supported; macOS and Linux stubs are ready for contributors.
