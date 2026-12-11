# Dioxus 版 → Native Shell (nsh) 版 移植ギャップ調査

対象: v0.2.10 (`3a50efa`, 旧 Dioxus 0.6 UI) → v0.3.0 (`532713d`, nsh 0.9)
調査日: 2026-12-11
担当範囲: 実装前の差分調査のみ。`src/` は変更していない。

## 0. 調査方法と結論

- 旧実装は `git show 3a50efa:<path>` の実コードを行番号付きで確認した。以下の「旧」の記述はすべてこのコミットのソースに基づく。
- 現行実装は作業ツリーの `src/state.rs`, `src/ui/*`, `src/fs/*`, `src/export/mod.rs`, `tests/*` を確認した。
- nsh API は `~/.cargo/registry/src/index.crates.io-*/nsh-core-0.9.0` と `nsh-base-0.9.0` の実ソースで確認した。確認できた API と、確認できなかったため「代替」としたものを明示する。
- 既存の `docs/nsh-api-notes.md` はコンパイル検証済みのチートシートで、本調査と矛盾しない。本稿はそこに無い **入力の選択範囲操作 / undo / 縦書き / リサイズ / モーダル / ダークモード / ファイルダイアログ** を補う。

### 結論（要約）

1. 現行版は「プロジェクト作成・章/話の追加・タブ切替・Markdown 編集・ライブプレビュー・文字数・Ctrl+S・3 秒自動保存・ZIP バックアップのコア」までで、**旧版のユーザー向け機能の大半（書式、undo/redo、設定、出力 UI、削除/改名、レイアウト、縦書き、集中モード）が未実装**。
2. 書式挿入は `input()` の `ElementRef::set_selection` + `insert_text` で実装可能。ただし選択範囲は `on_selection_change` でアプリ側に保持する必要がある。
3. undo/redo は `input()` に公開 API が無い。**アプリ側履歴**（旧版と同じ 800ms デバウンス、上限 100）が確実。nsh-base の `Editor` コンポーネント（feature `editor`）を使う場合は `EditorApi::run(EditorCommand::Undo/Redo)` が使える。
4. 縦書きは nsh に `writing-mode` が無い（`writing_direction` は LTR/RTL のみ）。**完全な縦組みは現状の nsh では実現不可**で、回転または列分割の代替が必要。代替は未検証なので実装時にプロトタイプが要る。
5. パネルリサイズは `nsh_base::h_resizable()/v_resizable()` + `resizable_panel()` で、旧版の JS ドラッグを置き換えられる。
6. ダークモードは `set_color_scheme(Appearance::Dark)` + 既存の `fs::settings` 永続化で実装可能。
7. 削除・ZIP インポートは **コア (`fs::project::{delete_project, import_project_from_zip}`) に既にある**が、`state.rs` に公開 API が無く UI から呼べない。

---

## 1. 機能インベントリ（旧版のユーザー向け機能）

### 1.1 エディタ

| # | 機能 | 旧実装の根拠 | 旧挙動（具体値） | 現行 nsh 版 | 移植先 |
|---|---|---|---|---|---|
| E1 | 太字 | `components/formatting_bar.rs:25` → `components/editor.rs:28-42, 110-135` | 選択あり: `**選択**`、カーソル位置を閉じ `**` の後ろへ。選択なし: `**太文字**` を挿入し `太文字` を選択（UTF-16 2..5）。Ctrl+B | 未実装 | `src/ui/formatting_bar.rs`(新規) + `src/ui/editor.rs` |
| E2 | 斜体 | 同 `:26`, `editor.rs:43-51` | `*選択*` / `*斜体*`。Ctrl+I | 未実装 | 同上 |
| E3 | 見出し H1/H2/H3 | `formatting_bar.rs:32-34`, `editor.rs:52-54` | `# 見出し`, `## 見出し`, `### 見出し` を**行挿入**（前後に改行、`parts.sel+after` を後ろへ）。カーソルは見出し文字の位置 | 未実装 | 同上 |
| E4 | 引用 | `formatting_bar.rs:39`, `editor.rs:55` | `> 引用文` を行挿入 | 未実装 | 同上 |
| E5 | 箇条書き | `formatting_bar.rs:40`, `editor.rs:56` | `- 箇条書き` を行挿入 | 未実装 | 同上 |
| E6 | 番号付きリスト | `formatting_bar.rs:41`, `editor.rs:57` | `1. 番号付き` を行挿入 | 未実装 | 同上 |
| E7 | リンク | `formatting_bar.rs:42`, `editor.rs:58-66` | 選択なし `[リンクテキスト](url)`（`リンクテキスト` を選択）。選択あり `[選択](url)` | 未実装 | 同上 |
| E8 | 区切り線 | `formatting_bar.rs:43`, `editor.rs:67` | `---` の前後に改行を入れて挿入 | 未実装 | 同上 |
| E9 | ルビ | `formatting_bar.rs:27`, `editor.rs:68-76` | 選択なし `{漢字\|かんじ}`（`漢字` を選択）。選択あり `{選択}\|ルビ`（`ルビ` を選択）。`\|` は半角 | 未実装 | 同上 |
| E10 | 書式ヘルプ `?` | `formatting_bar.rs:45-62` | 使い方とショートカット一覧をトグル表示 | 未実装 | `formatting_bar.rs` |
| E11 | Ctrl+B / Ctrl+I | `editor.rs:177-212` | `onkeydown` の `Key::Character` + `Modifiers::CONTROL` で `prevent_default`。`b`→太字、`i`→斜体 | 未実装（Ctrl+S のみ `on_key`） | `src/ui/editor.rs` / `src/ui/mod.rs` |
| E12 | Ctrl+S | `editor.rs:196-198`（エディタ内） | `prevent_default` して保存 | **実装済み** (`src/ui/mod.rs:43-45` の `on_key("mod+s")`) | 維持 |
| E13 | Ctrl+Z / Ctrl+Y / Ctrl+Shift+Z | `editor.rs:183-194`, `app.rs:1011-1058` | Ctrl+Z=undo, Ctrl+Y=redo, Ctrl+Shift+Z=redo。`prevent_default`。履歴は 800ms デバウンスで記録（`app.rs:1581-1622`）、上限 100、タブ切替でクリア、新規編集で redo クリア | 未実装 | `src/state.rs` + `src/ui/editor.rs` |
| E14 | Esc でフォーカス解除 | `editor.rs:170-175` | `document.querySelector('.editor').blur()` | 未実装 | `src/ui/editor.rs`（`ElementRef::blur`） |
| E15 | 「」の後の Enter で空行 | `editor.rs:199-219` | 現在値が `」` で終わるとき Enter を `prevent_default` し、`\n\n` をカーソル位置に挿入（会話文の後に空行） | 未実装 | `src/ui/editor.rs` |
| E16 | IME 中は書式/ショートカットを無効化 | `editor.rs:97-100, 220-233` | `is_composing` 中の書式適用をスキップ。compositionstart/end で管理 | 未確認（nsh の composition イベントは `input().on_composition_change` がある） | `src/ui/editor.rs` |
| E17 | 段落字下げ | `editor.rs:105-109`, `preview.rs:20`, `dialog.rs:517-524` | `ProjectSettings.indent_paragraphs` で `indent-paragraphs` クラス。CSS で `text-indent` | **モデルのみ** (`model/project.rs:241`)。UI/描画なし | `src/ui/editor.rs`, `src/ui/preview.rs` |
| E18 | フォント種類/サイズ/行間/最大幅 | `editor.rs:101-104`（CSS 変数）, `dialog.rs:448-501` | `--editor-font-family`, `--editor-font-size`, `--editor-line-height`, `--editor-max-width` をラッパーに設定。設定は全アプリ共通 | **モデルのみ** (`GlobalSettings`, `model/project.rs:248-272`)。UI から未適用 | `src/ui/editor.rs`, `src/model/project.rs` は変更不要 |
| E19 | 集中モード | `app.rs:999`, `editor.rs:233-235`, `app.rs:293-305` | サイドバー/プレビューを隠す CSS クラス `focus-mode`。書式バーも隠す | 未実装 | `src/ui/mod.rs` |
| E20 | エディタ表示切替 | `app.rs:997`, `app.rs:1737-1739` | `show_editor` で `editor-pane hidden` | 未実装 | `src/ui/mod.rs` |
| E21 | プレースホルダ | `app.rs:1709-1715` | 話: `「{tale_title}」を書き始めましょう...`、資料: `「{title}」の内容を入力...`、未選択: `章・話を選択してください` | 部分（未選択時のみ「話を選択してください」） | `src/ui/editor.rs` |

