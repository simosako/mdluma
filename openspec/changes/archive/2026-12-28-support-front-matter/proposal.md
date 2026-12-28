# Proposal

## Why

Issue #52 の要望に対応するため。Obsidian のノートや Agent skills の定義ファイルなどで広く使われる YAML / TOML front matter を、現在の MDLuma は拡張無効のまま通常の Markdown として解釈するため、YAML では先頭の `---` が水平線、閉じの `---` が直前のメタデータを見出し（`<h2>`）に変えてしまい、TOML では `+++` を含む各行の改行が失われて一段落に潰れてしまう。メタデータを従来の読みやすさで確認できるよう、色付けされた専用ブロックとして整形表示できるようにする。

## What Changes

- ファイル先頭（BOM を許容）にある YAML front matter（`---` で開始・終了）と TOML front matter（`+++` で開始・終了）を検出し、通常の本文 Markdown から分離して表示する。閉じ区切りが存在しない場合は front matter として扱わず、従来どおり通常の Markdown としてベストエフォート変換する。
- 切り出した front matter はキー・値・インデント・コメントを含む元のテキスト構造を保持したまま、シンタックスハイライト付きの専用カードとして本文の先頭に表示する。形式に応じた小さな `YAML` または `TOML` ラベルを併記し、区切り線（`---` / `+++`）自体は内容に含めない。YAML/TOML としてのパースや表組み化は行わない。
- ハイライト配色は既存のコードブロックと同じダーク系テーマ（`base16-ocean.dark` 系）に統一し、ライト/ダークのどちらの UI テーマでも読みやすいダーク背景のコードカードとして表示する。YAML は既存の Syntect アダプタで色付けし、TOML は追加クレートを使わない軽量なトークン着色でキー・セクション・文字列・コメント・数値などを色付けする。
- 表示用 HTML は既存の HTML サニタイズ（許可タグ・許可属性・`span` の安全な `style` のみ許可）をそのまま通過する形で生成し、リモートリソースの遮断などの既存ポリシーを変更しない。ファイルの編集・保存や外部リンク方針の変更も行わない。

## Capabilities

### New Capabilities

(なし)

### Modified Capabilities

- `markdown-rendering`: ファイル先頭の YAML / TOML front matter を本文から分離して形式ラベル付きのハイライトカードとして先頭表示する振る舞い、および未閉鎖・先頭以外の区切りを front matter 扱いしない規則を追加する。あわせて、front matter が誤って見出しや水平線として出力されないことを明確化する。

## Impact

- `src/markdown.rs` — 先頭 front matter の検出・分離、YAML（既存 `SyntectAdapter`）と TOML（内蔵の簡易トークン着色）のハイライト HTML 生成、本文 HTML への専用コンテナ付きでの先頭連結、末尾改行の整理、および単体テストの追加。
- `src/ui/styles.css` — `.markdown-front-matter` 用のコンテナ・ラベル・コード領域のスタイル追加（既存の `--viewer-code-bg` / `--viewer-code-fg` 等の変数を利用）。
- `src/html_sanitizer.rs` — 既存の許可リスト（`div` / `pre` / `code` / `span` と `class`、許可プロパティに限定した `span` の `style`）でそのまま通過する見込みのため変更は不要。通過と安全性を確認するテストを必要に応じて追加する。
- 依存関係 — `Cargo.toml` の依存追加なし。YAML/TOML パーサや追加の構文定義パックは導入しない。
- 検証 — MSVC 環境での `cargo check` / `cargo test` に加え、実際のアプリで YAML / TOML front matter を含むファイル（Obsidian ノートや Agent skills 定義ファイル等）を開き、配色・ラベル・横スクロール・選択/コピーを目視確認する。
