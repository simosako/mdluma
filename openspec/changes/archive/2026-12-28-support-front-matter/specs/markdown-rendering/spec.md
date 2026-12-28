# Spec Delta

## ADDED Requirements

### Requirement: Front matter の検出と本文からの分離
システムは、Markdown ファイルの先頭（UTF-8 BOM がある場合はその直後）にある独立した `---` 行から同じ区切りの独立行までを YAML front matter として、独立した `+++` 行から同じ区切りの独立行までを TOML front matter として SHALL 認識する（LF・CRLF 両対応）。認識した front matter は通常の Markdown 本文から分離して本文の先頭に表示し、閉じ区切りが存在しない場合やファイル先頭以外の区切りは front matter として扱わず通常の Markdown としてベストエフォート変換しなければならない（MUST）。

#### Scenario: YAML front matter の分離表示
- **WHEN** `---` の開閉行に `title: Sample` を挟み、その後ろに `# 本文` を続ける Markdown ファイルを表示する
- **THEN** `title: Sample` が専用の front matter 領域に表示され、開閉の `---` が水平線に変換されたり `title: Sample` が見出しに変換されたりせず、後続の `# 本文` は見出しとして表示される

#### Scenario: TOML front matter の分離と改行保持
- **WHEN** `+++` の開閉行に `title = "Sample"` を挟み、その後ろに本文を続ける Markdown ファイルを表示する
- **THEN** `title = "Sample"` が `+++` や開閉行を含まない専用の front matter 領域に表示され、後続の本文も通常の Markdown として表示される

#### Scenario: 閉じ区切りがない場合のフォールバック
- **WHEN** 先頭に `---` があるが対応する閉じの `---` 行が存在しない Markdown ファイルを表示する
- **THEN** front matter 専用領域は生成されず、プロセスを停止させずに先頭の `---` と後続のテキストを通常の Markdown 変換結果として表示する

#### Scenario: ファイル先頭以外の区切りの扱い
- **WHEN** 見出しや段落の後ろに `---` や `+++` の行とメタデータらしきテキストを含む Markdown ファイルを表示する
- **THEN** ファイル先頭以外の区切りは front matter として扱わず、front matter 専用領域は生成されない

#### Scenario: BOM と CRLF 改行を伴う front matter
- **WHEN** UTF-8 BOM で始まり、改行コードが CRLF の `---` 区切り YAML front matter を含むファイルを表示する
- **THEN** front matter が正しく認識され、区切りを除いた内容が専用領域に表示される

### Requirement: Front matter のラベル付きハイライトカード表示
システムは、分離した front matter を本文の最初のコンテンツとして配置する専用カード内に表示し、カードに `YAML` または `TOML` の形式ラベルを SHALL 併記する。カードは区切り線を除く元のキー・値・インデント・コメントの文字列と行構造を保持して色付きで表示しなければならない（MUST）が、YAML/TOML データへの構文解析や表組み化は行わない。配色はライト・ダークのどちらの UI テーマでも暗い背景と読みやすい文字色とし、閉じタグ直前の余分な末尾改行が生じないようにする。

#### Scenario: YAML カードのラベルと色付け
- **WHEN** キー・値、配列、コメントを含む YAML front matter を表示する
- **THEN** `YAML` ラベルが表示され、中身のトークンが色付きの `span` 要素に分かれて出力され、キーや値やコメントの文字列と行構造が保持される

#### Scenario: TOML カードのラベルと色付け
- **WHEN** キー・値、セクション見出し、文字列、数値、コメントを含む TOML front matter を表示する
- **THEN** `TOML` ラベルが表示され、キーやセクションや文字列などが色付きの `span` 要素に分かれて出力され、元の文字列と行構造が保持される

#### Scenario: 空の front matter の表示
- **WHEN** `---` の開閉行の間が空、または空行のみであるファイルを表示する
- **THEN** アプリは停止せず、形式ラベルを持つ front matter カードを生成し、区切り線を内容に含めない

#### Scenario: テーマ切り替え時のカード背景と長い行の収め方
- **WHEN** 長い値を持つ front matter を含む文書でライトテーマとダークテーマを切り替えて表示する
- **THEN** カードの背景は両テーマで暗いまま維持され、トークンのハイライト色が読みやすく、長い行はカード内の横スクロールで表示されて本文幅をはみ出さない

### Requirement: Front matter 表示の安全性とサニタイズ整合
システムは、front matter 内の `<script>` 等の HTML タグや特殊文字を要素として実行させず、文字列としてエスケープして SHALL 表示する。front matter カードを含む本文 HTML 全体に既存の許可リスト方式のサニタイズを適用しなければならない（MUST）が、ハイライトに使われる安全な色・フォントスタイルを持つ `span` はサニタイズ後も保持されること。構文として壊れた内容の front matter でもアプリを停止させず、読めるテキストとしてベストエフォート表示すること。

#### Scenario: front matter 内の危険な文字列の無害化
- **WHEN** YAML や TOML の値として `<script>alert(1)</script>` や `<img src=x onerror=alert(1)>` を含む front matter を表示する
- **THEN** カード内にスクリプトや画像要素、イベントハンドラ属性としての生 HTML が生成されず、エスケープされたテキストとして内容が読める

#### Scenario: サニタイズ後のハイライト色の保持
- **WHEN** 色付きの `span` を含む front matter カードの HTML にサニタイズを適用する
- **THEN** 許可されたタグと安全な色の `style` を持つ `span` が残り、ハイライト表示が維持される

#### Scenario: 構文が壊れた front matter のベストエフォート表示
- **WHEN** 閉じられていない引用符や不整合な括弧など、形式として不完全な内容を持つ開閉済みの front matter を表示する
- **THEN** アプリは例外やプロセス終了を起こさず、中身のテキストを欠落させずにカード内へ表示する
