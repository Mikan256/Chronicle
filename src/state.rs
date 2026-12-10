//! Application state.
//!
//! One global store ([`global::<AppState>`]) holds the open project and its
//! documents. UI code and tests only see the functions below, so the shape of
//! the state can change without touching them.
//!
//! Project data lives under `nsh_core::data_dir()/projects` (`data_root()`),
//! which the engine injects in tests through `EngineConfig::data_dir`.

// The editor/preview/status UI for these functions lands in a follow-up task.
#![allow(dead_code)]

use std::path::PathBuf;
use std::time::Duration;

use nsh_core::prelude::*;

use crate::fs::{chapter, material, project as fs_project};
use crate::model::{ChapterEntry, DocRef, MaterialCategory, MaterialEntry, Project};

/// One document open in the tab strip, with the text being edited.
#[derive(Clone)]
struct OpenDoc {
    doc: DocRef,
    text: String,
}

#[derive(Clone, Default)]
struct AppState {
    project: Option<Project>,
    open_docs: Vec<OpenDoc>,
    active: Option<usize>,
    dirty: bool,
    save_status: String,
    preview_visible: bool,
    save_generation: u64,
    /// Bumped on every mutation; `Signal` uses it for change detection
    /// (the project itself is not `PartialEq`).
    revision: u64,
}

impl PartialEq for AppState {
    fn eq(&self, other: &Self) -> bool {
        self.revision == other.revision
    }
}

fn state() -> Signal<AppState> {
    global::<AppState>()
}

fn with_state<T>(f: impl FnOnce(&AppState) -> T) -> T {
    state().with(f)
}

/// Applies `f` and marks the state changed so reading components re-render.
fn mutate(f: impl FnOnce(&mut AppState)) {
    state().update(|state| {
        f(state);
        state.revision = state.revision.wrapping_add(1);
    });
}

fn no_project() -> String {
    "プロジェクトが開かれていません".to_string()
}

/// Keeps `active` in range after documents were removed.
fn fix_active(state: &mut AppState) {
    if state.open_docs.is_empty() {
        state.active = None;
    } else if state.active.is_none_or(|index| index >= state.open_docs.len()) {
        state.active = Some(state.open_docs.len() - 1);
    }
}

/// Writes `text` for `doc` and refreshes the tale's cached character count.
fn write_doc(project: &mut Project, doc: &DocRef, text: &str) -> Result<(), String> {
    match doc {
        DocRef::Tale {
            chapter_dir,
            tale_file,
            ..
        } => {
            chapter::save_tale(project, chapter_dir, tale_file, text)?;
            let count = text.chars().count();
            if let Some(chapter) = project.chapters.iter_mut().find(|c| &c.dir_name == chapter_dir) {
                if let Some(tale) = chapter.tales.iter_mut().find(|t| &t.file_name == tale_file) {
                    tale.cached_char_count = Some(count);
                }
            }
        }
        DocRef::Material { file_name, .. } => material::save_material(project, file_name, text)?,
    }
    Ok(())
}

/// Writes one document without changing the active document.
fn persist_doc(doc: &DocRef, text: &str) -> Result<(), String> {
    let Some(mut project) = project() else {
        return Err(no_project());
    };
    write_doc(&mut project, doc, text)?;
    fs_project::save_project(&project)?;
    mutate(|state| state.project = Some(project));
    Ok(())
}

/// Adopts a freshly created or loaded project.
fn adopt(project: Project) {
    mutate(|state| {
        state.project = Some(project);
        state.open_docs.clear();
        state.active = None;
        state.dirty = false;
        state.save_status = "保存済み".to_string();
    });
}

// ── Reading ──

/// The directory holding project data (`data_dir()/projects`'s parent).
pub fn data_root() -> Option<PathBuf> {
    data_dir()
}

/// Existing projects as `(name, root)` pairs, sorted by name.
pub fn projects() -> Vec<(String, PathBuf)> {
    let Some(root) = data_root() else {
        return Vec::new();
    };
    let dir = root.join("projects");
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut projects: Vec<(String, PathBuf)> = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let manifest = path.join("chronicle.json");
        if !manifest.is_file() {
            continue;
        }
        let name = std::fs::read_to_string(&manifest)
            .ok()
            .and_then(|json| serde_json::from_str::<Project>(&json).ok())
            .map(|project| project.name)
            .unwrap_or_else(|| entry.file_name().to_string_lossy().into_owned());
        projects.push((name, path));
    }
    projects.sort_by(|a, b| a.0.cmp(&b.0));
    projects
}

