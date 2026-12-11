//! Safe-area and software-keyboard insets of the phone layout.
//!
//! `EngineConfig::environment` carries the surface's safe area and keyboard
//! height, so the headless engine can reproduce a notched phone and a shown
//! keyboard; the layout nodes then say where the nav bar and the editor page
//! landed.

use std::path::Path;

use nsh_core::geometry::Edges;
use nsh_core::platform::Environment;
use nsh_core::{Points, Size};
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

const WIDTH: f32 = 390.0;
const HEIGHT: f32 = 844.0;
const SAFE_TOP: f32 = 47.0;
const SAFE_BOTTOM: f32 = 34.0;
const SAFE_SIDE: f32 = 20.0;
const KEYBOARD: f32 = 300.0;
const NAV_ROW: f32 = 52.0;
/// The nav bar's top border, which its box includes.
const NAV_BORDER: f32 = 1.0;

fn close(left: f32, right: f32) -> bool {
    (left - right).abs() < 0.5
}

fn start(data_dir: &Path, safe_area: Edges<Points>, keyboard: f32) -> Headless {
    let mut config = EngineConfig::new(Root::of::<chronicle::App>());
    config.data_dir = Some(data_dir.to_path_buf());
    config.viewport = Size::new(Points(WIDTH), Points(HEIGHT));
    config.environment = Environment {
        safe_area,
        keyboard_height: Points(keyboard),
        ..Default::default()
    };
    Headless::start(config).unwrap()
}

fn open_editor(app: &mut Headless) {
    app.wait_for("id:welcome").unwrap();
    app.type_text("id:new-project-name", "インセット").unwrap();
    app.press("id:create-project").unwrap();
    app.wait_for("id:mobile-nav").unwrap();
    // A tale to edit: the editor shows one once a document is selected.
    app.press("id:mobile-files").unwrap();
    app.wait_for("id:sidebar").unwrap();
    app.type_text("id:new-chapter-title", "第一章").unwrap();
    app.press("id:add-chapter").unwrap();
    app.wait_for("text:第一章").unwrap();
    app.press("id:add-tale-01-第一章").unwrap();
    app.press("id:mobile-editor").unwrap();
    app.wait_for("id:editor").unwrap();
}

/// The bounds of the view with `test_id`: left, top, width, height.
fn rect(app: &Headless, test_id: &str) -> (f32, f32, f32, f32) {
    let node = app
        .screen()
        .layout_nodes()
        .into_iter()
        .find(|node| node.test_id.as_deref() == Some(test_id))
        .unwrap_or_else(|| panic!("no layout node with test id {test_id}"));
    let bounds = node.bounds;
    (
        bounds.origin.x.0,
        bounds.origin.y.0,
        bounds.size.width.0,
        bounds.size.height.0,
    )
}

fn notched() -> Edges<Points> {
    Edges {
        top: Points(SAFE_TOP),
        right: Points(SAFE_SIDE),
        bottom: Points(SAFE_BOTTOM),
        left: Points(SAFE_SIDE),
    }
}

#[test]
fn the_phone_layout_keeps_pages_inside_the_safe_area() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start(tmp.path(), notched(), 0.0);
    open_editor(&mut app);

    // The nav bar: its row keeps the usual height, with the home indicator's
    // inset below it, and the landscape insets at its sides.
    let (nav_x, nav_y, nav_w, nav_h) = rect(&app, "mobile-nav");
    assert!(close(nav_x, SAFE_SIDE), "nav x: {nav_x}");
    assert!(
        close(nav_w, WIDTH - SAFE_SIDE * 2.0),
        "nav width: {nav_w}"
    );
    assert!(
        close(nav_h, NAV_ROW + NAV_BORDER + SAFE_BOTTOM),
        "nav height: {nav_h}"
    );
    assert!(close(nav_y + nav_h, HEIGHT), "nav bottom: {}", nav_y + nav_h);

    // The row of items sits above the home indicator, not under it.
    let (row_x, row_y, row_w, row_h) = rect(&app, "mobile-nav-row");
    assert!(close(row_x, SAFE_SIDE), "row x: {row_x}");
    assert!(close(row_w, WIDTH - SAFE_SIDE * 2.0), "row width: {row_w}");
    assert!(close(row_h, NAV_ROW), "row height: {row_h}");
    assert!(
        close(row_y + row_h, HEIGHT - SAFE_BOTTOM),
        "row bottom: {}",
        row_y + row_h
    );

    // The editor page starts below the notch/status bar, inside the
    // landscape insets, and ends where the nav begins.
    let (page_x, page_y, page_w, page_h) = rect(&app, "mobile-editor-page");
    assert!(close(page_x, SAFE_SIDE), "page x: {page_x}");
    assert!(
        close(page_w, WIDTH - SAFE_SIDE * 2.0),
        "page width: {page_w}"
    );
    assert!(close(page_y, SAFE_TOP), "page y: {page_y}");
    assert!(
        close(page_y + page_h, HEIGHT - nav_h),
        "page bottom: {}",
        page_y + page_h
    );

    // Without a keyboard the document reaches the bottom of its page.
    let (_, editor_y, _, editor_h) = rect(&app, "editor");
    assert!(
        editor_y + editor_h <= page_y + page_h + 0.5,
        "editor bottom without a keyboard: {}",
        editor_y + editor_h
    );

    // The keyboard height is reactive: showing it lifts the document by its
    // height, and hiding it puts the document back.
    app.set_environment("show keyboard", |environment| {
        environment.keyboard_height = Points(KEYBOARD);
    })
    .unwrap();
    let (_, keyboard_y, _, keyboard_h) = rect(&app, "editor");
    let keyboard_bottom = keyboard_y + keyboard_h;
    assert!(
        keyboard_bottom <= page_y + page_h - KEYBOARD + 0.5,
        "editor bottom with a keyboard: {keyboard_bottom}"
    );
    assert!(keyboard_bottom < editor_y + editor_h, "the document moved");

    app.set_environment("hide keyboard", |environment| {
        environment.keyboard_height = Points(0.0);
    })
    .unwrap();
    let (_, restored_y, _, restored_h) = rect(&app, "editor");
    assert!(
        restored_y + restored_h > keyboard_bottom + 0.5,
        "editor bottom after hiding the keyboard: {}",
        restored_y + restored_h
    );
}

#[test]
fn without_insets_the_phone_layout_is_unchanged() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start(tmp.path(), Edges::all(Points(0.0)), 0.0);
    open_editor(&mut app);

    let (nav_x, nav_y, nav_w, nav_h) = rect(&app, "mobile-nav");
    assert!(close(nav_x, 0.0), "nav x: {nav_x}");
    assert!(close(nav_w, WIDTH), "nav width: {nav_w}");
    assert!(close(nav_h, NAV_ROW + NAV_BORDER), "nav height: {nav_h}");
    assert!(close(nav_y, HEIGHT - nav_h), "nav y: {nav_y}");

    let (page_x, page_y, page_w, page_h) = rect(&app, "mobile-editor-page");
    assert!(close(page_x, 0.0), "page x: {page_x}");
    assert!(close(page_w, WIDTH), "page width: {page_w}");
    assert!(close(page_y, 0.0), "page y: {page_y}");
    assert!(close(page_y + page_h, nav_y), "page bottom");
}
