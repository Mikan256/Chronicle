//! Sidebar / dialog management flows through the headless UI.
//!
//! Each test owns its data directory. The assertions check both what the user
//! sees (dialogs, tabs, sidebar) and the real files on disk.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;

use nsh_core::prelude::*;
use nsh_engine::{EngineConfig, Root};
use nsh_testing::Headless;

const PROJECT: &str = "管理作品";

fn start(data_dir: &Path) -> Headless {
    let mut config = EngineConfig::new(Root::of::<chronicle::App>());
    config.data_dir = Some(data_dir.to_path_buf());
    config.viewport = Size::new(px(1440.0), px(1000.0));
    Headless::start(config).unwrap()
}

fn project_dir(data_dir: &Path, name: &str) -> PathBuf {
    data_dir.join("projects").join(name)
}

fn create_project(app: &mut Headless, name: &str) {
    app.wait_for("id:welcome").unwrap();
    app.type_text("id:new-project-name", name).unwrap();
    app.press("id:create-project").unwrap();
    app.wait_for("text:章を追加").unwrap();
}

fn add_chapter(app: &mut Headless, title: &str, dir: &str) {
    app.type_text("id:new-chapter-title", title).unwrap();
    app.press("id:add-chapter").unwrap();
    app.wait_for(&format!("id:add-tale-{dir}")).unwrap();
}

fn add_tale(app: &mut Headless, chapter_dir: &str) {
    app.press(&format!("id:add-tale-{chapter_dir}")).unwrap();
    app.wait_for("id:editor").unwrap();
}

/// The single `.md` file in `dir` (or `None`).
fn only_md(dir: &Path) -> Option<String> {
    let entries = std::fs::read_dir(dir).ok()?;
    let mut found = None;
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.ends_with(".md") {
            if found.is_some() {
                return None;
            }
            found = Some(name);
        }
    }
    found
}

fn manifest(data_dir: &Path, name: &str) -> String {
    std::fs::read_to_string(project_dir(data_dir, name).join("chronicle.json")).unwrap()
}

#[test]
fn sidebar_stretches_to_the_window_height() {
    // The chapter/tale tree lives in a scroll area that only has a height
    // when the sidebar itself fills the window; a content-sized sidebar
    // leaves the list at 0px tall and hidden behind the main column.
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start(tmp.path());
    create_project(&mut app, PROJECT);

    let sidebar = app
        .screen()
        .layout_nodes()
        .into_iter()
        .find(|node| node.test_id.as_deref() == Some("sidebar"))
        .expect("sidebar laid out");
    assert_eq!(sidebar.bounds.size.height.0, 1000.0, "sidebar height");
}

#[test]
fn renames_chapter_tale_and_material_on_disk() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start(tmp.path());
    create_project(&mut app, PROJECT);
    add_chapter(&mut app, "第一章", "01-第一章");

    // ── Rename the chapter through the ✎ dialog ──
    app.press("id:rename-chapter-01-第一章").unwrap();
    app.wait_for("id:rename-dialog").unwrap();
    app.clear("id:rename-input").unwrap();
    app.type_text("id:rename-input", "序章").unwrap();
    app.press("id:rename-ok").unwrap();
    app.wait_for_gone("id:rename-dialog", Duration::from_secs(5)).unwrap();

    let chapters = project_dir(tmp.path(), PROJECT).join("chapters");
    assert!(!chapters.join("01-第一章").exists());
    assert!(chapters.join("01-序章").is_dir());
    assert!(manifest(tmp.path(), PROJECT).contains("序章"));

    // The renamed chapter is the live tree, so its tale button follows.
    add_tale(&mut app, "01-序章");
    let tale_dir = chapters.join("01-序章");
    let old_tale = only_md(&tale_dir).expect("tale file");
    assert!(old_tale.contains("新しい話"));

    // ── Rename the tale ──
    app.press(&format!("id:rename-tale-01-序章-{old_tale}"))
        .unwrap();
    app.wait_for("id:rename-dialog").unwrap();
    app.clear("id:rename-input").unwrap();
    app.type_text("id:rename-input", "第一話").unwrap();
    app.press("id:rename-ok").unwrap();
    app.wait_for_gone("id:rename-dialog", Duration::from_secs(5)).unwrap();

    assert!(!tale_dir.join(&old_tale).exists());
    let new_tale = only_md(&tale_dir).expect("renamed tale file");
    assert!(tale_dir.join(&new_tale).is_file());
    assert!(manifest(tmp.path(), PROJECT).contains("第一話"));

    // ── Rename the material ──
    app.press("id:add-material").unwrap();
    app.wait_for("id:editor").unwrap();
    let materials = project_dir(tmp.path(), PROJECT).join("materials");
    let old_material = only_md(&materials).expect("material file");
    assert!(old_material.contains("新しい資料"));

    app.press(&format!("id:rename-material-{old_material}"))
        .unwrap();
    app.wait_for("id:rename-dialog").unwrap();
    app.clear("id:rename-input").unwrap();
    app.type_text("id:rename-input", "人物設定").unwrap();
    app.press("id:rename-ok").unwrap();
    app.wait_for_gone("id:rename-dialog", Duration::from_secs(5)).unwrap();

    assert!(!materials.join(&old_material).exists());
    assert!(materials.join("人物設定.md").is_file());
    assert!(manifest(tmp.path(), PROJECT).contains("人物設定"));
}

