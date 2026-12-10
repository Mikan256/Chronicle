use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DailyStats {
    pub last_date: String,
    pub start_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub name: String,
    pub root_dir: PathBuf,
    pub chapters: Vec<ChapterEntry>,
    #[serde(default)]
    pub materials: Vec<MaterialEntry>,
    pub settings: ProjectSettings,
    #[serde(default)]
    pub daily_stats: DailyStats,
}

impl Project {
    pub fn new(name: &str, root_dir: PathBuf) -> Self {
        Self {
            name: name.to_string(),
            root_dir,
            chapters: Vec::new(),
            materials: Vec::new(),
            settings: ProjectSettings::default(),
            daily_stats: DailyStats::default(),
        }
    }

    pub fn sanitize_name(s: &str, max: usize) -> String {
        s.chars()
            .take(max)
            .collect::<String>()
            .replace(|c: char| !c.is_alphanumeric() && c != ' ' && c != '-' && c != '_', "")
            .trim()
            .to_string()
    }

    // ── Chapters ──

    pub fn add_chapter(&mut self, title: &str) -> ChapterEntry {
        let order = self.chapters.len();
        let safe = Self::sanitize_name(title, 20).replace(' ', "-");
        let dir_name = format!("{:02}-{}", order + 1, if safe.is_empty() { "無題" } else { &safe });
        let entry = ChapterEntry {
            title: title.to_string(),
            dir_name,
            order,
            tales: Vec::new(),
        };
        self.chapters.push(entry.clone());
        entry
    }

    pub fn rename_chapter(&mut self, old_dir: &str, new_title: &str) -> Option<String> {
        let entry = self.chapters.iter_mut().find(|c| c.dir_name == old_dir)?;
        let safe = Self::sanitize_name(new_title, 20).replace(' ', "-");
        let new_dir = format!("{:02}-{}", entry.order + 1, if safe.is_empty() { "無題" } else { &safe });
        entry.title = new_title.to_string();
        entry.dir_name = new_dir.clone();
        Some(new_dir)
    }

    pub fn remove_chapter(&mut self, dir_name: &str) {
        self.chapters.retain(|c| c.dir_name != dir_name);
        for (i, c) in self.chapters.iter_mut().enumerate() {
            c.order = i;
        }
    }

    // ── Tales ──

    pub fn add_tale(&mut self, chapter_dir: &str, title: &str) -> Option<TaleEntry> {
        let ch = self.chapters.iter_mut().find(|c| c.dir_name == chapter_dir)?;
        let order = ch.tales.len();
        let safe = Self::sanitize_name(title, 30).replace(' ', "-");
        let file_name = format!(
            "{:02}-{}.md",
            order + 1,
            if safe.is_empty() { "無題" } else { &safe }
        );
        let entry = TaleEntry {
            title: title.to_string(),
            file_name,
            order,
            cached_char_count: None,
        };
        ch.tales.push(entry.clone());
        Some(entry)
    }

    pub fn rename_tale(
        &mut self,
        chapter_dir: &str,
        old_file: &str,
        new_title: &str,
    ) -> Option<(String, String)> {
        let ch = self.chapters.iter_mut().find(|c| c.dir_name == chapter_dir)?;
        let entry = ch.tales.iter_mut().find(|t| t.file_name == old_file)?;
        let safe = Self::sanitize_name(new_title, 30).replace(' ', "-");
        let new_file = format!(
            "{:02}-{}.md",
            entry.order + 1,
            if safe.is_empty() { "無題" } else { &safe }
        );
        entry.title = new_title.to_string();
        let old = entry.file_name.clone();
        entry.file_name = new_file.clone();
        Some((old, new_file))
    }

    pub fn remove_tale(&mut self, chapter_dir: &str, file_name: &str) {
        if let Some(ch) = self.chapters.iter_mut().find(|c| c.dir_name == chapter_dir) {
            ch.tales.retain(|t| t.file_name != file_name);
            for (i, t) in ch.tales.iter_mut().enumerate() {
                t.order = i;
            }
        }
    }

    // ── Materials ──

    pub fn add_material(&mut self, title: &str, category: MaterialCategory) -> MaterialEntry {
        let order = self.materials.len();
        let safe = Self::sanitize_name(title, 30).replace(' ', "-");
        let base = if safe.is_empty() { "無題" } else { &safe };
        let mut file_name = format!("{}.md", base);
        let mut counter = 1;
        while self.materials.iter().any(|m| m.file_name == file_name) {
            file_name = format!("{}-{}.md", base, counter);
            counter += 1;
        }
        let entry = MaterialEntry {
            title: title.to_string(),
            file_name,
            category,
            order,
        };
        self.materials.push(entry.clone());
        entry
    }

