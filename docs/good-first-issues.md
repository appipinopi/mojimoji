# Good First Issues 候補一覧

OSS 公開後に GitHub Issue として起票するための `good first issue` 候補 10 件です。

---

## 1. カウント方式の追加: Note / Zenn / Qiita の目安読了時間

- **Labels**: `good first issue`, `enhancement`, `counter`
- **背景**: 技術ブログや記事執筆時に、日本語技術記事の平均的な読了速度を基準にした目安時間を確認したいニーズがあります。
- **期待する動作**: `profiles` に `"article_reading"`（仮）を指定すると、コードブロックや見出しを考慮した目安読了時間を表示できるようにする。
- **実装ヒント**:
  - `src/counter.rs`: `CountProfile` にバリアントを追加し、独立した計算関数と単体テストを実装。
  - `src/config.rs`: `parsed_profiles` のマッピングとテストを追加。

---

## 2. カウント方式の追加: 400字詰め原稿用紙換算の改行考慮オプション

- **Labels**: `good first issue`, `enhancement`, `counter`
- **背景**: 現在の `genko` プロファイルは単純に文字数を 400 で割っていますが、小説や論文では改行による行末の余白も原稿用紙のマス目を消費します。
- **期待する動作**: 20 字 × 20 行の折り返し・改行を考慮した原稿用紙換算（例: `genko_strict`）を追加する。
- **実装ヒント**:
  - `src/counter.rs`: 1 行 20 文字として各段落の必要行数を計算し、20 行で割る関数と単体テストを追加。

---

## 3. X 換算の精度向上: 半角カナ・特定記号の正式ウェイト対応

- **Labels**: `good first issue`, `enhancement`, `counter`
- **背景**: 現在の `count_x_post` は ASCII かどうかで 0.5 / 1.0 を判定していますが、X（旧 Twitter）の仕様では半角カナや一部の記号・絵文字のウェイトが異なります。
- **期待する動作**: X の公式文字数カウント仕様（重み付けルール）に近づけ、エッジケースの単体テストを拡充する。
- **実装ヒント**:
  - `src/counter.rs`: `count_x_segment` 内の判定ロジックを更新し、`tests` に半角カナ・絵文字・URL 末尾記号のテストを追加。

---

## 4. ダブルクリック・トリプルクリックによる単語/行選択の検知対応

- **Labels**: `good first issue`, `enhancement`, `windows`
- **背景**: 現在はドラッグ操作（5px 以上の移動）のみを選択として検知しているため、ダブルクリックでの単語選択やトリプルクリックでの行選択ではフキダシが出ません。
- **期待する動作**: ダブルクリック・トリプルクリック後の選択も検知し、フキダシを表示できるようにする（設定で有効/無効を切り替え可能にするとより良い）。
- **実装ヒント**:
  - `src/platform/windows.rs`: `mouse_hook_proc` でクリック間隔と回数を判定し、`WM_SELECTION_DETECTED` を発火。

---

## 5. フキダシのダークモード / 配色カスタマイズ機能

- **Labels**: `good first issue`, `enhancement`, `ui`
- **背景**: 現在はダークグレー背景・白文字の固定配色ですが、ライトテーマ環境や好みに合わせて色を変えたいユーザーもいます。
- **期待する動作**: `config.json` でテーマ（`dark` / `light`）や背景色・文字色（HEX 文字列など）を指定できるようにする。
- **実装ヒント**:
  - `src/config.rs`: 配色設定フィールドを追加。
  - `src/platform/windows.rs`: `bg_brush` と `SetTextColor` に設定色を反映。

---

## 6. 設定ファイル（config.json）のホットリロード

- **Labels**: `good first issue`, `enhancement`, `config`
- **背景**: トレイメニューの「設定ファイルを開く」から `config.json` を編集した後、現在はアプリを再起動しないと反映されません。
- **期待する動作**: `config.json` の更新を検知して再起動なしで設定を反映する（またはトレイメニューに「設定を再読み込み」を追加する）。
- **実装ヒント**:
  - `src/platform/windows.rs`: トレイメニューコマンド追加、またはファイル更新時刻のチェック。

---

## 7. macOS 向けの選択テキスト取得実装（Accessibility API）

- **Labels**: `good first issue`, `help wanted`, `macos`
- **背景**: `src/platform/macos.rs` は現在スタブのみです。
- **期待する動作**: macOS の Accessibility API（`AXUIElement`）を使ってフォーカス中のアプリから選択テキストを取得し、メニューバー常駐・フローティングパネル表示を実装する。
- **実装ヒント**:
  - `src/platform/macos.rs`: `PlatformBackend` trait の各メソッドを実装。
  - `Cargo.toml`: `[target.'cfg(target_os = "macos")'.dependencies]` に必要なクレートを追加。

---

## 8. Linux (X11 / Wayland) 向けのドラッグ選択検知・テキスト取得実装

- **Labels**: `good first issue`, `help wanted`, `linux`
- **背景**: `src/platform/linux.rs` は現在スタブのみです。
- **期待する動作**: X11 の `PRIMARY` セレクションや Wayland 環境に対応した選択テキスト取得とオーバーレイ表示を実装する。
- **実装ヒント**:
  - `src/platform/linux.rs`: `PlatformBackend` trait の各メソッドを実装。

---

## 9. 設定項目のバリデーション改善とエラー通知

- **Labels**: `good first issue`, `enhancement`, `config`
- **背景**: 現在、`config.json` のパースに失敗した場合は標準エラー出力にログを出してデフォルト値にフォールバックしていますが、GUI アプリとして起動しているためユーザーが気づきにくいです。
- **期待する動作**: 設定エラー時にタスクトレイのバルーン通知（または控えめな通知）でユーザーに知らせる。
- **実装ヒント**:
  - `src/config.rs`: エラー理由を返却できるようにする。
  - `src/platform/windows.rs`: `NOTIFYICONDATAW` の `NIF_INFO` を用いた通知表示。

---

## 10. README・ドキュメントの多言語化（英語・簡体字など）

- **Labels**: `good first issue`, `documentation`, `translation`
- **背景**: 現在は日本語を中心にドキュメントが書かれていますが、世界中のコントリビューターが参加しやすいように英語版 README（`README.en.md` など）や他言語版を整備したいです。
- **期待する動作**: 英語版の `README.en.md` を作成し、`README.md` 冒頭から相互リンクを張る。
- **実装ヒント**:
  - `README.md`, `CONTRIBUTING.md` の内容をベースに翻訳。
