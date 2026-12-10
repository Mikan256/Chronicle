//! Headless tests for the settings dialog, the toolbar and the writing
//! statistics it shows.
//!
//! Each test owns its data directory; the app's settings are stored at
//! `<data_dir>/settings.json` and the project's at `<project>/chronicle.json`.

use std::path::{Path, PathBuf};
use std::time::Duration;

use nsh_core::prelude::*;
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

const PROJECT: &str = "設定作品";
const CHAPTER_DIR: &str = "01-第一章";

fn start(data_dir: &Path) -> Headless {
    let mut config = EngineConfig::new(Root::of::<chronicle::App>());
    config.data_dir = Some(data_dir.to_path_buf());
    // The default headless viewport is a phone; the workspace is a desktop.
    config.viewport = size(px(1440.0), px(900.0));
    Headless::start(config).unwrap()
}

fn project_root(data_dir: &Path) -> PathBuf {
    data_dir.join("projects").join(PROJECT)
}

fn settings_path(data_dir: &Path) -> PathBuf {
    data_dir.join("settings.json")
}

fn read_json(path: &Path) -> serde_json::Value {
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|error| panic!("cannot read {path:?}: {error}"));
    serde_json::from_str(&text)
        .unwrap_or_else(|error| panic!("invalid JSON in {path:?}: {error}\n{text}"))
}

/// Creates [`PROJECT`] through the welcome screen.
fn create_project(app: &mut Headless) {
    app.wait_for("id:welcome").unwrap();
    app.type_text("id:new-project-name", PROJECT).unwrap();
    app.press("id:create-project").unwrap();
    app.wait_for("text:章を追加").unwrap();
}

/// Creates the project, a chapter and one tale, leaving the tale open.
fn setup_tale(app: &mut Headless) {
    create_project(app);
    app.type_text("id:new-chapter-title", "第一章").unwrap();
    app.press("id:add-chapter").unwrap();
    app.wait_for("text:第一章").unwrap();
    app.press(&format!("id:add-tale-{CHAPTER_DIR}")).unwrap();
    app.wait_for("id:editor").unwrap();
}

#[test]
fn settings_round_trip_persists_global_and_project_values() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start(tmp.path());
    setup_tale(&mut app);

    app.press("id:open-settings").unwrap();
    app.wait_for("id:settings-dialog").unwrap();

    // 作品情報
    app.clear("id:settings-name").unwrap();
    app.type_text("id:settings-name", "改名作品").unwrap();
    app.clear("id:settings-author").unwrap();
    app.type_text("id:settings-author", "作者名").unwrap();
    app.clear("id:settings-description").unwrap();
    app.type_text("id:settings-description", "作品の説明").unwrap();

    // 執筆目標
    app.clear("id:settings-goal").unwrap();
    app.type_text("id:settings-goal", "100").unwrap();

    // エディタ
    app.press("id:settings-font-family-noto-serif-jp").unwrap();
    app.clear("id:settings-font-size").unwrap();
    app.type_text("id:settings-font-size", "20").unwrap();
    app.clear("id:settings-line-height").unwrap();
    app.type_text("id:settings-line-height", "2.5").unwrap();
    app.clear("id:settings-max-width").unwrap();
    app.type_text("id:settings-max-width", "900").unwrap();

    // 表示
    app.press("id:settings-writing-mode-vertical").unwrap();
    app.press("id:settings-indent").unwrap();
    app.press("id:settings-preview-position-bottom").unwrap();
    app.press("id:settings-sidebar-position-right").unwrap();
    app.press("id:settings-auto-save").unwrap();

    assert!(app.screen().matches("id:settings-delete-project").unwrap());

    app.press("id:settings-save").unwrap();
    app.wait_for_gone("id:settings-dialog", Duration::from_secs(5))
        .unwrap();
    app.wait_for("id:toast").unwrap();
    assert!(app.screen().shows("設定を保存しました"));

    let settings = read_json(&settings_path(tmp.path()));
    assert_eq!(settings["font_size"], 20);
    assert_eq!(settings["font_family"], "Noto Serif JP");
    assert_eq!(settings["line_height"], 2.5);
    assert_eq!(settings["max_width"], 900);
    assert_eq!(settings["auto_save"], false);
    assert!(
        settings["last_project_path"].is_string(),
        "the last project path must be preserved: {settings}"
    );

    let manifest = read_json(&project_root(tmp.path()).join("chronicle.json"));
    assert_eq!(manifest["name"], "改名作品");
    assert_eq!(manifest["settings"]["author"], "作者名");
    assert_eq!(manifest["settings"]["description"], "作品の説明");
    assert_eq!(manifest["settings"]["daily_goal"], 100);
    assert_eq!(manifest["settings"]["writing_mode"], "Vertical");
    assert_eq!(manifest["settings"]["preview_position"], "Bottom");
    assert_eq!(manifest["settings"]["sidebar_position"], "Right");
    // The default is true; pressing the toggle once turns indentation off.
    assert_eq!(manifest["settings"]["indent_paragraphs"], false);

    // Reopening shows the saved values.
    app.press("id:open-settings").unwrap();
    app.wait_for("id:settings-dialog").unwrap();
    assert_eq!(
        app.screen().input_text("id:settings-font-size").unwrap(),
        Some("20")
    );
    assert_eq!(
        app.screen().input_text("id:settings-line-height").unwrap(),
        Some("2.5")
    );
    assert_eq!(
        app.screen().input_text("id:settings-max-width").unwrap(),
        Some("900")
    );
    assert_eq!(
        app.screen().input_text("id:settings-goal").unwrap(),
        Some("100")
    );
    assert_eq!(
        app.screen().input_text("id:settings-name").unwrap(),
        Some("改名作品")
    );
    app.press("id:settings-cancel").unwrap();
    app.wait_for_gone("id:settings-dialog", Duration::from_secs(5))
        .unwrap();
}

