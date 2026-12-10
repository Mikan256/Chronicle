# nsh 0.9 Rust API チートシート（コンパイル検証済み）

このメモは、Dioxus アプリを Native Shell (nsh) 0.9 の **Rust アプリ**へ移行する担当者向けに、
「実際にこのリポジトリ外の検証プロジェクトでコンパイル・実行できた」API だけを載せている。

- 検証プロジェクト: `/tmp/opencode/nshpike`
  - `src/api_probe.rs`（全 API の使用例）
  - `tests/api_probe.rs`（9 テスト）
- 検証コマンド: `cd /tmp/opencode/nshpike && cargo test`
- 検証結果: `test result: ok. 9 passed; 0 failed`（`app.rs` の既存 1 件と合わせて全 10 件成功）
- 依存（`/tmp/opencode/nshpike/Cargo.toml`）:

```toml
[dependencies]
nsh-core = "0.9.0"
nsh-base = { version = "0.9.0", default-features = false }

[dev-dependencies]
nsh-engine = { version = "0.9.0", default-features = false }
nsh-testing = { version = "0.9.0", default-features = false }
```

表記:

- **検証済み**: `/tmp/opencode/nshpike` でコンパイルが通り、テストで動作も確認した。
- **代替**: その名前の API は無い／使えなかったので、検証済みの代替を書く。
- **無い**: 該当 API が存在しないことをソースで確認した。

基本の import:

```rust
use nsh_core::prelude::*;                 // view/text/input/when/each/list/scroll/signal/spawn/timer 等
use nsh_base::{button, input, theme};     // nsh/base のコンポーネントとテーマ
```

`input()` は `nsh_core::element::input` と `nsh_base::input` のどちらからでも入る（`nsh_base` は再エクスポート）。

---

## 1. 要素

### 1.1 `view()` / `text()` / `input()`

```rust
use nsh_core::prelude::*;
use nsh_base::{input, theme};
use nsh_core::element::FontWeight;

view()
    .flex_1()
    .p_4()
    .gap_3()
    .bg(move || theme().background)
    .child(
        text("Probe")
            .test_id("title")                 // UI テスト用 testID
            .font_weight(FontWeight::BOLD)
            .text_lg()
            .text_color(move || theme().foreground),
    )
    .child(
        input()
            .test_id("editor")
            .value(move || draft.get())       // controlled。on_change で必ず書き戻す
            .on_change(move |value: &str| draft.set(value.to_owned()))
            .on_submit(move |value: &str| { /* Return で確定 */ })
            .placeholder("Write here")
            .multiline(true)                  // ★ 複数行はこれ。true で UITextView / EditText 相当
            .auto_focus(true)                 // ★ autofocus ではなく auto_focus
            .flex_1()
            .min_h(px(80.0))
            .px_3()
            .py_2()
            .border_1()
            .border_color(move || theme().input)
            .rounded(move || theme().radius)
            .text_color(move || theme().foreground),
    );
```

正確なシグネチャ（`nsh-core 0.9.0/src/element/host.rs`）:

| メソッド | 型 |
|---|---|
| `value` | `fn value(self, text: impl IntoReactive<String>) -> Self` |
| `default_value` | `fn default_value(self, text: impl IntoReactive<String>) -> Self` |
| `placeholder` | `fn placeholder(self, text: impl IntoReactive<String>) -> Self` |
| `multiline` | `fn multiline(self, multiline: impl IntoReactive<bool>) -> Self` |
| `auto_focus` | `fn auto_focus(self, focus: impl IntoReactive<bool>) -> Self` |
| `on_change` | `fn on_change<M>(self, listener: impl IntoListener<str, M>) -> Self`（クロージャは `|value: &str|`） |
| `on_submit` | `fn on_submit<M>(self, listener: impl IntoListener<str, M>) -> Self` |
| `select_text_on_focus` | `fn select_text_on_focus(self, select: impl IntoReactive<bool>) -> Self` |
| `max_length` | `fn max_length(self, length: impl IntoReactive<u32>) -> Self` |
| `readonly` | `fn readonly(self, readonly: impl IntoReactive<bool>) -> Self` |
| `on_key_press` | `fn on_key_press<M>(self, listener: impl IntoListener<str, M>) -> Self` |

