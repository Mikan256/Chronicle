//! Headless UI tests for the preview's caret-driven scroll sync and for the
//! cell-based vertical preview.
//!
//! The offset arithmetic itself is unit tested in `src/ui/preview.rs`
//! (`estimated_content_height`, `sync_offset`, `split_vertical_cells`). Here
//! the app is driven end to end: a document longer than the viewport must make
//! the preview ask to scroll, and the vertical mode must render one cell per
//! character with the ruby beside its base.

use std::path::Path;
use std::time::Duration;

use nsh_core::prelude::{px, size};
use nsh_core::Command;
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
    app.type_text("id:new-project-name", "プレビュー動作").unwrap();
    app.press("id:create-project").unwrap();
    app.wait_for("text:章を追加").unwrap();
    app.type_text("id:new-chapter-title", "第一章").unwrap();
    app.press("id:add-chapter").unwrap();
    app.wait_for("text:第一章").unwrap();
    app.press("id:add-tale-01-第一章").unwrap();
    app.wait_for("id:editor").unwrap();
}

/// Thirty lines, enough to overflow the 800-point preview viewport.
fn long_text() -> String {
    (0..30)
        .map(|line| format!("{line:02}行目の本文です。"))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn caret_at_the_end_scrolls_the_preview() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start(tmp.path());
    setup_tale(&mut app);

    app.press("id:toggle-preview").unwrap();
    app.wait_for("id:preview-scroll").unwrap();

    // Typing leaves the caret at the end of the document, so the effect that
    // follows `caret_ratio` must ask the preview to scroll down.
    app.type_text("id:editor", &long_text()).unwrap();
    app.settle();

    let scrolled = app
        .screen()
        .commands()
        .iter()
        .any(|(_, command)| matches!(command, Command::ScrollTo { y, .. } if y.0 > 0.0));
    assert!(
        scrolled,
        "the preview was never asked to scroll down after typing"
    );
}

#[test]
fn vertical_preview_renders_ruby_cells() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start(tmp.path());
    setup_tale(&mut app);

    app.type_text("id:editor", "# 縦書き\n{漢字|かんじ}の本文")
        .unwrap();
    app.press("id:toggle-preview").unwrap();
    app.wait_for("id:preview").unwrap();

    app.press("id:open-settings").unwrap();
    app.wait_for("id:settings-dialog").unwrap();
    app.press("id:settings-writing-mode-vertical").unwrap();
    app.press("id:settings-save").unwrap();
    app.wait_for_gone("id:settings-dialog", Duration::from_secs(5))
        .unwrap();

    app.wait_for("id:preview-vertical").unwrap();
    // The horizontal body and the vertical body stay exclusive.
    assert!(
        !app.screen().matches("id:preview").unwrap(),
        "the horizontal preview is still mounted in vertical mode"
    );

    let texts = app.screen().texts();
    for expected in ["漢", "字", "かんじ"] {
        assert!(
            texts.iter().any(|text| text.contains(expected)),
            "missing {expected} in vertical preview texts: {texts:?}"
        );
    }
}