#[test]
fn cancelling_the_settings_dialog_discards_the_changes() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start(tmp.path());
    create_project(&mut app);

    app.press("id:open-settings").unwrap();
    app.wait_for("id:settings-dialog").unwrap();
    app.clear("id:settings-font-size").unwrap();
    app.type_text("id:settings-font-size", "24").unwrap();
    app.clear("id:settings-name").unwrap();
    app.type_text("id:settings-name", "破棄された作品").unwrap();
    app.press("id:settings-cancel").unwrap();
    app.wait_for_gone("id:settings-dialog", Duration::from_secs(5))
        .unwrap();

    // Nothing was persisted.
    if settings_path(tmp.path()).is_file() {
        let settings = read_json(&settings_path(tmp.path()));
        assert_ne!(settings["font_size"], 24);
    }
    let manifest = read_json(&project_root(tmp.path()).join("chronicle.json"));
    assert_eq!(manifest["name"], PROJECT);

    // Reopening starts from the saved (default) values again.
    app.press("id:open-settings").unwrap();
    app.wait_for("id:settings-dialog").unwrap();
    assert_eq!(
        app.screen().input_text("id:settings-font-size").unwrap(),
        Some("16")
    );
    assert_eq!(
        app.screen().input_text("id:settings-name").unwrap(),
        Some(PROJECT)
    );
    app.press("id:settings-cancel").unwrap();
}

#[test]
fn dark_mode_toggle_updates_the_persisted_theme() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start(tmp.path());
    create_project(&mut app);

    app.press("id:toggle-dark").unwrap();
    let settings = read_json(&settings_path(tmp.path()));
    assert_eq!(settings["theme_dark"], true);

    app.press("id:toggle-dark").unwrap();
    let settings = read_json(&settings_path(tmp.path()));
    assert_eq!(settings["theme_dark"], false);
}

#[test]
fn toolbar_toggles_the_panels_and_focus_mode() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start(tmp.path());
    setup_tale(&mut app);

    // Sidebar.
    assert!(app.screen().matches("id:sidebar").unwrap());
    app.press("id:toggle-sidebar").unwrap();
    app.wait_for_gone("id:sidebar", Duration::from_secs(5)).unwrap();
    app.press("id:toggle-sidebar").unwrap();
    app.wait_for("id:sidebar").unwrap();

    // Editor.
    assert!(app.screen().matches("id:editor").unwrap());
    app.press("id:toggle-editor").unwrap();
    app.wait_for_gone("id:editor", Duration::from_secs(5)).unwrap();
    app.press("id:toggle-editor").unwrap();
    app.wait_for("id:editor").unwrap();

    // Preview.
    assert!(!app.screen().matches("id:preview").unwrap());
    app.press("id:toggle-preview").unwrap();
    app.wait_for("id:preview").unwrap();
    app.press("id:toggle-preview").unwrap();
    app.wait_for_gone("id:preview", Duration::from_secs(5)).unwrap();

    // Focus mode hides the sidebar (and the preview, already hidden).
    app.press("id:toggle-focus").unwrap();
    app.wait_for_gone("id:sidebar", Duration::from_secs(5)).unwrap();
    app.press("id:toggle-focus").unwrap();
    app.wait_for("id:sidebar").unwrap();
}

#[test]
fn toolbar_shows_version_and_font_controls() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start(tmp.path());
    create_project(&mut app);

    app.wait_for("id:version-label").unwrap();
    assert!(app
        .screen()
        .shows(&format!("Chronicle v{}", env!("CARGO_PKG_VERSION"))));

    app.press("id:font-increase").unwrap();
    let settings = read_json(&settings_path(tmp.path()));
    assert_eq!(settings["font_size"], 17);

    app.press("id:font-decrease").unwrap();
    let settings = read_json(&settings_path(tmp.path()));
    assert_eq!(settings["font_size"], 16);
}

#[test]
fn statistics_follow_the_typed_text_and_the_daily_goal() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start(tmp.path());
    setup_tale(&mut app);

    // A goal of 100 characters keeps the percentages small and exact.
    app.press("id:open-settings").unwrap();
    app.wait_for("id:settings-dialog").unwrap();
    app.clear("id:settings-goal").unwrap();
    app.type_text("id:settings-goal", "100").unwrap();
    app.press("id:settings-save").unwrap();
    app.wait_for_gone("id:settings-dialog", Duration::from_secs(5))
        .unwrap();

    app.type_text("id:editor", "あああああ").unwrap();
    app.wait_for("text:今日 5字").unwrap();
    app.wait_for("text:目標 5%").unwrap();
    app.wait_for("text:読了 1分").unwrap();

    // 400 non-whitespace characters make one minute and 100% of the goal.
    app.type_text("id:editor", &"い".repeat(395)).unwrap();
    app.wait_for("text:今日 400字").unwrap();
    app.wait_for("text:目標 100%").unwrap();
    app.wait_for("text:読了 1分").unwrap();

    // One more character starts a second minute.
    app.type_text("id:editor", "う").unwrap();
    app.wait_for("text:読了 2分").unwrap();
}