**旧版の書式挿入の実装方式（重要）**: textarea の `selectionStart/selectionEnd` を JS (`dioxus::document::eval`) で読み、`before/sel/after` を Rust に送り、`apply_format` で新テキストと UTF-16 の選択位置を計算し、JS で `ta.value` と `selectionStart/End` を設定して `focus()` する（`editor.rs:110-160`）。nsh ではこの JS 往復を `ElementRef` に置き換える（§2.1）。

### 1.2 プレビュー

| # | 機能 | 旧実装の根拠 | 旧挙動 | 現行 nsh 版 | 移植先 |
|---|---|---|---|---|---|
| P1 | ライブ更新 | `components/preview.rs:13` | `renderer::render_to_html(&content)` を毎描画 | **実装済み** (`src/ui/preview.rs:33-40`)。ただし `text_view().markdown()` を使用 | 維持 |
| P2 | 右/下の位置 | `app.rs:293-305`, `dialog.rs:548-566` | `ProjectSettings.preview_position` で `preview-bottom` クラス。CSS で flex 方向変更 | **未実装**（常に右） | `src/ui/mod.rs` |
| P3 | 縦書き/横書き | `components/preview.rs:14-30`, `app.rs:283-288` | `writing_mode` で `vertical` クラス。CSS `writing-mode: vertical-rl` 相当。縦書き時は最大幅を `none` | **未実装**（モデル `WritingMode` のみ） | `src/ui/preview.rs`（§2.3 の制約参照） |
| P4 | ルビ描画 | `markdown/renderer.rs:143-176` | `{漢字\|かんじ}` → `<ruby>漢字<rt>かんじ</rt></ruby>`。`render_to_html` を使用 | **未反映**。現行プレビューは `text_view().markdown()` なのでカスタムルビ記法は素通り | `src/ui/preview.rs`（`.html()` + 既存 renderer） |
| P5 | 段落字下げ | `preview.rs:20` | `indent-paragraphs` クラス | 未実装 | `src/ui/preview.rs` |
| P6 | プレビューのスクロール同期 | `app.rs:508-521` (JS MutationObserver) | エディタのカーソル比率に合わせてプレビューをスクロール（縦書きは横） | 未実装 | 低優先。nsh の `on_scroll` / `ElementRef::scroll_to` で代替可能だが旧挙動の完全再現は別タスク |

### 1.3 レイアウト

| # | 機能 | 旧実装の根拠 | 旧挙動 | 現行 nsh 版 | 移植先 |
|---|---|---|---|---|---|
| L1 | サイドバー表示切替 | `app.rs:996`, `toolbar.rs:105-108` | ツールバー `☰`。状態 `show_sidebar` | 未実装（常時表示） | `src/ui/mod.rs`, `toolbar.rs` |
| L2 | エディタ表示切替 | `app.rs:997` | `E` ボタン。`show_editor` | 未実装 | 同上 |
| L3 | プレビュー表示切替 | `app.rs:998`, `toolbar.rs:109` | 目アイコン。`show_preview` | **部分実装** (`src/ui/toolbar.rs:57-78`, `state::toggle_preview`) | 維持/拡張 |
| L4 | 集中モード | `app.rs:999` | サイドバー・プレビュー・書式バーを隠す | 未実装 | `src/ui/mod.rs` |
| L5 | ドラッグリサイズ（横） | `app.rs:336-508` (埋め込み JS) | サイドバー 150–500px、プレビュー 200–800px、エディタ最小 200px。ハンドル 5px | 未実装（固定 240px） | `src/ui/mod.rs`（`h_resizable`） |
| L6 | ドラッグリサイズ（下） | 同上 | プレビュー高さ 200–800px、エディタ最小 200px | 未実装 | 同上（`v_resizable`） |
| L7 | サイドバー左右 | `app.rs:293-305`, `dialog.rs:570-590` | `SidebarPosition` で `sidebar-right` クラス | **未実装**（モデルのみ） | `src/ui/mod.rs` |
| L8 | 表示切替時の幅再計算 | `app.rs:1561-1565` | `window.__chronicle_apply()` を呼ぶ | 未実装 | リサイズ API が自動処理するため不要 |
| L9 | モバイル/狭幅レイアウト | `app.rs:1840-1967`, `1986-2010` | CSS の `.desktop-only` / `.mobile-only` で切替。Files/Editor/Preview の 3 ページ + 下部ナビ | **未実装**。現行は `cfg` 分岐も無い | 別タスク。nsh の画面幅判定 API は本調査では未確認 |

### 1.4 サイドバー

| # | 機能 | 旧実装の根拠 | 旧挙動 | 現行 nsh 版 | 移植先 |
|---|---|---|---|---|---|
| S1 | 章・話ツリー | `components/sidebar.rs:44-230` | 章ごとに折り畳み（既定展開）。章クリックで先頭話を開く | **部分**（`src/ui/sidebar.rs:130-230`）。折り畳みなし、章クリック不可 | `src/ui/sidebar.rs` |
| S2 | 章の追加 | `sidebar.rs:214-221`, `app.rs:1140-1152` | `+ 章を追加` → 既定名 `新規章`。通知「章を追加しました」 | **部分**（入力欄 + ボタン、既定名なし。`sidebar.rs:85-125`） | `src/ui/sidebar.rs` |
| S3 | 話の追加 | `sidebar.rs:209-213, 222-250`, `app.rs:1225-1254` | 章ごとの `+ 話を追加`、既定名 `新規話`。章が無ければ `本編` を作ってから話を追加 | **部分**（各章 `+ 話`、既定名 `新しい話`。`sidebar.rs:160-180`） | `src/ui/sidebar.rs` |
| S4 | 章の改名 | `sidebar.rs:76-82`, `app.rs:1161-1224` | `✎` ボタンまたはタイトル**ダブルクリック** → ダイアログ。ディレクトリ名も変更し、開いているタブの `DocRef` / 内容を移行 | 未実装 | `src/ui/sidebar.rs` + `src/ui/dialogs.rs` |
| S5 | 章の削除 | `sidebar.rs:83-89`, `app.rs:1154-1159, 1361-1500` | `×` → 確認ダイアログ。章内の話タブを全終了し、ディレクトリ削除 | 未実装（`state::delete_chapter` は実装済み） | 同上 |
| S6 | 話の改名 | `sidebar.rs:160-178`, `app.rs:1263-1338` | `✎` またはダブルクリック。ファイル名変更 + タブ移行 | 未実装 | 同上 |
| S7 | 話の削除 | `sidebar.rs:179-185`, `app.rs:1256-1261` | `×` → 確認。タブ終了 + ファイル削除 | 未実装（`state::delete_tale` は実装済み） | 同上 |
| S8 | 資料の一覧 | `sidebar.rs:252-320` | 「設定資料」タブ。カテゴリバッジ + タイトル | **部分**（`src/ui/sidebar.rs:232-277`、カテゴリバッジなし） | `src/ui/sidebar.rs` |
| S9 | 資料の追加 | `sidebar.rs:311-318`, `app.rs:1339-1352` | `+ 設定資料を追加`。**実際は `新規資料` を `MaterialCategory::Other("資料")` で追加**（カテゴリ選択 UI は旧版にも無い） | **部分**（`資料を追加`、常に `Other("その他")`。`state.rs:347-364`） | `src/ui/sidebar.rs`（カテゴリ選択は新規追加ではなく「旧版に無い」ため任意） |
| S10 | 資料の改名/削除 | `sidebar.rs:286-303`, `app.rs:1354-1359, 1500-1559` | `✎` / `×`、ダブルクリック改名。タブ移行/終了 | 未実装（state の rename/delete は実装済み） | 同上 |
| S11 | 章・話の並び替え | — | **旧版にも無い**（追加順のみ） | 未実装 | 対象外 |
| S12 | Explorer / Materials タブ | `sidebar.rs:28-42` | サイドバー上部で「章・話」「設定資料」を切替 | 未実装（縦に併記） | `src/ui/sidebar.rs` |
| S13 | プロジェクト情報 | `sidebar.rs:48-51` | サイドバーに作品名 | **実装済み**（`sidebar.rs:40-45`） | 維持 |

### 1.5 タブ

