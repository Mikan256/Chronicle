//! Application state.
//!
//! One global store ([`global::<AppState>`]) holds the open project and its
//! documents. UI code and tests only see the functions below, so the shape of
//! the state can change without touching them.
//!
//! Project data lives under `nsh_core::data_dir()/projects` (`data_root()`),
//! which the engine injects in tests through `EngineConfig::data_dir`.

use std::path::{Path, PathBuf};
use std::time::Duration;

use nsh_core::prelude::*;

use crate::export::ExportFormat;
use crate::fs::{chapter, material, project as fs_project, settings as fs_settings};
use crate::model::{
    ChapterEntry, DailyStats, DocRef, GlobalSettings, MaterialCategory, MaterialEntry,
    PanelPosition, Project, ProjectSettings, SidebarPosition, WritingMode,
};

/// One document open in the tab strip, with the text being edited.
#[derive(Clone)]
struct OpenDoc {
    doc: DocRef,
    text: String,
}

/// A modal dialog the UI should present.
#[derive(Clone, Debug, PartialEq)]
pub enum Dialog {
    NewProject,
    Settings,
    Export,
    Rename(RenameTarget),
    ConfirmDelete(DeleteTarget),
    CloseTab(DocRef),
    CloseProject,
}

/// What a rename dialog is editing.
#[derive(Clone, Debug, PartialEq)]
pub enum RenameTarget {
    Chapter {
        dir_name: String,
        title: String,
    },
    Tale {
        chapter_dir: String,
        file_name: String,
        title: String,
    },
    Material {
        file_name: String,
        title: String,
    },
}

/// What a delete confirmation dialog is about to delete.
#[derive(Clone, Debug, PartialEq)]
pub enum DeleteTarget {
    Chapter {
        dir_name: String,
        title: String,
    },
    Tale {
        chapter_dir: String,
        file_name: String,
        title: String,
    },
    Material {
        file_name: String,
        title: String,
    },
    Project {
        name: String,
        path: PathBuf,
    },
}

#[derive(Clone)]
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

    // ── Settings (cached; persisted under data_dir/settings.json) ──
    settings: GlobalSettings,
    last_project_path: Option<String>,
    show_sidebar: bool,
    show_editor: bool,
    focus_mode: bool,
    sidebar_width: f32,
    preview_size: f32,

    // ── Undo/redo (800 ms debounce, at most 100 snapshots) ──
    undo: Vec<String>,
    redo: Vec<String>,
    /// Text before the current edit burst, committed when the burst settles.
    history_pending: Option<String>,
    history_generation: u64,

    // ── Dialog + toast ──
    dialog: Option<Dialog>,
    notification: Option<String>,
    notification_generation: u64,
}

impl PartialEq for AppState {
    fn eq(&self, other: &Self) -> bool {
        self.revision == other.revision
    }
}

