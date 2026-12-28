# MDLuma

MDLuma は Rust で書かれた、Windows 向けの軽量な読み取り専用デスクトップ Markdown ビューアです。

![Windows 11](https://img.shields.io/badge/Windows%2011-0078D4?logo=windows11&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-000000?logo=rust&logoColor=white)
![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)

**高速な起動と低メモリ使用量**に重点を置いており、Rust によるコンパクトな実装と [Sciter](https://sciter.com)（軽量 HTML/CSS/JS エンジン）によるレンダリングにより、WebView や Electron ベースのアプローチのオーバーヘッドを回避しています。English README: [README.md](README.md)。

![screenshot](images/mdluma-top.jpg)

## 機能

- CommonMark および GFM のレンダリング（テーブル、取り消し線、タスクリスト、自動リンク、`[!NOTE]` 形式のアラート、見出しアンカーリンク）
- コードブロックのシンタックスハイライト
- YAML / TOML フロントマターのハイライト表示
- ファイル内検索（`Ctrl+F`）とダーク/ライトテーマの切り替え
- ファイルを開く（`Ctrl+O`）、ドラッグ＆ドロップ、コマンドラインからのファイル指定、最近使ったファイル、再読み込み（`Ctrl+R`）
- 外部エディタとの連携（起動するエディタのパスを変更可能。未設定時はメモ帳を使用）
- 本文フォントのカスタマイズなどの表示設定（コンテンツの最大幅など）

## ビルド

MDLuma は Windows 10 / 11（x64）の `x86_64-pc-windows-msvc` ターゲットを対象としています。

必要環境:

- Rust ツールチェーン（edition 2024、Rust 1.89 以降）
- Visual Studio 2022 Build Tools（MSVC の C++ ビルドツール、`link.exe` などを含むもの）
- Sciter.js SDK 6.0 のランタイム（`sciter.dll` を `vendor/sciter-js-sdk-main/bin/windows/x64/sciter.dll` に配置してください。[開発者リソース](#開発者リソース)を参照）

Visual Studio の Developer PowerShell（または `Enter-Vs` などで MSVC 環境を読み込んだシェル）でビルドします:

```bash
cargo build --release --target x86_64-pc-windows-msvc
```

ビルドスクリプトはアプリケーションアイコンを埋め込み、`vendor/` 内の `sciter.dll` をターゲットのプロファイルディレクトリ（`target/x86_64-pc-windows-msvc/release/`）の `mdluma.exe` の隣へコピーします。UI の HTML/CSS/JS やアイコンは実行ファイルに埋め込まれています。

テスト（同じ MSVC 環境で実行）:

```bash
cargo test
```

ビルドした実行ファイルを直接起動する場合は、Markdown ファイルのパスを引数で渡せます（1 回の起動あたり最大 10 ファイル。複数ファイルは別ウィンドウで開きます）。ウィンドウへのファイルのドラッグ＆ドロップでも開けます。

## リリース

リリースは GitHub Actions（`.github/workflows/release.yml`）で自動化されています。
`v*` タグをプッシュすると、Windows 用のリリース zip がビルドされ、自動生成のリリースノート付き GitHub リリースが公開されます:

```bash
# 1. Cargo.toml の version をタグに合わせて更新（例: "0.4.12"。次回の cargo 実行時に Cargo.lock も更新されます）
# 2. コミットし、タグを作成してプッシュ
git tag v0.4.12
git push origin v0.4.12
```

プリリリース以外のタグでは、タグのバージョンと `Cargo.toml` の `version` が一致しているかワークフローで検証されます（`v0.4.12-rc.1` のようなプリリリースタグでは厳密な一致チェックはスキップされます）。

ワークフローは `mdluma-<tag>.zip` を添付します。内容は `mdluma.exe`、`sciter.dll`、`README.md`、および `licenses/` フォルダ内の Sciter ライセンスファイルです。同じタグを再プッシュするとリリースの添付ファイルがその場で更新されます。

## 開発者リソース

このプロジェクトはデスクトップ UI に [Sciter.js SDK](https://gitlab.com/sciter-engine/sciter-js-sdk) を使用しています。

開発環境のセットアップ:

1. [公式ダウンロードページ](https://sciter.com/download/)から Sciter.js SDK をダウンロード
2. 内容を `vendor/sciter-js-sdk-main/` に展開し、ランタイム DLL が `vendor/sciter-js-sdk-main/bin/windows/x64/sciter.dll` に配置されるようにする

Sciter SDK のドキュメント（`docs/` フォルダ）は `vendor/sciter-js-sdk-main/docs/` に配置することで、Sciter の API やビヘイビアなどのオフラインリファレンスとして利用できます。

> **注:** このリポジトリの `vendor/` では `sciter.dll` と Sciter のライセンスファイルのみを追跡しています。完全な SDK は Sciter のライセンス条件に従い別途入手する必要があります。

### sciter.dll の更新

`sciter.dll` を新しいバージョンに更新する際は、bindgen を使用して Rust バインディングを再生成する必要があります。手順については `tools/bindgen/README.md` を参照してください。

## ランタイムに関する注意事項

MDLuma は組み込みデスクトップ UI に Sciter ランタイムを使用しています。実行時、`sciter.dll` は `mdluma.exe` と同じフォルダに配置されている必要があります（HTML/CSS/JS などの外部アセットファイルは不要です）。

### Sciter DLL のバージョンチェック

MDLuma は起動時に Sciter DLL のバージョンチェックを行い、ビルド時に使用された API との互換性を確認します。

- DLL のフルバージョン（例: `6.0.4.9`）を取得し、デバッグ目的でログに記録します
- 互換性はメジャーバージョンとマイナーバージョンのみ（期待値 `6.0`）で検証されます
- メジャーまたはマイナーバージョンが期待されるバージョンと一致しない場合、MDLuma は分かりやすいエラーメッセージを表示して即座に終了します

このアプローチにより、パッチ番号やビルド番号の違いは許容しつつ、API レベルの互換性を確保しています。

## 設定

設定は `%LOCALAPPDATA%\MDLuma\settings.json`（通常 `C:\Users\<user>\AppData\Local\MDLuma\settings.json`）に保存されます。

多くの設定（テーマ、本文フォント、外部エディタ、最近使ったファイル、ウィンドウ位置とサイズ）はアプリケーションの UI から変更・保存されます。手動で編集する主な項目は以下の通りです:

- `content_max_width_px`: コンテンツの最大幅をピクセル単位で指定（デフォルト: `1040`、有効範囲: `640`〜`2400`。不正な値の場合は `1040` にフォールバック）
- `cjk_friendly_emphasis`: `注意：__注意事項__` のようなケースで Comrak の CJK 対応強調構文解析をデフォルトで有効にします（`true`）。より厳密な CommonMark/GFM 互換のアンダースコア解析を行いたい場合は `false` に設定してください

これらの調整が必要な場合は、`settings.json` に次のように追加または変更してください:

```json
{
  "content_max_width_px": 1100,
  "cjk_friendly_emphasis": false
}
```

## 技術スタック

- Rust（edition 2024）
- [Comrak](https://github.com/kivikakk/comrak) 1.3 — Markdown（CommonMark / GFM）から HTML への変換
- Syntect（Comrak の `syntect-onig` フィーチャー経由）— コードブロックのシンタックスハイライト
- [Sciter.js SDK](https://gitlab.com/sciter-engine/sciter-js-sdk) 6.0 — HTML/CSS/JS ベースのデスクトップ UI レンダリング

## ライセンス

MDLuma プロジェクトのソースコードは以下のデュアルライセンスの下で提供されています:

- MIT
- Apache License 2.0

いずれかのライセンスを選択して本プロジェクトを利用できます。詳細は `LICENSE-MIT` および `LICENSE-APACHE` を参照してください。

## サードパーティランタイム: Sciter

MDLuma はデスクトップ UI のレンダリングに Sciter.js SDK を内部的に使用しています。

Sciter はサードパーティのコンポーネントであり、MDLuma プロジェクトのライセンスの対象外です。Sciter のランタイムファイル、SDK ファイル、または関連バイナリは、Sciter 独自のライセンスと再配布条件に従います。

MDLuma を Sciter ランタイムファイルと共に配布する場合は、適用される Sciter ライセンス条件への準拠の責任は使用者にあります。

参考として、Sciter SDK の配布物には Sciter の各部分に対する個別のライセンス文書が含まれています:

- `LICENSE` — Sciter SDK ソース配布ライセンス（BSD 3-Clause）
- `SCITER-ENGINE-EULA.md` — `sciter.dll` などのエンジンバイナリに対する Sciter Engine ランタイムライセンス条項

SDK パッケージおよび付属のライセンスファイルについては、公式 Sciter SDK ダウンロードページを参照してください:

- [https://sciter.com/download/](https://sciter.com/download/)

再配布、パッケージング、または商用/非商用の利用条件を評価する際は、特にアプリケーションに同梱されるランタイムバイナリに関する Sciter Engine EULA を注意深く確認してください。
