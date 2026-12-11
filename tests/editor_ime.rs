//! Headless tests for the IME guard (port gap E16): while an input method is
//! composing, formatting — from the toolbar or `mod+b`/`mod+i` — must leave
//! the document alone, and the normal behavior must return once the
//! composition ends.
//!
//! `nsh-testing` sends a composition with `compose(selector, text)` (empty
//! text ends it), so the guard is exercised through the real event path
//! rather than the pure `should_skip_format` alone (which `src/ui/editor.rs`
//! also covers in its unit tests).

use std::path::Path;

use nsh_core::geometry::{Points, Size};
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

/// Starts the app on a desktop-sized viewport with its data inside `dir`.
fn start(data_dir: &Path) -> Headless {
    let mut config = EngineConfig::new(Root::of::<chronicle::App>());
    config.data_dir = Some(data_dir.to_path_buf());
    config.viewport = Size::new(Points(1200.0), Points(800.0));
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

#[test]
fn formatting_buttons_are_skipped_while_composing() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start(tmp.path());
    setup_tale(&mut app);

    app.type_text("id:editor", "abc").unwrap();
    app.compose("id:editor", "にほん").unwrap();

    // The toolbar calls `editor::apply` too: the guard there covers it.
    app.press("id:fmt-bold").unwrap();
    assert!(
        !editor_text(&app).contains("**"),
        "bold applied during composition: {:?}",
        editor_text(&app)
    );
    app.press("id:fmt-italic").unwrap();
    assert!(
        !editor_text(&app).contains('*'),
        "italic applied during composition: {:?}",
        editor_text(&app)
    );

    // Once the composition ends, formatting works again.
    app.compose("id:editor", "").unwrap();
    app.press("id:fmt-bold").unwrap();
    assert!(
        editor_text(&app).contains("**太文字**"),
        "bold not applied after composition: {:?}",
        editor_text(&app)
    );
}

#[test]
fn formatting_shortcuts_are_skipped_while_composing() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start(tmp.path());
    setup_tale(&mut app);

    app.type_text("id:editor", "abc").unwrap();
    app.compose("id:editor", "にほん").unwrap();

    app.press_key("mod+b").unwrap();
    assert!(
        !editor_text(&app).contains("**"),
        "mod+b applied during composition: {:?}",
        editor_text(&app)
    );
    app.press_key("mod+i").unwrap();
    assert!(
        !editor_text(&app).contains('*'),
        "mod+i applied during composition: {:?}",
        editor_text(&app)
    );

    // The guard is per composition: ending it restores the shortcuts.
    app.compose("id:editor", "").unwrap();
    app.press_key("mod+b").unwrap();
    assert!(
        editor_text(&app).contains("**太文字**"),
        "mod+b not applied after composition: {:?}",
        editor_text(&app)
    );
}

#[test]
fn composition_does_not_write_the_document_until_committed() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start(tmp.path());
    setup_tale(&mut app);

    app.type_text("id:editor", "abc").unwrap();
    app.compose("id:editor", "にほん").unwrap();

    // The composed text is not the input's text yet; nothing was committed.
    let composing = editor_text(&app);
    assert!(
        composing.starts_with("abc") || composing.is_empty(),
        "composition replaced the document: {composing:?}"
    );

    app.compose("id:editor", "").unwrap();
    assert_eq!(editor_text(&app), "abc", "composition end changed the text");
}
