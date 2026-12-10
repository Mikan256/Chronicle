use std::fs;
use std::io::Read;
use std::path::Path;

use crate::model::project::Project;

pub fn create_project(name: &str, dir: &Path) -> Result<Project, String> {
    let safe_name = crate::model::project::Project::sanitize_name(name, 50);
    let safe_name = if safe_name.is_empty() { "project".to_string() } else { safe_name };
    let root_dir = dir.join(&safe_name);
    if root_dir.exists() {
        return Err(format!("ディレクトリ '{}' は既に存在します", safe_name));
    }
    fs::create_dir_all(&root_dir).map_err(|e| e.to_string())?;
    fs::create_dir_all(root_dir.join("chapters")).map_err(|e| e.to_string())?;
    fs::create_dir_all(root_dir.join("materials")).map_err(|e| e.to_string())?;

    let project = Project::new(name, root_dir.clone());
    save_project(&project)?;
    Ok(project)
}

pub fn save_project(project: &Project) -> Result<(), String> {
    let json = serde_json::to_string_pretty(project).map_err(|e| e.to_string())?;
    fs::write(project.project_file_path(), json).map_err(|e| e.to_string())?;
    Ok(())
}

pub fn load_project(dir: &Path) -> Result<Project, String> {
    let project_file = dir.join("chronicle.json");
    if !project_file.exists() {
        return Err("chronicle.json が見つかりません".to_string());
    }
    let json = fs::read_to_string(&project_file).map_err(|e| e.to_string())?;
    let mut project: Project = serde_json::from_str(&json).map_err(|e| e.to_string())?;
    project.root_dir = dir.to_path_buf();
    Ok(project)
}

/// Import a project from a ZIP archive (as produced by `export_project_zip`).
/// The archive must contain a `chronicle.json` at its root.
/// Files are extracted into `projects_dir/<project_name>`.
pub fn import_project_from_zip(zip_bytes: &[u8], projects_dir: &Path) -> Result<Project, String> {
    let reader = std::io::Cursor::new(zip_bytes);
    let mut archive = zip::ZipArchive::new(reader).map_err(|e| e.to_string())?;

    // Read chronicle.json first to get the project name
    let mut chronicle_json = None;
    for i in 0..archive.len() {
        let mut file = archive.by_index(i).map_err(|e| e.to_string())?;
        if file.name() == "chronicle.json" {
            let mut contents = String::new();
            file.read_to_string(&mut contents).map_err(|e| e.to_string())?;
            chronicle_json = Some(contents);
            break;
        }
    }
    let json = chronicle_json.ok_or("chronicle.json が見つかりません")?;
    let mut project: Project = serde_json::from_str(&json).map_err(|e| e.to_string())?;

    // Determine safe directory name from project name
    let safe_name = Project::sanitize_name(&project.name, 50);
    let safe_name = if safe_name.is_empty() { "imported".to_string() } else { safe_name };
    let root_dir = projects_dir.join(&safe_name);
    if root_dir.exists() {
        return Err(format!("プロジェクト '{}' は既に存在します", safe_name));
    }

    // Extract all entries
    fs::create_dir_all(&root_dir).map_err(|e| e.to_string())?;
    for i in 0..archive.len() {
        let mut file = archive.by_index(i).map_err(|e| e.to_string())?;
        let name = file.name().to_string();
        if name.ends_with('/') {
            fs::create_dir_all(root_dir.join(&name)).map_err(|e| e.to_string())?;
            continue;
        }
        let target = root_dir.join(&name);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let mut buf = Vec::new();
        file.read_to_end(&mut buf).map_err(|e| e.to_string())?;
        fs::write(&target, &buf).map_err(|e| e.to_string())?;
    }

    project.root_dir = root_dir;
    Ok(project)
}