    pub fn rename_material(&mut self, old_file: &str, new_title: &str) -> Option<(String, String)> {
        let entry = self.materials.iter_mut().find(|m| m.file_name == old_file)?;
        let safe = Self::sanitize_name(new_title, 30).replace(' ', "-");
        let new_file = format!("{}.md", if safe.is_empty() { "無題" } else { &safe });
        entry.title = new_title.to_string();
        let old = entry.file_name.clone();
        entry.file_name = new_file.clone();
        Some((old, new_file))
    }

    pub fn remove_material(&mut self, file_name: &str) {
        self.materials.retain(|m| m.file_name != file_name);
        for (i, m) in self.materials.iter_mut().enumerate() {
            m.order = i;
        }
    }

    // ── Paths ──

    pub fn tale_path(&self, chapter_dir: &str, file_name: &str) -> PathBuf {
        self.root_dir.join("chapters").join(chapter_dir).join(file_name)
    }

    pub fn material_path(&self, file_name: &str) -> PathBuf {
        self.root_dir.join("materials").join(file_name)
    }

    pub fn project_file_path(&self) -> PathBuf {
        self.root_dir.join("chronicle.json")
    }
}

// ── Entry types ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChapterEntry {
    pub title: String,
    pub dir_name: String,
    pub order: usize,
    #[serde(default)]
    pub tales: Vec<TaleEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaleEntry {
    pub title: String,
    pub file_name: String,
    pub order: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cached_char_count: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaterialEntry {
    pub title: String,
    pub file_name: String,
    pub category: MaterialCategory,
    pub order: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum MaterialCategory {
    Character,
    World,
    Glossary,
    Timeline,
    Other(String),
}

impl MaterialCategory {
    pub fn label(&self) -> &str {
        match self {
            MaterialCategory::Character => "キャラクター",
            MaterialCategory::World => "世界観",
            MaterialCategory::Glossary => "用語集",
            MaterialCategory::Timeline => "年表",
            MaterialCategory::Other(s) => s,
        }
    }
}

// ── Settings ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectSettings {
    pub writing_mode: WritingMode,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub daily_goal: usize,
    #[serde(default)]
    pub preview_position: PanelPosition,
    #[serde(default)]
    pub sidebar_position: SidebarPosition,
    #[serde(default)]
    pub indent_paragraphs: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlobalSettings {
    pub theme_dark: bool,
    pub font_size: u32,
    pub auto_save: bool,
    pub font_family: String,
    pub line_height: f32,
    pub max_width: u32,
    #[serde(default)]
    pub last_project_path: Option<String>,
    /// Layout state, persisted so a restart restores the panel arrangement.
    #[serde(default = "default_true")]
    pub show_sidebar: bool,
    #[serde(default = "default_true")]
    pub show_editor: bool,
    #[serde(default = "default_true")]
    pub preview_visible: bool,
    #[serde(default = "default_sidebar_width")]
    pub sidebar_width: f32,
    #[serde(default = "default_preview_size")]
    pub preview_size: f32,
}

fn default_true() -> bool {
    true
}

fn default_sidebar_width() -> f32 {
    240.0
}

fn default_preview_size() -> f32 {
    360.0
}

impl Default for GlobalSettings {
    fn default() -> Self {
        Self {
            theme_dark: false,
            font_size: 16,
            auto_save: true,
            font_family: "Noto Sans JP".to_string(),
            line_height: 2.0,
            max_width: 800,
            last_project_path: None,
            show_sidebar: true,
            show_editor: true,
            preview_visible: true,
            sidebar_width: default_sidebar_width(),
            preview_size: default_preview_size(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum WritingMode {
    Vertical,
    Horizontal,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum PanelPosition {
    Right,
    Bottom,
}

impl Default for PanelPosition {
    fn default() -> Self { Self::Right }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum SidebarPosition {
    Left,
    Right,
}

impl Default for SidebarPosition {
    fn default() -> Self { Self::Left }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum ActivityTab {
    Explorer,
    Materials,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[allow(dead_code)]
pub enum MobilePage {
    Files,
    Editor,
    Preview,
}

// ── Document reference ──

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DocRef {
    Tale {
        chapter_dir: String,
        tale_file: String,
        chapter_title: String,
        tale_title: String,
    },
    Material {
        file_name: String,
        title: String,
    },
}

impl DocRef {
    #[allow(dead_code)]
    pub fn short_label(&self) -> String {
        match self {
            DocRef::Tale { tale_title, .. } => tale_title.clone(),
            DocRef::Material { title, .. } => title.clone(),
        }
    }
}



impl Default for ProjectSettings {
    fn default() -> Self {
        Self {
            writing_mode: WritingMode::Horizontal,
            author: String::new(),
            description: String::new(),
            daily_goal: 1000,
            preview_position: PanelPosition::Right,
            sidebar_position: SidebarPosition::Left,
            indent_paragraphs: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project() -> Project {
        Project::new("テスト", PathBuf::from("/virtual/project"))
    }

    // ── Project::new / sanitize_name ──

    #[test]
    fn new_project_has_empty_collections_and_default_settings() {
        let p = project();
        assert_eq!(p.name, "テスト");
        assert_eq!(p.root_dir, PathBuf::from("/virtual/project"));
        assert!(p.chapters.is_empty());
        assert!(p.materials.is_empty());
        assert_eq!(p.settings.daily_goal, 1000);
        assert_eq!(p.settings.writing_mode, WritingMode::Horizontal);
        assert_eq!(p.daily_stats.start_count, 0);
        assert_eq!(p.daily_stats.last_date, "");
    }

    #[test]
    fn sanitize_keeps_japanese_and_ascii_alnum() {
        assert_eq!(Project::sanitize_name("あいうえお", 10), "あいうえお");
        assert_eq!(Project::sanitize_name("Novel2026", 50), "Novel2026");
        assert_eq!(Project::sanitize_name("小説Chronicle2", 50), "小説Chronicle2");
    }

    #[test]
    fn sanitize_keeps_space_hyphen_underscore() {
        assert_eq!(
            Project::sanitize_name("Novel 2026_test-01", 50),
            "Novel 2026_test-01"
        );
    }

    #[test]
    fn sanitize_removes_symbols() {
        assert_eq!(Project::sanitize_name("a!b#c$d%e", 50), "abcde");
        assert_eq!(Project::sanitize_name("『小説』（改訂）", 50), "小説改訂");
    }

    #[test]
    fn sanitize_truncates_to_max_chars() {
        assert_eq!(Project::sanitize_name("あいうえおかきくけこ", 5), "あいうえお");
    }

    #[test]
    fn sanitize_truncates_before_filtering() {
        // take(max) is applied first, so symbols inside the max window consume slots.
        assert_eq!(Project::sanitize_name("!!!abcdef", 6), "abc");
    }

    #[test]
    fn sanitize_trims_surrounding_spaces() {
        assert_eq!(Project::sanitize_name("  テスト  ", 50), "テスト");
    }

    #[test]
    fn sanitize_can_return_empty() {
        assert_eq!(Project::sanitize_name("", 50), "");
        assert_eq!(Project::sanitize_name("!!!", 50), "");
        assert_eq!(Project::sanitize_name("   ", 50), "");
    }

    // ── Chapters ──

    #[test]
    fn add_chapter_builds_numbered_dir_name() {
        let mut p = project();
        let c = p.add_chapter("第一章");
        assert_eq!(c.title, "第一章");
        assert_eq!(c.dir_name, "01-第一章");
        assert_eq!(c.order, 0);
        assert!(c.tales.is_empty());
        assert_eq!(p.chapters.len(), 1);

        let c2 = p.add_chapter("第二章");
        assert_eq!(c2.dir_name, "02-第二章");
        assert_eq!(c2.order, 1);
    }

    #[test]
    fn add_chapter_empty_title_becomes_mutdai() {
        let mut p = project();
        assert_eq!(p.add_chapter("").dir_name, "01-無題");
        assert_eq!(p.add_chapter("!!!").dir_name, "02-無題");
    }

    #[test]
    fn add_chapter_replaces_spaces_with_hyphens() {
        let mut p = project();
        assert_eq!(p.add_chapter("第一 章").dir_name, "01-第一-章");
    }

    #[test]
    fn add_chapter_truncates_title_to_20_chars() {
        let mut p = project();
        let c = p.add_chapter(&"あ".repeat(25));
        assert_eq!(c.dir_name, format!("01-{}", "あ".repeat(20)));
        // Full title is preserved in the entry even though the dir is truncated.
        assert_eq!(c.title, "あ".repeat(25));
    }

    #[test]
    fn rename_chapter_updates_title_and_dir_name() {
        let mut p = project();
        let c1 = p.add_chapter("第一章");
        let c2 = p.add_chapter("第二章");

        let new_dir = p.rename_chapter(&c2.dir_name, "序章").unwrap();
        assert_eq!(new_dir, "02-序章");
        assert_eq!(p.chapters[1].dir_name, "02-序章");
        assert_eq!(p.chapters[1].title, "序章");
        // The other chapter is untouched.
        assert_eq!(p.chapters[0].dir_name, c1.dir_name);

        assert!(p.rename_chapter("存在しない", "何か").is_none());
    }

    #[test]
    fn remove_chapter_reorders_remaining_entries() {
        let mut p = project();
        let a = p.add_chapter("A");
        let b = p.add_chapter("B");
        let c = p.add_chapter("C");

        p.remove_chapter(&b.dir_name);
        assert_eq!(p.chapters.len(), 2);
        assert_eq!(p.chapters[0].dir_name, a.dir_name);
        assert_eq!(p.chapters[1].dir_name, c.dir_name);
        assert_eq!(p.chapters[0].order, 0);
        assert_eq!(p.chapters[1].order, 1);
        // Current behavior: model orders are renumbered, directory names are kept as-is.
        assert_eq!(p.chapters[1].dir_name, "03-C");

        // Removing an unknown dir is a no-op.
        p.remove_chapter("存在しない");
        assert_eq!(p.chapters.len(), 2);
    }

    // ── Tales ──

    #[test]
    fn add_tale_builds_sequential_file_names() {
        let mut p = project();
        let ch = p.add_chapter("第一章");
        let t1 = p.add_tale(&ch.dir_name, "第一話").unwrap();
        let t2 = p.add_tale(&ch.dir_name, "第二話").unwrap();

        assert_eq!(t1.title, "第一話");
        assert_eq!(t1.file_name, "01-第一話.md");
        assert_eq!(t1.order, 0);
        assert_eq!(t2.file_name, "02-第二話.md");
        assert_eq!(t2.order, 1);
        assert_eq!(p.chapters[0].tales.len(), 2);
    }

    #[test]
    fn add_tale_empty_title_becomes_mutdai() {
        let mut p = project();
        let ch = p.add_chapter("第一章");
        assert_eq!(p.add_tale(&ch.dir_name, "").unwrap().file_name, "01-無題.md");
    }

    #[test]
    fn add_tale_replaces_spaces_with_hyphens() {
        let mut p = project();
        let ch = p.add_chapter("第一章");
        assert_eq!(p.add_tale(&ch.dir_name, "第一 話").unwrap().file_name, "01-第一-話.md");
    }

    #[test]
    fn add_tale_unknown_chapter_returns_none() {
        let mut p = project();
        assert!(p.add_tale("存在しない", "第一話").is_none());
    }

    #[test]
    fn rename_tale_returns_old_and_new_file_names() {
        let mut p = project();
        let ch = p.add_chapter("第一章");
        let t = p.add_tale(&ch.dir_name, "第一話").unwrap();

        let (old, new) = p.rename_tale(&ch.dir_name, &t.file_name, "序話").unwrap();
        assert_eq!(old, "01-第一話.md");
        assert_eq!(new, "01-序話.md");
        assert_eq!(p.chapters[0].tales[0].file_name, "01-序話.md");
        assert_eq!(p.chapters[0].tales[0].title, "序話");

        assert!(p.rename_tale("存在しない", "01-序話.md", "x").is_none());
        assert!(p.rename_tale(&ch.dir_name, "存在しない.md", "x").is_none());
    }

    #[test]
    fn remove_tale_reorders_remaining_entries() {
        let mut p = project();
        let ch = p.add_chapter("第一章");
        p.add_tale(&ch.dir_name, "第一話");
        let second = p.add_tale(&ch.dir_name, "第二話").unwrap();
        p.add_tale(&ch.dir_name, "第三話");

        p.remove_tale(&ch.dir_name, &second.file_name);
        let tales = &p.chapters[0].tales;
        assert_eq!(tales.len(), 2);
        assert_eq!(tales[0].file_name, "01-第一話.md");
        assert_eq!(tales[1].file_name, "03-第三話.md");
        assert_eq!(tales[0].order, 0);
        assert_eq!(tales[1].order, 1);
    }

    // ── Materials ──

    #[test]
    fn add_material_makes_file_names_unique() {
        let mut p = project();
        let m1 = p.add_material("メモ", MaterialCategory::World);
        let m2 = p.add_material("メモ", MaterialCategory::World);
        let m3 = p.add_material("メモ", MaterialCategory::World);

        assert_eq!(m1.file_name, "メモ.md");
        assert_eq!(m1.order, 0);
        assert_eq!(m1.category, MaterialCategory::World);
        assert_eq!(m2.file_name, "メモ-1.md");
        assert_eq!(m2.order, 1);
        assert_eq!(m3.file_name, "メモ-2.md");
        assert_eq!(m3.order, 2);
    }

    #[test]
    fn add_material_empty_title_becomes_mutdai_and_stays_unique() {
        let mut p = project();
        assert_eq!(p.add_material("", MaterialCategory::Other("その他".into())).file_name, "無題.md");
        assert_eq!(p.add_material("!!!", MaterialCategory::World).file_name, "無題-1.md");
    }

    #[test]
    fn rename_material_updates_title_and_file_name() {
        let mut p = project();
        let m = p.add_material("メモ", MaterialCategory::Glossary);

        let (old, new) = p.rename_material(&m.file_name, "用語").unwrap();
        assert_eq!(old, "メモ.md");
        assert_eq!(new, "用語.md");
        assert_eq!(p.materials[0].file_name, "用語.md");
        assert_eq!(p.materials[0].title, "用語");

        assert!(p.rename_material("存在しない.md", "x").is_none());
    }

    #[test]
    fn remove_material_reorders_remaining_entries() {
        let mut p = project();
        p.add_material("A", MaterialCategory::Character);
        let b = p.add_material("B", MaterialCategory::Character);
        p.add_material("C", MaterialCategory::Character);

        p.remove_material(&b.file_name);
        assert_eq!(p.materials.len(), 2);
        assert_eq!(p.materials[0].file_name, "A.md");
        assert_eq!(p.materials[1].file_name, "C.md");
        assert_eq!(p.materials[0].order, 0);
        assert_eq!(p.materials[1].order, 1);
    }

    // ── Paths ──

    #[test]
    fn paths_are_relative_to_root_dir() {
        let p = Project::new("n", PathBuf::from("/virtual/root"));
        assert_eq!(
            p.tale_path("01-章", "01-話.md"),
            PathBuf::from("/virtual/root/chapters/01-章/01-話.md")
        );
        assert_eq!(
            p.material_path("メモ.md"),
            PathBuf::from("/virtual/root/materials/メモ.md")
        );
        assert_eq!(p.project_file_path(), PathBuf::from("/virtual/root/chronicle.json"));
    }

    // ── DocRef / settings ──

    #[test]
    fn docref_short_label_returns_title() {
        let tale = DocRef::Tale {
            chapter_dir: "01-章".into(),
            tale_file: "01-話.md".into(),
            chapter_title: "章".into(),
            tale_title: "話".into(),
        };
        assert_eq!(tale.short_label(), "話");

        let material = DocRef::Material {
            file_name: "メモ.md".into(),
            title: "メモ".into(),
        };
        assert_eq!(material.short_label(), "メモ");
    }

    #[test]
    fn project_settings_default_values() {
        let s = ProjectSettings::default();
        assert_eq!(s.writing_mode, WritingMode::Horizontal);
        assert_eq!(s.author, "");
        assert_eq!(s.description, "");
        assert_eq!(s.daily_goal, 1000);
        assert_eq!(s.preview_position, PanelPosition::Right);
        assert_eq!(s.sidebar_position, SidebarPosition::Left);
        assert!(s.indent_paragraphs);
    }

    #[test]
    fn global_settings_default_values() {
        let s = GlobalSettings::default();
        assert!(!s.theme_dark);
        assert_eq!(s.font_size, 16);
        assert!(s.auto_save);
        assert_eq!(s.font_family, "Noto Sans JP");
        assert_eq!(s.line_height, 2.0);
        assert_eq!(s.max_width, 800);
        assert!(s.last_project_path.is_none());
    }

    #[test]
    fn material_category_labels() {
        assert_eq!(MaterialCategory::Character.label(), "キャラクター");
        assert_eq!(MaterialCategory::World.label(), "世界観");
        assert_eq!(MaterialCategory::Glossary.label(), "用語集");
        assert_eq!(MaterialCategory::Timeline.label(), "年表");
        assert_eq!(MaterialCategory::Other("独自".into()).label(), "独自");
    }
}