複数行入力では `type_text` に `\n` を渡すと改行がそのまま入る（検証済み:
`type_text("id:editor", "line one\nline two")` → `input_text` が同じ文字列）。
単一行入力では `\n` は Return（submit）になる（`nsh-testing` の実装）。

### 1.2 `button()`

`button()` は `nsh_base::button`（コンポーネント）。`nsh_core` には同名の関数は無い。

```rust
use nsh_base::{button, theme};
use nsh_core::prelude::*;

button()
    .test_id("save")
    .disabled(move || draft.with(|draft| draft.trim().is_empty()))
    .on_press(move || save())
    .px_4()
    .py_2()
    .rounded(move || theme().radius)
    .bg(move || theme().primary)
    .active(|s| s.opacity(0.6))               // 押下中のスタイル
    .disabled_style(|s| s.opacity(0.4))
    .child(text("Save").text_color(move || theme().primary_foreground));
```

### 1.3 `when()` / `each()`

```rust
when(move || shown.get(), || text("Shown").test_id("shown"))
    .otherwise(|| text("Hidden"));           // ★ else は otherwise
```

```rust
// items: Signal<Vec<String>>
each(
    move || items.get(),
    |item: &String| item.clone(),            // キー
    |item: ReadSignal<String>, index: ReadSignal<usize>| text(item.get()),
)
```

シグネチャ（`element/flow.rs`）:

```rust
pub fn when<E: IntoElements>(
    condition: impl IntoReactive<bool>,
    then: impl Fn() -> E + 'static,
) -> If;

pub fn each<T, K, E>(
    items: impl IntoReactive<Vec<T>>,
    key: impl Fn(&T) -> K + 'static,
    row: impl Fn(ReadSignal<T>, ReadSignal<usize>) -> E + 'static,
) -> AnyElement
where T: Clone + PartialEq + 'static, K: Hash + Eq + Clone + 'static, E: IntoElements;
```

### 1.4 `list()`（仮想リスト）

```rust
list(
    move || items.with(|items| items.len()), // 件数（リアクティブ）
    move |at: Position| {
        text(move || {
            items.with(|items| items.get(at.index()).cloned().unwrap_or_default())
        })
    },
)
.estimated_item_size(px(32.0))
// .keys(store::task_ids)                    // 行の key（任意）
// .separator(|| view().h(px(1.0)))          // 行間の区切り（任意）
```

`Position` は `at.index()` を持つ。tasks-rs の実例も同じ形。

### 1.5 `scroll()`

```rust
scroll()                                     // 縦スクロール
    .test_id("scroller")
    .flex_1()
    .min_h(px(0.0))
    .border_1()
    .border_color(move || theme().border)
    .child(/* long content */);

scroll().horizontal()                        // 横スクロール
```

### 1.6 区切り線・余白・色・フォント（TypedStyle 相当）

**注意**: `TypedStyle` という型は存在しない。実体は `nsh_core::element::Styled` トレイトで、
`nsh_core::prelude::*` を入れれば `view()` / `text()` / `input()` / `scroll()` などに使える。
スタイルは Tailwind 風のメソッド（`StyleRefinement` を返す）で指定する。

```rust
use nsh_core::prelude::*;
use nsh_base::theme;

view()
    .p_4()                                  // padding 16px（Tailwind のスケール）
    .px(px(12.0))                           // 任意の px
    .gap_3()
    .flex_row()
    .items_center()
    .border_1()
    .border_color(move || theme().border)
    .rounded(move || theme().radius)
    .bg(move || theme().card)
    .text_color(move || theme().foreground)
    .font_weight(FontWeight::SEMIBOLD)
    .text_lg();

// 区切り線: 専用の汎用要素は無い（"無い"）。検証済みの代替:
view().h(px(1.0)).bg(move || theme().border);

// 色は Hsla / AdaptiveColor。AdaptiveColor は light/dark を両方持つ:
use nsh_core::element::AdaptiveColor;
let accent = AdaptiveColor::rgb(0x2563eb, 0x60a5fa).opacity(0.9);
view().bg(accent);                          // ライト/ダークを自動で切り替える
```