pub fn delete_project(root_dir: &Path) -> Result<(), String> {
    if root_dir.exists() {
        fs::remove_dir_all(root_dir).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::project::Project;

    #[test]
    fn create_project_makes_layout_and_manifest() {
        let tmp = tempfile::tempdir().unwrap();
        let project = create_project("テスト小説", tmp.path()).unwrap();

        assert_eq!(project.name, "テスト小説");
        assert_eq!(project.root_dir, tmp.path().join("テスト小説"));
        assert!(project.root_dir.join("chapters").is_dir());
        assert!(project.root_dir.join("materials").is_dir());

        let manifest = project.root_dir.join("chronicle.json");
        assert!(manifest.is_file());
        let json = fs::read_to_string(&manifest).unwrap();
        let parsed: Project = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.name, "テスト小説");
    }

    #[test]
    fn create_project_rejects_existing_directory() {
        let tmp = tempfile::tempdir().unwrap();
        create_project("重複", tmp.path()).unwrap();

        let err = create_project("重複", tmp.path()).unwrap_err();
        assert!(err.contains("既に存在します"), "unexpected error: {err}");
    }

    #[test]
    fn create_project_falls_back_to_project_for_empty_name() {
        let tmp = tempfile::tempdir().unwrap();
        let project = create_project("!!!", tmp.path()).unwrap();
        assert_eq!(project.root_dir, tmp.path().join("project"));
        assert_eq!(project.name, "!!!");
    }

    #[test]
    fn save_and_load_project_round_trip() {
        let tmp = tempfile::tempdir().unwrap();
        let mut project = create_project("往復", tmp.path()).unwrap();
        let chapter = project.add_chapter("第一章");
        project.add_tale(&chapter.dir_name, "第一話");
        let material = project.add_material("メモ", crate::model::project::MaterialCategory::World);
        assert_eq!(material.file_name, "メモ.md");
        save_project(&project).unwrap();

        let loaded = load_project(&project.root_dir).unwrap();
        // `load_project` overrides root_dir with the directory it was given.
        assert_eq!(loaded.root_dir, project.root_dir);
        assert_eq!(loaded.name, "往復");
        assert_eq!(loaded.chapters.len(), 1);
        assert_eq!(loaded.chapters[0].title, "第一章");
        assert_eq!(loaded.chapters[0].tales[0].file_name, "01-第一話.md");
        assert_eq!(loaded.materials[0].file_name, "メモ.md");
    }

    #[test]
    fn load_project_errors_without_manifest() {
        let tmp = tempfile::tempdir().unwrap();
        let err = load_project(tmp.path()).unwrap_err();
        assert!(err.contains("chronicle.json"), "unexpected error: {err}");
    }

    #[test]
    fn import_from_zip_restores_structure() {
        let tmp = tempfile::tempdir().unwrap();

        // Build a source project and export it.
        let source_root = tmp.path().join("source");
        fs::create_dir_all(&source_root).unwrap();
        let mut source = create_project("取り込み元", &source_root).unwrap();
        let chapter = source.add_chapter("第一章");
        crate::fs::chapter::create_chapter_dir(&source, &chapter.dir_name).unwrap();
        let tale = source.add_tale(&chapter.dir_name, "第一話").unwrap();
        crate::fs::chapter::save_tale(&source, &chapter.dir_name, &tale.file_name, "本文です。\n").unwrap();
        // Re-save so the manifest reflects the added chapter/tale.
        save_project(&source).unwrap();

        let zip_path = tmp.path().join("export.zip");
        crate::export::export_project_zip(&source, &zip_path).unwrap();
        let bytes = fs::read(&zip_path).unwrap();

        let projects_dir = tmp.path().join("projects");
        fs::create_dir_all(&projects_dir).unwrap();
        let imported = import_project_from_zip(&bytes, &projects_dir).unwrap();

        assert_eq!(imported.name, "取り込み元");
        assert_eq!(imported.root_dir, projects_dir.join("取り込み元"));
        assert_eq!(imported.chapters.len(), 1);
        assert_eq!(imported.chapters[0].title, "第一章");
        assert_eq!(imported.chapters[0].tales[0].title, "第一話");
        let content =
            crate::fs::chapter::load_tale(&imported, &imported.chapters[0].dir_name, &imported.chapters[0].tales[0].file_name)
                .unwrap();
        assert_eq!(content, "本文です。\n");

        // Importing the same project again must fail because the directory exists.
        let err = import_project_from_zip(&bytes, &projects_dir).unwrap_err();
        assert!(err.contains("既に存在します"), "unexpected error: {err}");
    }

    #[test]
    fn import_from_zip_errors_without_manifest() {
        let tmp = tempfile::tempdir().unwrap();
        let zip_path = tmp.path().join("empty.zip");
        {
            let file = fs::File::create(&zip_path).unwrap();
            let mut writer = zip::ZipWriter::new(file);
            writer
                .start_file("dummy.txt", zip::write::SimpleFileOptions::default())
                .unwrap();
            std::io::Write::write_all(&mut writer, b"hello").unwrap();
            writer.finish().unwrap();
        }
        let bytes = fs::read(&zip_path).unwrap();
        let projects_dir = tmp.path().join("projects");
        fs::create_dir_all(&projects_dir).unwrap();

        let err = import_project_from_zip(&bytes, &projects_dir).unwrap_err();
        assert!(err.contains("chronicle.json"), "unexpected error: {err}");
    }

    #[test]
    fn delete_project_removes_directory_and_is_idempotent() {
        let tmp = tempfile::tempdir().unwrap();
        let project = create_project("削除", tmp.path()).unwrap();
        assert!(project.root_dir.exists());

        delete_project(&project.root_dir).unwrap();
        assert!(!project.root_dir.exists());
        // Deleting again is still Ok.
        delete_project(&project.root_dir).unwrap();
    }
}