| # | 機能 | 旧実装の根拠 | 旧挙動 | 現行 nsh 版 | 移植先 |
|---|---|---|---|---|---|
| T1 | 複数タブ | `tab_bar.rs:20-44`, `app.rs:525-573` | `open_tabs: Vec<DocRef>`。同じ DocRef は再利用 | **実装済み** (`src/ui/tabs.rs`, `state.rs:366-394`) | 維持 |
| T2 | タブ切替 | `tab_bar.rs:37-42` | クリックで `on_open_doc` | **実装済み**（`tabs.rs:29-33`） | 維持 |
| T3 | タブを閉じる | `tab_bar.rs:42-47`, `app.rs:621-633` | `×`。未保存なら「保存して閉じる / 保存せずに閉じる / キャンセル」、保存済みなら即閉じ | 未実装（`state::close_doc` は保存して閉じるのみ） | `src/ui/tabs.rs` + `src/ui/dialogs.rs` |
| T4 | 未保存表示（タブ） | `app.rs:235-249` | **旧版もタブにマーカーは無い**。`tab_dirty` は閉じる確認だけに使用 | 未実装（旧版にも無い） | 旧仕様を踏襲するなら不要。付けるなら新規仕様 |
| T5 | 保存状態表示 | `status_bar.rs:44-49` | ステータスバーに「保存済 / 未保存」 | **実装済み** (`src/ui/status_bar.rs:26-31`) | 維持 |
| T6 | タブのラベル | `tab_bar.rs:24-32` | 話: `章 / 話`、資料: タイトル | **部分**（`DocRef::short_label` で話名のみ） | `src/ui/tabs.rs` |

### 1.6 プロジェクト

| # | 機能 | 旧実装の根拠 | 旧挙動 | 現行 nsh 版 | 移植先 |
|---|---|---|---|---|---|
| R1 | 新規プロジェクト | `app.rs:744-778`, `dialog.rs:206-269` | ダイアログで**作品名 + 作者名**。作成先をフォルダ選択。作者を `settings.author` に保存。最近一覧/最終プロジェクト更新 | **部分** (`src/ui/welcome.rs:36-48`)。作品名のみ、保存先は `data_dir()/projects` 固定、作者/説明なし | `src/ui/welcome.rs` + `src/ui/dialogs.rs` |
| R2 | 既存プロジェクト一覧 | `app.rs:129-165`（recent）, `1841-1967` | デスクトップは「最近のプロジェクト」一覧。Android は保存領域をスキャン | **実装済み** (`src/state.rs:128-155`, `welcome.rs:88-114`) | 維持 |
| R3 | プロジェクトを開く | `app.rs:779-848` | デスクトップは**フォルダ選択** + `resolve_project_dir`。エラー「開くエラー: {e}」「プロジェクトが見つかりませんでした」 | **部分**（一覧クリックのみ。フォルダ選択なし） | `src/ui/welcome.rs` + ファイルダイアログ |
| R4 | プロジェクトを閉じる | `app.rs:676-696, 1059-1070` | 未保存なら確認ダイアログ（保存して閉じる/保存せず/キャンセル）。閉じると `last_project_path` を消す | **部分** (`src/ui/sidebar.rs:42-50`)。未保存は自動保存して即閉じ、確認なし | `src/ui/dialogs.rs` |
| R5 | プロジェクト削除 | `app.rs:1071-1088`, `dialog.rs:391-655`（設定内「危険な操作」）, `app.rs:1361+` | 設定ダイアログから削除 → 確認 → ルートディレクトリ削除、最近一覧/最終プロジェクトから除去 | 未実装（`fs::project::delete_project` はある。`fs/project.rs:91`） | `src/ui/dialogs.rs` + `state.rs` |
| R6 | ZIP インポート | `app.rs:877-971` | デスクトップは ZIP ファイル選択 → 親ディレクトリに展開。Android は `<input type=file>` + base64 + 120 秒タイムアウト。成功通知「インポートしました」、失敗「インポートエラー: {e}」 | 未実装（`fs::project::import_project_from_zip` はある。`fs/project.rs:43`） | `src/ui/welcome.rs` + `state.rs` |
| R7 | 最終プロジェクト自動オープン | `app.rs:251-278` | 起動時に `last_project_path` があれば読み込み | 未実装（`GlobalSettings.last_project_path` はあるが未使用） | `src/state.rs` または App 初期化 |
| R8 | 最近のプロジェクト | `app.rs:129-165, 1841-1967` | 専用の recent ファイル（`recent_path()`）に保存。最大件数は `push_recent` 実装依存 | 未実装 | `src/fs/settings.rs` + `welcome.rs` |
| R9 | 作品情報（作者・説明） | `dialog.rs:419-442` | 設定ダイアログで作品名/作者/説明を編集 | **モデルのみ** (`ProjectSettings.author/description`) | `src/ui/dialogs.rs` |

### 1.7 設定

| # | 機能 | 旧実装の根拠 | 旧挙動 | 現行 nsh 版 | 移植先 |
|---|---|---|---|---|---|
| C1 | 設定ダイアログ | `dialog.rs:391-655`, `app.rs:1089-1137` | モーダル。作品情報、執筆目標、エディタ/プレビュー設定、レイアウト、共通設定、危険な操作、バージョン表示 | 未実装 | `src/ui/dialogs.rs` |
| C2 | ダークモード | `app.rs:981-995, 1106-1127` | トグルで `GlobalSettings.theme_dark` 保存 + `documentElement.classList` 切替 | **未実装**（モデルのみ） | `src/ui/toolbar.rs` + `state.rs` |
| C3 | フォント種類 | `dialog.rs:448-466` | `Noto Serif JP`, `Noto Sans JP`, `Yu Mincho`, `Yu Gothic`, `monospace` | 未実装 | `src/ui/dialogs.rs` |
| C4 | フォントサイズ | `dialog.rs:503-515`, `app.rs:1000-1009` | 8–32px。スライダー + ツールバー A-/A+ | 未実装 | 同上 |
| C5 | 行間 | `dialog.rs:468-484` | 1.0–4.0 倍（0.1 刻み）、既定 2.0 | 未実装 | 同上 |
| C6 | 最大幅 | `dialog.rs:486-501` | 400–2000px（50 刻み）、既定 800 | 未実装 | 同上 |
| C7 | 自動保存 | `dialog.rs:598-610` | ON/OFF、既定 ON。3 秒 | **部分**（常時 ON、`state.rs:430-459`。設定値は無視） | `state.rs` |
| C8 | 1 日目標 | `dialog.rs:444-451` | 文字数、既定 1000 | **モデルのみ** (`ProjectSettings.daily_goal`) | `state.rs` + `dialogs.rs` |
| C9 | 字下げ | `dialog.rs:517-524` | チェックボックス、既定 OFF | **モデルのみ** | `editor.rs`, `preview.rs` |
| C10 | 書字方向 | `dialog.rs:527-546` | 縦書き/横書き（作品固有） | **モデルのみ** | `preview.rs`（§2.3） |
| C11 | プレビュー位置 | `dialog.rs:548-566` | 右/下 | **モデルのみ** | `src/ui/mod.rs` |
| C12 | サイドバー位置 | `dialog.rs:570-590` | 左/右 | **モデルのみ** | `src/ui/mod.rs` |
| C13 | 設定の保存先 | `fs/settings.rs:3-38` | `$XDG_CONFIG_HOME/chronicle/settings.json`（無ければ `~/.config`）。`GlobalSettings` 全体 | **実装済み**（現行も同じパス・同じ型。`fs/settings.rs`） | そのまま利用 |
| C14 | 設定の反映タイミング | `app.rs:1106-1137` | 保存時にグローバル設定 + プロジェクト設定を書き、ダーク CSS を即時適用 | 未実装 | `state.rs` |

### 1.8 ステータス / 執筆支援

| # | 機能 | 旧実装の根拠 | 旧挙動 | 現行 nsh 版 | 移植先 |
|---|---|---|---|---|---|
| D1 | 文字数 | `status_bar.rs:30-36`, `toolbar.rs:36` | **空白を除く**文字数（`chars().filter(!is_whitespace)`）。ステータスとツールバー両方 | **部分**（`state.rs:259-261` は空白を含む。`status_bar.rs:25`） | `state.rs` |
| D2 | 今日の執筆文字数 | `app.rs:220-228`, `toolbar.rs:40` | 「今日の進捗」= 現在話 + 他ファイル合計 − 開始時文字数 | 未実装 | `state.rs` |
| D3 | 開始時文字数/日次リセット | `app.rs:166-187` | `handle_daily_stats` が `DailyStats` を更新（`get_total_chars`, `get_other_files_total`） | 未実装 | `state.rs` |
| D4 | 読了時間 | `toolbar.rs:34-42` | `ceil(文字数 / 400)` 分、0 文字なら 0、最低 1 分 | 未実装 | `state.rs` / `toolbar.rs` |
| D5 | 目標 % | `toolbar.rs:44-52` | `min(今日の文字数 / daily_goal * 100, 100)`。`daily_goal=0` は 0% | 未実装 | 同上 |
| D6 | 進捗バー | `toolbar.rs:143-148` | ツールバー右にバー | 未実装 | `toolbar.rs` |
| D7 | 保存状態 | `status_bar.rs:44-49` | 保存済 / 未保存 | **実装済み** (`status_bar.rs:26-31`) | 維持 |
| D8 | 自動保存 ON/OFF 表示 | `status_bar.rs:50-52` | 「自動保存 ON/OFF」 | 未実装 | `status_bar.rs` |
| D9 | 保存通知 | `app.rs:634-675, 1673-1684` | 「保存しました」等を 3 秒表示。エラーは「保存エラー: {e}」 | 未実装（`save_status` 文字列のみ） | `src/ui/mod.rs` |
| D10 | バージョン表示 | `toolbar.rs:55-70` | タイトルバーに `Chronicle v{VERSION}` | 未実装 | `toolbar.rs` |

