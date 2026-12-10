//! End-to-end user flows through the headless UI.
//!
//! Every test owns its data directory so the file runs under `cargo test`
//! without sharing state. Assertions are made against what a user sees
//! (`screen().texts()`, `input_text`) and against the real project layout on
//! disk.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use nsh_core::time::Clock;
use nsh_core::{Points, Size};
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

const PROJECT: &str = "フロー作品";
const CHAPTER_DIR: &str = "01-第一章";

/// Starts the app with its data directory inside `data_dir`.
fn start(data_dir: &Path) -> Headless {
    let mut config = EngineConfig::new(Root::of::<chronicle::App>());
    config.data_dir = Some(data_dir.to_path_buf());
    // Desktop window; the app lays out a sidebar, editor and status bar.
    config.viewport = Size::new(Points(1200.0), Points(800.0));
    Headless::start(config).unwrap()
}

/// Starts the app on a manual clock so timers only advance with `run_for`.
fn start_manual(data_dir: &Path) -> Headless {
    let mut config = EngineConfig::new(Root::of::<chronicle::App>());
    config.data_dir = Some(data_dir.to_path_buf());
    // Desktop window; the app lays out a sidebar, editor and status bar.
    config.viewport = Size::new(Points(1200.0), Points(800.0));
    config.clock = Clock::manual(SystemTime::UNIX_EPOCH);
    Headless::start(config).unwrap()
}

fn project_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("projects").join(PROJECT)
}

fn tale_path(data_dir: &Path, file_name: &str) -> PathBuf {
    project_dir(data_dir)
        .join("chapters")
        .join(CHAPTER_DIR)
        .join(file_name)
}

/// Creates [`PROJECT`] from the welcome screen and waits for the workspace.
fn create_project(app: &mut Headless) {
    app.wait_for("id:welcome").unwrap();
    app.type_text("id:new-project-name", PROJECT).unwrap();
    app.press("id:create-project").unwrap();
    app.wait_for("text:章を追加").unwrap();
}

/// Adds "第一章" through the sidebar form.
fn add_chapter(app: &mut Headless) {
    app.type_text("id:new-chapter-title", "第一章").unwrap();
    app.press("id:add-chapter").unwrap();
    app.wait_for("text:第一章").unwrap();
}

/// Clicks the chapter's "+ 話" button and waits for the editor.
fn add_tale(app: &mut Headless) {
    app.press("id:add-tale-01-第一章").unwrap();
    app.wait_for("id:editor").unwrap();
}

#[test]
fn creating_a_project_writes_the_expected_layout() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start(tmp.path());

    create_project(&mut app);

    // The sidebar shows the project name and the empty-editor hint.
    app.wait_for("text:フロー作品").unwrap();
    assert!(app.screen().shows("フロー作品"));
    assert!(app.screen().shows("章・話を選択してください"));

    let root = project_dir(tmp.path());
    let manifest = root.join("chronicle.json");
    assert!(manifest.is_file(), "missing manifest at {manifest:?}");
    let json = std::fs::read_to_string(&manifest).unwrap();
    assert!(json.contains(PROJECT), "manifest: {json}");
    assert!(root.join("chapters").is_dir(), "missing chapters/");
    assert!(root.join("materials").is_dir(), "missing materials/");
}

#[test]
fn blank_project_name_cannot_be_created() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start(tmp.path());
    app.wait_for("id:welcome").unwrap();

    // Whitespace only: the button stays disabled and nothing happens.
    app.type_text("id:new-project-name", "   ").unwrap();
    assert!(!app.screen().enabled("id:create-project").unwrap());
    // Pressing it does nothing: the welcome screen stays and no project is made.
    let _ = app.press("id:create-project");
    assert!(app.screen().matches("id:welcome").unwrap());
    assert!(!tmp.path().join("projects").join(PROJECT).exists());

    // A real name works, and the project can be reopened from the list.
    app.type_text("id:new-project-name", PROJECT).unwrap();
    assert!(app.screen().enabled("id:create-project").unwrap());
    app.press("id:create-project").unwrap();
    app.wait_for("text:章を追加").unwrap();

    app.press("id:close-project").unwrap();
    app.wait_for("id:welcome").unwrap();
    app.wait_for("id:project-0").unwrap();
    assert!(app.screen().shows(PROJECT));

    app.press("id:project-0").unwrap();
    app.wait_for("text:章を追加").unwrap();
    assert!(app.screen().shows(PROJECT));
}

