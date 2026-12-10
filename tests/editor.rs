//! Headless tests for the editor, preview, toolbar and status bar.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use nsh_core::time::Clock;
use nsh_core::{Points, Size};
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

/// Starts the app with its data directory inside `dir`.
fn start(data_dir: &Path) -> Headless {
    let mut config = EngineConfig::new(Root::of::<chronicle::App>());
    config.data_dir = Some(data_dir.to_path_buf());
    // Desktop window; the app lays out a sidebar, editor and status bar.
    config.viewport = Size::new(Points(1200.0), Points(800.0));
    Headless::start(config).unwrap()
}

/// Starts the app on a manual clock so autosave can be advanced deterministically.
fn start_manual(data_dir: &Path) -> Headless {
    let mut config = EngineConfig::new(Root::of::<chronicle::App>());
    config.data_dir = Some(data_dir.to_path_buf());
    // Desktop window; the app lays out a sidebar, editor and status bar.
    config.viewport = Size::new(Points(1200.0), Points(800.0));
    config.clock = Clock::manual(SystemTime::UNIX_EPOCH);
    Headless::start(config).unwrap()
}

/// Creates a project, a chapter and one tale, leaving the tale open in the editor.
fn setup_tale(app: &mut Headless) {
    app.wait_for("id:welcome").unwrap();
    app.type_text("id:new-project-name", "テスト作品").unwrap();
    app.press("id:create-project").unwrap();
    app.wait_for("text:章を追加").unwrap();
    app.type_text("id:new-chapter-title", "第一章").unwrap();
    app.press("id:add-chapter").unwrap();
    app.wait_for("text:第一章").unwrap();
    app.press("id:add-tale-01-第一章").unwrap();
    app.wait_for("id:editor").unwrap();
}

/// Path of the tale file created by [`setup_tale`].
fn tale_path(data_dir: &Path) -> PathBuf {
    data_dir
        .join("projects")
        .join("テスト作品")
        .join("chapters")
        .join("01-第一章")
        .join("01-新しい話.md")
}

#[test]
fn typing_updates_editor_count_and_save_status() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start(tmp.path());
    setup_tale(&mut app);

    app.type_text("id:editor", "こんにちは世界").unwrap();

    assert_eq!(
        app.screen().input_text("id:editor").unwrap(),
        Some("こんにちは世界")
    );
    app.wait_for("text:文字数: 7").unwrap();
    app.wait_for("text:未保存").unwrap();
    assert!(app.screen().shows("文字数: 7"));
    assert!(app.screen().shows("未保存"));
}

#[test]
fn save_button_writes_the_tale_file() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start(tmp.path());
    setup_tale(&mut app);

    app.type_text("id:editor", "こんにちは世界").unwrap();
    app.press("id:save").unwrap();
    app.wait_for("text:保存済み").unwrap();

    let path = tale_path(tmp.path());
    assert!(path.is_file(), "missing tale file at {path:?}");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "こんにちは世界");
}

#[test]
fn autosave_writes_the_file_after_three_seconds() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start_manual(tmp.path());
    setup_tale(&mut app);

    app.type_text("id:editor", "自動保存テスト").unwrap();

    // Nothing is written yet: the debounce has not elapsed.
    let path = tale_path(tmp.path());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "");

    app.run_for(Duration::from_secs(3)).unwrap();
    app.wait_for("text:保存済み").unwrap();

    assert_eq!(std::fs::read_to_string(&path).unwrap(), "自動保存テスト");
}

#[test]
fn preview_toggles_and_shows_markdown_text() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start(tmp.path());
    setup_tale(&mut app);

    app.type_text("id:editor", "こんにちは世界").unwrap();

    // The preview panel starts hidden.
    assert!(!app.screen().matches("id:preview").unwrap());

    app.press("id:toggle-preview").unwrap();
    app.wait_for("id:preview").unwrap();
    assert!(
        app.screen().texts().iter().any(|text| text.contains("こんにちは")),
        "preview texts: {:?}",
        app.screen().texts()
    );

    app.press("id:toggle-preview").unwrap();
    app.wait_for_gone("id:preview", Duration::from_secs(5)).unwrap();
}

#[test]
fn mod_s_saves_the_tale_file() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start(tmp.path());
    setup_tale(&mut app);

    app.type_text("id:editor", "ショートカット保存").unwrap();
    app.press_key("mod+s").unwrap();
    app.wait_for("text:保存済み").unwrap();

    let path = tale_path(tmp.path());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "ショートカット保存");
}