### 1.9 エクスポート

コアは現行 `src/export/mod.rs` にすべて残っている（`export_project_zip:18`, `export_site_zip:340`, `export_manuscript_zip:401`, `export_platform_zip:520`, `ExportFormat:8-16`）。**UI と保存先選択だけが無い。**

| # | 機能 | 旧実装の根拠 | 旧挙動 | 現行 nsh 版 | 移植先 |
|---|---|---|---|---|---|
| X1 | プロジェクトバックアップ ZIP | `dialog.rs:84-87`, `app.rs:702-740` | 既定名 `{作品名}-backup.zip`。`export_project_zip` | **コアのみ** | `src/ui/export_dialog.rs`(新規) |
| X2 | サイト出力 ZIP | `dialog.rs:85-87` | 既定名 `site.zip`。`export_site_zip` | **コアのみ** | 同上 |
| X3 | 原稿分割 ZIP（txt） | `dialog.rs:101-140` | 章フォルダごと、話を `.txt`。既定名 `原稿_テキスト.zip` | **コアのみ** | 同上 |
| X4 | 原稿分割 ZIP（html） | 同上 | `.html`。既定名 `原稿_HTML.zip` | **コアのみ** | 同上 |
| X5 | 投稿サイト ZIP（なろう） | `dialog.rs:142-204` | 既定名 `なろう投稿用.zip`。`export_platform_zip(..., "narou")`。ルビ `｜漢字《かんじ》` | **コアのみ** | 同上 |
| X6 | 投稿サイト ZIP（カクヨム） | 同上 | 既定名 `カクヨム投稿用.zip`。ルビ `漢字《かんじ》` | **コアのみ** | 同上 |
| X7 | 投稿サイト ZIP（ハーメルン） | 同上 | 既定名 `ハーメルン投稿用.zip`。ルビ `｜漢字《かんじ》`（README 表記） | **コアのみ** | 同上 |
| X8 | 出力形式の階層選択 | `dialog.rs:69-204` | メニュー → 原稿分割なら txt/html、投稿サイトなら 3 サイトを追加ダイアログで選択 | 未実装 | 同上 |
| X9 | 出力先選択 | `app.rs:33-67, 702-740` | デスクトップは `rfd` の保存ダイアログ。Android は Downloads/Chronicle 系（`android_storage_dir`） | 未実装 | `pick_save_path`（§2.7） |
| X10 | 完了/失敗通知 | `app.rs:730-738` | 「出力しました: {ファイル名}」/「エクスポートエラー: {e}」 | 未実装 | `src/ui/mod.rs` |

### 1.10 ダイアログ

| # | ダイアログ | 旧実装の根拠 | 旧挙動 | 現行 | 移植先 |
|---|---|---|---|---|---|
| G1 | 新規プロジェクト | `dialog.rs:206-269` | 作品名（必須）/作者名。Escape・背景クリックで閉じる | なし（welcome のインライン入力のみ） | `src/ui/dialogs.rs` |
| G2 | 設定 | `dialog.rs:391-655` | 上記 C1–C12 + 削除。Escape で閉じる | なし | 同上 |
| G3 | エクスポート | `dialog.rs:69-204` | 形式一覧 → サブ選択。Escape で閉じる | なし | `src/ui/export_dialog.rs` |
| G4 | 改名 | `dialog.rs:271-341` | 章/話/資料でタイトルとラベルを切替。空文字は不可 | なし | `src/ui/dialogs.rs` |
| G5 | 削除確認 | `dialog.rs:8-67` | 章/話/資料/プロジェクトで文言切替。「この操作は元に戻せません」 | なし | 同上 |
| G6 | プロジェクト選択（Android） | `dialog.rs:343-389` | スキャン結果一覧から選択 | なし（一覧は welcome） | 任意 |
| G7 | タブを閉じる確認 | `app.rs` render 内 `tab_close_pending` | 保存して閉じる/保存せず/キャンセル | なし | `src/ui/dialogs.rs` |
| G8 | プロジェクトを閉じる確認 | `app.rs` render 内 `close_pending` | 同上（CloseProject / CloseWindow） | なし | 同上 |
| G9 | 通知トースト | `app.rs:1673-1684` | 3 秒で消える | なし | `src/ui/mod.rs` |

### 1.11 モバイル / Android 固有

| # | 機能 | 旧実装の根拠 | 旧挙動 | nsh 版での方針 |
|---|---|---|---|---|
| M1 | 画面切替 | `app.rs:307-310, 1840-1967, 1986-2010` | Files / Editor / Preview の 3 ページ + 下部ナビ | nsh では共通 UI にできるか未確認（画面幅 API を本調査で特定できていない）。まずデスクトップ共通 UI を完成させ、モバイルは別タスク |
| M2 | Android のプロジェクト探索 | `app.rs:42-101, 779-848` | ストレージをスキャンし、1 件なら自動オープン、複数ならピッカー | nsh のデータディレクトリ + 一覧で代替可能。専用分岐は不要 |
| M3 | Android の ZIP 取込 | `app.rs:877-940` | `<input type=file>` + base64 + 120 秒タイムアウト | `pick_paths` で共通化できる（§2.7） |
| M4 | Android の保存先 | `app.rs:33-68`, コミット `2ecaedf`/`86abb7e` | 公開 Downloads/Chronicle へ JNI で保存 | nsh の `pick_save_path` に統一。Android 固有の JNI は不要になる見込み（実機検証は別途） |
| M5 | セーフエリア/キーボード | `app.rs:433-508`（touch）, CSS | タッチでリサイズ、`--safe-area` | nsh の insets は `Scope::insets`（api-notes）だが、本調査ではモバイル固有の適用を未確認 |
| M6 | ウィンドウ操作 | `app.rs:307-335` | `use_window().close()` / `always_on_top(false)` | nsh の `window()` API。デスクトップ専用 |

**モバイルに関する結論**: 旧版の `cfg(target_os = "android")` 分岐は「ファイル選択・保存先・画面レイアウト・JS eval」に集中しており、nsh の共通 API（`pick_paths`, `pick_save_path`, レスポンシブな view）でかなり統合できる。ただし nsh の画面幅判定と insets の実用法は本調査では確認していないため、**共通 UI 化は「可能そう」までで、確定ではない**。

### 1.12 見落としやすい旧挙動

- **空文字バリデーション**: 章/話/資料の追加・改名は trim 後空ならエラー（`app.rs:1140-1152` 等）。プロジェクト名も空なら作成ボタン無効（`dialog.rs:258`）。
- **タブ内容の同期**: `content` の変更を `use_effect` で `tab_content` に書き戻す（`app.rs:1567-1579`）。タブ切替時に `undo` 履歴をクリア（`app.rs:525-573`）。
- **保存時の文字数キャッシュ**: 話を保存すると `cached_char_count` を更新（`app.rs:634-675`）。
- **改名時のタブ移行**: 章・話・資料の改名で `DocRef` と `tab_content` のキーを移行（`app.rs:1170-1338, 1509-1559`）。
- **削除時のタブ整理**: 章削除は章内の全話タブ、話/資料削除は該当タブを閉じ、アクティブなら隣へ（`app.rs:1361-1500`）。
- **「話を追加」の章なし時**: 章が無ければ `本編` を自動作成してから話を追加（`sidebar.rs:222-250`）。
- **設定保存時の `last_project_path: None`**: 設定ダイアログの保存で `GlobalSettings` を作り直すため、`last_project_path` が `None` になる（`dialog.rs:630-640`）。現行実装に移植するときは保持すること。
- **設定のフォントサイズは 8–32 にクランプ**（`app.rs:1000-1009`）。行間は parse 失敗時 2.0、最大幅は 800 にフォールバック（`dialog.rs:620-625`）。
- **通知は 3 秒で自動消去**（`app.rs:1673-1683`）。
- **エクスポートの既定ファイル名**（§1.9）。Android では通知にフルパス、デスクトップではファイル名のみ（`app.rs:730-734`）。
- **`DailyStats.start_count` の減算**は「今日」の進捗計算に使う（`app.rs:220-228`）。単純な累計文字数ではない。

---

## 2. nsh 0.9 での実現方法（実ソース確認）

