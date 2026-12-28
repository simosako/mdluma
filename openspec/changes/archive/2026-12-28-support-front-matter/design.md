# Design

## Context

現状の Markdown → HTML 変換と描画パイプラインは次の構成になっている。

- `src/markdown.rs` の `ComrakMarkdownRenderer::render_with_options` は、`MarkdownOptions::gfm_viewer`（`front_matter_delimiter` 未設定）で `markdown_to_html_with_plugins` を呼び、結果の `html_body` に対して閉じタグ直前の末尾改行除去を 2 パターン適用している。コードフェンスの色付けには `OnceLock` 保持の `SyntectAdapter`（テーマ `base16-ocean.dark`）を使っている。
- 生成された `html_body` は `src/html_shell.rs` の `content_html`（`src/html_shell.rs:302-324`）で `sanitize_body_html(content, base_dir)` を通過し、`<article class="markdown-body" ... selectable>` に埋め込まれる。CSS は `src/ui/styles.css`（`include_str!` で埋め込み）が使われる。
- サニタイザ（`src/html_sanitizer.rs:346-433`）は `div` / `pre` / `code` / `span` と、全タグ共通の `class` を許可する。`style` 属性は `span` のみ許可され、`filter_safe_highlight_style` によって `color`・`background-color`・`font-style`・`font-weight` に限定される（`pre` や `div` の `style` は除去される）。`id` は見出しのみ許可、`data-*` は `data-href` を除き許可されない。
- コードブロックの背景は `base16-ocean.dark` の背景色ではなく CSS の `--viewer-code-bg`（ライト `#111827` / ダーク `#0d1117`）と `--viewer-code-fg` で決まっている（`src/ui/styles.css:14-15, 54-55, 528-539`）。Syntect が `pre` に付けるインライン `background-color` はサニタイズで除去されるため、トークンの色だけがその CSS 背景の上に乗るのが既存の見た目である。

依存ライブラリ（`Cargo.lock` の Comrak 1.3.0 / Syntect 5.3.0）のソース確認で分かった制約：

- Comrak 1.3.0 の `options.extension.front_matter_delimiter` は区切り文字列を 1 つしか設定できない。また `html.rs` では `NodeValue::FrontMatter(_) => Ok(ChildRendering::HTML)` かつ子ノードを持たないため、HTML 出力には front matter 本体が出ない（公式 doc 例も `markdown_to_html` の結果が本文のみの HTML と一致することを示している）。さらに `FrontMatter(String)` の文字列には開閉の区切り行が含まれる。
- Syntect 5.3.0 の標準構文セット（`default_newlines.packdump`）には `YAML` は存在するが `TOML` は存在しない。`SyntectAdapter` の `write_highlighted` は `find_syntax_by_token("toml")` に失敗すると `Plain Text` にフォールバックするため、TOML には色が付かない。
- `comrak::adapters::{SyntaxHighlighterAdapter, SyntaxHighlightMeta}` は公開 API で、`SyntaxHighlightMeta::new(lang, meta, code)` を使って `write_highlighted(&mut dyn fmt::Write, &SyntaxHighlightMeta)` を直接呼べる（`<pre>` ラッパーなしの色付き `span` 列だけを取得できる）。

Sciter に関わる点：本変更は既存の `html_body` 文字列の生成と CSS にのみ閉じ、新しい Sciter イベント・DOM API・ウィンドウ操作は追加しない。カードは既存の `<article class="markdown-body" selectable>` 内に静的 HTML として埋め込まれる。CSS で使う `display: flex`・`gap`（`src/ui/styles.css:129-131` で使用済み）、`overflow-x: auto`（同 529 行で使用済み）、CSS カスタムプロパティ、`border-radius` もすべて既存の `styles.css` 内で動作している範囲に限定する。ラベルは `::before` 擬似要素ではなく実要素のテキストとして出力し、Sciter での擬似要素テキスト描画や選択・コピー時の扱いに依存しないようにする。

## Goals / Non-Goals

**Goals:**

- ファイル先頭の YAML（`---`）/ TOML（`+++`）front matter を本文 Markdown から確実に分離し、区切りやメタデータが `<hr>` や誤った見出しに変換されないようにする。
- 形式ラベル（`YAML` / `TOML`）付きのダーク系カードで、元のキー・値・インデント・コメントのテキストと行構造を保ったまま色付き表示する。
- 既存のサニタイザとコードブロック CSS 資産をそのまま通過・再利用し、依存クレートを一切増やさない。
- YAML/TOML として不正・不完全な中身や閉じ区切り欠落でもパニックせず、ベストエフォート表示に留める。

**Non-Goals:**

