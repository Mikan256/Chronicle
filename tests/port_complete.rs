//! End-to-end coverage for the features ported from the Dioxus version:
//! the phone layout, vertical preview, dark mode, focus mode and the save
//! notification.

use std::path::{Path, PathBuf};
use std::time::Duration;

use nsh_core::{Points, Size};
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

fn start(data_dir: &Path, width: f32, height: f32) -> Headless {
    let mut config = EngineConfig::new(Root::of::<chronicle::App>());
    config.data_dir = Some(data_dir.to_path_buf());
    config.viewport = Size::new(Points(width), Points(height));
    Headless::start(config).unwrap()
}

fn project_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("projects").join("移植作品")
}

fn create_project(app: &mut Headless) {
    app.wait_for("id:welcome").unwrap();
    app.type_text("id:new-project-name", "移植作品").unwrap();
    app.press("id:create-project").unwrap();
    app.wait_for("text:章を追加").unwrap();
}

fn add_tale(app: &mut Headless, title: &str) {
    app.type_text("id:new-chapter-title", "第一章").unwrap();
    app.press("id:add-chapter").unwrap();
    app.wait_for("text:第一章").unwrap();
    app.press("id:add-tale-01-第一章").unwrap();
    app.wait_for("id:editor").unwrap();
    app.type_text("id:editor", title).unwrap();
}

#[test]
fn the_phone_layout_has_files_editor_and_preview_pages() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start(tmp.path(), 390.0, 844.0);

    // Create the project on the phone-sized welcome screen.
    app.wait_for("id:welcome").unwrap();
    app.type_text("id:new-project-name", "移植作品").unwrap();
    app.press("id:create-project").unwrap();
    app.wait_for("id:mobile-nav").unwrap();

    // Files page: the sidebar with the chapter controls.
    app.press("id:mobile-files").unwrap();
    app.wait_for("id:sidebar").unwrap();
    assert!(app.screen().shows("章を追加"));

    app.type_text("id:new-chapter-title", "第一章").unwrap();
    app.press("id:add-chapter").unwrap();
    app.wait_for("text:第一章").unwrap();
    app.press("id:add-tale-01-第一章").unwrap();

    // Editor page: typing works and the status bar shows the count.
    app.press("id:mobile-editor").unwrap();
    app.wait_for("id:editor").unwrap();
    app.type_text("id:editor", "携帯で書く文章").unwrap();
    app.wait_for("text:文字数: 7").unwrap();

    // Preview page: the same document is shown.
    app.press("id:mobile-preview").unwrap();
    app.wait_for("id:preview").unwrap();
    assert!(app.screen().shows("携帯で書く文章"));

    // Back to the files page.
    app.press("id:mobile-files").unwrap();
    app.wait_for("id:sidebar").unwrap();
}

#[test]
fn vertical_writing_uses_the_column_preview() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start(tmp.path(), 1200.0, 800.0);
    create_project(&mut app);
    add_tale(&mut app, "# 縦書き\n{漢字|かんじ}の本文");

    app.press("id:toggle-preview").unwrap();
    app.wait_for("id:preview").unwrap();

    app.press("id:open-settings").unwrap();
    app.wait_for("id:settings-dialog").unwrap();
    app.press("id:settings-writing-mode-vertical").unwrap();
    app.press("id:settings-save").unwrap();
    app.wait_for_gone("id:settings-dialog", Duration::from_secs(5))
        .unwrap();

    app.wait_for("id:preview-vertical").unwrap();
    let texts = app.screen().texts();
    // Columns are one character per line, so the two glyphs are separate.
    assert!(
        texts.iter().any(|text| text.contains('漢'))
            && texts.iter().any(|text| text.contains('字')),
        "vertical preview texts: {texts:?}"
    );

    // Back to horizontal writing.
    app.press("id:open-settings").unwrap();
    app.wait_for("id:settings-dialog").unwrap();
    app.press("id:settings-writing-mode-horizontal").unwrap();
    app.press("id:settings-save").unwrap();
    app.wait_for("id:preview").unwrap();
}

#[test]
fn dark_mode_focus_mode_and_save_notification_work() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start(tmp.path(), 1200.0, 800.0);
    create_project(&mut app);
    add_tale(&mut app, "保存のテスト");

    // Dark mode is persisted in the app's own settings file.
    app.press("id:toggle-dark").unwrap();
    let settings = std::fs::read_to_string(tmp.path().join("settings.json")).unwrap();
    assert!(settings.contains("\"theme_dark\": true"), "settings: {settings}");

    // An explicit save shows the notification.
    app.press("id:save").unwrap();
    app.wait_for("id:toast").unwrap();
    assert!(app.screen().shows("保存しました"));

    // Focus mode hides the sidebar and the formatting bar.
    app.press("id:toggle-focus").unwrap();
    assert!(!app.screen().matches("id:sidebar").unwrap_or(false));
    assert!(!app.screen().matches("id:fmt-bold").unwrap_or(false));
    assert!(app.screen().matches("id:editor").unwrap_or(false));

    app.press("id:toggle-focus").unwrap();
    app.wait_for("id:sidebar").unwrap();
    assert!(app.screen().matches("id:fmt-bold").unwrap_or(false));

    // The tale was written to disk under the project directory.
    let tale = project_dir(tmp.path())
        .join("chapters")
        .join("01-第一章")
        .join("01-新しい話.md");
    assert_eq!(std::fs::read_to_string(tale).unwrap(), "保存のテスト");
}
