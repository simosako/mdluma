# Proposal

## Why

GitHub 風の Markdown 内部リンク(`[Developer Resources](#developer-resources)`)が MDLuma では機能しない(Issue #16)。ユーザーが文書内の目次や参照に使う頻出構文であり、表示はされるがクリックしてもジャンプせず、Sciter のデフォルト動作により文書が壊れた状態に置き換わることすらある。内部リンクは Markdown ビューアとして基本的な閲覧体験の一部であるため、早急に対応する。

## What Changes

- Comrak のレンダリングで見出しに GitHub 互換のスラッグ ID(`id` 属性)を生成する(`header_id_prefix = Some("")`)。GFM アルゴリズム(小文字化・空白→`-`・重複時 `-N` 接尾辞)により、CJK 見出しも GitHub と同一のスラッグになる
- HTML サニタイザが見出しタグ(h1〜h6)の `id` 属性を許可する。他タグの `id` は引き続き除去し、イベントハンドラ属性(onclick 等)も従来どおり除去する
- Sciter の `navigation` イベントを処理するハンドラを app.js に追加する:
  - フラグメント URL(`#...`)の場合、ID で対象要素を検索し `scrollIntoView(true)` でスクロールする(対象が存在しない場合は何もしない)
  - フラグメント以外の URL(例: `other.md` への相対リンク)はナビゲーションを無効化する。ビューア内でのドキュメント遷移は行わない(現状の「文書が壊れた状態に置き換わる」挙動を改善)
- 外部リンク(http/https)のブラウザ起動は既存の `HYPERLINK_CLICK` + `data-href` 経路を維持し、変更しない

## Capabilities

### New Capabilities

- `markdown-internal-links`: レンダリング済み Markdown 文書内のアンカーリンク(`#fragment`)の動作を規定する。見出しへの GitHub 互換スラッグ ID 付与、フラグメントリンククリック時の同一文書内スクロール、文書遷移を伴わないリンクの無効化を含む

### Modified Capabilities

(なし — 既存の specs は空)

## Impact

- `src/markdown.rs` — `MarkdownOptions::gfm_viewer` に `header_id_prefix` を追加
- `src/html_sanitizer.rs` — `is_allowed_render_body_attribute` で見出しの `id` を許可
- `src/ui/app.js` — `navigation` イベントハンドラとアンカー要素検索を追加
- テスト — `src/markdown.rs`(スラッグ生成: 英字・CJK・重複)、`src/html_sanitizer.rs`(id 許可/拒否)、`src/ui/mod.rs`(`run_node_assertions` による JS ハンドラ検証)
- 影響なし: 外部リンク経路(`src/sciter/window.rs` の `HYPERLINK_CLICK` 処理)、サニタイザの既存ポリシー(リモート href の `#` 置換 + `data-href`)、CSS・レイアウト