impl Default for AppState {
    fn default() -> Self {
        let settings = GlobalSettings::default();
        Self {
            project: None,
            open_docs: Vec::new(),
            active: None,
            dirty: false,
            save_status: String::new(),
            preview_visible: false,
            save_generation: 0,
            revision: 0,
            last_project_path: settings.last_project_path.clone(),
            show_sidebar: settings.show_sidebar,
            show_editor: settings.show_editor,
            focus_mode: false,
            sidebar_width: settings.sidebar_width,
            preview_size: settings.preview_size,
            settings,
            undo: Vec::new(),
            redo: Vec::new(),
            history_pending: None,
            history_generation: 0,
            dialog: None,
            notification: None,
            notification_generation: 0,
        }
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

// ── Paths and settings storage ──

fn settings_path() -> Option<PathBuf> {
    data_dir().map(|dir| dir.join("settings.json"))
}

fn apply_color_scheme(dark: bool) {
    set_color_scheme(if dark {
        Appearance::Dark
    } else {
        Appearance::Light
    });
}

/// Effective global settings: the persisted values plus the live layout.
pub fn global_settings() -> GlobalSettings {
    with_state(|state| {
        let mut settings = state.settings.clone();
        settings.show_sidebar = state.show_sidebar;
        settings.show_editor = state.show_editor;
        settings.preview_visible = state.preview_visible;
        settings.sidebar_width = state.sidebar_width;
        settings.preview_size = state.preview_size;
        settings.last_project_path = state.last_project_path.clone();
        settings
    })
}

/// Persists global settings. `last_project_path` is always kept at its
/// current value (clearing it is [`save_last_project_path`]'s job).
pub fn save_global_settings(settings: GlobalSettings) -> Result<(), String> {
    let mut settings = settings;
    settings.last_project_path = with_state(|state| state.last_project_path.clone());
    let path = settings_path().ok_or_else(|| "データディレクトリが見つかりません".to_string())?;
    fs_settings::save_global_settings_to(&path, &settings)?;
    mutate(|state| {
        state.show_sidebar = settings.show_sidebar;
        state.show_editor = settings.show_editor;
        state.preview_visible = settings.preview_visible;
        state.sidebar_width = settings.sidebar_width;
        state.preview_size = settings.preview_size;
        state.settings = settings;
    });
    Ok(())
}

fn persist_layout() {
    let settings = global_settings();
    if let Some(path) = settings_path() {
        let _ = fs_settings::save_global_settings_to(&path, &settings);
    }
}

fn update_global_settings(f: impl FnOnce(&mut GlobalSettings)) -> Result<(), String> {
    let mut settings = global_settings();
    f(&mut settings);
    save_global_settings(settings)
}

pub fn set_dark_mode(dark: bool) -> Result<(), String> {
    update_global_settings(|settings| settings.theme_dark = dark)?;
    apply_color_scheme(dark);
    Ok(())
}

pub fn set_font_size(size: u32) -> Result<(), String> {
    update_global_settings(|settings| settings.font_size = size.clamp(8, 32))
}

pub fn set_font_family(family: String) -> Result<(), String> {
    update_global_settings(|settings| settings.font_family = family)
}

pub fn set_line_height(height: f32) -> Result<(), String> {
    update_global_settings(|settings| settings.line_height = height.clamp(1.0, 4.0))
}

pub fn set_max_width(width: u32) -> Result<(), String> {
    update_global_settings(|settings| settings.max_width = width.clamp(400, 2000))
}

pub fn set_auto_save(enabled: bool) -> Result<(), String> {
    update_global_settings(|settings| settings.auto_save = enabled)
}

// ── Settings / project info ──

pub fn project_settings() -> ProjectSettings {
    with_state(|state| {
        state
            .project
            .as_ref()
            .map(|project| project.settings.clone())
            .unwrap_or_default()
    })
}

pub fn update_project_settings(settings: ProjectSettings) -> Result<(), String> {
    let Some(mut project) = project() else {
        return Err(no_project());
    };
    project.settings = settings;
    fs_project::save_project(&project)?;
    mutate(|state| state.project = Some(project));
    Ok(())
}

pub fn update_project_info(name: &str, author: &str, description: &str) -> Result<(), String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("作品名を入力してください".to_string());
    }
    let Some(mut project) = project() else {
        return Err(no_project());
    };
    project.name = name.to_string();
    project.settings.author = author.to_string();
    project.settings.description = description.to_string();
    fs_project::save_project(&project)?;
    mutate(|state| state.project = Some(project));
    Ok(())
}

/// The current wallpaper of the app, applied once at mount.
pub fn initialize() {
    let flag = global::<InitFlag>();
    if flag.with_untracked(|flag| flag.0) {
        return;
    }
    flag.update(|flag| flag.0 = true);

    let settings = settings_path()
        .map(|path| fs_settings::load_global_settings_from(&path))
        .unwrap_or_default();
    apply_color_scheme(settings.theme_dark);

    let last = settings.last_project_path.clone();
    mutate(|state| {
        state.show_sidebar = settings.show_sidebar;
        state.show_editor = settings.show_editor;
        state.sidebar_width = settings.sidebar_width.clamp(150.0, 500.0);
        state.preview_size = settings.preview_size.clamp(200.0, 800.0);
        state.last_project_path = last;
        state.settings = settings;
    });

    let last = with_state(|state| state.last_project_path.clone());
    if let Some(path) = last.map(PathBuf::from) {
        if path.join("chronicle.json").is_file() {
            let _ = open_project(path);
        }
    }
}

#[derive(Clone, Default)]
struct InitFlag(bool);

// ── Writing documents ──