#[test]
fn adding_a_chapter_shows_its_heading() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start(tmp.path());
    create_project(&mut app);

    add_chapter(&mut app);

    // The heading appears in the sidebar, and the tale button exists for it.
    app.wait_for("text:第一章").unwrap();
    app.wait_for("id:add-tale-01-第一章").unwrap();
    assert!(app.screen().shows("第一章"));
    assert!(app.screen().matches("id:add-tale-01-第一章").unwrap());
    assert!(project_dir(tmp.path()).join("chapters").join(CHAPTER_DIR).is_dir());
}

#[test]
fn blank_chapter_name_is_rejected() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start(tmp.path());
    create_project(&mut app);

    // Leave the form empty and press the button.
    app.press("id:add-chapter").unwrap();

    app.wait_for("text:章名を入力してください").unwrap();
    assert!(!app.screen().matches("id:add-tale-01-第一章").unwrap());
    assert!(!project_dir(tmp.path()).join("chapters").join(CHAPTER_DIR).exists());
}

#[test]
fn adding_a_tale_opens_a_tab_and_the_editor() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start(tmp.path());
    create_project(&mut app);
    add_chapter(&mut app);

    app.press("id:add-tale-01-第一章").unwrap();

    // The tale is selected automatically: tab, editor and sidebar entry.
    app.wait_for("id:tab-0").unwrap();
    app.wait_for("id:editor").unwrap();
    assert!(app.screen().matches("id:tab-0").unwrap());
    assert!(app.screen().shows("新しい話"));
    assert_eq!(app.screen().input_text("id:editor").unwrap(), Some(""));

    app.type_text("id:editor", "本文を書き始めます。").unwrap();
    assert_eq!(
        app.screen().input_text("id:editor").unwrap(),
        Some("本文を書き始めます。")
    );

    let tale = tale_path(tmp.path(), "01-新しい話.md");
    assert!(tale.is_file(), "missing tale file at {tale:?}");
}

#[test]
fn typing_updates_char_count_and_save_status() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start(tmp.path());
    create_project(&mut app);
    add_chapter(&mut app);
    add_tale(&mut app);

    // Empty document: zero characters, saved.
    assert!(app.screen().shows("文字数: 0"));
    assert!(app.screen().shows("保存済み"));

    app.type_text("id:editor", "日本語の文章").unwrap();

    app.wait_for("text:文字数: 6").unwrap();
    app.wait_for("text:未保存").unwrap();
    assert!(app.screen().shows("文字数: 6"));
    assert!(app.screen().shows("未保存"));
}

#[test]
fn save_button_persists_the_tale() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start(tmp.path());
    create_project(&mut app);
    add_chapter(&mut app);
    add_tale(&mut app);

    app.type_text("id:editor", "保存ボタンのテスト").unwrap();
    app.press("id:save").unwrap();
    app.wait_for("text:保存済み").unwrap();

    let path = tale_path(tmp.path(), "01-新しい話.md");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "保存ボタンのテスト");
}

#[test]
fn autosave_persists_after_three_seconds() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start_manual(tmp.path());
    create_project(&mut app);
    add_chapter(&mut app);
    add_tale(&mut app);

    app.type_text("id:editor", "自動保存のテスト").unwrap();

    // The debounce has not elapsed, so nothing is on disk yet.
    let path = tale_path(tmp.path(), "01-新しい話.md");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "");

    app.run_for(Duration::from_secs(3)).unwrap();
    app.wait_for("text:保存済み").unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "自動保存のテスト");
}