- YAML/TOML をデータ構造としてパースして表組み・プロパティ一覧・フォーム風 UI に変換すること。
- front matter の編集・保存・折りたたみトグルや、カード内の新規クリックイベント追加。
- YAML の `...` 終端マーカーや任意カスタム区切り、複数ドキュメント YAML の個別カード分割（今回の対象は `---` と `+++` のみ）。
- 通常のコードブロックの配色・テーマ・言語対応の変更。

## Decisions

### 1. 先頭 front matter の検出・分離は独自の行ベース抽出器で行う

`ComrakMarkdownRenderer::render_with_options` の先頭で、元の `source.markdown` に対して小さな抽出関数（戻り値は `Option<(FrontMatterFormat, String, &str)>` などの形式・中身・残り本文の組）を適用し、抽出に成功した場合は残りの本文スライスだけを従来どおり `markdown_to_html_with_plugins` に渡す。`options.extension.front_matter_delimiter` は使わない。

抽出ルール：

1. 文字列先頭の BOM（`\u{feff}`）があれば読み飛ばし、その直後が開始位置になる。
2. 最初の行を `\n` で区切って取得し、末尾の `\r`（CRLF 対応）を除いた内容が完全一致で `"---"`（YAML）または `"+++"`（TOML）であること。それ以外（空行始まり、インデント付き、`----`、先頭以外など）は `None` を返す。
3. 2 行目以降を上から順に走査し、末尾の `\r` を除いた内容が開始区切りと完全に一致する最初の独立行を閉じ区切りとする。`--- extra` や `---x` のような前方一致行は閉じ区切りにしない（Comrak の `split_after_front_matter_closer` と同じ行末厳密判定）。
4. 閉じ区切りが見つかったら、開閉の間の中身（バイト位置で切り出し）を inner text とし、閉じ行の改行（`\r\n` または `\n`、EOF 直後で改行なしの場合は終端）より後ろを残り本文 `rest` とする。見つからなければ `None`（元の文字列全体が従来の Markdown として処理される）。
5. inner text は HTML `<pre>` 内での扱いを安定させるため改行を `\n` に正規化し、末尾の改行を 1 つ除去しておく。これにより `</code>` 直前に余分な空行が出ないことを構造側で保証する。閉じ行直後の本文は従来のパーサに任せるため、閉じ行直後の空行や見出しの扱いは変わらない。

代替案と不採用理由：

- **Comrak の `front_matter_delimiter` を使う案**：1 種類の区切りしか設定できず YAML と TOML を同時に扱えない点、有効にしても HTML から中身が消えるため結局 AST 操作かテキスト再切り出しが必要になる点から不採用。AST で `FrontMatter` を `CodeBlock` に置き換える案も、`<pre>` に専用クラスを付けるには追加の属性機構や文字列後処理が必要になり複雑になるため見送る。
- **本文先頭に ` ```yaml ` フェンスを合成して Comrak に渡す案**：front matter 内に ` ``` ` を含む値があるとフェンスが途中で閉じる危険があり、ラベル付きカードのラッパー生成も HTML 文字列置換に頼ることになるため不採用。

なお、`---` で始まるファイルの後方に別の `---` 行が現れた場合に最初の `---` 行を閉じ区切りとみなすのは、Comrak や一般的な front matter 実装（Jekyll 等）と同じ仕様であり、仕様書の `閉じ区切りがない場合のフォールバック` と整合する。

### 2. YAML の色付けは既存 `SyntectAdapter` を直接再利用する

既存の `SYNTECT_ADAPTER` `OnceLock` を初期化する処理を小さなヘルパー関数（`fn syntect_adapter() -> &'static SyntectAdapter`）に切り出し、コードフェンス用のプラグイン設定と front matter 用の両方から同じインスタンスを使う。

YAML の中身は `SyntaxHighlightMeta::new("yaml", "", &inner)` を作って `adapter.write_highlighted(&mut highlighted, &meta)` を呼び、色付き `span` 列を文字列として得る。`<pre>` / `<code>` タグは `write_pre_tag` / `write_code_tag` を経由せず、後述の固定テンプレートで自前生成する。これは `pre` に不要なインライン `background-color` を付けられないようにするためであり、出力 HTML が決定的になりテストしやすい。

### 3. TOML の色付けは依存追加なしの内蔵ライトウェイト・トークナイザで行う

Syntect 標準セットに TOML がないため、TOML 用の小さなトークナイザを `src/markdown.rs`（または肥大化を避ける場合は同じ挙動に閉じたサブモジュール）に実装し、出力を `<span style="color:#...">...</span>` とエスケープ済みテキストの列にする。