### 2.1 `input()` のカーソル / 選択 / テキスト挿入

**確認できた API**

- `nsh_core::element::host.rs:746-960` の `Input`:
  - `.value(impl IntoReactive<String>)`（:749）
  - `.on_change(|value: &str| ...)`（:915）
  - `.selected_range(impl IntoReactive<(u32, u32)>)`（:908）— 選択範囲を**設定**する prop
  - `.on_selection_change(|Selection { start, end }| ...)`（:932）— 選択変更の**取得**
  - `.on_key_press`（:954）、`.on_composition_change`（:961）、`.select_text_on_focus`（:887）、`.auto_focus`（:880）
- `Selection` は `nsh_core::element::events.rs:131-139`。`start`/`end` は **UTF-16 コード単位**、キャレットは `start == end`。
- `ElementRef`（`nsh_core::element::element_ref.rs`）:
  - `set_selection(start: u32, end: u32)`（:523）
  - `insert_text(text)`（:532）— **選択範囲を置換**して挿入。`on_change` に報告され、「プラットフォームが undo 履歴を持つ場合はその 1 ステップ」と明記（:532-539）
  - `select_all()`（:497）、`clear_selection()`（:489）、`focus()`（:410）、`blur()`（:481）
- 取得方法: `element_ref()`（`ambient.rs:1803`）で作り、要素に `.element_ref(&handle)`（`builder.rs:1070`）。`ambient.rs:2037` に `impl ElementRef` の拡張あり。

**書式ボタンの実装方法（確認済み API の組み合わせ）**

1. `editing: Signal<Selection>` を `on_selection_change` で更新。
2. テキストは既に `value` で制御しているので、`active_text()` と `editing` から `before/sel/after` を Rust 側で切り出す（JS eval 不要）。
3. 旧 `apply_format`（`components/editor.rs:28-88`）と同じ純関数で `new_text` と新しい選択範囲（UTF-16）を計算。
4. `state::set_active_text(new_text)` で値を更新し、`ElementRef::set_selection(start, end)` を呼ぶ。

**注意点**

- `ElementRef::insert_text` だけでも書式挿入はできるが、「選択なしのときに見本テキストを入れて一部を選択する」旧挙動には `set_selection` が別途必要。
- `ElementRef` のコマンドは次フレームで適用される。連続呼び出し（insert → set_selection）は同じフレームで送ってよいが、テストでは 1 フレーム待つ。
- `selected_range` prop を `Signal` で制御する方法もあるが、ユーザーのドラッグ選択と競合しやすい。**取得は `on_selection_change`、設定は `ElementRef`** が安全。

**代替: `nsh_base::Editor`（feature `editor`）**

`nsh-base/src/editor/mod.rs` に本格的なコードエディタがある。

- `EditorApi`（:538-）: `insert(String)`（:587）、`selections() -> Vec<EditorSelection>`（:592）、`set_selections(...)`（:598）、`selected_text()`（:685）、`run(EditorCommand)`（:603）、`can_undo()`（:645）、`can_redo()`（:650）、`replace_all`（:616）。
- `EditorCommand`（:340-）に `Undo`（:447）/`Redo`（:449）。
- props（:76-230）: `value`, `on_change`, `font_family`, `font_size`, `line_height`, `soft_wrap`, `line_numbers`, `auto_focus`, `placeholder` など。
- **現在の `Cargo.toml` は `nsh-base = { default-features = false }`** で、`editor` feature は無効（`nsh-base/Cargo.toml:29-43`）。使うなら `features = ["editor"]` の追加が必要。ropey 等の依存が増えるが GTK 不要。

**推奨**: まず `input()` + `ElementRef` で旧版の書式を再現する（依存追加なし）。undo/redo と本格的な編集キーまで欲張るなら `Editor` へ切り替える。`Editor` は行番号・折り畳み・シンタックスハイライトを持つため、小説エディタとしては見た目の調整（`classes`/`styles`, `line_numbers(false)`, `soft_wrap(true)`）が必要。

### 2.2 Undo / Redo

**確認できた事実**

- `input()` 自体に「undo を実行する」公開メソッドは無い。`insert_text` の doc に「プラットフォームが undo 履歴を持つ場合はその 1 ステップ」（`element_ref.rs:532-539`）とあるだけ。
- キーマップの既定アクションには `text::Undo` が `ctrl+z` / `cmd+z` に割り当てられている（`nsh-core/src/actions/default-linux.json:90`, `default-macos.json:104`, `default-windows.json:91`）。つまり**フォーカス中のテキストフィールドのネイティブ undo は存在する**。
- ただしアプリからそれを起動する API は、標準メニュー項目 `MenuRole::Undo` / `Redo`（`nsh-core/src/desktop.rs:681-690`）としてのみ確認できた。`on_key("mod+z")` で横取りすると、ネイティブ undo との競合が起きる可能性が高い。
- `nsh_base::Editor` には `EditorCommand::Undo/Redo` と `can_undo/can_redo` がある（§2.1）。

**推奨（旧版互換）**: `state.rs` にアプリ側履歴を持つ。

- 旧版: 変更から **800ms** 静止後にスナップショットを push、上限 **100**、タブ切替でクリア、新規編集で redo クリア（`app.rs:1581-1622`）。
- キー: `on_key("mod+z")` / `on_key("mod+y")` / `on_key("mod+shift+z")`。`on_key` は `nsh-core/src/element/ambient.rs` の `pub fn on_key(keystroke: &str, handler: impl Fn(&str) + 'static)`（api-notes §10 で検証済み）。
- 注意: エディタにフォーカスがあるとき `mod+z` を `on_key` が受け取るかは、キーマップのスコープ次第。api-notes の `on_key` は「ウィンドウ全体」既定なので、入力のネイティブ undo より先に来处理される可能性がある。**実装時に「アプリ履歴のみ」に統一し、ネイティブ undo に任せない**のが最も予測可能。`pass_through` は使わない。

### 2.3 縦書き

**確認できた事実**

- `nsh-core/src/element/style.rs` に `WritingDirection`（:1212-1214, `Auto`/`Ltr`/`Rtl`）と `writing_direction`（:4244）はあるが、**`writing-mode` / `vertical-rl` に相当するプロパティは無い**（`grep -i "writing.mode\|vertical"` でテキスト組版用のものはヒットしない）。
- `vertical` はレイアウト軸（`Axis::Vertical`）、パディング、スクロールなどの意味でのみ使われる。
- 変換 `rotate` は style にある（`style.rs:3473` 付近「Rotates by angle 周 vertical axis (3D)」とは別に 2D rotate がある）。正確なメソッド名は `rotate(...)`（api-notes 1.6 の Tailwind 風メソッド群）。

**現実的な代替案（いずれも未検証。実装時にプロトタイプ必須）**

1. **横書きのまま「縦書き」設定を保存し、表示は横書き**（機能を落とす）。最も安全だが旧機能の移植にはならない。
2. **プレビュー全体を 90° 回転**し、横スクロールで読む。文字は回転するが、行の進行方向・句読点・ルビの位置が日本語の縦組みと一致しない。選択・コピーのヒットテストも回転座標になる。
3. **固定文字数で列に分割**し、各列を `text` として横に並べる。`writing-mode` が無いため、約物の詰め・ルビ・禁則処理は自前。実装コスト大。
4. nsh の `text_view().html()` に CSS 付き HTML を渡す。ただし nsh の HTML レンダラが `writing-mode` を解釈するかは**未確認**（WebView ではなくネイティブ描画のため、期待できない）。

**結論**: 縦書きは「nsh 0.9 の標準 API では実現不可」。タスクとしては独立させ、**まず 1（横書き固定 + 設定値の保存）で機能を閉じ、縦組みは別途調査**するのが現実的。旧版の `writing_mode` 設定 UI 自体は移植し、描画だけ制約を明記する。

### 2.4 パネルリサイズ

**確認できた API**（`nsh-base/src/resizable/`）

- `nsh_base::prelude` / `nsh_base::{h_resizable, v_resizable, resizable_panel, resizable_panel_group}`（`lib.rs:220-226`）。
- `h_resizable()` = `resizable_panel_group().axis(Axis::Horizontal)`（`resizable/mod.rs:138-141`）。`v_resizable()` は Vertical。
- `ResizablePanelGroup` の props（`resizable/panel.rs:24-100`）:
  - `axis`（既定 Horizontal）
  - `disabled`
  - `handle_class`（例 `"w-px bg-border"`）/ `handle_style`
  - `handle_thumb_class` / `handle_thumb_style`
  - `handle_accessibility_label`
  - `render_handle`
  - `children`（直下の `ResizablePanel`）
