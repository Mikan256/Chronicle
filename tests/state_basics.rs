//! State-level tests driven through the headless UI.
//!
//! Signals live on the engine thread, so the state API cannot be called from
//! a test thread directly. These tests exercise the same paths through the
//! shell (status bar, keyboard shortcuts, settings files on disk), and the
//! pure calculations are covered by unit tests in `src/state.rs`.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use chronicle::fs::settings::{load_global_settings_from, save_global_settings_to};
use chronicle::model::GlobalSettings;
use nsh_core::time::Clock;
use nsh_core::{Points, Size};
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

fn config(data_dir: &Path) -> EngineConfig {
    let mut config = EngineConfig::new(Root::of::<chronicle::App>());
    config.data_dir = Some(data_dir.to_path_buf());
    // The app is a desktop layout: give it a desktop-sized window.
    config.viewport = Size::new(Points(1200.0), Points(800.0));
    config
}

fn start(data_dir: &Path) -> Headless {
    Headless::start(config(data_dir)).unwrap()
}

fn start_manual(data_dir: &Path) -> Headless {
    let mut config = config(data_dir);
    config.clock = Clock::manual(SystemTime::UNIX_EPOCH);
    Headless::start(config).unwrap()
}

fn create_project(app: &mut Headless, name: &str) {
    app.wait_for("id:welcome").unwrap();
    app.type_text("id:new-project-name", name).unwrap();
    app.press("id:create-project").unwrap();
    app.wait_for("text:章を追加").unwrap();
}

fn add_chapter(app: &mut Headless, title: &str) {
    app.type_text("id:new-chapter-title", title).unwrap();
    app.press("id:add-chapter").unwrap();
    app.wait_for(format!("text:{title}").as_str()).unwrap();
}

fn add_tale(app: &mut Headless, chapter: &str) {
    let selector = format!("id:add-tale-01-{chapter}");
    app.press(selector.as_str()).unwrap();
    app.wait_for("id:editor").unwrap();
}

fn project_dir(data_dir: &Path, name: &str) -> PathBuf {
    data_dir.join("projects").join(name)
}

fn tale_path(data_dir: &Path, name: &str) -> PathBuf {
    project_dir(data_dir, name)
        .join("chapters")
        .join("01-第一章")
        .join("01-新しい話.md")
}

fn rewrite_settings(path: &Path, edit: impl FnOnce(&mut serde_json::Value)) {
    let mut value: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    edit(&mut value);
    std::fs::write(path, serde_json::to_string_pretty(&value).unwrap()).unwrap();
}

#[test]
fn settings_are_restored_and_last_project_reopens() {
    let tmp = tempfile::tempdir().unwrap();
    let project = "設定読込作品";

    {
        let mut app = start(tmp.path());
        create_project(&mut app, project);
        add_chapter(&mut app, "第一章");
        add_tale(&mut app, "第一章");
    }

    // Simulate a saved configuration from an earlier run.
    let settings_path = tmp.path().join("settings.json");
    assert!(
        settings_path.is_file(),
        "creating a project records the last path"
    );
    rewrite_settings(&settings_path, |value| {
        value["theme_dark"] = serde_json::Value::Bool(true);
        value["font_size"] = serde_json::Value::from(24);
        value["auto_save"] = serde_json::Value::Bool(false);
        value["sidebar_width"] = serde_json::Value::from(310.0);
    });

    let mut app = start_manual(tmp.path());
    // `initialize()` loaded the settings and auto-opened the last project.
    app.wait_for("text:第一章").unwrap();
    // The colour scheme is a window-level ambient value; the persisted
    // setting is the observable part in a headless test.
    assert!(load_global_settings_from(&settings_path).theme_dark);
    assert!(app.screen().matches("id:sidebar").unwrap_or(false));
    assert!(app.screen().shows(project));

    // Auto save is off: typing and waiting does not touch the file.
    app.press("text:新しい話").unwrap();
    app.wait_for("id:editor").unwrap();
    app.type_text("id:editor", "空白 を 含む 本文").unwrap();
    app.run_for(Duration::from_secs(3)).unwrap();

    let tale = tale_path(tmp.path(), project);
    assert_eq!(std::fs::read_to_string(&tale).unwrap(), "");
    app.wait_for("text:未保存").unwrap();

    // The explicit save still works.
    app.press("id:save").unwrap();
    app.wait_for("text:保存済み").unwrap();
    assert_eq!(
        std::fs::read_to_string(&tale).unwrap(),
        "空白 を 含む 本文"
    );

    // Saving a document did not clobber the global settings.
    let loaded = load_global_settings_from(&settings_path);
    assert!(loaded.theme_dark);
    assert_eq!(loaded.font_size, 24);
    assert!(!loaded.auto_save);
    assert!(loaded.show_sidebar);
    assert_eq!(loaded.sidebar_width, 310.0);
    assert_eq!(
        loaded.last_project_path.as_deref(),
        Some(project_dir(tmp.path(), project).to_str().unwrap())
    );
}

