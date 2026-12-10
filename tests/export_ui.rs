//! Headless UI tests for the export dialog and the extended status bar.
//!
//! The file dialogs are answered with `on_pick_save_path`; the exported ZIPs
//! are opened again to check their entries and the ruby conversion.

use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use nsh_core::time::Clock;
use nsh_core::{Points, Size};
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

const PROJECT: &str = "書き出し作品";
const CHAPTER_TITLE: &str = "第一章";
const CHAPTER_DIR: &str = "01-第一章";
const TALE_FILE: &str = "01-新しい話";
const BODY: &str = "これは{漢字|かんじ}の本文です。\n";

fn start(data_dir: &Path) -> Headless {
    let mut config = EngineConfig::new(Root::of::<chronicle::App>());
    config.data_dir = Some(data_dir.to_path_buf());
    // Desktop window; the app lays out a sidebar, editor and status bar.
    config.viewport = Size::new(Points(1200.0), Points(800.0));
    // A manual clock so autosave timers advance deterministically with
    // `run_for` (the same pattern as `tests/editor.rs`).
    config.clock = Clock::manual(SystemTime::UNIX_EPOCH);
    Headless::start(config).unwrap()
}

/// Creates a project with one chapter and one saved tale.
fn setup_project(app: &mut Headless) {
    app.wait_for("id:welcome").unwrap();
    app.type_text("id:new-project-name", PROJECT).unwrap();
    app.press("id:create-project").unwrap();
    app.wait_for("text:章を追加").unwrap();
    app.type_text("id:new-chapter-title", CHAPTER_TITLE).unwrap();
    app.press("id:add-chapter").unwrap();
    app.wait_for("text:第一章").unwrap();
    app.press("id:add-tale-01-第一章").unwrap();
    app.wait_for("id:editor").unwrap();
    app.type_text("id:editor", BODY).unwrap();
    // Let the three-second autosave write the tale to disk (auto save is on by
    // default). Exports read the tale files from disk.
    app.run_for(Duration::from_secs(4)).unwrap();
    app.wait_for("text:保存済み").unwrap();
}

/// Opens the export dialog. The toolbar's `open-export` button belongs to a
/// parallel task; the status bar also binds `mod+shift+e` to the dialog.
fn open_export(app: &mut Headless) {
    if app.screen().matches("id:open-export").unwrap_or(false) {
        app.press("id:open-export").unwrap();
    } else {
        app.press_key("mod+shift+e").unwrap();
    }
    app.wait_for("id:export-dialog").unwrap();
}

fn read_entry(zip_path: &Path, name: &str) -> String {
    let file = File::open(zip_path).unwrap();
    let mut archive = zip::ZipArchive::new(file).unwrap();
    let mut entry = archive.by_name(name).unwrap();
    let mut content = String::new();
    entry.read_to_string(&mut content).unwrap();
    content
}

fn entry_names(zip_path: &Path) -> Vec<String> {
    let file = File::open(zip_path).unwrap();
    let mut archive = zip::ZipArchive::new(file).unwrap();
    (0..archive.len())
        .map(|i| archive.by_index(i).unwrap().name().to_string())
        .collect()
}

fn output_path(tmp: &Path, name: &str) -> PathBuf {
    tmp.join("out").join(name)
}

#[test]
fn export_project_zip_from_the_dialog() {
    let tmp = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(tmp.path().join("out")).unwrap();
    let mut app = start(tmp.path());
    setup_project(&mut app);

    let out = output_path(tmp.path(), "backup.zip");
    open_export(&mut app);
    assert!(app.screen().shows("プロジェクト丸ごと (ZIP)"));
    app.on_pick_save_path(Some(out.clone())).unwrap();
    app.press("id:export-project").unwrap();
    app.wait_for_gone("id:export-dialog", Duration::from_secs(5))
        .unwrap();

    let names = entry_names(&out);
    assert!(
        names.iter().any(|n| n == "chronicle.json"),
        "names: {names:?}"
    );
    assert!(
        names
            .iter()
            .any(|n| n == &format!("chapters/{CHAPTER_DIR}/{TALE_FILE}.md")),
        "names: {names:?}"
    );
    assert_eq!(
        read_entry(&out, &format!("chapters/{CHAPTER_DIR}/{TALE_FILE}.md")),
        BODY
    );

    let manifest: serde_json::Value =
        serde_json::from_str(&read_entry(&out, "chronicle.json")).unwrap();
    assert_eq!(manifest["name"], PROJECT);
}

#[test]
fn export_site_zip_from_the_dialog() {
    let tmp = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(tmp.path().join("out")).unwrap();
    let mut app = start(tmp.path());
    setup_project(&mut app);

    let out = output_path(tmp.path(), "site.zip");
    open_export(&mut app);
    app.on_pick_save_path(Some(out.clone())).unwrap();
    app.press("id:export-site").unwrap();
    app.wait_for_gone("id:export-dialog", Duration::from_secs(5))
        .unwrap();

    let names = entry_names(&out);
    assert!(names.iter().any(|n| n == "index.html"), "names: {names:?}");
    assert!(
        names
            .iter()
            .any(|n| n == &format!("{CHAPTER_DIR}-{TALE_FILE}.html")),
        "names: {names:?}"
    );
    let index = read_entry(&out, "index.html");
    assert!(index.contains(PROJECT));
    assert!(index.contains(CHAPTER_TITLE));
    // The table of contents links the tale; the body lives on its page.
    let page = read_entry(&out, &format!("{CHAPTER_DIR}-{TALE_FILE}.html"));
    assert!(page.contains("本文です"));
}