pub fn project() -> Option<Project> {
    with_state(|state| state.project.clone())
}

pub fn project_root() -> Option<PathBuf> {
    with_state(|state| state.project.as_ref().map(|project| project.root_dir.clone()))
}

pub fn project_title() -> String {
    with_state(|state| {
        state
            .project
            .as_ref()
            .map(|project| project.name.clone())
            .unwrap_or_default()
    })
}

pub fn chapters() -> Vec<ChapterEntry> {
    with_state(|state| {
        state
            .project
            .as_ref()
            .map(|project| project.chapters.clone())
            .unwrap_or_default()
    })
}

pub fn materials() -> Vec<MaterialEntry> {
    with_state(|state| {
        state
            .project
            .as_ref()
            .map(|project| project.materials.clone())
            .unwrap_or_default()
    })
}

pub fn open_docs() -> Vec<DocRef> {
    with_state(|state| state.open_docs.iter().map(|open| open.doc.clone()).collect())
}

pub fn active_doc() -> Option<DocRef> {
    with_state(|state| {
        state
            .active
            .and_then(|index| state.open_docs.get(index))
            .map(|open| open.doc.clone())
    })
}

pub fn active_text() -> String {
    with_state(|state| {
        state
            .active
            .and_then(|index| state.open_docs.get(index))
            .map(|open| open.text.clone())
            .unwrap_or_default()
    })
}

pub fn doc_text(doc: &DocRef) -> String {
    let open = with_state(|state| {
        state
            .open_docs
            .iter()
            .find(|open| &open.doc == doc)
            .map(|open| open.text.clone())
    });
    if let Some(text) = open {
        return text;
    }
    match doc {
        DocRef::Tale {
            chapter_dir,
            tale_file,
            ..
        } => project()
            .map(|project| chapter::load_tale(&project, chapter_dir, tale_file).unwrap_or_default())
            .unwrap_or_default(),
        DocRef::Material { file_name, .. } => project()
            .map(|project| material::load_material(&project, file_name).unwrap_or_default())
            .unwrap_or_default(),
    }
}

pub fn is_dirty() -> bool {
    with_state(|state| state.dirty)
}

pub fn save_status() -> String {
    with_state(|state| {
        if state.project.is_none() {
            String::new()
        } else if state.save_status.is_empty() {
            "保存済み".to_string()
        } else {
            state.save_status.clone()
        }
    })
}

pub fn char_count() -> usize {
    active_text().chars().count()
}

pub fn preview_visible() -> bool {
    with_state(|state| state.preview_visible)
}

// ── Projects ──

pub fn create_project(name: &str) -> Result<(), String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("作品名を入力してください".to_string());
    }
    let root = data_root().ok_or_else(|| "データディレクトリが見つかりません".to_string())?;
    let projects_dir = root.join("projects");
    std::fs::create_dir_all(&projects_dir).map_err(|e| e.to_string())?;
    let project = fs_project::create_project(name, &projects_dir)?;
    adopt(project);
    Ok(())
}

pub fn open_project(path: PathBuf) -> Result<(), String> {
    let project = fs_project::load_project(&path)?;
    adopt(project);
    Ok(())
}

pub fn close_project() {
    if is_dirty() {
        let _ = save_now();
    }
    mutate(|state| {
        state.project = None;
        state.open_docs.clear();
        state.active = None;
        state.dirty = false;
        state.save_status.clear();
    });
}

// ── Chapters, tales, materials ──

pub fn add_chapter(title: &str) -> Result<(), String> {
    let title = title.trim();
    if title.is_empty() {
        return Err("章名を入力してください".to_string());
    }
    let Some(mut project) = project() else {
        return Err(no_project());
    };
    let chapter = project.add_chapter(title);
    chapter::create_chapter_dir(&project, &chapter.dir_name)?;
    fs_project::save_project(&project)?;
    mutate(|state| state.project = Some(project));
    Ok(())
}

pub fn add_tale(chapter_dir: &str, title: &str) -> Result<(), String> {
    let title = title.trim();
    if title.is_empty() {
        return Err("話名を入力してください".to_string());
    }
    let Some(mut project) = project() else {
        return Err(no_project());
    };
    let chapter_title = project
        .chapters
        .iter()
        .find(|chapter| chapter.dir_name == chapter_dir)
        .map(|chapter| chapter.title.clone())
        .ok_or_else(|| "章が見つかりません".to_string())?;
    let tale = project
        .add_tale(chapter_dir, title)
        .ok_or_else(|| "章が見つかりません".to_string())?;
    chapter::save_tale(&project, chapter_dir, &tale.file_name, "")?;
    fs_project::save_project(&project)?;
    mutate(|state| state.project = Some(project));
    select_doc(DocRef::Tale {
        chapter_dir: chapter_dir.to_string(),
        tale_file: tale.file_name,
        chapter_title,
        tale_title: title.to_string(),
    });
    Ok(())
}