#[test]
fn layout_changes_are_persisted_and_preserve_other_settings() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start(tmp.path());
    create_project(&mut app, "レイアウト作品");
    add_chapter(&mut app, "第一章");
    add_tale(&mut app, "第一章");
    drop(app);

    // Set a value in the settings file, then change the layout via the
    // toolbar; saving the layout must keep the unrelated value.
    let settings_path = tmp.path().join("settings.json");
    rewrite_settings(&settings_path, |value| {
        value["font_family"] = serde_json::Value::from("Yu Mincho");
    });

    let mut app = start(tmp.path());
    app.wait_for("text:新しい話").unwrap();
    app.press("text:新しい話").unwrap();
    app.wait_for("id:editor").unwrap();
    app.type_text("id:editor", "# 見出し").unwrap();
    app.press("id:toggle-preview").unwrap();
    app.wait_for("id:preview").unwrap();

    let saved = load_global_settings_from(&settings_path);
    assert!(saved.preview_visible);
    assert_eq!(saved.font_family, "Yu Mincho");
    assert!(saved.last_project_path.is_some());

    // Restart: the last project auto-opens again.
    drop(app);
    let mut app = start(tmp.path());
    app.wait_for("text:章を追加").unwrap();
    assert!(!app.screen().matches("id:welcome").unwrap_or(true));
}

#[test]
fn char_count_excludes_whitespace_in_the_status_bar() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start(tmp.path());
    create_project(&mut app, "文字数作品");
    add_chapter(&mut app, "第一章");
    add_tale(&mut app, "第一章");

    assert!(app.screen().shows("文字数: 0"));

    app.type_text("id:editor", "あ い\nう\tえ").unwrap();
    app.wait_for("text:文字数: 4").unwrap();
    assert!(app.screen().shows("文字数: 4"));
}

#[test]
fn switching_tabs_clears_the_history() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start_manual(tmp.path());
    create_project(&mut app, "履歴クリア作品");
    add_chapter(&mut app, "第一章");
    add_tale(&mut app, "第一章");

    app.type_text("id:editor", "一つ目の話").unwrap();
    app.run_for(Duration::from_millis(900)).unwrap();

    // A second tale opens a new tab; the switch drops the history.
    app.press("id:add-tale-01-第一章").unwrap();
    app.wait_for("id:tab-1").unwrap();
    app.press("id:tab-0").unwrap();
    app.wait_for("text:文字数: 5").unwrap();

    app.press_key("mod+z").unwrap();
    assert_eq!(
        app.screen().input_text("id:editor").unwrap(),
        Some("一つ目の話")
    );
}

#[test]
fn settings_file_round_trips_and_fills_new_layout_defaults() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("settings.json");

    let mut settings = GlobalSettings::default();
    settings.theme_dark = true;
    settings.font_size = 20;
    settings.show_sidebar = false;
    settings.preview_size = 420.0;
    save_global_settings_to(&path, &settings).unwrap();

    let loaded = load_global_settings_from(&path);
    assert!(loaded.theme_dark);
    assert_eq!(loaded.font_size, 20);
    assert!(!loaded.show_sidebar);
    assert_eq!(loaded.preview_size, 420.0);

    // Files written before the layout fields existed still deserialize with
    // the documented defaults.
    std::fs::write(
        &path,
        r#"{
            "theme_dark": false,
            "font_size": 16,
            "auto_save": true,
            "font_family": "Noto Sans JP",
            "line_height": 2.0,
            "max_width": 800
        }"#,
    )
    .unwrap();
    let legacy = load_global_settings_from(&path);
    assert!(legacy.show_sidebar);
    assert!(legacy.show_editor);
    assert!(legacy.preview_visible);
    assert_eq!(legacy.sidebar_width, 240.0);
    assert_eq!(legacy.preview_size, 360.0);
    assert!(legacy.last_project_path.is_none());
}