#[test]
fn manuscript_split_offers_txt_and_html() {
    let tmp = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(tmp.path().join("out")).unwrap();
    let mut app = start(tmp.path());
    setup_project(&mut app);

    open_export(&mut app);
    app.press("id:export-manuscript").unwrap();
    app.wait_for("id:export-manuscript-txt").unwrap();
    app.wait_for("id:export-manuscript-html").unwrap();

    // Text: the story body is written verbatim, ruby braces included.
    let txt = output_path(tmp.path(), "manuscript.zip");
    app.on_pick_save_path(Some(txt.clone())).unwrap();
    app.press("id:export-manuscript-txt").unwrap();
    app.wait_for_gone("id:export-dialog", Duration::from_secs(5))
        .unwrap();
    assert_eq!(
        read_entry(&txt, &format!("{CHAPTER_DIR}/{TALE_FILE}.txt")),
        BODY
    );

    // HTML: a full document is generated.
    open_export(&mut app);
    app.press("id:export-manuscript").unwrap();
    app.wait_for("id:export-manuscript-html").unwrap();
    let html = output_path(tmp.path(), "manuscript_html.zip");
    app.on_pick_save_path(Some(html.clone())).unwrap();
    app.press("id:export-manuscript-html").unwrap();
    app.wait_for_gone("id:export-dialog", Duration::from_secs(5))
        .unwrap();
    let page = read_entry(&html, &format!("{CHAPTER_DIR}/{TALE_FILE}.html"));
    assert!(page.starts_with("<!DOCTYPE html>"), "page: {page}");
    assert!(page.contains("本文です"));
}

#[test]
fn platform_exports_convert_ruby_per_site() {
    let tmp = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(tmp.path().join("out")).unwrap();
    let mut app = start(tmp.path());
    setup_project(&mut app);

    // (button, file name, expected ruby)
    let cases = [
        (
            "export-narou",
            "narou.zip",
            "これは｜漢字《かんじ》の本文です。\n",
        ),
        (
            "export-kakuyomu",
            "kakuyomu.zip",
            "これは漢字《かんじ》の本文です。\n",
        ),
        (
            "export-hameln",
            "hameln.zip",
            "これは|漢字《かんじ》の本文です。\n",
        ),
    ];

    for (button, file_name, expected) in cases {
        open_export(&mut app);
        app.press("id:export-platform").unwrap();
        app.wait_for(button).unwrap();

        let out = output_path(tmp.path(), file_name);
        app.on_pick_save_path(Some(out.clone())).unwrap();
        app.press(button).unwrap();
        app.wait_for_gone("id:export-dialog", Duration::from_secs(5))
            .unwrap();

        let text = read_entry(&out, &format!("{CHAPTER_DIR}/{TALE_FILE}.txt"));
        assert_eq!(text, expected, "{button}");
    }
}

#[test]
fn cancelling_the_save_dialog_writes_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(tmp.path().join("out")).unwrap();
    let mut app = start(tmp.path());
    setup_project(&mut app);

    let out = output_path(tmp.path(), "cancelled.zip");
    open_export(&mut app);
    app.on_pick_save_path(None).unwrap();
    app.press("id:export-project").unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();

    assert!(!out.exists(), "cancelled export wrote {out:?}");
    // The dialog stays open so another format can be chosen.
    assert!(app.screen().matches("id:export-dialog").unwrap());

    app.press("id:export-cancel").unwrap();
    app.wait_for_gone("id:export-dialog", Duration::from_secs(5))
        .unwrap();
}

#[test]
fn escape_closes_the_export_dialog() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start(tmp.path());
    setup_project(&mut app);

    open_export(&mut app);
    app.press_key("escape").unwrap();
    app.wait_for_gone("id:export-dialog", Duration::from_secs(5))
        .unwrap();
}

#[test]
fn a_failed_export_shows_an_error_and_keeps_the_dialog() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start(tmp.path());
    setup_project(&mut app);

    // The parent directory does not exist, so creating the ZIP fails.
    let out = tmp.path().join("missing-dir").join("backup.zip");
    open_export(&mut app);
    app.on_pick_save_path(Some(out)).unwrap();
    app.press("id:export-project").unwrap();

    app.wait_for("id:export-error").unwrap();
    assert!(
        app.screen()
            .texts()
            .iter()
            .any(|text| text.contains("エクスポートエラー"))
    );
    assert!(app.screen().matches("id:export-dialog").unwrap());
}

#[test]
fn status_bar_shows_document_stats() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start(tmp.path());
    setup_project(&mut app);

    app.wait_for("text:第一章 / 新しい話").unwrap();
    let expected = BODY.chars().filter(|c| !c.is_whitespace()).count();
    app.wait_for(format!("text:文字数: {expected}").as_str())
        .unwrap();
    assert!(app.screen().shows("保存済み"));
    assert!(app.screen().shows("自動保存 ON"));
    assert!(app.screen().shows("フォントサイズ: 16px"));
    assert!(app.screen().shows(&format!("読了時間: 約{}分", expected.div_ceil(400))));
}

#[test]
fn status_bar_shows_zero_characters_without_an_open_document() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start(tmp.path());
    app.wait_for("id:welcome").unwrap();
    app.type_text("id:new-project-name", PROJECT).unwrap();
    app.press("id:create-project").unwrap();
    app.wait_for("text:章を追加").unwrap();

    // The project is open but no document is selected: the count is 0.
    app.wait_for("text:文字数: 0").unwrap();
}