- **カラーパレット**：既存のコードブロックと揃えるため `base16-ocean.dark` 系の色相（キー、文字列 `#a3be8c` 系、セクション・識別子、数値・真偽値 `#d08770` 系、コメント `#8fa1b3` 等）を使い、`#111827` / `#0d1117` の両背景で十分なコントラストが出る具体的な HEX 値を実装時に選定する。`style` 属性はサニタイザの `filter_safe_highlight_style` が受理する `color:#rrggbb`（末尾セミコロンなしでもよい）形式のみを出力する。
- **スキャン方針**：`char_indices` ベースで UTF-8 文字境界を壊さないように行を走査する。
  - 行頭の空白はそのまま保持し、行頭空白後が `#` なら行末までコメント span にする。
  - 行頭空白後が `[` なら `[[...]]` または `[...]` の閉じブラケットまでをセクション span とし、残りの行（コメント等）を継続処理する。
  - それ以外の行は、クォートの外にある最初の `=` を探し、直前のキー部分（ベアキーまたはクォート付きキーの前後空白を分けて）をキー span、`=` はプレーンとして出力する。
  - 値部分は二重引用符文字列（`\"` 等のバックスラッシュエスケープを考慮して閉じ `"` を探す）、単一引用符文字列、括弧 `[...]` やインラインテーブル `{...}` の内側の再帰的な値走査、`true` / `false`、数値・日付っぽいトークン（数字始まりで空白・`,`・`]`・`}` までの連続）、および `#` 以降のコメントを区別して色付けする。`=` が見つからない不完全な行はプレーンまたは文字列色としてそのまま出力する。
  - 多行文字列 `"""..."""` / `'''...'''` については、行またぎの開閉状態を bool で持ち越すだけの簡易処理を入れ、開始から終端までを文字列色にする（複雑な TOML 仕様の完全な字句解析は目指さない）。
- **安全性**：出力するテキスト（スパン内外ともに、色付けのために元文字列の一部をそのまま連結しない部分を含むすべての非タグ文字）は必ず小さな HTML エスケープ関数（`&` `<` `>` `"` を置換）を通す。色 span の開始・終了タグは固定文字列なので、ユーザー入力がタグを閉じ込める余地はない。どんなに壊れた入力でもパニックせず、文字列全体が欠落なく出力されることを単体テストで保証する。

代替案と不採用理由：

- **Syntect に TOML の `.sublime-syntax` を動的ロードする案 / `two-face` クレートを追加する案**：Syntect の YAML 構文定義ロードには `yaml-load` フィーチャー（および YAML パーサ依存）が必要になり、ビルド・起動時ロード・バイナリサイズのコストが増える。`two-face` もバイナリ同梱の構文データが増えるため、front matter の TOML 色付けという限定目的に対して `initialdesign.md` の軽量・高速起動・省メモリ方針と合わないので不採用。
- **YAML/TOML パーサクレートで解析して値の型ごとに色を付ける案**：コメントや書式が失われ、不正な front matter のベストエフォート表示と矛盾するため不採用。

### 4. カードの HTML 構造と CSS 設計

生成する HTML はすべて固定のタグ・クラス名とエスケープ済みテキスト・ハイライト span から組み立てる。

```html
<div class="markdown-front-matter markdown-front-matter-yaml"><div class="markdown-front-matter-label">YAML</div><pre><code class="language-yaml">...</code></pre></div>
```

TOML の場合は `markdown-front-matter-toml`、`TOML`、`language-toml` に切り替える。空の front matter でも `<pre><code ...></code></pre>` の構造は生成し、ラベルだけのカードになるようにする（ラベル部とコード部の区切りが不自然にならないよう余白を調整）。カード HTML の後ろに本文の `html_body` を連結し、`ComrakMarkdownRenderer` はこれを `html_body` として返す。連結前に本文側へだけ既存の `\n</code></pre>` / `\n</span></code></pre>` 除去を適用しておけば、既存のコードブロック整形テストへの影響もない。

サニタイザとの整合：

- 使用するタグ `div` / `pre` / `code` / `span` と `class` 属性はすべて既存の許可リスト内にあり、`style` は `span` の `color` だけなので `html_sanitizer.rs` のコード変更は不要になる見込み。`id` や `data-*`、`style`（`div` / `pre` 上）は付けない。
- 見出し要素を一切含まないため、`markdown-internal-links` の見出し ID やリンクジャンプとは干渉しない。`<article selectable>` 内の通常要素なので、選択・右クリック Copy・検索も既存の `app.js` の仕組みでそのまま動作する想定であり、JS の変更は行わない。

`src/ui/styles.css` の追加方針（既存の `.markdown-body pre` の直後などに配置）：

