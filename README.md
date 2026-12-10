# Chronicle — 小説執筆支援アプリケーション

**Chronicle** は、小説家のためのデスクトップ執筆環境です。Native Shell (nsh) 上のネイティブ Rust アプリとして動作し、プロジェクト管理、Markdown エディタ、ライブプレビュー、ZIP バックアップを備えています。

---

## 機能

### 実装済み

- **プロジェクト管理** — 新規プロジェクトの作成と既存プロジェクトの再オープン
- **章・話・設定資料** — 作品ごとに章・話をツリー管理し、キャラクターや世界観などの資料も保存
- **タブ編集** — 複数の話・資料をタブで切り替え
- **Markdown エディタ** — 本文を Markdown で執筆
- **ライブプレビュー** — 編集内容をプレビューペインに即時反映
- **文字数カウント** — 現在の文字数を表示
- **保存** — Ctrl+S による手動保存と、3 秒無入力後の自動保存
- **ZIP バックアップ** — プロジェクト全体を ZIP として書き出し

### コアロジックのみ実装済み(UI は今後)

以下はモデル・ロジックとテストを保持していますが、現行 UI からはまだ操作できません。

- ルビ挿入ボタン
- 縦書き表示
- 集中モード
- 詳細設定ダイアログ
- サイト出力 / 原稿分割 / 投稿サイト出力の UI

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
3. エディタに本文を執筆し、プレビューで確認
4. **Ctrl+S** で手動保存(3 秒無入力で自動保存)
5. ZIP バックアップとして書き出し

### ショートカット

| キー | 機能 |
|------|------|
| Ctrl+S | 保存 |

## テスト

```bash
cargo test --all-targets
```

- **コア/モデル** — プロジェクト・章・話・資料のモデルと状態遷移
- **FS** — プロジェクトの保存・読み込み・再オープン
- **Markdown** — パーサとレンダラ
- **エクスポート** — ZIP バックアップ
- **UI ヘッドレス** — スモークテストとエディタフロー

現在 90 件以上のテストがあります。テストは `EngineConfig::data_dir` で各テスト専用の一時ディレクトリを指定して実行され、互いのデータに干渉しません。

`tests/` には次のテストがあります。

| ファイル | 内容 |
|---------|------|
| `tests/editor.rs` | エディタ・モデルのフロー |
| `tests/flows.rs` | UI フロー(プロジェクト作成・タブ・保存など) |
| `tests/smoke.rs` | UI のヘッドレススモークテスト |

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
├── tests/
│   ├── editor.rs
│   └── smoke.rs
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
| `v*` タグの push | Linux x86_64 向け `chronicle-<version>-x86_64-linux.tar.gz` をビルドし、GitHub Release に添付 |

Linux リリースビルドでは GTK4 / WebKitGTK 6.0 の開発パッケージを導入し、`cargo build --release --features desktop` を実行します。アーカイブには `chronicle` バイナリ、`Chronicle.png`、`Chronicle.svg`、`README.md` が含まれます。

macOS / Windows / Android は自動リリースの対象外です。各プラットフォームの環境で nsh CLI の `nsh run` / `nsh package` を使用してください(未検証の CI ジョブは残していません)。

## ライセンス

MIT