- `ResizablePanel` の props（`panel.rs:277-300`）:
  - `size: Option<Points>`
  - `min_size`（既定 100）
  - `max_size`
  - `fixed`（サイドバー向け）
  - `visible`
- イベント:
  - group: `Resize(Vec<Points>)`（`panel.rs:70-90`）— **ドラッグ終了時のみ**、可視パネルのサイズを左→右順で返す。
  - panel: `Resize(Points)`（`panel.rs:307-315`）。
- 使用例（`resizable/mod.rs:20-30`）:
  ```rust
  h_resizable()
      .handle_class("w-px bg-border")
      .on_resize(|sizes: &Vec<Points>| save(sizes))
      .child(resizable_panel().size(px(240.0)).size_range(px(160.0)..px(480.0)).child(sidebar()))
      .child(resizable_panel().child(content()))
  ```
- `size_range` は `min_size` + `max_size` を同時設定（`mod.rs:144-149`）。
- `ResizableState` はドラッグ中の状態をコア内で持ち、JS 往復しない（`mod.rs` の doc）。**旧版の埋め込み JS（`app.rs:336-508`）は不要**。
- 制約:
  - ハンドルは**キーボードでは動かせない**（doc に明記。スクリーンリーダーの increment/decrement のみ）。
  - サイズは `Points`（f32）。設定ファイルには数値で保存する。
  - `Resize` はドラッグ終了時だけなので、ドラッグ中の永続化は不要。終了時に `GlobalSettings` へ保存すればよい。
  - 3 パネル（サイドバー / エディタ / プレビュー）は、サイドバーを `fixed(true)`、エディタをサイズなし（残り）、プレビューを `size` 付きにする。プレビューが下位置のときは `v_resizable` をエディタ+プレビューに使うか、ネストした group にする。

### 2.5 ダイアログ / オーバーレイ

**確認できた API**

- `nsh_base::dialog()`（`nsh-base/src/navigation.rs:38-40`）は `nsh_core::element::modal()`（`host.rs:341-350`）に `AccessibilityRole::Dialog` を付けたもの。
- **表示/非表示は「view に含めるかどうか」**。`when(visible, || dialog()...)` で出す（navigation.rs の doc）。
- `Dialog` のメソッド（`host.rs:1556-1620`）:
  - `close_on_escape(bool)`（:1609）
  - `close_on_backdrop_press(bool)`（:1616）
  - `presentation`, `animation`, `status_bar`, `supported_orientations`
  - `on_cancel` は navigation.rs の doc に「Escape、Android の戻る、背景クリック、iOS シートの下スワイプで `on_cancel`」と記載されている（`Dialog` のイベント。正確なメソッド定義は `Interactive` 側にあるため、実装時に型エラーで確認する）。
- 見た目はアプリ側。`view().bg(black.opacity(0.4))` のバックドロップ + 中央のカードを `dialog()` の子にする。
- `nsh_base::sheet()`（`sheet.rs`）はモバイル向けの下端シート。`open` 制御、`close_on_escape`、`close_on_backdrop_press`、`detents`。
- `nsh_base::alert_dialog()`（`alert_dialog.rs`）は**ネイティブ**の確認ダイアログ。`title/description/action/cancel/destructive/show()`。削除確認だけならこれが簡単。ヘッドレステストは `app.on_dialog(...)` + `DialogAnswer` で応答できる（api-notes §6）。

**推奨**

- 設定・エクスポート・改名などの複雑なフォームは **アプリ内 `dialog()`**（test_id を付けられる）。
- 削除確認は `alert_dialog()`（ネイティブ）でもよいが、旧版の文言・3 択（保存して閉じる等）を再現するならアプリ内ダイアログ。
- 旧版の `Escape` で閉じる挙動は `close_on_escape(true)` で統一。

### 2.6 ダークモード

**確認できた API**

- `nsh_core::element::ambient::set_color_scheme(appearance: Appearance)`（:1468）。
- `nsh_core::element::ambient::dark() -> bool`（:399）。
- `Appearance` は `nsh_core::platform::Appearance`（`platform.rs:53`）で `System` / `Light` / `Dark`。
- `nsh_base::theme()` の色は `AdaptiveColor`（light/dark 両方）なので、`set_color_scheme` だけで全体が切り替わる（api-notes §9）。
- **永続化 API は無い**。既存の `GlobalSettings.theme_dark` を `fs::settings` で保存し、起動時とトグル時に `set_color_scheme` を呼ぶ。

**実装位置**

- 起動時: `App` コンポーネントの初期化（`src/lib.rs`）で `GlobalSettings` を読み、`set_color_scheme` を 1 回呼ぶ。`state.rs` に `global_settings()` を追加して UI から読む。
- トグル: `toolbar.rs` のボタン → `state::set_dark_mode(bool)` → 設定保存 + `set_color_scheme`。
- 注意: `set_color_scheme` はアプリ全体（ウィンドウ）に効く。テストでは `dark()` の値と設定ファイルを確認できるが、実際の色はヘッドレスでは検証しにくい。

### 2.7 ファイルダイアログ

**確認できた API**（`nsh-core/src/element/ambient.rs`, api-notes §7 で検証済み）

```rust
pub fn pick_save_path(dialog: SaveDialog) -> Answer<Result<Option<PathBuf>, String>>;
pub fn pick_paths(dialog: OpenDialog) -> Answer<Result<Option<Vec<PathBuf>>, String>>;
```

- `SaveDialog::new().file_name("...").filter(FileFilter::new("ZIP", ["zip"])).title(...).button_label(...).directory(...)`
- `OpenDialog::files()` / `OpenDialog::folders()` / `OpenDialog::files_and_folders()`、`.multiple(bool)`, `.filter(...)`
- 戻り値: `Result<Option<...>, String>`。キャンセルは `Ok(None)`、Web では `Err`。
- **ヘッドレス**: 既定はキャンセル（`None`）。テストからは
  - `app.on_pick_save_path(Some(PathBuf::from("/tmp/out.zip"))).unwrap();`
  - `app.on_pick_paths(vec![PathBuf::from("/tmp/in.zip")]).unwrap();`
  で応答する。
- プロジェクトを開く（フォルダ選択）は `pick_paths(OpenDialog::folders().multiple(false))`。複数プロジェクトの一括取込は `.multiple(true)`。

**旧版との差**

- 旧デスクトップは `rfd` で「保存先フォルダを選んで作成」「プロジェクトフォルダを選んで開く」だった。現行は `data_dir()/projects` 固定。**どちらに合わせるかは仕様判断**。旧互換にするなら、新規作成時に `pick_paths(OpenDialog::folders())` で親を選び、`create_project(name, parent)` を呼ぶ。現行の `create_project` は `projects_dir` を渡す設計なので、`state::create_project_in(parent, name)` を追加する。

### 2.8 テキスト選択・コピー

- `input()`: 選択は `on_selection_change` / `selected_range` / `ElementRef::set_selection`。コピーはプラットフォームの標準編集メニュー（`MenuRole::Copy` 等）と、テキストフィールドのネイティブ機能。
- `text_view()`: `.selectable(true)`（api-notes §5）。現行プレビューも設定済み（`src/ui/preview.rs:39`）。選択変更は `.on_selection_change`、選択全解除は `ElementRef::clear_selection`、全選択は `select_all`。
- `nsh_base::Editor`: `selected_text()`（`editor/mod.rs:685`）、`EditorSelection`。
- ルビのコピー: プレビューを `text_view` でルビ描画した場合、コピーされる文字列が `漢字かんじ` になるか `漢字` になるかは未確認。**エクスポート用途ではエディタの生テキストを使う**（旧版も同様）。

### 2.9 フォント / 行間 / 最大幅

- `style.rs:3958` に `line_height(impl IntoReactive<LineHeight>)`、`:3972` に `font_family(impl IntoReactive<SharedString>)` を確認。
- 文字サイズは Tailwind 風ユーティリティ（`text_sm`, `text_lg` 等）または `text_size`。api-notes §1.6 の `Styled` トレイト。
- 最大幅は `.max_w(px(...))`（`style.rs` のレイアウト系）。
- `input()` のフォントは `input()` 自体に `font_family` を付ける（`Input` は `Styled` を実装）。旧版の CSS 変数 `--editor-font-*` に相当するまとめた指定は無いので、`Editor` コンポーネントなら `font_family` / `font_size` / `line_height` props を使う方が確実（§2.1）。

### 2.10 キーボード

- `on_key(keystroke, handler)`（api-notes §10、`ambient.rs`）。`"mod+s"`, `"mod+z"`, `"mod+shift+z"`, `"escape"`, `"mod+b"` など。
- `on_key` はコンポーネント描画中に 1 回呼ぶ。`cleanup` で解除。
- 予約キー（Cmd+Q, Alt+F4）は panic するので避ける。
- テストは `app.press_key("mod+s")` で発火（api-notes で検証済み）。

