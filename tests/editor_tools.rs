//! Headless tests for the formatting bar, its shortcuts and undo/redo.

use std::path::Path;
use std::time::{Duration, SystemTime};

use nsh_core::geometry::{Points, Size};
use nsh_core::time::Clock;
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

/// Starts the app on a desktop-sized viewport with its data inside `dir`.
fn start(data_dir: &Path, manual_clock: bool) -> Headless {
    let mut config = EngineConfig::new(Root::of::<chronicle::App>());
    config.data_dir = Some(data_dir.to_path_buf());
    config.viewport = Size::new(Points(1200.0), Points(800.0));
    if manual_clock {
        config.clock = Clock::manual(SystemTime::UNIX_EPOCH);
    }
    Headless::start(config).unwrap()
}

/// Creates a project, a chapter and one tale, leaving the tale open.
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

fn editor_text(app: &Headless) -> String {
    app.screen()
        .input_text("id:editor")
        .unwrap()
        .unwrap_or_default()
        .to_string()
}

fn assert_contains(app: &Headless, needle: &str) {
    let text = editor_text(app);
    assert!(
        text.contains(needle),
        "editor text {text:?} does not contain {needle:?}"
    );
}

#[test]
fn formatting_buttons_insert_markdown() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start(tmp.path(), false);
    setup_tale(&mut app);

    let cases = [
        ("fmt-bold", "**太文字**"),
        ("fmt-italic", "*斜体*"),
        ("fmt-h1", "\n# 見出し\n"),
        ("fmt-h2", "\n## 見出し\n"),
        ("fmt-h3", "\n### 見出し\n"),
        ("fmt-quote", "\n> 引用文\n"),
        ("fmt-bullet", "\n- 箇条書き\n"),
        ("fmt-number", "\n1. 番号付き\n"),
        ("fmt-link", "[リンクテキスト](url)"),
        ("fmt-hr", "\n---\n"),
        ("fmt-ruby", "{漢字|かんじ}"),
    ];

    for (id, expected) in cases {
        // Start from an empty document so the sample text is inserted with
        // no selection (the selected-text paths are covered by the unit
        // tests in `src/ui/formatting_bar.rs`).
        app.clear("id:editor").unwrap();
        app.press(&format!("id:{id}")).unwrap();
        assert_eq!(editor_text(&app), expected, "after {id}");
    }
}

#[test]
fn help_panel_toggles() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start(tmp.path(), false);
    setup_tale(&mut app);

    assert!(!app.screen().matches("id:fmt-help-panel").unwrap());

    app.press("id:fmt-help").unwrap();
    app.wait_for("id:fmt-help-panel").unwrap();
    assert!(
        app.screen().texts().iter().any(|text| text.contains("Ctrl+B")),
        "help texts: {:?}",
        app.screen().texts()
    );

    app.press("id:fmt-help").unwrap();
    app.wait_for_gone("id:fmt-help-panel", Duration::from_secs(2))
        .unwrap();
}

#[test]
fn undo_and_redo_restore_the_text() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start(tmp.path(), true);
    setup_tale(&mut app);

    app.type_text("id:editor", "abc").unwrap();
    // Let the 800 ms history debounce commit the pre-edit snapshot.
    app.run_for(Duration::from_millis(900)).unwrap();

    // Toolbar route (the buttons call the same state API as the keys).
    app.press("id:undo").unwrap();
    assert_eq!(editor_text(&app), "", "undo should restore the empty text");

    app.press("id:redo").unwrap();
    assert_eq!(editor_text(&app), "abc", "redo should restore the edit");

    // Keyboard route: the original application's shortcuts.
    app.press("id:undo").unwrap();
    assert_eq!(editor_text(&app), "");
    app.press_key("mod+y").unwrap();
    assert_eq!(editor_text(&app), "abc", "mod+y should redo");

    app.press_key("mod+z").unwrap();
    assert_eq!(editor_text(&app), "", "mod+z should undo");

    app.press_key("mod+shift+z").unwrap();
    assert_eq!(editor_text(&app), "abc", "mod+shift+z should redo");
}

#[test]
fn mod_b_and_mod_i_apply_formatting() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start(tmp.path(), false);
    setup_tale(&mut app);

    app.type_text("id:editor", "abc").unwrap();

    app.press_key("mod+b").unwrap();
    assert_contains(&app, "**太文字**");

    app.clear("id:editor").unwrap();
    app.press_key("mod+i").unwrap();
    assert_contains(&app, "*斜体*");
}