pub fn add_material(title: &str) -> Result<(), String> {
    let title = title.trim();
    if title.is_empty() {
        return Err("資料名を入力してください".to_string());
    }
    let Some(mut project) = project() else {
        return Err(no_project());
    };
    let entry = project.add_material(title, MaterialCategory::Other("その他".to_string()));
    material::save_material(&project, &entry.file_name, "")?;
    fs_project::save_project(&project)?;
    mutate(|state| state.project = Some(project));
    select_doc(DocRef::Material {
        file_name: entry.file_name,
        title: entry.title,
    });
    Ok(())
}

pub fn select_doc(doc: DocRef) {
    let existing = with_state(|state| state.open_docs.iter().position(|open| open.doc == doc));
    if let Some(index) = existing {
        mutate(|state| {
            state.active = Some(index);
            state.dirty = false;
        });
        return;
    }
    let Some(project) = project() else {
        return;
    };
    let text = match &doc {
        DocRef::Tale {
            chapter_dir,
            tale_file,
            ..
        } => chapter::load_tale(&project, chapter_dir, tale_file).unwrap_or_default(),
        DocRef::Material { file_name, .. } => {
            material::load_material(&project, file_name).unwrap_or_default()
        }
    };
    mutate(|state| {
        let index = state.open_docs.len();
        state.open_docs.push(OpenDoc { doc, text });
        state.active = Some(index);
        state.dirty = false;
    });
}

pub fn close_doc(doc: &DocRef) {
    if active_doc().as_ref() == Some(doc) && is_dirty() {
        let _ = save_now();
    }
    mutate(|state| {
        if let Some(index) = state.open_docs.iter().position(|open| &open.doc == doc) {
            state.open_docs.remove(index);
            state.active = if state.open_docs.is_empty() {
                None
            } else if index >= state.open_docs.len() {
                Some(state.open_docs.len() - 1)
            } else {
                Some(index)
            };
            state.dirty = false;
        }
    });
}

pub fn set_active_text(text: String) {
    let mut scheduled = None;
    let mut generation = 0_u64;
    state().update(|state| {
        if let Some(index) = state.active {
            if let Some(open) = state.open_docs.get_mut(index) {
                open.text = text;
                scheduled = Some(open.doc.clone());
            }
        }
        state.dirty = true;
        state.save_status = "未保存".to_string();
        state.save_generation = state.save_generation.wrapping_add(1);
        generation = state.save_generation;
        state.revision = state.revision.wrapping_add(1);
    });

    let Some(doc) = scheduled else {
        return;
    };
    // Debounced autosave: only the newest edit within three seconds wins.
    spawn(async move {
        timer(Duration::from_secs(3)).await;
        if state().with_untracked(|state| state.save_generation) != generation {
            return;
        }
        let text = state().with_untracked(|state| {
            state
                .open_docs
                .iter()
                .find(|open| open.doc == doc)
                .map(|open| open.text.clone())
        });
        let Some(text) = text else {
            return;
        };
        match persist_doc(&doc, &text) {
            Ok(()) => mutate(|state| {
                state.dirty = false;
                state.save_status = "保存済み".to_string();
            }),
            Err(message) => mutate(|state| state.save_status = message),
        }
    });
}

pub fn save_now() -> Result<(), String> {
    let Some(mut project) = project() else {
        return Err(no_project());
    };
    let active = with_state(|state| {
        state.active.and_then(|index| {
            state
                .open_docs
                .get(index)
                .map(|open| (open.doc.clone(), open.text.clone()))
        })
    });
    let result = (|| -> Result<(), String> {
        if let Some((doc, text)) = active {
            write_doc(&mut project, &doc, &text)?;
        }
        fs_project::save_project(&project)
    })();
    match result {
        Ok(()) => {
            mutate(|state| {
                state.project = Some(project);
                state.dirty = false;
                state.save_status = "保存済み".to_string();
            });
            Ok(())
        }
        Err(message) => {
            let reported = message.clone();
            mutate(|state| state.save_status = reported);
            Err(message)
        }
    }
}

pub fn toggle_preview() {
    mutate(|state| state.preview_visible = !state.preview_visible);
}

// ── Deleting / renaming ──