- `.markdown-front-matter`：`box-sizing: border-box; width: *;`、下部マージン（`margin: 0 0 1.25rem` 程度）、角丸（`border-radius: 0.5rem`）、背景 `var(--viewer-code-bg)`、文字色 `var(--viewer-code-fg)`。必要なら薄いボーダーを付けるが、色は両テーマで暗いカードに馴染む固定値にする。
- `.markdown-front-matter-label`：`padding: 0.5rem 1rem 0` 程度、小さめのフォントサイズ（`0.75rem` 前後）と字間、`font-weight: 600`。文字色は**テーマ変数ではなく固定の明るいグレー（例 `#9ca3af`）**にする。カード背景が両テーマで暗いのに対し、テーマの通常テキスト変数を使うとライトテーマ時に暗い文字が暗背景に埋もれるため。
- `.markdown-body .markdown-front-matter pre`：既存の `.markdown-body pre`（`margin: 0 0 1rem; padding: 1rem;`）より詳細度の高いセレクタで `margin: 0; padding: 0.5rem 1rem 1rem; background: transparent;` 等を指定し、二重の角丸背景や二重マージンを防ぐ。`overflow-x: auto` と `code` の等幅フォントは既存の `.markdown-body pre` / `.markdown-body code` ルールを再利用する。

### 5. 検証設計

- `src/markdown.rs` の単体テスト：
  - YAML / TOML の分離、ラベルと `language-yaml` / `language-toml` の存在、`<hr` や誤った `<h2` が front matter から生成されないこと、本文の見出し ID が従来どおりであること。
  - YAML と TOML の色付き `<span style=` が含まれること、inner text のキー・値・コメントが失われないこと、区切り線（`---` / `+++`）がカード内テキストに混入しないこと、閉じ `</code>` 直前に余分な `\n` がないこと。
  - 未閉鎖・ファイル先頭以外・区切り行に余計な文字がある（`---extra` 等）ケースで front matter カードが生成されないこと。BOM・CRLF・閉じ行後ろの改行なし EOF・空 front matter・不正な引用符・`<script>` 文字列のエスケープを個別に検証する。
- `src/html_sanitizer.rs`（または `markdown.rs` からサニタイザ関数を呼ぶテスト）で、`sanitize_body_html` 後もカードのラベル・`class`・色付き `span` が残り、エスケープされた `<script>` が生タグにならないことを確認する。
- CSS 追加に伴い、`src/ui/mod.rs` や `src/html_shell.rs` の既存の CSS 文字列チェックテストの流儀に合わせて `.markdown-front-matter` セレクタの存在チェックが必要か確認する（既存テストが壊れないことも確認）。
- 初期 HTML の軽量ガードテスト（`src/lib.rs` の `initial_html_bytes()` 上限）は、カード用 CSS 追加分（約 0.4 KB）を収容するため、ユーザー確認のうえ上限を 64 KiB から 66 KiB へ調整する。
- MSVC 環境で `cargo check` と `cargo test` を実行して実出力を記録し、さらに実アプリで Obsidian 風 YAML・Agent skills 定義（`name` / `description` 等）・TOML（`+++`）・閉じなし・長い行のファイルを開いて、ラベル・配色・横スクロール・テーマ切り替え・コピーを目視確認する。

## Risks / Trade-offs

- [Risk] ファイル冒頭を水平線 `---` から始め、さらに本文中にも `---` の区切り線がある文書が front matter として解釈される可能性がある → Mitigation: 一般的な front matter パーサ（Comrak 含む）と同じ「先頭の `---` から次の独立した `---` まで」という規則に限定し、閉じ行の完全一致判定と未閉鎖時フォールバックを徹底する。仕様・テストでこの規則を明文化する。
- [Risk] 自前の TOML トークナイザは TOML 仕様の全構文（複雑なエスケープ、マルチライン文字列内の特殊な引用符列など）を完全には再現しないため、ハイライト色の分け方が正確でない場合がある → Mitigation: 色分けの精度よりも「文字列と行構造を欠落なく表示すること」「HTML エスケープで安全性を保つこと」「絶対にパニックしないこと」を優先し、テストで文字列の保持を担保する。ハイライト精度の改善は後続の追加対応とし、パーサクレート導入までは行わない。
- [Risk] ダーク背景カード上に載せるラベルやトークンの色のコントラストがテーマによって読みにくくなる → Mitigation: 背景は `--viewer-code-bg` 固定でトークン色は YAML・通常コードブロックと同じ Syntect テーマに揃え、ラベルは固定の明るいグレーとする。実装時に両テーマで目視確認する。
- [Trade-off] キー・値の表組み表示ではなく元テキストのカード表示のため、Obsidian のプロパティ欄のようなフォーム的な見た目にはならない → ただし Issue #52 の意図とユーザー確認結果として「カラーリングしたハイライトカード」が採用されており、コメント保持・不正構文耐性・軽量性で優れるため許容する。

## Migration Plan

- 設定ファイル・永続データ・公開インターフェースの変更を伴わない表示機能の追加であり、マイグレーション手順は不要。リリース版へそのまま組み込めば既存ファイルに対して後方互換に動作する（front matter を含むファイルの表示だけが改善される）。
- 問題が見つかった場合は本変更の差し戻しで従来の描画に戻せる。
