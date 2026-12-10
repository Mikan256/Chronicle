use std::fs;

use crate::model::project::Project;

pub fn save_material(project: &Project, file_name: &str, content: &str) -> Result<(), String> {
    let path = project.material_path(file_name);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::write(&path, content).map_err(|e| e.to_string())?;
    Ok(())
}

pub fn load_material(project: &Project, file_name: &str) -> Result<String, String> {
    let path = project.material_path(file_name);
    if !path.exists() {
        return Ok(String::new());
    }
    fs::read_to_string(&path).map_err(|e| e.to_string())
}

pub fn rename_material_file(project: &Project, old_file: &str, new_file: &str) -> Result<(), String> {
    let old_path = project.material_path(old_file);
    let new_path = project.material_path(new_file);
    if old_path.exists() {
        fs::rename(&old_path, &new_path).map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn delete_material_file(project: &Project, file_name: &str) -> Result<(), String> {
    let path = project.material_path(file_name);
    if path.exists() {
        fs::remove_file(&path).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fs::project::create_project;

    #[test]
    fn save_and_load_material_round_trip() {
        let tmp = tempfile::tempdir().unwrap();
        let project = create_project("作品", tmp.path()).unwrap();

        save_material(&project, "メモ.md", "設定メモ\n").unwrap();
        assert!(project.material_path("メモ.md").is_file());
        assert_eq!(load_material(&project, "メモ.md").unwrap(), "設定メモ\n");
    }

    #[test]
    fn load_material_returns_empty_for_missing_file() {
        let tmp = tempfile::tempdir().unwrap();
        let project = create_project("作品", tmp.path()).unwrap();
        assert_eq!(load_material(&project, "無い.md").unwrap(), "");
    }

    #[test]
    fn rename_material_file_moves_file() {
        let tmp = tempfile::tempdir().unwrap();
        let project = create_project("作品", tmp.path()).unwrap();
        save_material(&project, "メモ.md", "中身").unwrap();

        rename_material_file(&project, "メモ.md", "用語.md").unwrap();

        assert!(!project.material_path("メモ.md").exists());
        assert_eq!(load_material(&project, "用語.md").unwrap(), "中身");
    }

    #[test]
    fn delete_material_file_removes_file() {
        let tmp = tempfile::tempdir().unwrap();
        let project = create_project("作品", tmp.path()).unwrap();
        save_material(&project, "メモ.md", "中身").unwrap();

        delete_material_file(&project, "メモ.md").unwrap();
        assert!(!project.material_path("メモ.md").exists());
        // Deleting again is still Ok.
        delete_material_file(&project, "メモ.md").unwrap();
    }
}
