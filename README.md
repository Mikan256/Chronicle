# Chronicle — 小説執筆支援アプリケーション

**Chronicle** は、小説家のためのデスクトップ執筆環境です。Native Shell (nsh) 上のネイティブ Rust アプリとして動作し、プロジェクト管理、Markdown エディタ、ライブプレビュー、ZIP バックアップを備えています。

---

## 機能

旧 Dioxus 版のユーザー向け機能を Native Shell 上に移植済みです。

### プロジェクト

- **新規作成** — 作品名・作者名・説明・保存先フォルダを指定(クイック作成も可)
- **既存プロジェクト** — 一覧から再オープン、フォルダから開く、前回のプロジェクトを起動時に自動オープン
- **ZIP インポート** — バックアップ ZIP からプロジェクトを復元
- **閉じる / 削除** — 未保存時の確認、危険な操作の確認ダイアログ付き

### 執筆

- **章・話・設定資料** — ツリー管理(章の折り畳み、章クリックで先頭話)、改名(✎)、削除(×)、資料カテゴリ表示
- **タブ編集** — 複数タブ、閉じる際の「保存して閉じる / 保存せずに閉じる / キャンセル」
- **Markdown 書式バー** — 太字・斜体・H1/H2/H3・引用・箇条書き・番号リスト・リンク・区切り線・**ルビ**
- **ショートカット** — Ctrl+B / Ctrl+I / Ctrl+S / Ctrl+Z / Ctrl+Y / Ctrl+Shift+Z / Esc
- **Undo / Redo** — 旧版と同じ 800ms デバウンス・履歴 100 件
- **エディタ設定** — フォント種類・サイズ(8–32)・行間(1.0–4.0)・最大幅(400–2000)・段落字下げ
- **集中モード** — サイドバー・プレビュー・書式バーを隠す
- **IME 対応** — 変換中は書式・ショートカット・特殊 Enter を適用しない
- **モバイルレイアウト** — 幅 700px 未満で「ファイル / 編集 / プレビュー」の 3 画面 + 下部ナビ。セーフエリアとソフトキーボードの高さに追従

### プレビュー

- **ライブ更新** — 右または下に表示、ドラッグでリサイズ(プレビュー 200–800px)
- **ルビ描画** — `{漢字|かんじ}` を `<ruby>` として表示
- **段落字下げ** — 設定に応じて全角スペースを付与
- **スクロール同期** — エディタのキャレット位置に合わせてプレビューが追従
- **縦書き(近似)** — 文字を列分割して右から左へ配置。ルビ付きセルと基本禁則(列頭の句読点回避)に対応。nsh 0.9 に `writing-mode` が無いため、約物位置や完全な禁則処理は近似です

### レイアウト

- サイドバー / エディタ / プレビューの表示切替
- サイドバーとプレビューのドラッグリサイズ(サイドバー 150–500px)
- サイドバー左右、プレビュー右/下の設定

### 執筆支援・設定

- **文字数(空白除外)・保存状態・自動保存 ON/OFF・フォントサイズ・読了時間**
- **今日の進捗・1 日目標・達成率・進捗バー**
- **ダークモード** — 設定に永続化し、起動時に適用
- **設定ダイアログ** — 作品情報、目標、エディタ、表示、自動保存、プロジェクト削除、バージョン表示

### エクスポート

| 形式 | 内容 |
|------|------|
| プロジェクトバックアップ (ZIP) | 全ファイルを圧縮 |
| サイト出力 (ZIP) | HTML サイト(目次付き) |
| 原稿分割 (ZIP) | 章フォルダごとに `.txt` / `.html` |
| 投稿サイト用 (ZIP) | なろう / カクヨム / ハーメルンのルビ記法に変換 |

出力先は保存ダイアログで指定し、完了・失敗をトーストで通知します。

## 技術スタック