#[test]
fn mod_s_shortcut_persists_the_tale() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start(tmp.path());
    create_project(&mut app);
    add_chapter(&mut app);
    add_tale(&mut app);

    app.type_text("id:editor", "ショートカット保存").unwrap();
    app.press_key("mod+s").unwrap();

    app.wait_for("text:保存済み").unwrap();
    let path = tale_path(tmp.path(), "01-新しい話.md");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "ショートカット保存");
}

#[test]
fn preview_toggles_and_renders_markdown() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start(tmp.path());
    create_project(&mut app);
    add_chapter(&mut app);
    add_tale(&mut app);

    app.type_text("id:editor", "# 第一章\n\n本文の段落です。").unwrap();

    // Hidden by default.
    assert!(!app.screen().matches("id:preview").unwrap());

    app.press("id:toggle-preview").unwrap();
    app.wait_for("id:preview").unwrap();
    app.wait_for("text:第一章").unwrap();

    let texts = app.screen().texts().join("\n");
    assert!(texts.contains("第一章"), "preview texts: {texts}");
    assert!(texts.contains("本文の段落です。"), "preview texts: {texts}");
    // The raw markdown marker is not shown as literal text.
    assert!(!texts.contains("# 第一章"), "preview texts: {texts}");

    app.press("id:toggle-preview").unwrap();
    app.wait_for_gone("id:preview", Duration::from_secs(5)).unwrap();
}

#[test]
fn two_tabs_keep_separate_text() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start(tmp.path());
    create_project(&mut app);
    add_chapter(&mut app);
    add_tale(&mut app);

    app.type_text("id:editor", "一番目の話の本文").unwrap();

    // Adding another tale opens a second tab.
    app.press("id:add-tale-01-第一章").unwrap();
    app.wait_for("id:tab-1").unwrap();
    assert!(app.screen().matches("id:tab-0").unwrap());
    assert_eq!(app.screen().input_text("id:editor").unwrap(), Some(""));

    app.type_text("id:editor", "二番目の話の本文").unwrap();

    // Switching tabs shows each document's own text.
    app.press("id:tab-0").unwrap();
    app.wait_for("text:文字数: 8").unwrap();
    assert_eq!(
        app.screen().input_text("id:editor").unwrap(),
        Some("一番目の話の本文")
    );

    app.press("id:tab-1").unwrap();
    assert_eq!(
        app.screen().input_text("id:editor").unwrap(),
        Some("二番目の話の本文")
    );
}

#[test]
fn closing_and_reopening_restores_the_workspace() {
    let tmp = tempfile::tempdir().unwrap();

    {
        let mut app = start(tmp.path());
        create_project(&mut app);
        add_chapter(&mut app);
        add_tale(&mut app);
        app.type_text("id:editor", "再オープンしても残る本文").unwrap();

        // Closing saves the dirty document.
        app.press("id:close-project").unwrap();
        app.wait_for("id:welcome").unwrap();
    }

    let mut app = start(tmp.path());
    app.wait_for("id:project-0").unwrap();
    app.press("id:project-0").unwrap();
    app.wait_for("text:章を追加").unwrap();

    // Chapter and tale are restored in the sidebar.
    app.wait_for("text:第一章").unwrap();
    app.wait_for("text:新しい話").unwrap();

    // Opening the tale restores its text from disk.
    app.press("text:新しい話").unwrap();
    app.wait_for("id:editor").unwrap();
    app.wait_for("text:文字数: 12").unwrap();
    assert_eq!(
        app.screen().input_text("id:editor").unwrap(),
        Some("再オープンしても残る本文")
    );
}

#[test]
fn adding_a_material_writes_and_edits_its_file() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start(tmp.path());
    create_project(&mut app);

    app.press("id:add-material").unwrap();

    // The material opens automatically and appears in the sidebar.
    app.wait_for("text:新しい資料").unwrap();
    app.wait_for("id:editor").unwrap();
    assert!(app.screen().shows("新しい資料"));

    let path = project_dir(tmp.path()).join("materials").join("新しい資料.md");
    assert!(path.is_file(), "missing material at {path:?}");

    app.type_text("id:editor", "世界観のメモ").unwrap();
    app.press("id:save").unwrap();
    app.wait_for("text:保存済み").unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "世界観のメモ");
}