---

## 3. 実装タスク分割案（ファイル所有権の重複なし）

前提: T1 が状態 API とシェルの骨格を所有し、T2–T5 は T1 の API だけを使う。T1 完了後に T2–T5 を並列化できる。`src/ui/mod.rs` は T1 が所有し、他タスクは自分のモジュールを追加して T1 に 1 行の `mod` 追加を依頼する（コンフリクト回避のため、**mod 宣言とシェルへの組み込みは T1 が一括担当**）。

### T1: 状態・設定・シェル基盤

- 対象: `src/state.rs`, `src/fs/settings.rs`, `src/lib.rs`, `src/ui/mod.rs`, `src/model/project.rs`（必要な serde のみ）
- 内容:
  - `GlobalSettings` の読み込み/保存/適用、ダークモード、最終プロジェクト。
  - パネル表示状態、集中モード、プレビュー位置、サイドバー位置、書字方向、字下げ。
  - 日次統計（開始文字数、今日の文字数、読了時間、目標 %）、空白除外の文字数。
  - undo/redo 履歴（800ms、上限 100）。
  - `open_project` / `close_project` / `delete_project` / `import_zip` / `export` の状態 API。
  - 通知（トースト）状態。
  - `ui/mod.rs` のシェル骨格（T2–T5 のモジュールを `mod` 宣言し、`when` で組み込む）。
- 依存: なし。
- 検証: `cargo test --all-targets`。`tests/flows.rs` の既存テストが通ること。新規 `tests/state.rs`（設定の保存/読込、日次計算、undo/redo）。

**追加する `pub fn` のシグネチャ案**

```rust
// 設定
pub fn global_settings() -> GlobalSettings;
pub fn save_global_settings(settings: &GlobalSettings) -> Result<(), String>;
pub fn set_dark_mode(dark: bool) -> Result<(), String>;
pub fn project_settings() -> ProjectSettings;
pub fn update_project_settings(name: &str, settings: ProjectSettings) -> Result<(), String>;
pub fn apply_global_settings(); // 起動時に set_color_scheme / フォント適用

// レイアウト
pub fn sidebar_visible() -> bool;
pub fn editor_visible() -> bool;
pub fn toggle_sidebar();
pub fn toggle_editor();
pub fn focus_mode() -> bool;
pub fn toggle_focus_mode();
pub fn set_preview_position(position: PanelPosition) -> Result<(), String>;
pub fn set_sidebar_position(position: SidebarPosition) -> Result<(), String>;
pub fn set_writing_mode(mode: WritingMode) -> Result<(), String>;
pub fn set_indent_paragraphs(indent: bool) -> Result<(), String>;
pub fn set_panel_sizes(sidebar: f32, preview: f32); // リサイズ終了時

// 統計
pub fn char_count_no_whitespace() -> usize;
pub fn today_char_count() -> usize;
pub fn daily_progress_percent() -> usize;
pub fn reading_minutes() -> usize;

// 編集
pub fn apply_format(kind: FormatKind, selection: (u32, u32)) -> Result<(u32, u32), String>;
pub fn undo() -> bool;          // 実行できたら true
pub fn redo() -> bool;
pub fn can_undo() -> bool;
pub fn can_redo() -> bool;

// プロジェクト
pub fn create_project_in(parent: &Path, name: &str) -> Result<(), String>;
pub fn delete_current_project() -> Result<(), String>;
pub fn import_project_zip(bytes: &[u8]) -> Result<(), String>;
pub fn last_project_path() -> Option<PathBuf>;
pub fn open_last_project() -> Result<(), String>;

// エクスポート
pub fn export(format: ExportFormat, path: &Path) -> Result<(), String>;

// 通知
pub fn notify(message: impl Into<String>);
pub fn notification() -> Option<String>;
```

### T2: エディタ書式・ショートカット・undo/redo

- 対象: `src/ui/editor.rs`, `src/ui/formatting_bar.rs`(新規), `src/editor/format.rs`(新規、純関数)
- 内容:
  - `FormatKind`（旧 `components/formatting_bar.rs:4-17` を移植）と `apply_format`（旧 `editor.rs:28-88` を UTF-16 対応で移植）。
  - 書式バー全ボタン + ヘルプ。
  - Ctrl+B/I/S/Z/Y/Shift+Z、Esc、Enter（」の後）。
  - `on_selection_change` で選択を保持し、`ElementRef::set_selection` / `insert_text` または全体置換。
  - undo/redo は T1 の履歴 API を呼ぶ。
- 依存: T1。
- 検証: `tests/editor_format.rs`（純関数）+ ヘッドレスで書式ボタン押下 → `input_text` が期待値、選択位置は `set_selection` 後に `input_field_text` と `on_selection_change` で確認。undo/redo は manual clock で 800ms 進める。

### T3: ワークスペース（レイアウト・サイドバー・タブ・ツールバー・ステータス）

- 対象: `src/ui/sidebar.rs`, `src/ui/tabs.rs`, `src/ui/toolbar.rs`, `src/ui/status_bar.rs`
- 内容:
  - `h_resizable` / `v_resizable` でサイドバー・エディタ・プレビューをリサイズ。プレビュー下位置は `v_resizable`。
  - サイドバー: 章/話の折り畳み、章クリックで先頭話、`✎`/ダブルクリック改名、`×` 削除、`+ 章`/`+ 話`、資料の一覧・追加・改名・削除、Explorer/Materials タブ。
  - タブ: 閉じる `×`、未保存確認、ラベル `章 / 話`。
  - ツールバー: 保存、undo/redo、設定、新規/開く/取込/閉じる、縦横、出力、ダーク、パネル表示、集中、A-/A+、統計（今日/目標/読了）、進捗バー。
  - ステータス: ファイル名、保存状態、フォントサイズ、文字数、自動保存 ON/OFF。
- 依存: T1（T2 の書式バーをエディタ側に置くため、T3 はエディタのレイアウト枠だけ担当）。
- 検証: `tests/workspace.rs`。test_id で表示/非表示、章/話の改名・削除、タブ閉じる、統計表示を確認。リサイズのドラッグはヘッドレスで困難なので、`ResizablePanel` の存在と `size` の初期値を構造的に確認し、ドラッグは手動確認項目にする。

### T4: ダイアログ・プロジェクト管理・設定 UI

- 対象: `src/ui/dialogs.rs`(新規), `src/ui/welcome.rs`
- 内容:
  - 新規プロジェクト（作品名/作者/説明/保存先）、設定、改名、削除確認、プロジェクト選択、タブ閉じる確認、プロジェクト閉じる確認。
  - ZIP 取込、プロジェクト削除、最終プロジェクト、最近一覧。
  - 設定の全項目（C1–C12）。
  - 通知トーストは T1 の `notification()` を表示するだけ。
- 依存: T1。T3 のツールバー/サイドバーから開くコールバックは T1 の状態 API 経由。
- 検証: `tests/dialogs.rs`。`when` で表示したアプリ内ダイアログは `test_id` で操作。ネイティブ `alert_dialog` を使う場合は `app.on_dialog`。

### T5: エクスポート UI・プレビュー拡張

- 対象: `src/ui/export_dialog.rs`(新規), `src/ui/preview.rs`
- 内容:
  - 4 形式 + 原稿分割 txt/html + 投稿サイト 3 種の階層ダイアログ。
  - 既定ファイル名（§1.9）、`pick_save_path`、完了/失敗通知。
  - プレビューの右/下、字下げ、ルビ描画（`.html()` + 既存 `renderer`）、フォント/行間/最大幅。
  - 縦書きは §2.3 の制約に従い、設定保存 + 横書き表示（または回転プロトタイプ）に留める。
- 依存: T1、T4（ダイアログの共通部品）。
- 検証: `tests/export.rs`。`on_pick_save_path` で出力先を返し、ZIP のエントリを `zip` crate で検証。ルビは `text_view` の表示テキストで `<ruby>` が解釈されるか確認（難しい場合は HTML を直接検証）。

### 依存グラフ

```
T1 ── T2
  ├── T3
  ├── T4 ── T5
  └────────┘
```

---

## 4. テスト方針（ヘッドレス）

### 4.1 基本

- `nsh_testing::Headless` + `EngineConfig::data_dir` でテストごとに一時ディレクトリ（既存 `tests/*` と同じ）。
- 自動保存/undo のデバウンスは `Clock::manual(SystemTime::UNIX_EPOCH)` + `app.run_for(Duration)`（既存 `tests/flows.rs:20-38`）。
- セレクタは `id:<testID>`。既存の test_id を壊さない。
- ファイルダイアログは `app.on_pick_save_path(...)` / `app.on_pick_paths(...)` で応答。
- ネイティブ確認ダイアログは `app.on_dialog(...)` + `DialogAnswer::{Press, TypeAndPress, Dismiss}`。
- アプリ内モーダルは `test_id` で表示/非表示を確認（`screen().matches` / `count`）。