#[test]
fn delete_confirmation_cancels_then_deletes_and_closes_tabs() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start(tmp.path());
    create_project(&mut app, PROJECT);
    add_chapter(&mut app, "第一章", "01-第一章");
    add_tale(&mut app, "01-第一章");

    let tale_dir = project_dir(tmp.path(), PROJECT).join("chapters/01-第一章");
    let tale_file = only_md(&tale_dir).unwrap();
    let tale_path = tale_dir.join(&tale_file);
    let delete_id = format!("id:delete-tale-01-第一章-{tale_file}");

    // Cancel keeps both the file and the open tab.
    app.press(&delete_id).unwrap();
    app.wait_for("id:confirm-dialog").unwrap();
    assert!(app.screen().shows("この操作は元に戻せません。"));
    app.press("id:confirm-cancel").unwrap();
    app.wait_for_gone("id:confirm-dialog", Duration::from_secs(5)).unwrap();
    assert!(tale_path.is_file());
    assert!(app.screen().matches("id:tab-0").unwrap());

    // OK deletes the file and closes its tab.
    app.press(&delete_id).unwrap();
    app.wait_for("id:confirm-dialog").unwrap();
    app.press("id:confirm-ok").unwrap();
    app.wait_for_gone("id:confirm-dialog", Duration::from_secs(5)).unwrap();
    app.wait_for_gone("id:tab-0", Duration::from_secs(5)).unwrap();
    assert!(!tale_path.exists());
    assert!(!manifest(tmp.path(), PROJECT).contains(&tale_file));

    // Chapters delete too.
    add_chapter(&mut app, "第二章", "02-第二章");
    app.press("id:delete-chapter-02-第二章").unwrap();
    app.wait_for("id:confirm-dialog").unwrap();
    app.press("id:confirm-cancel").unwrap();
    app.wait_for_gone("id:confirm-dialog", Duration::from_secs(5)).unwrap();
    assert!(project_dir(tmp.path(), PROJECT)
        .join("chapters/02-第二章")
        .is_dir());
    app.press("id:delete-chapter-02-第二章").unwrap();
    app.wait_for("id:confirm-dialog").unwrap();
    app.press("id:confirm-ok").unwrap();
    app.wait_for_gone("id:confirm-dialog", Duration::from_secs(5)).unwrap();
    assert!(!project_dir(tmp.path(), PROJECT)
        .join("chapters/02-第二章")
        .exists());

    // Materials delete too.
    app.press("id:add-material").unwrap();
    app.wait_for("id:editor").unwrap();
    let material = only_md(&project_dir(tmp.path(), PROJECT).join("materials")).unwrap();
    app.press(&format!("id:delete-material-{material}"))
        .unwrap();
    app.wait_for("id:confirm-dialog").unwrap();
    app.press("id:confirm-ok").unwrap();
    app.wait_for_gone("id:confirm-dialog", Duration::from_secs(5)).unwrap();
    assert!(!project_dir(tmp.path(), PROJECT)
        .join("materials")
        .join(&material)
        .exists());
}

#[test]
fn close_tab_prompts_and_saves_or_discards() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start(tmp.path());
    create_project(&mut app, PROJECT);
    add_chapter(&mut app, "第一章", "01-第一章");
    add_tale(&mut app, "01-第一章");

    let tale_dir = project_dir(tmp.path(), PROJECT).join("chapters/01-第一章");
    let tale_file = only_md(&tale_dir).unwrap();
    let tale_path = tale_dir.join(&tale_file);

    // Cancel keeps the tab and the pending text.
    app.type_text("id:editor", "破棄する本文").unwrap();
    app.press("id:tab-close-0").unwrap();
    app.wait_for("id:close-tab-dialog").unwrap();
    app.press("id:close-tab-cancel").unwrap();
    app.wait_for_gone("id:close-tab-dialog", Duration::from_secs(5))
        .unwrap();
    assert!(app.screen().matches("id:tab-0").unwrap());
    assert_eq!(
        app.screen().input_text("id:editor").unwrap(),
        Some("破棄する本文")
    );

    // Discarding closes the tab without writing the file.
    app.press("id:tab-close-0").unwrap();
    app.wait_for("id:close-tab-dialog").unwrap();
    app.press("id:close-tab-discard").unwrap();
    app.wait_for_gone("id:tab-0", Duration::from_secs(5)).unwrap();
    assert_eq!(std::fs::read_to_string(&tale_path).unwrap(), "");

    // Reopen from the sidebar, then save on close.
    app.press("text:新しい話").unwrap();
    app.wait_for("id:editor").unwrap();
    app.type_text("id:editor", "保存する本文").unwrap();
    app.press("id:tab-close-0").unwrap();
    app.wait_for("id:close-tab-dialog").unwrap();
    app.press("id:close-tab-save").unwrap();
    app.wait_for_gone("id:tab-0", Duration::from_secs(5)).unwrap();
    assert_eq!(
        std::fs::read_to_string(&tale_path).unwrap(),
        "保存する本文"
    );
}