`List` には `.separator(|| ...)` がある。`menu_separator()` / `toolbar_separator()` は
それぞれのコンポーネント用で、汎用の区切り線ではない。

---

## 2. 状態（signal / computed / global / spawn）

```rust
use nsh_core::prelude::*;

let draft = signal(String::new());                    // Signal<T: PartialEq + 'static>
let memo = computed(move || draft.with(|s| s.len())); // Memo<T>

draft.get();                 // 読む（購読する）
draft.get_untracked();       // 読む（購読しない）
draft.set("new".into());     // 書く
draft.update(|s| s.push('!'));// 変更
draft.with(|s| s.len());     // 参照で読む（購読する）
draft.with_untracked(|s| s.len());
draft.read_only();           // ReadSignal<T>
```

グローバル:

```rust
#[derive(Clone, Default, PartialEq)]
struct Autosave { text: String, saves: u32 }

fn autosave() -> Signal<Autosave> {
    global::<Autosave>()     // G: Default + 'static
}
```

**グローバルはテスト（エンジン）ごとに分離される — 検証済み。**
`global::<G>()` はエンジンの ambient データに `TypeId` ごとに保持される。
`tests/api_probe.rs::globals_are_per_engine` で、1 つ目の `Headless` で `Saves: 1` にした後、
2 つ目の `Headless` が `Saves: 0` から始まることを確認した。
（tasks-rs のコメントも "A global is per surface, so each test has its own."）

タスク:

```rust
let task: Spawned<()> = spawn(async move { /* ... */ });
task.cancel();               // 明示的に止める場合
```

`spawn` は `element/ambient.rs: pub fn spawn<T: 'static>(future: impl Future<Output = T> + 'static) -> Spawned<T>`。
`Spawned<T>` は `Future<Output = T>`。

---

## 3. タイマー / 非同期（autosave のデバウンス）

`nsh_core::prelude::*` に `timer`, `timer_until`, `set_timeout`, `set_interval`,
`request_animation_frame` が入る。**`sleep` という関数は無い（"無い"）**。
`timer(...).await` を `spawn` の中で使う。

```rust
use std::time::Duration;
use nsh_core::prelude::*;

// 1) デバウンス: 最後の入力から 300ms 静かになったら保存
let generation = signal(0_u64);

let schedule_save = move |value: &str| {
    draft.set(value.to_owned());
    generation.update(|g| *g += 1);
    let mine = generation.get_untracked();
    let value = value.to_owned();
    spawn(async move {
        timer(Duration::from_millis(300)).await;      // Delay: Future
        if generation.get_untracked() == mine {
            autosave().update(|state| {
                state.text = value;
                state.saves += 1;
            });
        }
    });
};
```

```rust
// 2) コールバック形式（await 不要）
let _ = set_timeout(Duration::from_millis(500), move || save());

// 3) 一定間隔
let _ = set_interval(Duration::from_secs(5), move || tick());
```

正確なシグネチャ（`nsh-core 0.9.0/src/element/ambient.rs`）:

```rust
pub fn timer(delay: Duration) -> Delay;                 // Delay: Future<Output = ()>
pub fn timer_until(at: Instant) -> Delay;
pub fn set_timeout(delay: Duration, f: impl FnOnce() + 'static) -> Spawned<()>;
pub fn set_interval(period: Duration, f: impl Fn() + 'static) -> Spawned<()>;
pub fn request_animation_frame(f: impl FnOnce(Instant) + 'static) -> Spawned<()>;
```

時計そのものは `nsh_core::time`:

```rust
use nsh_core::time::{Clock, now, unix_ms, manual};
// Clock::manual(SystemTime) / Clock::system() / clock.advance_to(instant) / clock.at(instant, alarm)
```

---

## 4. テスト（nsh_testing::Headless）

セレクタ（`nsh-testing/src/selector.rs`）:

| セレクタ | 一致対象 |
|---|---|
| `id:<testID>` | `.test_id("...")` を付けた要素 |
| `text:<text>` / `text:/<regex>/<flags>` | その文字を表示するテキスト、その文字を持つ入力、空なら placeholder |
| `label:<label>` | accessibility label |
| `role:<role>` / `role:<role>[<name>]` | role と名前（例 `role:button[Save]`） |
| `view:<id>` | トレースの node id |
| そのままの文字列 | まず testID、次に label、最後に text として解釈 |
| `A >> B` | A の内側で B |
| `nth=<n>` | 直前の一致の n 番目 |

Rust で testID を付けるメソッド: **`.test_id("id")`**（`Interactive::test_id`、引数は `&str`）。
`view()` / `text()` / `input()` / `button()` のすべてで検証済み。コンポーネント側にも `.test_id` がある。

```rust
use std::time::Duration;
use nsh_engine::{EngineConfig, Root};
use nsh_testing::{DialogAnswer, Headless};

let mut app = Headless::start(EngineConfig::new(Root::of::<Probe>())).unwrap();

app.wait_for("id:title").unwrap();                       // 既定タイムアウト
app.wait_for_gone("text:Never shown", Duration::from_millis(50)).unwrap();

app.type_text("id:editor", "line one\nline two").unwrap();
app.press("id:save").unwrap();
app.press_key("mod+s").unwrap();

assert_eq!(app.screen().input_text("id:editor").unwrap(), Some("line one\nline two"));
assert!(app.screen().matches("id:scroller").unwrap());
assert!(app.screen().shows("Probe"));
assert!(app.screen().texts().iter().any(|t| t.contains("Probe")));
```

正確なシグネチャ（`nsh-testing/src/headless/mod.rs`）:

```rust
pub fn start(config: EngineConfig) -> std::io::Result<Headless>;

pub fn wait_for(&mut self, selector: &str) -> Result<(), String>;
pub fn wait_for_within(&mut self, selector: &str, timeout: Duration) -> Result<(), String>;
pub fn wait_for_gone(&mut self, selector: &str, timeout: Duration) -> Result<(), String>;
pub fn wait_until(
    &mut self,
    what: &str,
    timeout: Duration,
    done: impl Fn(&Screen) -> bool,
) -> Result<(), String>;

pub fn press(&mut self, selector: &str) -> Result<(), String>;
pub fn press_key(&mut self, keys: &str) -> Result<(), String>;   // 例 "mod+s"
pub fn type_text(&mut self, selector: &str, text: &str) -> Result<(), String>;
pub fn clear(&mut self, selector: &str) -> Result<(), String>;
pub fn submit(&mut self, selector: &str) -> Result<(), String>;
pub fn scroll(&mut self, selector: &str, distance: Points) -> Result<(), String>;

pub fn screen(&self) -> &Screen;
pub fn run_for(&mut self, time: Duration) -> Result<(), String>;
pub fn fast_forward(&mut self, time: Duration) -> Result<(), String>;
pub fn pause_clock(&mut self) -> Result<(), String>;
pub fn resume_clock(&mut self) -> Result<(), String>;
pub fn clock(&self) -> &Clock;
```

`Screen` の読み取り:

```rust
pub fn texts(&self) -> Vec<&str>;
pub fn shows(&self, text: &str) -> bool;
pub fn matches(&self, selector: &str) -> Result<bool, String>;
pub fn count(&self, selector: &str) -> Result<usize, String>;
pub fn input_text(&self, selector: &str) -> Result<Option<&str>, String>;
pub fn input_field_text(&self, selector: &str) -> Result<Option<&str>, String>;
pub fn enabled(&self, selector: &str) -> Result<bool, String>;
pub fn dialogs(&self) -> &[AlertDialogRequest];
```

**`Screen::value` というメソッドは無い（"無い"）。入力値は `input_text(selector)` を使う。**
`input_text` は accessibility value を優先する場合がある。ネイティブフィールドの生値は
`input_field_text(selector)`。

### manual clock

```rust
use std::time::{SystemTime, UNIX_EPOCH};
use nsh_core::time::Clock;

let mut config = EngineConfig::new(Root::of::<Probe>());
config.clock = Clock::manual(UNIX_EPOCH);      // 時間は run_for/fast_forward でだけ進む
let mut app = Headless::start(config).unwrap();

app.type_text("id:editor", "hello").unwrap();
assert!(app.screen().shows("Saves: 0"));       // まだ 300ms 経っていない
app.run_for(Duration::from_millis(350)).unwrap();
app.wait_for("Saves: 1").unwrap();
```

