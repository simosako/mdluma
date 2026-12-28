# Tasks

## 1. 見出しアンカー ID の生成

- [x] 1.1 `src/markdown.rs` の `MarkdownOptions::gfm_viewer` に `options.extension.header_id_prefix = Some(String::new())` を追加し、スラッグ生成テスト(GitHub 互換スラッグ、CJK 見出し、重複時 `-1` 接尾辞、記号除去)を追加する。`cargo test` で `renders_heading_anchor_ids...` 系テストが通ることで検証する

## 2. サニタイザの `id` 属性許可

- [x] 2.1 `src/html_sanitizer.rs` の `is_allowed_render_body_attribute` で h1〜h6 の `id` を許可し、テスト(見出しの `id` 保持、非見出しタグ `div` の `id` 除去、`onclick` 等イベントハンドラ属性の引き続き除去、引用符を含む `id` 値の無害化)を追加する。`cargo test` で当該テストと既存サニタイザ テストが通ることで検証する

## 3. `navigation` イベントによる内部リンク処理

- [x] 3.1 `src/ui/app.js` に `^navigation` イベント ハンドラを追加する: `event.data.url` が `#` で始まる場合は `[id]` 属性走査の完全一致で対象要素を検索し `scrollIntoView(true)` を呼び、フラグメント以外の URL は消費のみ行い、ハンドラはイベントを消費して true を返す
  - Note(実装後): 手動検証の結果、CJK フラグメントが navigation 経由で解決できないため、design D3 のフォールバックに切り替え。スクロールは `^click` 捕獲ハンドラ(href 属性の生値)で実施し、`navigation` ハンドラはイベント消費専用に変更
- [x] 3.2 `src/ui/mod.rs` に `run_node_assertions` パターンのテストを追加する: モック DOM でフラグメント URL クリック時に対象要素の `scrollIntoView` が呼ばれること、対象不在時に何も起きないこと、非フラグメント URL で `scrollIntoView` が呼ばれないことを検証する

## 4. 統合検証

- [x] 4.1 MSVC 環境で `cargo check` と `cargo test` を実行し、全テストが通ることを出力で確認する
- [x] 4.2 アプリを起動し、`[Developer Resources](#developer-resources)` 形式のリンクを含むサンプル Markdown を手動で検証する: 内部リンクのジャンプ、存在しないアンカーのクリックで文書が保持されること、相対リンク クリックで文書が置き換わらないこと、外部リンクのブラウザ起動が維持されること

## Workflow follow-up

- プロジェクトのレビュー要件を満たした後、`/openspec-archive-change` でアーカイブし、メイン スペックへ反映する
- アーカイブ結果を検証する
