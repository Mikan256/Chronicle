use std::fs;

use crate::model::project::Project;

pub fn create_chapter_dir(project: &Project, dir_name: &str) -> Result<(), String> {
    let path = project.root_dir.join("chapters").join(dir_name);
    fs::create_dir_all(&path).map_err(|e| e.to_string())
}

pub fn save_tale(project: &Project, chapter_dir: &str, file_name: &str, content: &str) -> Result<(), String> {
    let path = project.tale_path(chapter_dir, file_name);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::write(&path, content).map_err(|e| e.to_string())?;
    Ok(())
}

pub fn load_tale(project: &Project, chapter_dir: &str, file_name: &str) -> Result<String, String> {
    let path = project.tale_path(chapter_dir, file_name);
    if !path.exists() {
        return Ok(String::new());
    }
    fs::read_to_string(&path).map_err(|e| e.to_string())
}

pub fn rename_chapter_dir(project: &Project, old_dir: &str, new_dir: &str) -> Result<(), String> {
    let old_path = project.root_dir.join("chapters").join(old_dir);
    let new_path = project.root_dir.join("chapters").join(new_dir);
    if old_path.exists() {
        fs::rename(&old_path, &new_path).map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn rename_tale_file(project: &Project, chapter_dir: &str, old_file: &str, new_file: &str) -> Result<(), String> {
    let old_path = project.tale_path(chapter_dir, old_file);
    let new_path = project.tale_path(chapter_dir, new_file);
    if old_path.exists() {
        fs::rename(&old_path, &new_path).map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn delete_chapter_dir(project: &Project, dir_name: &str) -> Result<(), String> {
    let path = project.root_dir.join("chapters").join(dir_name);
    if path.exists() {
        fs::remove_dir_all(&path).map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn delete_tale_file(project: &Project, chapter_dir: &str, file_name: &str) -> Result<(), String> {
    let path = project.tale_path(chapter_dir, file_name);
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
    fn create_chapter_dir_makes_directory() {
        let tmp = tempfile::tempdir().unwrap();
        let mut project = create_project("作品", tmp.path()).unwrap();
        let chapter = project.add_chapter("第一章");

        create_chapter_dir(&project, &chapter.dir_name).unwrap();
        assert!(project.root_dir.join("chapters").join(&chapter.dir_name).is_dir());
    }

    #[test]
    fn save_and_load_tale_round_trip() {
        let tmp = tempfile::tempdir().unwrap();
        let mut project = create_project("作品", tmp.path()).unwrap();
        let chapter = project.add_chapter("第一章");
        let tale = project.add_tale(&chapter.dir_name, "第一話").unwrap();

        save_tale(&project, &chapter.dir_name, &tale.file_name, "一行目\n二行目\n").unwrap();
        assert!(project.tale_path(&chapter.dir_name, &tale.file_name).is_file());
        assert_eq!(
            load_tale(&project, &chapter.dir_name, &tale.file_name).unwrap(),
            "一行目\n二行目\n"
        );
    }

    #[test]
    fn load_tale_returns_empty_for_missing_file() {
        let tmp = tempfile::tempdir().unwrap();
        let project = create_project("作品", tmp.path()).unwrap();
        assert_eq!(load_tale(&project, "01-無", "01-無.md").unwrap(), "");
    }

    #[test]
    fn rename_chapter_dir_moves_directory() {
        let tmp = tempfile::tempdir().unwrap();
        let mut project = create_project("作品", tmp.path()).unwrap();
        let chapter = project.add_chapter("第一章");
        create_chapter_dir(&project, &chapter.dir_name).unwrap();
        let tale = project.add_tale(&chapter.dir_name, "第一話").unwrap();
        save_tale(&project, &chapter.dir_name, &tale.file_name, "本文").unwrap();

        rename_chapter_dir(&project, &chapter.dir_name, "01-序章").unwrap();

        let old = project.root_dir.join("chapters").join(&chapter.dir_name);
        let new = project.root_dir.join("chapters").join("01-序章");
        assert!(!old.exists());
        assert!(new.join(&tale.file_name).is_file());
        assert_eq!(load_tale(&project, "01-序章", &tale.file_name).unwrap(), "本文");
    }

    #[test]
    fn rename_chapter_dir_missing_source_is_noop() {
        let tmp = tempfile::tempdir().unwrap();
        let project = create_project("作品", tmp.path()).unwrap();
        rename_chapter_dir(&project, "存在しない", "01-新").unwrap();
        assert!(!project.root_dir.join("chapters").join("01-新").exists());
    }

    #[test]
    fn rename_tale_file_moves_file() {
        let tmp = tempfile::tempdir().unwrap();
        let mut project = create_project("作品", tmp.path()).unwrap();
        let chapter = project.add_chapter("第一章");
        let tale = project.add_tale(&chapter.dir_name, "第一話").unwrap();
        save_tale(&project, &chapter.dir_name, &tale.file_name, "本文").unwrap();

        rename_tale_file(&project, &chapter.dir_name, &tale.file_name, "01-序話.md").unwrap();

        assert!(!project.tale_path(&chapter.dir_name, &tale.file_name).exists());
        assert_eq!(load_tale(&project, &chapter.dir_name, "01-序話.md").unwrap(), "本文");
    }

    #[test]
    fn delete_tale_file_removes_file() {
        let tmp = tempfile::tempdir().unwrap();
        let mut project = create_project("作品", tmp.path()).unwrap();
        let chapter = project.add_chapter("第一章");
        let tale = project.add_tale(&chapter.dir_name, "第一話").unwrap();
        save_tale(&project, &chapter.dir_name, &tale.file_name, "本文").unwrap();

        delete_tale_file(&project, &chapter.dir_name, &tale.file_name).unwrap();
        assert!(!project.tale_path(&chapter.dir_name, &tale.file_name).exists());
        // Deleting again is still Ok.
        delete_tale_file(&project, &chapter.dir_name, &tale.file_name).unwrap();
    }

    #[test]
    fn delete_chapter_dir_removes_tree() {
        let tmp = tempfile::tempdir().unwrap();
        let mut project = create_project("作品", tmp.path()).unwrap();
        let chapter = project.add_chapter("第一章");
        let tale = project.add_tale(&chapter.dir_name, "第一話").unwrap();
        save_tale(&project, &chapter.dir_name, &tale.file_name, "本文").unwrap();

        delete_chapter_dir(&project, &chapter.dir_name).unwrap();
        assert!(!project.root_dir.join("chapters").join(&chapter.dir_name).exists());
        delete_chapter_dir(&project, &chapter.dir_name).unwrap();
    }
}
