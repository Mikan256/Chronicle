//! Welcome screen: create a project, open an existing one, import a ZIP.

use std::path::{Path, PathBuf};

use nsh_base::{button, input, theme};
use nsh_core::file_dialog::{FileFilter, OpenDialog};
use nsh_core::prelude::*;

use crate::state::{self, DeleteTarget, Dialog};

/// Resolves a picked folder to a project root: either the folder itself or a
/// single project directly below it (the old `resolve_project_dir`).
fn resolve_project_dir(path: &Path) -> Option<PathBuf> {
    if path.join("chronicle.json").is_file() {
        return Some(path.to_path_buf());
    }
    let entries = std::fs::read_dir(path).ok()?;
    let mut found = None;
    for entry in entries.flatten() {
        let candidate = entry.path();
        if candidate.is_dir() && candidate.join("chronicle.json").is_file() {
            if found.is_some() {
                return None;
            }
            found = Some(candidate);
        }
    }
    found
}

pub(crate) fn welcome() -> impl IntoElement {
    let name = signal(String::new());
    let author = signal(String::new());
    let description = signal(String::new());
    let error = signal(None::<String>);

    let create = move || {
        let project_name = name.get_untracked().trim().to_owned();
        if project_name.is_empty() {
            error.set(Some("作品名を入力してください".to_string()));
            return;
        }
        let author_value = author.get_untracked();
        let description_value = description.get_untracked();
        if let Err(message) = state::create_project(&project_name) {
            error.set(Some(message));
            return;
        }
        // The welcome screen is unmounted on success; report through the
        // global toast instead of this screen's signals.
        if let Err(message) =
            state::update_project_info(&project_name, &author_value, &description_value)
        {
            state::notify(format!("作品情報の保存に失敗: {message}"));
        }
    };

    let open_folder = move || {
        let answer = pick_paths(OpenDialog::folders().multiple(false));
        spawn(async move {
            match answer.await {
                Ok(Some(paths)) => {
                    let Some(path) = paths.into_iter().next() else {
                        return;
                    };
                    match resolve_project_dir(&path) {
                        Some(root) => {
                            if let Err(message) = state::open_project(root) {
                                state::notify(format!("開くエラー: {message}"));
                            }
                        }
                        None => state::notify("プロジェクトが見つかりませんでした"),
                    }
                }
                Ok(None) => {}
                Err(message) => state::notify(format!("開くエラー: {message}")),
            }
        });
    };

    let import = move || {
        let answer = pick_paths(
            OpenDialog::files()
                .multiple(false)
                .filter(FileFilter::new("ZIP", ["zip"])),
        );
        spawn(async move {
            if let Ok(Some(paths)) = answer.await {
                if let Some(path) = paths.first() {
                    if let Err(message) = state::import_project_zip(path) {
                        state::notify(format!("インポートエラー: {message}"));
                    }
                }
            }
        });
    };

    view()
        .test_id("welcome")
        .flex_1()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_4()
        .p_8()
        .bg(move || theme().background)
        .child(
            text("Chronicle")
                .font_weight(FontWeight::BOLD)
                .text_lg()
                .text_color(move || theme().foreground),
        )
        .child(
            text("小説執筆支援アプリ").text_color(move || theme().muted_foreground),
        )
        .child(
            view()
                .flex_col()
                .items_center()
                .gap_2()
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .child(
                            input()
                                .test_id("new-project-name")
                                .value(move || name.get())
                                .on_change(move |value: &str| name.set(value.to_owned()))
                                .on_submit(move |_: &str| create())
                                .placeholder("作品名")
                                .w(px(240.0))
                                .px_3()
                                .py_2()
                                .border_1()
                                .border_color(move || theme().input)
                                .rounded(move || theme().radius)
                                .text_color(move || theme().foreground),
                        )
                        .child(
                            button()
                                .test_id("create-project")
                                .disabled(move || name.with(|name| name.trim().is_empty()))
                                .on_press(create)
                                .px_4()
                                .py_2()
                                .rounded(move || theme().radius)
                                .bg(move || theme().primary)
                                .active(|s| s.opacity(0.6))
                                .disabled_style(|s| s.opacity(0.4))
                                .child(
                                    text("作成")
                                        .text_color(move || theme().primary_foreground),
                                ),
                        ),
                )
                .child(
                    input()
                        .test_id("new-project-author")
                        .value(move || author.get())
                        .on_change(move |value: &str| author.set(value.to_owned()))
                        .placeholder("作者（任意）")
                        .w(px(320.0))
                        .px_2()
                        .py_1()
                        .border_1()
                        .border_color(move || theme().input)
                        .rounded(move || theme().radius)
                        .text_color(move || theme().foreground),
                )
                .child(
                    input()
                        .test_id("new-project-description")
                        .value(move || description.get())
                        .on_change(move |value: &str| description.set(value.to_owned()))
                        .placeholder("説明（任意）")
                        .w(px(320.0))
                        .px_2()
                        .py_1()
                        .border_1()
                        .border_color(move || theme().input)
                        .rounded(move || theme().radius)
                        .text_color(move || theme().foreground),
                ),
        )
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_2()
                .child(button().test_id("open-new-project-dialog").on_press(|| {
                    state::open_dialog(Dialog::NewProject)
                }).px_3().py_2().rounded(move || theme().radius).bg(move || theme().secondary).active(|s| s.opacity(0.6)).child(
                    text("詳細作成").text_color(move || theme().secondary_foreground),
                ))
                .child(button().test_id("open-project-folder").on_press(open_folder).px_3().py_2().rounded(move || theme().radius).bg(move || theme().secondary).active(|s| s.opacity(0.6)).child(
                    text("フォルダから開く").text_color(move || theme().secondary_foreground),
                ))
                .child(button().test_id("import-project").on_press(import).px_3().py_2().rounded(move || theme().radius).bg(move || theme().secondary).active(|s| s.opacity(0.6)).child(
                    text("ZIPを取り込む").text_color(move || theme().secondary_foreground),
                )),
        )
        .child(
            text(move || {
                SharedString::from(error.get().unwrap_or_else(String::new))
            })
            .text_color(move || theme().destructive),
        )
        .child(
            view()
                .w(px(320.0))
                .flex_col()
                .gap_2()
                .child(
                    text("既存のプロジェクト")
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(move || theme().foreground),
                )
                .child(each(
                    move || state::projects(),
                    |item: &(String, PathBuf)| item.1.clone(),
                    move |item, index| {
                        let (item_name, path) = item.get_untracked();
                        let open_error = error;
                        let open_path = path.clone();
                        let delete_name = item_name.clone();
                        let delete_path = path.clone();
                        view()
                            .flex_row()
                            .items_center()
                            .gap_1()
                            .child(
                                button()
                                    .test_id(&format!("project-{}", index.get_untracked()))
                                    .on_press(move || {
                                        if let Err(message) = state::open_project(open_path.clone())
                                        {
                                            open_error.set(Some(message));
                                        }
                                    })
                                    .flex_1()
                                    .min_w(px(0.0))
                                    .px_3()
                                    .py_2()
                                    .rounded(move || theme().radius)
                                    .bg(move || theme().card)
                                    .active(|s| s.opacity(0.6))
                                    .child(
                                        text(SharedString::from(item_name))
                                            .text_color(move || theme().card_foreground),
                                    ),
                            )
                            .child(
                                button()
                                    .test_id(&format!("delete-project-{}", index.get_untracked()))
                                    .on_press(move || {
                                        state::open_dialog(Dialog::ConfirmDelete(
                                            DeleteTarget::Project {
                                                name: delete_name.clone(),
                                                path: delete_path.clone(),
                                            },
                                        ));
                                    })
                                    .px_2()
                                    .py_1()
                                    .rounded(move || theme().radius)
                                    .active(|s| s.opacity(0.6))
                                    .child(
                                        text("×")
                                            .text_color(move || theme().destructive),
                                    ),
                            )
                    },
                )),
        )
}