#[test]
fn closing_and_reopening_a_project_saves_pending_edits() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start(tmp.path());
    create_project(&mut app, PROJECT);
    add_chapter(&mut app, "第一章", "01-第一章");
    add_tale(&mut app, "01-第一章");
    app.type_text("id:editor", "閉じる前の本文").unwrap();

    // Closing saves the dirty document (the old application's behaviour) and
    // returns to the welcome screen.
    app.press("id:close-project").unwrap();
    app.wait_for("id:welcome").unwrap();

    app.wait_for("id:project-0").unwrap();
    app.press("id:project-0").unwrap();
    app.wait_for("text:章を追加").unwrap();
    app.press("text:新しい話").unwrap();
    app.wait_for("id:editor").unwrap();
    assert_eq!(
        app.screen().input_text("id:editor").unwrap(),
        Some("閉じる前の本文")
    );
}

#[test]
fn author_and_description_are_stored_from_the_welcome_form() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start(tmp.path());
    app.wait_for("id:welcome").unwrap();
    app.type_text("id:new-project-name", "情報作品").unwrap();
    app.type_text("id:new-project-author", "作者A").unwrap();
    app.type_text("id:new-project-description", "説明B").unwrap();
    app.press("id:create-project").unwrap();
    app.wait_for("text:章を追加").unwrap();

    let json = manifest(tmp.path(), "情報作品");
    assert!(json.contains("作者A"), "manifest: {json}");
    assert!(json.contains("説明B"), "manifest: {json}");
}

#[test]
fn detailed_new_project_dialog_creates_with_metadata() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start(tmp.path());
    app.wait_for("id:welcome").unwrap();
    app.press("id:open-new-project-dialog").unwrap();
    app.wait_for("id:new-project-dialog").unwrap();

    // An empty name is rejected without creating anything.
    app.press("id:new-project-create").unwrap();
    app.wait_for("text:作品名を入力してください").unwrap();
    assert!(!project_dir(tmp.path(), "詳細作品").exists());

    app.type_text("id:new-project-dialog-name", "詳細作品").unwrap();
    app.type_text("id:new-project-dialog-author", "作者C").unwrap();
    app.type_text("id:new-project-dialog-description", "説明D")
        .unwrap();
    app.press("id:new-project-create").unwrap();
    app.wait_for("text:章を追加").unwrap();

    let json = manifest(tmp.path(), "詳細作品");
    assert!(json.contains("作者C"), "manifest: {json}");
    assert!(json.contains("説明D"), "manifest: {json}");
}

/// Recursively adds `dir` (relative to `root`) to the ZIP, with no top-level
/// folder so `import_project_from_zip` finds `chronicle.json` at the root.
fn add_dir(zip: &mut zip::ZipWriter<std::fs::File>, root: &Path, dir: &Path) {
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            add_dir(zip, root, &path);
        } else {
            let name = path
                .strip_prefix(root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            zip.start_file(name, zip::write::SimpleFileOptions::default())
                .unwrap();
            let bytes = std::fs::read(&path).unwrap();
            zip.write_all(&bytes).unwrap();
        }
    }
}

#[test]
fn zip_import_opens_the_project_from_the_welcome_screen() {
    let tmp = tempfile::tempdir().unwrap();
    let mut app = start(tmp.path());
    create_project(&mut app, "ZIP作品");
    add_chapter(&mut app, "第一章", "01-第一章");
    add_tale(&mut app, "01-第一章");
    app.type_text("id:editor", "取り込む本文").unwrap();
    app.press_key("mod+s").unwrap();
    app.wait_for("text:保存済み").unwrap();

    // Close (clean, so no prompt) and package the project directory.
    app.press("id:close-project").unwrap();
    app.wait_for("id:welcome").unwrap();

    let source = project_dir(tmp.path(), "ZIP作品");
    let zip_path = tmp.path().join("import.zip");
    let file = std::fs::File::create(&zip_path).unwrap();
    let mut zip = zip::ZipWriter::new(file);
    add_dir(&mut zip, &source, &source);
    zip.finish().unwrap();
    std::fs::remove_dir_all(&source).unwrap();

    app.on_pick_paths(vec![zip_path]).unwrap();
    app.press("id:import-project").unwrap();
    app.wait_for("text:ZIP作品").unwrap();
    app.wait_for("text:章を追加").unwrap();

    let imported = project_dir(tmp.path(), "ZIP作品");
    assert!(imported.join("chronicle.json").is_file());
    let tale = imported.join("chapters/01-第一章/01-新しい話.md");
    assert_eq!(std::fs::read_to_string(&tale).unwrap(), "取り込む本文");
}