注意: `wait_for` / `wait_until` は manual clock を自分で進める（1 フレームずつ）。
「デバウンス前」を確認したいときは `wait_*` ではなく `screen()` を直接読む。
`EngineConfig` はフィールドが多いので、`..EngineConfig::new(app)` より
「`let mut config = ...; config.clock = ...;`」が安全（検証済み）。

`EngineConfig` のその他の主なフィールド: `viewport: Size<Points>`, `trace: bool`,
`content_culling: bool`, `ui_sets: Vec<Registry>`, `network`, `runtime`, `clock`。

---

## 5. Markdown プレビュー（nsh_base::text_view）

`nsh_base::text_view()` が Markdown をパースして表示する。`default-features = false` でも動く（検証済み）。

```rust
use nsh_base::text_view;
use nsh_core::prelude::*;

text_view()
    .test_id("preview")
    .markdown(move || {
        Some(SharedString::from(format!(
            "# Preview\n\nSaved: {}",
            autosave().with(|state| state.saves)
        )))
    })
    .selectable(true)
    .flex_1();
```

- `markdown`: `impl IntoReactive<Option<SharedString>>`（静的なら `.markdown("# Title")` も可）
- `html`: `impl IntoReactive<Option<SharedString>>`（`markdown` が無いとき）
- `document`: `Option<Document>`
- `selectable: bool`
- `classes: TextViewClasses`, `styles: TextViewStyles`（パーツ別）
- `options: MarkdownOptions`
- イベント: `.on_link_press(...)`, `.on_selection_change(...)`, `.on_task_press(...)`
- `text_view` はパース結果を個別のテキストノードにする。テストでは
  `screen().shows("Preview")` のように **見出し単位**で確認する（Markdown 全体の生文字列では一致しない）。

Markdown をパースせず生テキストとして出したい場合は `text(markdown_string)` でよい（代替）。

---

## 6. ダイアログ（nsh_base::alert_dialog）

```rust
use nsh_base::alert_dialog;
use nsh_core::prelude::*;

fn confirm() {
    let answer = alert_dialog()
        .title("Remove this task?")
        .description("This cannot be undone.")
        .cancel("cancel", "Cancel")
        .destructive("remove", "Remove")
        .show();

    spawn(async move {
        if answer
            .await
            .is_ok_and(|answer| answer.action.as_deref() == Some("remove"))
        {
            // 削除する
        }
    });
}
```

- `alert_dialog() -> AlertDialogOptions`
- `.title(impl Into<SharedString>)`, `.description(...)`
- `.action(id, label)`, `.cancel(id, label)`, `.destructive(id, label)` — `id` は結果に入るアプリ側の名前
- `.action_sheet()` — アクションシート
- `.input(AlertDialogInput::new().default_value("Trip").placeholder("Name").select_text_on_focus(true).required(true))`
- `.close_on_escape(bool)`, `.close_on_backdrop_press(bool)`
- `.show() -> AlertDialogAnswer`（`Future`。`.await` すると `Result<AlertDialogResult, JsError>`）
- `AlertDialogResult { action: Option<SharedString>, value: Option<SharedString> }`

テスト側:

```rust
use nsh_testing::DialogAnswer;

app.on_dialog(|dialog| {
    assert_eq!(dialog.title.as_deref(), Some("Remove this task?"));
    DialogAnswer::Press("Remove".to_owned())
});
app.press("role:button[Remove]").unwrap();
```

`DialogAnswer` の全バリアント:

```rust
pub enum DialogAnswer {
    Press(String),                                  // ボタンのラベル
    TypeAndPress { text: String, button: String },  // 入力してからボタン
    Dismiss,                                        // ボタン無しで閉じる
}
```

そのほか: `app.pending_dialog()`, `app.answer_dialog(answer)`,
`app.answer_dialogs_myself()`, `app.screen().dialogs()`。

注意: Linux / Windows / ターミナルではネイティブのアラートにテキストフィールドが無く、
`value` は `None` になる（`AlertDialogOptions::input` のソースコメント）。

