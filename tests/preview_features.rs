//! Headless UI tests for the preview features added on top of the basic
//! Markdown preview: the renderer's ruby syntax and the absence of raw
//! Markdown markers.
//!
//! Paragraph indentation and the vertical column split are pure functions
//! covered by unit tests in `src/ui/preview.rs`; the vertical mode is chosen
//! through project settings, which a headless test cannot reach (the state
//! API needs the engine's ambient scope), so its rendering as a whole is
//! left to the end-to-end task. The column split itself is unit tested.

use std::path::Path;

use nsh_core::prelude::{px, size};
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

/// Starts the app with its data directory inside `data_dir`, at a desktop
/// window size so the editor and preview both have room.
fn start(data_dir: &Path) -> Headless {
    let mut config = EngineConfig::new(Root::of::<chronicle::App>());
    config.data_dir = Some(data_dir.to_path_buf());
    config.viewport = size(px(1280.0), px(800.0));
    Headless::start(config).unwrap()
}

/// Creates a project, a chapter and one tale, leaving the tale open.
fn setup_tale(app: &mut Headless) {
    app.wait_for("id:welcome").unwrap();
    app.type_text("id:new-project-name", "プレビュー作品")
        .unwrap();
    app.press("id:create-project").unwrap();
    app.wait_for("text:章を追加").unwrap();
    app.type_text("id:new-chapter-title", "第一章").unwrap();
    app.press("id:add-chapter").unwrap();
    app.wait_for("text:第一章").unwrap();
    app.press("id:add-tale-01-第一章").unwrap();
    app.wait_for("id:editor").unwrap();
}

#[test]
fn preview_renders_heading_and_ruby_without_raw_markup() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start(tmp.path());
    setup_tale(&mut app);

    app.type_text("id:editor", "# 第一章\n\nこれは{漢字|かんじ}のテストです。")
        .unwrap();

    app.press("id:toggle-preview").unwrap();
    app.wait_for("id:preview").unwrap();
    app.wait_for("text:第一章").unwrap();

    let texts = app.screen().texts().join("\n");
    assert!(texts.contains("第一章"), "preview texts: {texts}");
    // The ruby base and its reading both appear.
    assert!(texts.contains("漢字"), "preview texts: {texts}");
    assert!(texts.contains("かんじ"), "preview texts: {texts}");
    // Neither the custom ruby source nor the Markdown heading marker leaks.
    assert!(!texts.contains("{漢字|かんじ}"), "preview texts: {texts}");
    assert!(!texts.contains("# 第一章"), "preview texts: {texts}");
}

#[test]
fn preview_empty_state_is_kept_without_a_document() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start(tmp.path());

    // A project without a selected document shows the empty hint.
    app.wait_for("id:welcome").unwrap();
    app.type_text("id:new-project-name", "プレビュー作品")
        .unwrap();
    app.press("id:create-project").unwrap();
    app.wait_for("text:章を追加").unwrap();

    app.press("id:toggle-preview").unwrap();
    app.wait_for("id:preview-empty").unwrap();
    assert!(!app.screen().matches("id:preview-scroll").unwrap_or(false));
}