pub fn delete_chapter(dir: &str) -> Result<(), String> {
    let Some(mut project) = project() else {
        return Err(no_project());
    };
    if !project.chapters.iter().any(|chapter| chapter.dir_name == dir) {
        return Err("章が見つかりません".to_string());
    }
    project.remove_chapter(dir);
    chapter::delete_chapter_dir(&project, dir)?;
    fs_project::save_project(&project)?;
    mutate(|state| {
        state.project = Some(project);
        state.open_docs.retain(|open| {
            !matches!(&open.doc, DocRef::Tale { chapter_dir, .. } if chapter_dir == dir)
        });
        fix_active(state);
    });
    Ok(())
}

pub fn delete_tale(chapter_dir: &str, file: &str) -> Result<(), String> {
    let Some(mut project) = project() else {
        return Err(no_project());
    };
    project.remove_tale(chapter_dir, file);
    chapter::delete_tale_file(&project, chapter_dir, file)?;
    fs_project::save_project(&project)?;
    mutate(|state| {
        state.project = Some(project);
        state.open_docs.retain(|open| {
            !matches!(
                &open.doc,
                DocRef::Tale { chapter_dir: dir, tale_file, .. }
                    if dir == chapter_dir && tale_file == file
            )
        });
        fix_active(state);
    });
    Ok(())
}

pub fn delete_material(file: &str) -> Result<(), String> {
    let Some(mut project) = project() else {
        return Err(no_project());
    };
    project.remove_material(file);
    material::delete_material_file(&project, file)?;
    fs_project::save_project(&project)?;
    mutate(|state| {
        state.project = Some(project);
        state.open_docs.retain(|open| {
            !matches!(&open.doc, DocRef::Material { file_name, .. } if file_name == file)
        });
        fix_active(state);
    });
    Ok(())
}

pub fn rename_chapter(dir: &str, title: &str) -> Result<(), String> {
    let title = title.trim();
    if title.is_empty() {
        return Err("章名を入力してください".to_string());
    }
    let Some(mut project) = project() else {
        return Err(no_project());
    };
    let new_dir = project
        .rename_chapter(dir, title)
        .ok_or_else(|| "章が見つかりません".to_string())?;
    chapter::rename_chapter_dir(&project, dir, &new_dir)?;
    fs_project::save_project(&project)?;
    mutate(|state| {
        state.project = Some(project);
        for open in &mut state.open_docs {
            if let DocRef::Tale {
                chapter_dir,
                chapter_title,
                ..
            } = &mut open.doc
            {
                if chapter_dir == dir {
                    *chapter_dir = new_dir.clone();
                    *chapter_title = title.to_string();
                }
            }
        }
    });
    Ok(())
}

pub fn rename_tale(chapter_dir: &str, file: &str, title: &str) -> Result<(), String> {
    let title = title.trim();
    if title.is_empty() {
        return Err("話名を入力してください".to_string());
    }
    let Some(mut project) = project() else {
        return Err(no_project());
    };
    let (old_file, new_file) = project
        .rename_tale(chapter_dir, file, title)
        .ok_or_else(|| "話が見つかりません".to_string())?;
    chapter::rename_tale_file(&project, chapter_dir, &old_file, &new_file)?;
    fs_project::save_project(&project)?;
    mutate(|state| {
        state.project = Some(project);
        for open in &mut state.open_docs {
            if let DocRef::Tale {
                chapter_dir: dir,
                tale_file,
                tale_title,
                ..
            } = &mut open.doc
            {
                if dir == chapter_dir && tale_file == &old_file {
                    *tale_file = new_file.clone();
                    *tale_title = title.to_string();
                }
            }
        }
    });
    Ok(())
}

pub fn rename_material(file: &str, title: &str) -> Result<(), String> {
    let title = title.trim();
    if title.is_empty() {
        return Err("資料名を入力してください".to_string());
    }
    let Some(mut project) = project() else {
        return Err(no_project());
    };
    let (old_file, new_file) = project
        .rename_material(file, title)
        .ok_or_else(|| "資料が見つかりません".to_string())?;
    material::rename_material_file(&project, &old_file, &new_file)?;
    fs_project::save_project(&project)?;
    mutate(|state| {
        state.project = Some(project);
        for open in &mut state.open_docs {
            if let DocRef::Material {
                file_name,
                title: doc_title,
            } = &mut open.doc
            {
                if file_name == &old_file {
                    *file_name = new_file.clone();
                    *doc_title = title.to_string();
                }
            }
        }
    });
    Ok(())
}