---

## 7. ファイルダイアログ（nsh_core::file_dialog）

```rust
use nsh_core::prelude::*;
use nsh_core::file_dialog::{FileFilter, OpenDialog, SaveDialog};

fn export_as() {
    let answer = pick_save_path(
        SaveDialog::new()
            .file_name("note.md")
            .filter(FileFilter::new("Markdown", ["md", "markdown"])),
    );
    spawn(async move {
        if let Ok(Some(path)) = answer.await {
            // path: PathBuf。ファイルは自前で書く（ダイアログは作らない）
        }
    });
}

fn open_files() {
    let answer = pick_paths(OpenDialog::files().multiple(true));
    spawn(async move {
        if let Ok(Some(paths)) = answer.await {
            // paths: Vec<PathBuf>
        }
    });
}
```

正確なシグネチャ（`nsh-core/src/element/ambient.rs`）:

```rust
pub fn pick_save_path(dialog: SaveDialog) -> Answer<Result<Option<PathBuf>, String>>;
pub fn pick_paths(dialog: OpenDialog) -> Answer<Result<Option<Vec<PathBuf>>, String>>;
```

`Answer<T>` は `Future<Output = T>`。`SaveDialog` / `OpenDialog` は
`nsh_core::file_dialog::{SaveDialog, OpenDialog, OpenDialogKind, FileFilter}`。

- `SaveDialog::new().file_name(...).filter(...).title(...).button_label(...).directory(...)`
- `OpenDialog::files()` / `OpenDialog::folders()` / `OpenDialog::files_and_folders()`
  - `.multiple(bool)`, `.filter(FileFilter)`, `.title(...)`, `.button_label(...)`, `.directory(...)`
- `FileFilter::new("Markdown", ["md", "markdown"])`

ヘッドレスでの挙動: 既定ではキャンセル（`None`）が返る。テストから答えるには:

```rust
app.on_pick_save_path(Some(std::path::PathBuf::from("/tmp/out.md"))).unwrap();
// or
app.on_pick_save_path(None).unwrap();          // キャンセル
app.on_pick_paths(vec!["/tmp/a.md".into()]).unwrap();
```

`on_pick_save_path` / `on_pick_paths` は環境の `file_requests` を有効にする。
`pending_pick()` / `answer_pick()` / `picks()` もある。
Web では使えず、エラーが返る（`file_dialog.rs` のコメント）。

---

## 8. ウィンドウ（nsh_core::element::desktop::window）

`nsh_base` ではなく `nsh_core::element::desktop::window`。

```rust
use nsh_core::prelude::*;
use nsh_core::element::desktop::window as app_window;

#[component]
pub fn App() -> impl IntoElement {
    app_window().id("main").content(|| {
        view()
            .flex_1()
            .bg(move || nsh_base::theme().background)
            .child(/* content */)
    })
}
```

その他のビルダー（`element/desktop.rs`）:

```rust
window()
    .id("inspector")
    .title("Inspector")
    .kind(WindowKind::Panel)
    .default_size(size(px(320.0), px(560.0)))
    .open(inspector)                       // impl IntoReactive<bool>
    .on_open_change(move |e| inspector.set(e.open))
    .content(|| /* ... */);
```

- `.content(impl Fn() -> E + 'static)`
- `.restore_bounds(bool)`, `.modal(bool)`, `.parent("main")`
- デスクトップ以外では 1 サーフェスとして content がそのまま描画される（検証済み:
  `WindowedProbe` がヘッドレスで `Probe` を表示）。

---

## 9. テーマ（nsh_base::theme）

```rust
use nsh_base::theme;
use nsh_core::prelude::*;

let t = theme();                           // Arc<Theme>。読むと購読する
view()
    .bg(move || theme().background)
    .text_color(move || theme().foreground)
    .border_color(move || theme().border);
```

`Theme` の主なフィールド（`nsh-base/src/theme.rs`）:

- 面: `background`, `card`, `popover`, `primary`, `secondary`, `muted`, `accent`, `sidebar`
- 前景: `foreground`, `card_foreground`, `popover_foreground`, `primary_foreground`,
  `secondary_foreground`, `muted_foreground`, `accent_foreground`, `sidebar_foreground`
