# Tasks

## 1. Front matter 検出・分離と YAML ハイライトカード

- [x] 1.1 `src/markdown.rs` に先頭 front matter の抽出処理（先頭 BOM 許容、`---` / `+++` の完全一致開閉行判定、閉じ行の改行・EOF 処理、inner text の `\n` 正規化と末尾改行 1 つ除去、未検出時に `None`）を実装し、未閉鎖・先頭以外・`---extra` 等の非完全一致・CRLF・BOM・EOF 改行なし・空ブロックを検証する抽出器の単体テストを `Enter-Vs` 後の `cargo test markdown` でパスさせる
- [x] 1.2 既存の `SYNTECT_ADAPTER` `OnceLock` 初期化を共有ヘルパーに切り出し、`comrak::adapters::{SyntaxHighlighterAdapter, SyntaxHighlightMeta}` で YAML の `write_highlighted` を取得してカード HTML（`markdown-front-matter` / `markdown-front-matter-yaml` / `markdown-front-matter-label` / `language-yaml` のラベル要素と `<pre><code>`）を本文先頭へ連結する処理を `ComrakMarkdownRenderer::render_with_options` に組み込み、YAML のラベル・色付き span・テキスト保持・`<hr>` や誤った見出しの非生成・本文見出し ID の維持・`</code>` 直前に余分な末尾改行がないことの単体テストを `cargo test markdown` でパスさせる

## 2. TOML ハイライトと安全性・サニタイズ整合

- [x] 2.1 追加クレートを使わない TOML トークナイザ（行頭コメント・`[...]`/`[[...]]` セクション・キー/値・エスケープを考慮した引用符文字列・数値/真偽値・括弧内値・簡易的な多行文字列状態・行内コメントの色付けと、全テキストの HTML エスケープ、UTF-8 文字境界安全な走査）を実装して TOML カードを生成し、各トークンの色付き span・ラベル `TOML`・`<script>` や `<img onerror=...>` のエスケープ・壊れた引用符や括弧でも文字列欠落やパニックがないことの単体テストを `cargo test markdown` でパスさせる
- [x] 2.2 front matter カードを `crate::html_sanitizer::sanitize_body_html` に通した後も、ラベル・`markdown-front-matter` クラス・色付き `span`（安全な `color` スタイル）が残り、スクリプトやイベントハンドラが生の要素/属性として残らないことを検証する結合テストを追加し、`cargo test` でパスさせる

## 3. カード用 CSS スタイル

- [x] 3.1 `src/ui/styles.css` の `.markdown-body pre` 付近に `.markdown-front-matter`・`.markdown-front-matter-label`・`.markdown-body .markdown-front-matter pre` のスタイルを追加する（背景 `var(--viewer-code-bg)` と文字色 `var(--viewer-code-fg)` を維持し、ラベル色は固定の明るいグレー `#9ca3af` 等とし、`pre` の二重マージン・背景を打ち消して `overflow-x: auto` を有効にする）し、CSS の読み込みを検証するテストに `.markdown-front-matter` セレクタの存在確認を追加して `cargo test` でパスさせる

## 4. 統合検証

- [x] 4.1 MSVC 環境（`nmake.exe` / `link.exe` が PATH に無ければ `Enter-Vs`）で `cargo check` と `cargo test` を実行し、全件パスと警告なし（既存からのものを除く）の実出力を確認する
- [x] 4.2 実際のアプリを起動して、YAML front matter（Obsidian 風プロパティ・Agent skills 定義の `name` / `description`）、TOML front matter（`+++`・セクション・コメント・文字列）、閉じ区切りなし・長い行・`<script>` を含む front matter の各サンプルファイルを開き、ラベル・配色・改行/インデント保持・横スクロール・ライト/ダーク両テーマでの可読性・見出しアンカー・選択/コピーが仕様どおりであることを目視確認する（結果または未実施の項目を記録する）

### 4.2 実機確認の記録（Windows 11 / デバッグ版 `mdluma.exe`、Sciter 6.0.4.9）

検証用サンプルとスクリーンショット保存先: `C:\Users\ashim\AppData\Local\Temp\mdluma-fm-verify\`（検証後に `settings.json` とテーマ・ウィンドウ設定は元のバックアップへ復元済み）。

- **確認できた項目（スクリーンショット目視・実操作）**
  - YAML（Obsidian 風プロパティ `obsidian-yaml.md`・Agent skill `agent-skill.md`）: `YAML` ラベル、キー・値・コメント・リストの配色、インデントと改行の保持を確認。開閉 `---` はカードに含まれず、`<hr>` や誤った `<h2>` は生成されず、本文の `h1`（`id="本文見出し"` など）が通常どおり表示される。
  - テーマ切り替え（ツールバーのテーマボタンを実クリック）: ライト→ダーク、ダーク→ライトの両方向で切り替わり、どちらでもカード背景が暗いまま維持され、ラベル（`#9ca3af`）とトークン色が読みやすいことを確認。
  - TOML（`sample-toml.md`）: `TOML` ラベル、キー・セクション（`[server]` / `[[profiles]]`）・文字列・数値/真偽値・行内/行頭コメントの配色と、多行文字列の改行保持をライト/ダーク両テーマで確認。
  - 閉じ区切りなし（`unclosed.md` を閉じ `---` を一切含まない内容に修正して再検証）: カードが生成されず、先頭 `---` が水平線、本文が通常の Markdown としてベストエフォート表示されることを確認。なお設計どおり「後方の最初の独立 `---` 行」を閉じ区切りとみなすため、後方に別の `---` を含むファイルはカードになる（仕様・design.md のリスク記載と一致）。
  - `<script>` / `<img onerror=...>` のエスケープ（`long-and-script.md`）: `<script>alert(1)</script>` や `<img ...>` が生の要素にならず、エスケープされた文字列としてカード内に読めることを確認。
  - 長い行とカードの収まり: 長い `description` / `payload` 行はカードの枠内で折り返されずクリップされ、`<pre>` に横スクロールバーが表示され、本文幅をはみ出さないことを確認。横スクロールバーの見た目（バーが `pre` 下端に接する配置・標準グレーのトラック）は、既存の通常コードフェンス（`normal-long-code.md`）と同一の Sciter 標準描画であることを比較確認した。
  - 選択とコピー: カード内テキストをドラッグすると選択ハイライトが付き、右クリックメニュー（`Copy` / `Select All` / `External Editor`）が表示されることを確認。`title: サンプルノート\ntags:` を選択して `Copy` をクリックすると、クリップボードに完全一致の 20 文字が取得できた。
- **実マウスでの追加確認（ユーザー確認済み・両項目とも OK）**
  - 横スクロール後の表示位置の変化: 自動操作の合成スクロール入力（`SendInput` / `mouse_event`）ではネイティブスクロールが動かなかったため未確認としていたが、ユーザーが実環境のマウス操作で横スクロールできることを確認し **OK** と判定済み。
  - 見出しアンカークリックによるスクロールジャンプ: 同様に自動操作ではスクロール位置移動を確認できなかったが、ユーザーが実環境の実マウスで `Jump to Section B` リンクのジャンプを確認し **OK** と判定済み。
  - なお、アプリのデバッグログに記録された CSS 警告 `unrecognized css selector at ((411))` は、既存の `.markdown-body > :first-child`（`styles.css:411` 付近）由来で、今回追加した front matter 用セレクタに起因するものではないことを確認した。

## Workflow follow-up

- レビューと手動確認の完了後、`openspec-sync-specs` または `/openspec-archive-change` で `markdown-rendering` 仕様へ delta を反映し、アーカイブする。
