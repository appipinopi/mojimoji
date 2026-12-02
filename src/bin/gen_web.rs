//! GitHub Pages 用の Web サイト (`docs/index.html`) を生成する Rust バイナリ。

use std::fs;
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let out_dir = Path::new("docs");
    fs::create_dir_all(out_dir)?;
    let html = render_page();
    fs::write(out_dir.join("index.html"), html)?;
    println!("Generated docs/index.html");
    Ok(())
}

fn render_page() -> String {
    let features = [
        (
            "手数ゼロの UX",
            "ドラッグ選択した瞬間にカーソル右下へフキダシを表示。クリック透過・非フォーカスで作業を邪魔しません。Esc で即時消灯します。",
        ),
        (
            "極小フットプリント",
            "外部ランタイム不要の Rust 単体バイナリ。イベント駆動設計により、アイドル時の CPU 使用率は実質 0% です。",
        ),
        (
            "完全ローカル動作",
            "ネットワーク通信コードもテレメトリも一切なし。選択したテキストはメモリ上で計算するのみで、外部送信や保存は行いません。",
        ),
        (
            "多彩なカウント方式",
            "Unicode 書記素クラスタ、UTF-8 バイト数、空白除外、X 換算、400 字詰め原稿用紙換算、読了目安時間を複数同時表示できます。",
        ),
    ];

    let feature_cards: String = features
        .iter()
        .map(|(title, desc)| {
            format!(
                r#"          <div class="card">
            <h3>{title}</h3>
            <p>{desc}</p>
          </div>"#
            )
        })
        .collect::<Vec<_>>()
        .join("\n");

    format!(
        r##"<!DOCTYPE html>
<html lang="ja">
<head>
  <meta charset="UTF-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1.0" />
  <title>mojimoji — ドラッグするだけで、文字数がわかる。</title>
  <meta name="description" content="テキストをマウスでドラッグ選択した瞬間に、カーソル付近の小さなフキダシに文字数を表示する軽量な Rust 製常駐ツール。" />
  <style>
    :root {{
      --bg: #0f1117;
      --surface: #181b24;
      --border: #272c3a;
      --text: #eef1f6;
      --muted: #9aa4b8;
      --accent: #38bdf8;
      --accent-2: #2dd4bf;
    }}
    * {{ box-sizing: border-box; }}
    body {{
      margin: 0;
      font-family: "Yu Gothic UI", "Hiragino Kaku Gothic ProN", system-ui, -apple-system, sans-serif;
      background: radial-gradient(circle at 20% 0%, #172338 0%, var(--bg) 55%);
      color: var(--text);
      line-height: 1.7;
    }}
    a {{ color: var(--accent); text-decoration: none; }}
    a:hover {{ text-decoration: underline; }}
    .container {{ max-width: 960px; margin: 0 auto; padding: 0 24px; }}
    header {{
      display: flex; align-items: center; justify-content: space-between;
      padding: 24px 0; border-bottom: 1px solid var(--border);
    }}
    .logo {{ font-size: 1.25rem; font-weight: 700; letter-spacing: 0.02em; }}
    .logo span {{ color: var(--accent-2); }}
    nav {{ display: flex; gap: 20px; font-size: 0.95rem; }}
    .hero {{ padding: 72px 0 48px; text-align: center; }}
    .badge {{
      display: inline-block; padding: 4px 12px; border-radius: 999px;
      background: rgba(56, 189, 248, 0.12); color: var(--accent);
      border: 1px solid rgba(56, 189, 248, 0.3); font-size: 0.82rem; margin-bottom: 18px;
    }}
    h1 {{
      font-size: clamp(2rem, 4.5vw, 3rem); margin: 0 0 16px; line-height: 1.25;
      background: linear-gradient(135deg, #ffffff 0%, #a5f3fc 100%);
      -webkit-background-clip: text; -webkit-text-fill-color: transparent;
    }}
    .subtitle {{ color: var(--muted); max-width: 640px; margin: 0 auto 32px; font-size: 1.05rem; }}
    .cta {{ display: flex; gap: 14px; justify-content: center; flex-wrap: wrap; }}
    .btn {{
      display: inline-flex; align-items: center; gap: 8px;
      padding: 12px 22px; border-radius: 10px; font-weight: 600; font-size: 0.95rem;
      border: 1px solid var(--border); background: var(--surface); color: var(--text);
    }}
    .btn.primary {{
      background: linear-gradient(135deg, var(--accent), var(--accent-2));
      color: #081018; border: none;
    }}
    .btn:hover {{ text-decoration: none; opacity: 0.92; }}
    .contributors-grid {{
      display: flex; flex-wrap: wrap; gap: 12px; margin-top: 14px;
    }}
    .contributor-card {{
      display: inline-flex; align-items: center; gap: 10px;
      background: var(--surface); border: 1px solid var(--border); border-radius: 999px;
      padding: 6px 14px 6px 6px; font-size: 0.9rem; color: var(--text);
    }}
    .contributor-card:hover {{ text-decoration: none; border-color: var(--accent); }}
    .contributor-card img {{
      width: 32px; height: 32px; border-radius: 50%; object-fit: cover;
    }}
    .contributor-count {{
      font-size: 0.8rem; color: var(--accent-2); font-weight: 600;
      background: rgba(45, 212, 191, 0.12); padding: 2px 8px; border-radius: 999px;
    }}
    .demo-box {{
      margin: 48px auto 0; max-width: 720px; text-align: left;
      background: var(--surface); border: 1px solid var(--border); border-radius: 14px; padding: 24px;
    }}
    .demo-label {{ font-size: 0.82rem; color: var(--accent-2); font-weight: 600; margin-bottom: 8px; }}
    .demo-text {{ font-size: 1.05rem; color: #dbe2ef; user-select: text; cursor: text; }}
    .grid {{
      display: grid; grid-template-columns: repeat(auto-fit, minmax(210px, 1fr));
      gap: 18px; margin: 56px 0;
    }}
    .card {{
      background: var(--surface); border: 1px solid var(--border); border-radius: 12px; padding: 20px;
    }}
    .card h3 {{ margin: 0 0 8px; font-size: 1.05rem; color: #fff; }}
    .card p {{ margin: 0; font-size: 0.92rem; color: var(--muted); }}
    pre {{
      background: #0b0d12; border: 1px solid var(--border); border-radius: 10px;
      padding: 16px; overflow-x: auto; font-size: 0.88rem; color: #cbd5e1;
    }}
    section {{ margin: 56px 0; }}
    h2 {{ font-size: 1.5rem; margin-bottom: 16px; }}
    footer {{
      border-top: 1px solid var(--border); padding: 28px 0 48px;
      color: var(--muted); font-size: 0.88rem; display: flex; justify-content: space-between; flex-wrap: wrap; gap: 12px;
    }}
    #live-tooltip {{
      position: fixed; display: none; pointer-events: none; z-index: 9999;
      background: rgba(32, 32, 36, 0.94); color: #fff; padding: 6px 12px;
      border-radius: 8px; font-size: 0.88rem; font-weight: 500;
      box-shadow: 0 8px 24px rgba(0, 0, 0, 0.45); border: 1px solid rgba(255,255,255,0.12);
    }}
  </style>
</head>
<body>
  <div id="live-tooltip"></div>

  <div class="container">
    <header>
      <div class="logo">moji<span>moji</span></div>
      <nav>
        <a href="#features">特徴</a>
        <a href="#install">インストール</a>
        <a href="https://github.com/appipinopi/mojimoji" target="_blank" rel="noopener">GitHub</a>
      </nav>
    </header>

    <main>
      <section class="hero">
        <div class="badge">Windows 10 / 11 (x64) · Rust 製・単体バイナリ</div>
        <h1>ドラッグするだけで、文字数がわかる。</h1>
        <p class="subtitle">
          テキストをマウスでドラッグ選択した瞬間に、カーソル付近の小さなフキダシに文字数を表示する常駐型軽量ツール。
          コピーもペーストも右クリックも不要です。
        </p>
        <div class="cta">
          <a class="btn primary" href="https://github.com/appipinopi/mojimoji/releases" target="_blank" rel="noopener">ダウンロード (Releases)</a>
          <a class="btn" href="https://github.com/appipinopi/mojimoji" target="_blank" rel="noopener">ソースコードを見る</a>
        </div>

        <div class="demo-box">
          <div class="demo-label">インタラクティブ体験（下の文章をドラッグ選択してみてください）</div>
          <div class="demo-text" id="demo-area">
            「ドラッグするだけで、文字数がわかる。」mojimoji は、日本語の絵文字（👨‍👩‍👧）や結合文字も見た目の 1 文字として正確にカウントし、X（旧 Twitter）換算や 400 字詰め原稿用紙換算にも対応しています。
          </div>
        </div>
      </section>

      <section id="features">
        <div class="grid">
{feature_cards}
        </div>
      </section>

      <section id="screenshots">
        <h2>スクリーンショット</h2>
        <div style="display: grid; grid-template-columns: repeat(auto-fit, minmax(280px, 1fr)); gap: 18px; align-items: start;">
          <figure style="margin: 0; background: var(--surface); border: 1px solid var(--border); border-radius: 12px; padding: 12px;">
            <img src="images/tooltip-demo.png" alt="ドラッグ選択による文字数フキダシ表示" style="width: 100%; border-radius: 8px; display: block;" />
            <figcaption style="margin-top: 8px; font-size: 0.85rem; color: var(--muted);">ドラッグ選択した瞬間にカーソル付近へフキダシ表示</figcaption>
          </figure>
          <figure style="margin: 0; background: var(--surface); border: 1px solid var(--border); border-radius: 12px; padding: 12px;">
            <img src="images/settings-dialog.png" alt="mojimoji 設定ダイアログ" style="width: 100%; border-radius: 8px; display: block;" />
            <figcaption style="margin-top: 8px; font-size: 0.85rem; color: var(--muted);">Win32 ネイティブの軽量な設定ダイアログ</figcaption>
          </figure>
        </div>
      </section>

      <section id="install">
        <h2>インストール</h2>
        <p>Windows 10 / 11 (x64) 向けにインストーラー版（<code>mojimoji-&lt;version&gt;-setup.exe</code>）とポータブル版（<code>.zip</code>）を提供しています。ソースからビルドする場合は以下を実行してください：</p>
        <pre><code>git clone https://github.com/appipinopi/mojimoji.git
cd mojimoji
cargo install --path .</code></pre>
      </section>

      <section id="contributors">
        <h2>Contributors</h2>
        <p style="color: var(--muted); font-size: 0.92rem;">このプロジェクトに貢献してくださった方々（コミット回数）</p>
        <div id="contributors-list" class="contributors-grid">
          <span style="color: var(--muted); font-size: 0.9rem;">読み込み中...</span>
        </div>
      </section>
    </main>

    <footer>
      <div>© 2026 mojimoji contributors · Dual-licensed under MIT OR Apache-2.0</div>
      <div><a href="https://github.com/appipinopi/mojimoji/blob/main/SECURITY.md" target="_blank" rel="noopener">プライバシー・セキュリティ方針</a></div>
    </footer>
  </div>

  <script>
    (function () {{
      const tooltip = document.getElementById("live-tooltip");
      const segmenter = typeof Intl !== "undefined" && Intl.Segmenter
        ? new Intl.Segmenter("ja", {{ granularity: "grapheme" }})
        : null;

      function countGraphemes(str) {{
        if (segmenter) {{
          let n = 0;
          for (const _ of segmenter.segment(str)) n++;
          return n;
        }}
        return Array.from(str).length;
      }}

      document.addEventListener("mouseup", function (e) {{
        const sel = window.getSelection();
        const text = sel ? sel.toString() : "";
        const count = countGraphemes(text);
        if (count > 0) {{
          tooltip.textContent = count + " 文字";
          tooltip.style.left = (e.clientX + 14) + "px";
          tooltip.style.top = (e.clientY + 14) + "px";
          tooltip.style.display = "block";
        }} else {{
          tooltip.style.display = "none";
        }}
      }});

      document.addEventListener("keydown", function (e) {{
        if (e.key === "Escape") tooltip.style.display = "none";
      }});

      const contribContainer = document.getElementById("contributors-list");
      fetch("https://api.github.com/repos/appipinopi/mojimoji/contributors?per_page=30")
        .then(function (res) {{
          if (!res.ok) throw new Error("HTTP " + res.status);
          return res.json();
        }})
        .then(function (users) {{
          if (!Array.isArray(users) || users.length === 0) {{
            contribContainer.innerHTML = '<a href="https://github.com/appipinopi/mojimoji/graphs/contributors" target="_blank" rel="noopener">GitHub で貢献者を見る</a>';
            return;
          }}
          contribContainer.innerHTML = users.map(function (u) {{
            return '<a class="contributor-card" href="' + u.html_url + '" target="_blank" rel="noopener">'
              + '<img src="' + u.avatar_url + '&s=64" alt="' + u.login + '" loading="lazy" />'
              + '<span>' + u.login + '</span>'
              + '<span class="contributor-count">' + u.contributions + ' 回</span>'
              + '</a>';
          }}).join("");
        }})
        .catch(function () {{
          contribContainer.innerHTML = '<a href="https://github.com/appipinopi/mojimoji/graphs/contributors" target="_blank" rel="noopener">GitHub で貢献者を見る</a>';
        }});
    }})();
  </script>
</body>
</html>
"##
    )
}
