//! Smoke test: welcome → project → chapter → tale, with real files on disk.

use std::path::PathBuf;
use std::time::Duration;

use nsh_core::{Points, Size};
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

/// Starts the app with its data directory inside `dir`.
fn start(data_dir: &std::path::Path) -> Headless {
    let mut config = EngineConfig::new(Root::of::<chronicle::App>());
    config.data_dir = Some(data_dir.to_path_buf());
    config.viewport = Size::new(Points(1200.0), Points(800.0));
    Headless::start(config).unwrap()
}

fn project_dir(data_dir: &std::path::Path) -> PathBuf {
    data_dir.join("projects").join("テスト作品")
}

#[test]
fn creates_project_chapter_and_tale() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start(tmp.path());
    let gone = Duration::from_secs(5);

    // Welcome screen.
    app.wait_for("id:welcome").unwrap();
    assert!(app.screen().shows("Chronicle"));
    assert!(app.screen().shows("作成"));
    // A blank name cannot be submitted.
    assert!(!app.screen().enabled("id:create-project").unwrap());

    // Create the project.
    app.type_text("id:new-project-name", "テスト作品").unwrap();
    assert!(app.screen().enabled("id:create-project").unwrap());
    app.press("id:create-project").unwrap();

    app.wait_for_gone("id:welcome", gone).unwrap();
    app.wait_for("text:テスト作品").unwrap();
    app.wait_for("text:章を追加").unwrap();

    // Add a chapter.
    app.type_text("id:new-chapter-title", "第一章").unwrap();
    app.press("id:add-chapter").unwrap();
    app.wait_for("text:第一章").unwrap();

    // Add a tale to that chapter; it opens as a tab.
    app.press("id:add-tale-01-第一章").unwrap();
    app.wait_for("text:新しい話").unwrap();
    app.wait_for("id:tab-0").unwrap();
    assert_eq!(app.screen().count("id:tabs").unwrap(), 1);

    // The manifest and the chapter file exist on disk.
    let root = project_dir(tmp.path());
    let manifest = root.join("chronicle.json");
    assert!(manifest.is_file(), "missing manifest at {manifest:?}");
    let json = std::fs::read_to_string(&manifest).unwrap();
    assert!(json.contains("テスト作品"), "manifest: {json}");

    let tale = root
        .join("chapters")
        .join("01-第一章")
        .join("01-新しい話.md");
    assert!(tale.is_file(), "missing tale file at {tale:?}");
    assert_eq!(std::fs::read_to_string(&tale).unwrap(), "");
}

#[test]
fn reopens_an_existing_project() {
    let tmp = tempfile::tempdir().unwrap();

    {
        let mut app = start(tmp.path());
        app.wait_for("id:welcome").unwrap();
        app.type_text("id:new-project-name", "テスト作品").unwrap();
        app.press("id:create-project").unwrap();
        app.wait_for("text:章を追加").unwrap();
        app.press("id:close-project").unwrap();
        app.wait_for("id:welcome").unwrap();
    }

    let mut app = start(tmp.path());
    app.wait_for("id:project-0").unwrap();
    assert!(app.screen().shows("テスト作品"));
    app.press("id:project-0").unwrap();
    app.wait_for("text:章を追加").unwrap();
}