- 意味: `destructive`, `border`, `input`, `ring`
- チャート: `chart_1` … `chart_5`
- サイドバー: `sidebar_primary`, `sidebar_accent`, `sidebar_border`, `sidebar_ring` ほか
- `radius: Points`
- `font_sans: Option<SharedString>`, `font_mono: Option<SharedString>`

各色は `AdaptiveColor { light: Hsla, dark: Hsla }`。`.opacity(f32)`, `.map(fn)`,
`AdaptiveColor::rgb(light, dark)` が使える。

**ダーク/ライトの切り替え API はある（"無い"ではない）— 検証済み（コンパイル）:**

```rust
use nsh_core::prelude::{Appearance, dark, set_color_scheme};

set_color_scheme(Appearance::Dark);        // System | Light | Dark
let is_dark = dark();
```

`Appearance` は `nsh_core::platform::Appearance`（prelude 経由）。
`set_color_scheme` は `nsh_core::element::ambient` の関数で、アプリの外観を固定する。
テーマ自体を差し替える場合は `set_tokens(tokens)`（`nsh_core::prelude::set_tokens`）と
`nsh_base::theme::tokens_of(json)` がある。

---

## 10. キーボードショートカット

アプリ向けの API は `on_key`（`nsh_core::prelude`）。`keymap` モジュールは
低レベル（`Keystroke` / `KeyBinding` / `Keymap`）で、通常は `on_key` を使う。

```rust
use nsh_core::prelude::*;

// Ctrl+S (Linux/Windows) / Cmd+S (macOS)。"mod" が自動で切り替わる。
on_key("mod+s", move |_stroke: &str| {
    save();
});

// 明示的にウィンドウ全体・修飾キー付き
on_key_with(
    "shift+mod+l",
    KeyOptions { scope: KeyScope::App, ..Default::default() },
    move |_| { /* ... */ },
);
```

正確なシグネチャ（`element/ambient.rs`）:

```rust
pub fn on_key(keystroke: &str, handler: impl Fn(&str) + 'static);
pub fn on_key_with(keystroke: &str, options: KeyOptions, handler: impl Fn(&str) + 'static);
pub fn on_key_char(options: KeyOptions, handler: impl Fn(&str) + 'static);

pub struct KeyOptions {
    pub scope: KeyScope,          // Window (既定) | App
    pub when: keymap::When,
    pub repeat: bool,
    pub pass_through: bool,
    pub for_focus: bool,
    pub over_focused: keymap::OverFocused,
}
```

- keystroke の修飾キー: `ctrl`, `alt` (`option`), `shift`, `cmd` (`super`, `win`), `mod`
- キー名: 文字、`space`, `enter`, `escape`, `tab`, `backspace`, `delete`,
  `up`/`down`/`left`/`right`, `home`, `end`, `pageup`, `pagedown`, `f1`〜`f24`
- `mod` は Apple では Command、それ以外では Control
- プラットフォーム予約キー（Cmd+Q、Alt+F4 等）を渡すと panic する
  （`on_key` の doc。パニックはコンポーネントの error boundary に閉じる）
- テスト: `app.press_key("mod+s")` で発火（検証済み）

`on_key` はコンポーネントの描画中に 1 回だけ呼ぶ。`cleanup` で自動解除される。

---

## 検証コードの場所

- `/tmp/opencode/nshpike/src/api_probe.rs`
  - `Probe`: input(multiline) + on_change + test_id、when/each/list/scroll、
    text_view markdown、timer デバウンス + spawn、set_timeout、alert_dialog、
    pick_save_path / pick_paths、on_key("mod+s")、set_color_scheme
  - `WindowedProbe`: `window().id("main").content(...)`
  - `manual_clock()`: `Clock::manual(UNIX_EPOCH)`
- `/tmp/opencode/nshpike/tests/api_probe.rs`
  - 9 テスト（要素、複数行入力、デバウンス + manual clock、keymap、
    アラート、保存ダイアログ、グローバル分離、window、wait_until/wait_for_gone/texts）

最終確認:

```
cd /tmp/opencode/nshpike && cargo test
...
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```