### 4.2 機能別

| 機能 | 検証方法 | 限界 |
|---|---|---|
| 新規プロジェクト（作品名/作者/説明/保存先） | `type_text` → `press` → `chronicle.json` を読む | 保存先フォルダ選択は `on_pick_paths` でモック |
| 章/話/資料の追加・改名・削除 | `press("id:add-tale-...")`, `press("id:rename-...")`, ダイアログ入力 → ディスク上のファイル名/内容 | ダブルクリックは `press` 2 回では再現できない可能性。`test_id` の `✎` ボタン経由で検証 |
| タブ切替/閉じる/未保存確認 | `press("id:tab-0")`, `press("id:tab-close-0")` → ダイアログ → 保存/破棄 | `×` はタブ内の小ボタン。test_id を付与 |
| 書式（太字/斜体/…/ルビ） | 選択は `ElementRef::set_selection` 後 1 フレーム待ち、`press` → `input_text("id:editor")` | IME composition はヘッドレスで再現困難。`on_composition_change` の単体テストに留める |
| Ctrl+B/I/S/Z/Y | `app.press_key("mod+b")` 等 | フォーカスがエディタにあること。`on_key` と入力の競合は実機確認 |
| undo/redo | manual clock で 800ms 進め、`press_key("mod+z")` → テキスト | ネイティブ undo との競合はヘッドレスで再現しない |
| 自動保存 | manual clock で 3 秒進め、ファイル内容を確認 | 設定 OFF のとき保存されないこと |
| 今日の進捗/読了時間/目標 % | 文字を入力して `screen().shows("...")` | 日付跨ぎは `Clock::manual` で日付を進める必要がある（未検証） |
| リサイズ | `ResizablePanel` の `size` 初期値を `screen()` で確認 | **ドラッグ操作は nsh-testing に公開 API が見当たらない**。手動確認 |
| プレビュー右/下 | `test_id("preview")` の有無とレイアウト（`screen().matches`） | 実際の位置はヘッドレスでは座標取得が限定的 |
| 縦書き | 設定値の保存のみ | 描画は検証不可。手動/スクリーンショット |
| ダークモード | `dark()` の値、設定 JSON、`set_color_scheme` 呼び出し | 実際の色はヘッドレスで不可 |
| エクスポート全形式 | `on_pick_save_path` → ZIP を開いてエントリ名/内容を検証（ルビ変換含む） | Android の Downloads 保存は実機 |
| ZIP インポート | `on_pick_paths([zip])` → プロジェクトが開く/一覧に出る | Android の `<input type=file>` 経路は共通化後は不要 |
| 設定の永続化 | `XDG_CONFIG_HOME` を一時ディレクトリに向け、`settings.json` を検証 | `fs::settings` は `std::env` を読むため、テスト並列時の環境変数競合に注意（既存テストは data_dir のみ） |
| 通知 | `screen().shows("保存しました")` → `run_for(3s)` で消える | タイマーは manual clock |
| モバイル/レスポンシブ | 画面幅を変えた `EngineConfig` で確認（API 未確認） | 実機/エミュレータ |

### 4.3 ヘッドレスで検証できないもの（明記）

1. OS のネイティブファイルダイアログの見た目・実際のパス選択（モックのみ）。
2. パネルのドラッグリサイズ（マウス/タッチのドラッグ API が nsh-testing に公開されていない）。
3. 縦書きの実際の組版（nsh に `writing-mode` が無いため、そもそも実装方法が未確定）。
4. GTK4/WebKit 実ウィンドウでの描画、ウィンドウの閉じるボタン、`set_always_on_top`。
5. IME の composition 中の挙動（ヘッドレスでは composition イベントを送れない）。
6. ダークモードの実際の色（`dark()` と設定値のみ）。
7. モバイルのセーフエリア/キーボード insets。
8. Android の Downloads への保存（JNI）。

---

## 5. リスクと実装前の判断事項

1. **縦書き**: nsh 0.9 の標準 API では不可能。設定 UI だけ移植して描画は横書き固定にするか、回転プロトタイプを作るか、製品判断が必要。
2. **エディタの選択**: `input()` + `ElementRef` か `nsh_base::Editor` か。前者は依存追加なしで旧仕様に近い。後者は undo/redo・選択・複数カーソルが揃うが、行番号やコードエディタの見た目を消す調整と、`nsh-base` の `editor` feature 追加が必要。
3. **ルビ描画**: 現行の `text_view().markdown()` はカスタム `{漢字|かんじ}` を解釈しない。既存 `renderer::render_to_html` を `.html()` に渡す経路に変える必要がある。`text_view().html()` が `<ruby>` をどう描くかは未検証。
4. **プロジェクトの保存先**: 旧版はユーザーがフォルダを選択、現行は `data_dir()/projects` 固定。旧互換にするなら `state::create_project_in` とフォルダ選択を追加。現行仕様を維持するなら「保存先選択」は移植しない判断もあり得る。
5. **`GlobalSettings.last_project_path` の消失**: 旧設定ダイアログは保存時に `None` を入れていた（`dialog.rs:630-640`）。移植時は現在値を保持すること。
6. **`nsh-base` の feature**: 現在 `default-features = false`。`Editor` を使う場合のみ `features = ["editor"]` を追加する。リサイズ・ダイアログ・テーマは feature 無効でも使える（`lib.rs` の `mod resizable;` / `mod sheet;` は無条件）。
7. **旧版にも無い機能**: 章・話の並び替え、資料のカテゴリ選択 UI、タブの未保存マーカーは旧版にも存在しない。README の「カテゴリ別」は実装より先行した記述。**移植対象に含めない**（新規仕様として扱う）。

---

## 付録: 主要な旧実装の位置

| 対象 | ファイル:行 |
|---|---|
| アプリ状態・ハンドラ | `src/app.rs:206-2255` |
| ヘルパー（保存/読込/最近/日次） | `src/app.rs:103-205, 523-741` |
| プロジェクト callback | `src/app.rs:742-1137` |
| 章/話/資料 CRUD | `src/app.rs:1138-1560` |
| エフェクト（同期/undo/自動保存/通知） | `src/app.rs:1561-1684` |
| レンダー（デスクトップ/モバイル/ステータス/ナビ） | `src/app.rs:1685-2255` |
| 書式バー | `src/components/formatting_bar.rs:1-63` |
| エディタ | `src/components/editor.rs:1-271` |
| プレビュー | `src/components/preview.rs:1-35` |
| サイドバー | `src/components/sidebar.rs:1-325` |
| タブバー | `src/components/tab_bar.rs:1-47` |
| ステータスバー | `src/components/status_bar.rs:1-52` |
| ツールバー | `src/components/toolbar.rs:1-152` |
| ダイアログ | `src/components/dialog.rs:1-655` |
| エクスポート | `src/export/mod.rs`（現行と同等） |

---

## 6. 移植完了 (v0.5.0)

本文書で「未実装」とした項目はすべて nsh 0.9 版へ移植した。

- エディタ: 書式 11 種、ルビ、Ctrl+B/I/Z/Y/Shift+Z、Esc、」後の改行、Undo/Redo
- エディタ: IME composition 中は書式・ショートカット・特殊 Enter を抑止
- プレビュー: ルビ、字下げ、フォント/行間/最大幅、右/下、キャレット位置に追従するスクロール同期、縦組み近似（ルビ付きセル＋基本禁則）
- レイアウト: サイドバー/エディタ/プレビューの表示切替、ドラッグリサイズ、左右/上下、集中モード、幅 700px 未満の 3 画面モバイル UI（セーフエリア/キーボード対応）
- 管理: 章/話/資料の改名・削除、タブを閉じる確認、プロジェクトの閉じる/削除、ZIP 取込、作品情報
- 設定: ダークモード、フォント、行間、最大幅、目標、字下げ、書字方向、位置、自動保存、削除
- 出力: バックアップ / サイト / 原稿 (txt/html) / 投稿サイト 3 種
- 統計: 空白除外文字数、今日の進捗、目標 %、読了時間、自動保存表示

制約: nsh 0.9 には `writing-mode` が無いため縦書きは列分割の近似（約物位置・完全な禁則・縦中横は未対応）。IME 変換中の書式抑止とプレビューのスクロール同期は実装済み。

リリース: Linux x86_64 / macOS aarch64 / Windows x86_64 のネイティブバイナリを CI でビルドし、1 つの GitHub Release に添付。Android は署名と NDK のため `nsh package --target android` を手動実行。
