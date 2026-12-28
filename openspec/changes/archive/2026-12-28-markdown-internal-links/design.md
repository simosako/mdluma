# Design

## Context

現在のレンダリング パイプラインは Comrak による Markdown→HTML 変換 (`src/markdown.rs`)、HTML サニタイズ (`src/html_sanitizer.rs`)、シェルへの埋め込みと Sciter へのロード (`src/html_shell.rs`) で構成される。リンク クリックはネイティブ側の `HYPERLINK_CLICK` 処理 (`src/sciter/window.rs`) が `data-href` を読み、http/https のみブラウザ起動する。

内部リンクが機能しない原因は次の 3 つの独立した欠落である(プロポーザル参照):

1. Comrak は `header_id_prefix` 未設定のため見出しに `id` を出力しない
2. サニタイザの属性許可リストに見出しの `id` がなく、生成されていても除去される
3. フラグメント リンクのクリック処理がどこにも存在しない

Sciter はブラウザと異なり `href="#id"` をネイティブにスクロールしない。公式 SDK サンプル (`vendor/sciter-js-sdk-main/samples/markdown/md2html.htm`) は JS で手動処理しており、公式ドキュメント (docs/md/DOM/Event.md) は `navigation` イベントを「ハイパーリンク クリックへの応答で生成され、sinking phase で消費すると既定のドキュメント読み込みが阻止される」と定義している。本ビューアのスクロール コンテナは `.viewer-viewport` (`overflow-y: auto`) で、検索機能の `scrollIntoView(true)` が同一パターンとして実績がある。

## Goals / Non-Goals

**Goals:**

- GitHub 記法の内部リンク(`#スラッグ`)を CJK 見出し含め完全に動作させる
- 既存のセキュリティ ポリシー(リモート リソース遮断、イベントハンドラ属性除去)を維持したまま最小の変更で実現する
- ビューア内での意図しないドキュメント遷移を一律に無効化し、閲覧状態を保護する

**Non-Goals:**

- 相対リンク先の別 Markdown ファイルをビューアで開く機能(将来課題)
- 脚注リンク(`footnotes` 拡張は現状無効)
- スクロールのスムーズ アニメーション
- 生 HTML 中の任意タグへの `id` 許可

## Decisions

### D1: Comrak `header_id_prefix = Some(String::new())` で見出し ID を生成

Comrak 1.3 の `Anchorizer` は GFM(GitHub)アルゴリズムの実装であり、空プレフィックスで GitHub と同一のスラッグ(`## Developer Resources` → `id="developer-resources"`)を生成する。CJK は `is_letter()` が保持するため `## 使い方` → `id="使い方"` となり、GitHub 互換。

- 代替案: GitHub の DOM 上の実際の ID と合わせる `user-content-` プレフィックス → 文書内リンク記述はスラッグそのものであるため不一致が起きる。不採用。
- 代替案: Rust 側で HTML 後処理により ID を注入 → Comrak 組み込みの方が単純で軽量。不採用。

### D2: サニタイザは見出しタグ(h1〜h6)の `id` のみ許可

`is_allowed_render_body_attribute` に h1〜h6 → `id` の規則を追加する。`id` 値は引用符付きで逐語出力され、値に囲み引用符を含められない構造上属性 breakout は不可能であり、`onclick` 等のイベントハンドラ属性は従来どおり除去されるため許可は安全。

- 代替案: 全許可タグへ `id` を許可 → 最小権限原則に反し、現要件(見出しアンカー)に不要。不採用。
- 代替案: 生成 ID をサニタイザで再検証 → Comrak 出力の文字集合はスラッグ アルゴリズムで限定済みであり冗長。不採用(引用符構造により安全は既に保証)。

### D3: JS 側で `^click` 捕獲ハンドラによるスクロール + `^navigation` 消費

`document.on("^click", "[data-markdown-body] a[href]", handler)` でアンカー クリックを捕獲し、`getAttribute("href")` の生値が `#` で始まる場合に ID 一致検索 → `scrollIntoView(true)` でスクロールする(公式サンプル方式)。`document.on("^navigation", ...)` は常にイベントを消費し、既定のドキュメント読み込みを阻止する。外部リンクはネイティブの `HYPERLINK_CLICK` + `data-href` 経路で処理されるため、このハンドラに到達しない。

**実装後の決済**: 当初は `navigation` イベントの `event.data.url` でスクロールする設計だったが、手動検証で ASCII スラッグは動作する一方 CJK フラグメント(`#使い方`)がジャンプせず、`decodeURIComponent` によるデコードでも解決しなかった。URL 層を介さず href 属性の生値を直接読む `^click` 方式(SDK サンプルと同一)に切り替え、`navigation` は消費専用とした。

- 代替案: 公式サンプル方式の `^click` 捕獲のみ → ドキュメント保護(全 URL の遷移無効化)には `navigation` 消費が必要なため両方を併用。採用。

### D4: アンカー要素の検索は `[id]` 属性走査の完全一致

`querySelector("#id")` は数字始まり ID や記号を含む ID でセレクタとして不正になるため、`querySelectorAll("[id]")` を走査して `getAttribute("id")` と完全一致で検索する。走査はクリック時のみで、大文書でも許容範囲。

- 代替案: `CSS.escape` 相当のエスケープ → Sciter.js での提供可否を SDK ドキュメントで確認できていない。不採用。

### D5: 非フラグメント ナビゲーションはすべて無効化(ユーザー決定済み)

相対リンク等のクリックで現状は Sciter 既定動作により文書が壊れた状態に置き換わるため、フラグメント以外の `navigation` は消費のみ行い遷移させない。相対 Markdown リンクをビューアで開く機能は範囲外とする。

## Risks / Trade-offs

- [Sciter の `navigation` イベントが想定どおり発火・消費できない可能性] → 実装時に手動検証を行い、発火しない場合は D3 のフォールバック(`^click` 捕獲、SDK サンプル方式)に切り替える。仕様上の要求(スペック)は変わらない
- [`[id]` 走査の大文書での性能] → クリック時の 1 回のみの走査であり、検索機能(全文走査)より軽い。問題が顕在化した場合にのみインデックス化を検討する
- [既存テストへの影響] → フラグメント href 保持の既存テスト(`data-href` を持たないことの検証)は変更対象外で、見出し `id` 許可は既存アサーションを壊さない前提。タスク段階で全テスト実行により確認する
- [`id` 許可による攻撃面の拡大] → 属性 breakout 不可の引用符構造とイベントハンドラ属性の除去により、実行可能な注入経路は存在しない。サニタイザ テストで引用符・不正値を含むケースを検証する

## Migration Plan

新規挙動の追加のみでデータ移行は不要。ロールバックは当該変更の revert で完結する。

## Open Questions

(なし)