| 層 | 技術 |
|---|------|
| 言語 | Rust (edition 2024) |
| UI フレームワーク | Native Shell (nsh) 0.9 |
| Markdown 処理 | 自作パーサ + pulldown-cmark |
| ストレージ | JSON (プロジェクト設定) + Markdown (本文) |
| エクスポート | ZIP (`zip` crate) |
| ネイティブバックエンド | `nsh-platform-linux` (GTK4、`desktop` feature) |

## セットアップ

### テスト(ヘッドレス)

デフォルト features は空のため、GTK をインストールしなくてもテストが実行できます。

```bash
cargo test --all-targets
```

### Linux デスクトップとして実行

GTK4 4.14 以降が必要です。

```bash
cargo run --features desktop
```

#### Linux の必要パッケージ

Ubuntu 24.04 以降を想定しています(nsh の Linux ランタイムは glibc 2.39 / GTK 4.14+ が必要)。

```bash
sudo apt install libgtk-4-dev libwebkitgtk-6.0-dev libglib2.0-dev \
  pkg-config clang
```

### nsh CLI 経由で実行・パッケージ

[nsh](https://nsh.dev) をインストールすると、`nsh.json` の設定に従って実行・パッケージできます。

```bash
# インストール(macOS / Linux)
curl -fsSL https://nsh.dev/install.sh | sh

# 開発実行
nsh run

# 配布用パッケージ
nsh package
```

インストール方法の詳細は <https://nsh.dev> を参照してください。

## 使い方

1. **「新規」** でプロジェクトを作成(作品名・作者名を入力)
2. サイドバーで章・話を追加
3. エディタに本文を執筆し、書式バーやルビ、プレビューを使って確認
4. **Ctrl+S** で手動保存(3 秒無入力で自動保存)
5. **「出力」** から ZIP を書き出し、設定でダークモードやフォントを調整

### ショートカット

| キー | 機能 |
|------|------|
| Ctrl+S | 保存 |
| Ctrl+B / Ctrl+I | 太字 / 斜体 |
| Ctrl+Z | 元に戻す |
| Ctrl+Y / Ctrl+Shift+Z | やり直す |
| Esc | エディタのフォーカス解除 / ダイアログを閉じる |

## テスト

```bash
cargo test --all-targets
```

- **コア/モデル** — プロジェクト・章・話・資料のモデルと状態遷移
- **FS** — プロジェクトの保存・読み込み・再オープン・ZIP 取込
- **Markdown** — パーサ、レンダラ、ルビ
- **エクスポート** — バックアップ / サイト / 原稿 / 投稿サイトの ZIP
- **UI ヘッドレス** — 書式・設定・管理・出力・モバイル・縦書きを含む全フロー

現在 165 件のテストがあります。テストは `EngineConfig::data_dir` で各テスト専用の一時ディレクトリを指定して実行され、互いのデータに干渉しません。デスクトップ UI のテストは 1200×800、モバイルのテストは 390×844 のビューポートを使います。

`tests/` には次のテストがあります。

| ファイル | 内容 |
|---------|------|
| `tests/editor.rs` | エディタの基本フロー |
| `tests/editor_tools.rs` | 書式 11 種・ルビ・ヘルプ・Undo/Redo・Ctrl+B/I |
| `tests/flows.rs` | プロジェクト・タブ・保存・プレビュー |
| `tests/smoke.rs` | ヘッドレススモークテスト |
| `tests/state_basics.rs` | 設定・統計・履歴・自動保存 |
| `tests/sidebar_management.rs` | 改名・削除・タブを閉じる・ZIP 取込 |
| `tests/settings_ui.rs` | 設定の保存/復元・ダークモード・統計 |
| `tests/export_ui.rs` | 7 形式の書き出しとステータスバー |
| `tests/preview_features.rs` | ルビ・見出し・縦組みプレビュー |
| `tests/port_complete.rs` | モバイル 3 画面・縦書き・ダーク・集中モード |
| `tests/editor_ime.rs` | IME 変換中の書式・ショートカット抑止 |
| `tests/mobile_insets.rs` | セーフエリア・ソフトキーボードインセット |
| `tests/preview_motion.rs` | プレビューのスクロール同期・縦書きルビ/禁則 |

コアロジックの単体テストは `src/` 内の `#[cfg(test)]` モジュールにあります。

## プロジェクト構成

```
.
├── nsh.json                 # nsh アプリ設定 (root = "App")
├── Cargo.toml
├── build.rs                 # GIT_TAG から CHRONICLE_VERSION / CHRONICLE_BUILD_TAG を設定
├── src/
│   ├── lib.rs               # #[component] App
│   ├── main.rs              # `desktop` feature 時の nsh-platform-linux ランチャー
│   ├── state.rs             # アプリ状態
│   ├── ui/                  # 画面コンポーネント
│   ├── model/               # プロジェクト・章・話・資料モデル
│   ├── fs/                  # 保存・読み込み
│   ├── markdown/            # パーサ・レンダラ
│   └── export/              # ZIP エクスポート
├── tests/                   # コア + ヘッドレス UI テスト (165 件)
│   ├── editor.rs / editor_tools.rs
│   ├── flows.rs / smoke.rs / port_complete.rs
│   ├── state_basics.rs / settings_ui.rs
│   ├── sidebar_management.rs / export_ui.rs
│   └── preview_features.rs
├── docs/                    # nsh API ノート・移植ギャップ調査
├── Chronicle.png            # アプリアイコン
└── Chronicle.svg
```

### プロジェクトデータの構成

```
my-novel/
├── chronicle.json         # プロジェクト設定
├── chapters/
│   ├── 01-第一章/
│   │   ├── 01-第一話.md
│   │   └── 02-第二話.md
│   └── 02-第二章/
│       └── 01-第一話.md
└── materials/
    ├── 01-主人公.md
    └── 02-年表.md
```

## CI / リリース

`.github/workflows/release.yml` が以下を実行します。

| トリガー | 内容 |
|---------|------|
| main への push / Pull Request | `cargo test --all-targets`(GTK 不要) |
| `v*` タグの push | Linux / macOS / Windows 向けバイナリをビルドし、1 つの GitHub Release に添付 |

| プラットフォーム | 成果物 |
|---------|------|
| Linux x86_64 | `chronicle-<version>-x86_64-linux.tar.gz` |
| macOS x86_64 | `chronicle-<version>-x86_64-macos.tar.gz` |
| Windows x86_64 | `chronicle-<version>-x86_64-windows.zip` |

`release-linux` / `release-windows` の artifact を `publish` ジョブがまとめて 1 つの Release に添付します。macOS は `macos-13` ランナーでビルドし、成功した場合は `publish-macos` が後から同じ Release に添付します。GitHub アカウントに macOS ランナーが割り当てられていない場合、macOS ジョブはキューに残りますが、Linux/Windows のリリースはブロックされません。アーカイブには各プラットフォームのバイナリ(`chronicle` / `chronicle.exe`)、`Chronicle.png`、`Chronicle.svg`、`README.md` が含まれます。Linux ビルドでは GTK4 / WebKitGTK 6.0 の開発パッケージを導入します。

### ビルド方法

いずれも stable Rust と `--features desktop` を使います。

```bash
# Linux (GTK4 / WebKitGTK 6.0 の開発パッケージが必要)
cargo build --release --features desktop

# macOS x86_64 (Xcode Command Line Tools; nsh-platform-macos は AppKit を使用)
cargo build --release --features desktop

# Windows x86_64 (MSVC ツールチェーン; nsh-platform-windows は Win32/Direct2D を使用)
cargo build --release --features desktop
```

### nsh CLI

[nsh](https://nsh.dev) をインストールしている場合は、`nsh.json` に従って実行・パッケージできます。

```bash
nsh run      # 開発実行
nsh package  # 配布用パッケージ (ホスト OS 向け)
```

### Android

Android は署名鍵と NDK が必要なため CI では自動ビルドしません。手元の環境で nsh CLI を使ってください。

```bash
nsh package --target android
```

## ライセンス

MIT