/// Writes `text` for `doc` and refreshes the tale's cached character count.
fn write_doc(project: &mut Project, doc: &DocRef, text: &str) -> Result<(), String> {
    match doc {
        DocRef::Tale {
            chapter_dir,
            tale_file,
            ..
        } => {
            chapter::save_tale(project, chapter_dir, tale_file, text)?;
            let count = text_char_count(text);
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
    let mut project = project;
    let total = project_cached_total(&project);
    if refresh_daily(&mut project.daily_stats, total, &today_string()) {
        let _ = fs_project::save_project(&project);
    }
    mutate(|state| {
        state.project = Some(project);
        state.open_docs.clear();
        state.active = None;
        state.dirty = false;
        state.save_status = "保存済み".to_string();
        state.undo.clear();
        state.redo.clear();
        state.history_pending = None;
        state.history_generation = state.history_generation.wrapping_add(1);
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

// ── Writing statistics ──

/// Characters without whitespace, matching the original Dioxus application.
pub fn text_char_count(text: &str) -> usize {
    text.chars().filter(|c| !c.is_whitespace()).count()
}

pub fn char_count() -> usize {
    text_char_count(&active_text())
}

fn today_string() -> String {
    chrono::Local::now().format("%Y-%m-%d").to_string()
}

/// Resets the daily baseline when the calendar day changed. Returns whether
/// the stats were updated.
fn refresh_daily(daily: &mut DailyStats, total: usize, today: &str) -> bool {
    if daily.last_date == today {
        return false;
    }
    daily.last_date = today.to_string();
    daily.start_count = total;
    true
}

/// Total characters currently held by the project's tales: live text for
/// open documents, the cached count for the rest.
fn total_char_count(state: &AppState) -> usize {
    let Some(project) = &state.project else {
        return 0;
    };
    let mut total = 0;
    for chapter in &project.chapters {
        for tale in &chapter.tales {
            let open = state.open_docs.iter().find(|open| {
                matches!(
                    &open.doc,
                    DocRef::Tale { chapter_dir, tale_file, .. }
                        if chapter_dir == &chapter.dir_name && tale_file == &tale.file_name
                )
            });
            total += open
                .map(|open| text_char_count(&open.text))
                .or(tale.cached_char_count)
                .unwrap_or(0);
        }
    }
    total
}

fn project_cached_total(project: &Project) -> usize {
    project
        .chapters
        .iter()
        .flat_map(|chapter| chapter.tales.iter())
        .map(|tale| tale.cached_char_count.unwrap_or(0))
        .sum()
}

pub fn today_char_count() -> usize {
    with_state(|state| {
        let total = total_char_count(state);
        let start = state
            .project
            .as_ref()
            .map(|project| project.daily_stats.start_count)
            .unwrap_or(0);
        total.saturating_sub(start)
    })
}

pub fn daily_progress_percent() -> usize {
    daily_progress_for(today_char_count(), project_settings().daily_goal)
}

fn daily_progress_for(today: usize, goal: usize) -> usize {
    if goal == 0 {
        return 0;
    }
    (today * 100 / goal).min(100)
}

pub fn reading_minutes() -> usize {
    reading_minutes_for(char_count())
}

fn reading_minutes_for(count: usize) -> usize {
    if count == 0 {
        0
    } else {
        count.div_ceil(400)
    }
}

// ── Layout ──

pub fn preview_visible() -> bool {
    with_state(|state| state.preview_visible)
}

pub fn sidebar_visible() -> bool {
    with_state(|state| state.show_sidebar)
}

pub fn editor_visible() -> bool {
    with_state(|state| state.show_editor)
}

pub fn focus_mode() -> bool {
    with_state(|state| state.focus_mode)
}

pub fn sidebar_width() -> f32 {
    with_state(|state| state.sidebar_width)
}

pub fn preview_size() -> f32 {
    with_state(|state| state.preview_size)
}

pub fn sidebar_position() -> SidebarPosition {
    project_settings().sidebar_position
}

pub fn preview_position() -> PanelPosition {
    project_settings().preview_position
}

pub fn toggle_preview() {
    mutate(|state| state.preview_visible = !state.preview_visible);
    persist_layout();
}

pub fn toggle_sidebar() {
    mutate(|state| state.show_sidebar = !state.show_sidebar);
    persist_layout();
}

pub fn toggle_editor() {
    mutate(|state| state.show_editor = !state.show_editor);
    persist_layout();
}

pub fn toggle_focus_mode() {
    mutate(|state| state.focus_mode = !state.focus_mode);
}

pub fn set_panel_sizes(sidebar: f32, preview: f32) {
    mutate(|state| {
        state.sidebar_width = sidebar.clamp(150.0, 500.0);
        state.preview_size = preview.clamp(200.0, 800.0);
    });
    persist_layout();
}

pub fn set_sidebar_position(position: SidebarPosition) -> Result<(), String> {
    let mut settings = project_settings();
    settings.sidebar_position = position;
    update_project_settings(settings)
}

pub fn set_preview_position(position: PanelPosition) -> Result<(), String> {
    let mut settings = project_settings();
    settings.preview_position = position;
    update_project_settings(settings)
}

pub fn set_writing_mode(mode: WritingMode) -> Result<(), String> {
    let mut settings = project_settings();
    settings.writing_mode = mode;
    update_project_settings(settings)
}

pub fn set_indent_paragraphs(indent: bool) -> Result<(), String> {
    let mut settings = project_settings();
    settings.indent_paragraphs = indent;
    update_project_settings(settings)
}

// ── Undo / redo ──

const HISTORY_LIMIT: usize = 100;
const HISTORY_DELAY: Duration = Duration::from_millis(800);

pub fn can_undo() -> bool {
    with_state(|state| !state.undo.is_empty())
}

pub fn can_redo() -> bool {
    with_state(|state| !state.redo.is_empty())
}

fn clear_history() {
    mutate(|state| {
        state.undo.clear();
        state.redo.clear();
        state.history_pending = None;
        state.history_generation = state.history_generation.wrapping_add(1);
    });
}

/// Schedules the 800 ms history snapshot for an edit burst.
fn schedule_history(doc: DocRef, generation: u64) {
    spawn(async move {
        timer(HISTORY_DELAY).await;
        let mut previous = None;
        state().update(|state| {
            if state.history_generation == generation {
                previous = state.history_pending.take();
            }
        });
        if let Some(previous) = previous {
            let _ = doc;
            mutate(|state| {
                state.undo.push(previous);
                if state.undo.len() > HISTORY_LIMIT {
                    let excess = state.undo.len() - HISTORY_LIMIT;
                    state.undo.drain(0..excess);
                }
                state.redo.clear();
            });
        }
    });
}

/// Schedules the 3 second autosave, if the setting is on.
fn schedule_autosave(doc: DocRef, generation: u64) {
    if !with_state(|state| state.settings.auto_save) {
        return;
    }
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

/// Replaces the active document's text without recording history.
fn restore_text(doc: &DocRef, text: String) {
    let mut generation = 0;
    state().update(|state| {
        if let Some(index) = state.open_docs.iter().position(|open| &open.doc == doc) {
            state.active = Some(index);
            state.open_docs[index].text = text;
        }
        state.dirty = true;
        state.save_status = "未保存".to_string();
        state.save_generation = state.save_generation.wrapping_add(1);
        generation = state.save_generation;
        state.revision = state.revision.wrapping_add(1);
    });
    schedule_autosave(doc.clone(), generation);
}

pub fn undo() -> bool {
    let Some(doc) = active_doc() else {
        return false;
    };
    let mut previous = None;
    state().update(|state| {
        previous = state.undo.pop();
        if previous.is_some() {
            state.history_pending = None;
            state.history_generation = state.history_generation.wrapping_add(1);
        }
    });
    let Some(previous) = previous else {
        return false;
    };
    let current = active_text();
    mutate(|state| {
        state.redo.push(current);
        if state.redo.len() > HISTORY_LIMIT {
            let excess = state.redo.len() - HISTORY_LIMIT;
            state.redo.drain(0..excess);
        }
    });
    restore_text(&doc, previous);
    true
}

pub fn redo() -> bool {
    let Some(doc) = active_doc() else {
        return false;
    };
    let mut next = None;
    state().update(|state| {
        next = state.redo.pop();
        if next.is_some() {
            state.history_pending = None;
            state.history_generation = state.history_generation.wrapping_add(1);
        }
    });
    let Some(next) = next else {
        return false;
    };
    let current = active_text();
    mutate(|state| {
        state.undo.push(current);
        if state.undo.len() > HISTORY_LIMIT {
            let excess = state.undo.len() - HISTORY_LIMIT;
            state.undo.drain(0..excess);
        }
    });
    restore_text(&doc, next);
    true
}

// ── Dialog / toast ──

pub fn dialog() -> Option<Dialog> {
    with_state(|state| state.dialog.clone())
}

pub fn open_dialog(dialog: Dialog) {
    mutate(|state| state.dialog = Some(dialog));
}

pub fn close_dialog() {
    mutate(|state| state.dialog = None);
}

pub fn notify(message: impl Into<String>) {
    let message = message.into();
    let mut generation = 0;
    state().update(|state| {
        state.notification = Some(message);
        state.notification_generation = state.notification_generation.wrapping_add(1);
        generation = state.notification_generation;
        state.revision = state.revision.wrapping_add(1);
    });
    spawn(async move {
        timer(Duration::from_secs(3)).await;
        if state().with_untracked(|state| state.notification_generation) == generation {
            mutate(|state| state.notification = None);
        }
    });
}

pub fn notification() -> Option<String> {
    with_state(|state| state.notification.clone())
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
    let project_root = project.root_dir.clone();
    adopt(project);
    let _ = save_last_project_path(Some(&project_root));
    Ok(())
}

/// Creates a project directly inside `parent` (the folder picker flow).
pub fn create_project_in(parent: &Path, name: &str) -> Result<(), String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("作品名を入力してください".to_string());
    }
    std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let project = fs_project::create_project(name, parent)?;
    let project_root = project.root_dir.clone();
    adopt(project);
    let _ = save_last_project_path(Some(&project_root));
    Ok(())
}

pub fn open_project(path: PathBuf) -> Result<(), String> {
    let project = fs_project::load_project(&path)?;
    let root = project.root_dir.clone();
    adopt(project);
    let _ = save_last_project_path(Some(&root));
    Ok(())
}

/// Closes the project, saving a dirty document first (the old behaviour).
pub fn close_project() {
    if is_dirty() {
        let _ = save_now();
    }
    close_project_state();
}

fn close_project_state() {
    mutate(|state| {
        state.project = None;
        state.open_docs.clear();
        state.active = None;
        state.dirty = false;
        state.save_status.clear();
        state.undo.clear();
        state.redo.clear();
        state.history_pending = None;
        state.history_generation = state.history_generation.wrapping_add(1);
        state.dialog = None;
    });
    let _ = save_last_project_path(None);
}

pub fn request_close_project() {
    if is_dirty() {
        open_dialog(Dialog::CloseProject);
    } else {
        close_project_state();
    }
}

pub fn close_project_with(save: bool) {
    if save && is_dirty() {
        if let Err(message) = save_now() {
            notify(format!("保存エラー: {message}"));
            return;
        }
    }
    close_project_state();
}

pub fn delete_current_project() -> Result<(), String> {
    let Some(root) = project_root() else {
        return Err(no_project());
    };
    fs_project::delete_project(&root)?;
    mutate(|state| {
        state.project = None;
        state.open_docs.clear();
        state.active = None;
        state.dirty = false;
        state.save_status.clear();
        state.undo.clear();
        state.redo.clear();
        state.history_pending = None;
        state.history_generation = state.history_generation.wrapping_add(1);
        state.dialog = None;
    });
    save_last_project_path(None)?;
    Ok(())
}

pub fn import_project_zip(path: &Path) -> Result<(), String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let root = data_root().ok_or_else(|| "データディレクトリが見つかりません".to_string())?;
    let projects_dir = root.join("projects");
    std::fs::create_dir_all(&projects_dir).map_err(|e| e.to_string())?;
    let project = fs_project::import_project_from_zip(&bytes, &projects_dir)?;
    let project_root = project.root_dir.clone();
    adopt(project);
    let _ = save_last_project_path(Some(&project_root));
    notify("インポートしました");
    Ok(())
}

pub fn last_project_path() -> Option<PathBuf> {
    with_state(|state| state.last_project_path.clone().map(PathBuf::from))
}

pub fn save_last_project_path(path: Option<&Path>) -> Result<(), String> {
    let path = path.map(|path| path.to_string_lossy().into_owned());
    mutate(|state| {
        state.last_project_path = path.clone();
        state.settings.last_project_path = path;
    });
    let settings = global_settings();
    if let Some(path) = settings_path() {
        fs_settings::save_global_settings_to(&path, &settings)?;
    }
    Ok(())
}

// ── Export ──

pub fn export_project(format: ExportFormat, path: &Path) -> Result<(), String> {
    let Some(project) = project() else {
        return Err(no_project());
    };
    let result = match &format {
        ExportFormat::ProjectZip => crate::export::export_project_zip(&project, path),
        ExportFormat::ManuscriptZipTxt | ExportFormat::ManuscriptZipHtml => {
            crate::export::export_manuscript_zip(&project, format.clone(), path)
        }
        ExportFormat::SiteZip => crate::export::export_site_zip(&project, path),
        ExportFormat::NarouZip => crate::export::export_platform_zip(&project, "narou", path),
        ExportFormat::KakuyomuZip => {
            crate::export::export_platform_zip(&project, "kakuyomu", path)
        }
        ExportFormat::HamelnZip => crate::export::export_platform_zip(&project, "hameln", path),
    };
    match result {
        Ok(()) => {
            let name = path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default();
            notify(format!("出力しました: {name}"));
            Ok(())
        }
        Err(message) => {
            notify(format!("エクスポートエラー: {message}"));
            Err(message)
        }
    }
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

/// Adds a tale to the first chapter, creating a "本編" chapter when the
/// project has none (the old application's behaviour).
pub fn add_tale_to_first_or_new_chapter(title: &str) -> Result<(), String> {
    let title = title.trim();
    if title.is_empty() {
        return Err("話名を入力してください".to_string());
    }
    let chapter_dirs = chapters();
    if chapter_dirs.is_empty() {
        add_chapter("本編")?;
    }
    let chapter_dir = chapters()
        .into_iter()
        .next()
        .map(|chapter| chapter.dir_name)
        .ok_or_else(|| "章が見つかりません".to_string())?;
    add_tale(&chapter_dir, title)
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
    clear_history();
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

/// Closes a document, saving it first when it is the dirty active tab.
pub fn close_doc(doc: &DocRef) {
    if active_doc().as_ref() == Some(doc) && is_dirty() {
        let _ = save_now();
    }
    close_doc_discard(doc);
}

/// Closes a document without saving any pending edits.
pub fn close_doc_discard(doc: &DocRef) {
    clear_history();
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

pub fn request_close_tab(doc: DocRef) {
    if is_dirty() && active_doc().as_ref() == Some(&doc) {
        open_dialog(Dialog::CloseTab(doc));
    } else {
        close_doc_discard(&doc);
    }
}

pub fn close_tab_with(save: bool) {
    let Some(Dialog::CloseTab(doc)) = dialog() else {
        return;
    };
    if save && is_dirty() && active_doc().as_ref() == Some(&doc) {
        if let Err(message) = save_now() {
            notify(format!("保存エラー: {message}"));
            return;
        }
    }
    close_doc_discard(&doc);
    close_dialog();
}

pub fn set_active_text(text: String) {
    let mut scheduled = None;
    let mut generation = 0;
    let mut history_generation = 0;
    state().update(|state| {
        if let Some(index) = state.active {
            if let Some(open) = state.open_docs.get_mut(index) {
                let previous = std::mem::replace(&mut open.text, text);
                if state.history_pending.is_none() {
                    state.history_pending = Some(previous);
                    state.redo.clear();
                }
                scheduled = Some(open.doc.clone());
            }
        }
        state.dirty = true;
        state.save_status = "未保存".to_string();
        state.save_generation = state.save_generation.wrapping_add(1);
        generation = state.save_generation;
        state.history_generation = state.history_generation.wrapping_add(1);
        history_generation = state.history_generation;
        state.revision = state.revision.wrapping_add(1);
    });

    let Some(doc) = scheduled else {
        return;
    };
    schedule_autosave(doc.clone(), generation);
    schedule_history(doc, history_generation);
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
        let total = project_cached_total(&project);
        refresh_daily(&mut project.daily_stats, total, &today_string());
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
    clear_history();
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
    clear_history();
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
    clear_history();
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
