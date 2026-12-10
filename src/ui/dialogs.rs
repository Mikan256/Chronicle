//! Modal dialogs: new project, rename, delete confirmation, and the
//! unsaved-changes prompts for closing a tab or a project.
//!
//! They are mounted by `ui::mod` through `when(...)`, so visibility is simply
//! "is this component in the tree". Every dialog closes on Escape.

use nsh_base::{button, dialog, input, theme};
use nsh_core::file_dialog::OpenDialog;
use nsh_core::prelude::*;

use crate::state::{self, DeleteTarget, Dialog, RenameTarget};

/// The common modal frame: a full-window backdrop with a centered card.
fn modal(test_id: &'static str, content: impl IntoElement) -> impl IntoElement {
    on_key("escape", |_stroke: &str| state::close_dialog());
    dialog()
        .test_id(test_id)
        .close_on_escape(true)
        .child(
            view()
                .absolute()
                .top(px(0.0))
                .left(px(0.0))
                .w_full()
                .h_full()
                .flex_col()
                .items_center()
                .justify_center()
                .bg(move || theme().foreground.opacity(0.35))
                .child(
                    view()
                        .w(px(420.0))
                        .flex_col()
                        .gap_3()
                        .p_4()
                        .rounded(move || theme().radius)
                        .border_1()
                        .border_color(move || theme().border)
                        .bg(move || theme().card)
                        .child(content),
                ),
        )
}

fn dialog_button(
    test_id: &'static str,
    label: &'static str,
    primary: bool,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    button()
        .test_id(test_id)
        .on_press(on_press)
        .px_3()
        .py_2()
        .rounded(move || theme().radius)
        .bg(move || {
            if primary {
                theme().primary
            } else {
                theme().secondary
            }
        })
        .active(|s| s.opacity(0.6))
        .child(
            text(label).text_color(move || {
                if primary {
                    theme().primary_foreground
                } else {
                    theme().secondary_foreground
                }
            }),
        )
}

fn text_field(
    test_id: &'static str,
    value: Signal<String>,
    placeholder: &'static str,
    multiline: bool,
) -> impl IntoElement {
    input()
        .test_id(test_id)
        .value(move || value.get())
        .on_change(move |text: &str| value.set(text.to_owned()))
        .placeholder(placeholder)
        .multiline(multiline)
        .w_full()
        .px_2()
        .py_1()
        .border_1()
        .border_color(move || theme().input)
        .rounded(move || theme().radius)
        .text_color(move || theme().foreground)
}

fn error_line(error: Signal<Option<String>>) -> impl IntoElement {
    text(move || SharedString::from(error.get().unwrap_or_default()))
        .text_color(move || theme().destructive)
}

// ── New project ──

pub fn new_project_dialog() -> impl IntoElement {
    let name = signal(String::new());
    let author = signal(String::new());
    let description = signal(String::new());
    let default_parent = state::data_root().map(|root| root.join("projects"));
    let parent = signal(default_parent);
    let error = signal(None::<String>);

    let pick_folder = move || {
        let answer = pick_paths(OpenDialog::folders().multiple(false));
        spawn(async move {
            if let Ok(Some(paths)) = answer.await {
                if let Some(path) = paths.into_iter().next() {
                    parent.set(Some(path));
                }
            }
        });
    };

    let create = move || {
        let name_value = name.get_untracked().trim().to_owned();
        if name_value.is_empty() {
            error.set(Some("作品名を入力してください".to_string()));
            return;
        }
        let Some(parent_dir) = parent
            .get_untracked()
            .or_else(|| state::data_root().map(|root| root.join("projects")))
        else {
            error.set(Some("データディレクトリが見つかりません".to_string()));
            return;
        };
        if let Err(message) = state::create_project_in(&parent_dir, &name_value) {
            error.set(Some(message));
            return;
        }
        let author_value = author.get_untracked();
        let description_value = description.get_untracked();
        if let Err(message) =
            state::update_project_info(&name_value, &author_value, &description_value)
        {
            error.set(Some(message));
            return;
        }
        state::close_dialog();
    };

    let folder_label = move || {
        parent
            .with(|path| {
                path.as_ref()
                    .map(|path| path.to_string_lossy().into_owned())
            })
            .unwrap_or_else(|| "既定 (projects)".to_string())
    };

    modal(
        "new-project-dialog",
        view()
            .flex_col()
            .gap_3()
            .child(
                text("新規プロジェクト")
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(move || theme().foreground),
            )
            .child(text_field(
                "new-project-dialog-name",
                name,
                "作品名",
                false,
            ))
            .child(text_field(
                "new-project-dialog-author",
                author,
                "作者",
                false,
            ))
            .child(text_field(
                "new-project-dialog-description",
                description,
                "説明",
                true,
            ))
            .child(
                view()
                    .flex_col()
                    .gap_1()
                    .child(
                        text("保存先フォルダ")
                            .text_color(move || theme().muted_foreground),
                    )
                    .child(
                        view()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            .child(
                                text(folder_label)
                                    .flex_1()
                                    .text_color(move || theme().muted_foreground),
                            )
                            .child(dialog_button(
                                "new-project-pick-folder",
                                "選択…",
                                false,
                                pick_folder,
                            )),
                    ),
            )
            .child(error_line(error))
            .child(
                view()
                    .flex_row()
                    .justify_between()
                    .gap_2()
                    .child(dialog_button("new-project-cancel", "キャンセル", false, || {
                        state::close_dialog()
                    }))
                    .child(dialog_button("new-project-create", "作成", true, create)),
            ),
    )
}

// ── Rename ──

pub fn rename_dialog() -> impl IntoElement {
    let target = match state::dialog() {
        Some(Dialog::Rename(target)) => Some(target),
        _ => None,
    };

    let initial = match &target {
        Some(RenameTarget::Chapter { title, .. }) => title.clone(),
        Some(RenameTarget::Tale { title, .. }) => title.clone(),
        Some(RenameTarget::Material { title, .. }) => title.clone(),
        None => String::new(),
    };
    let heading = match &target {
        Some(RenameTarget::Chapter { .. }) => "章の名前を変更",
        Some(RenameTarget::Tale { .. }) => "話の名前を変更",
        Some(RenameTarget::Material { .. }) => "資料の名前を変更",
        None => "名前を変更",
    };

    let value = signal(initial);
    let error = signal(None::<String>);

    let confirm = move || {
        let title = value.get_untracked();
        if title.trim().is_empty() {
            error.set(Some("名前を入力してください".to_string()));
            return;
        }
        let result = match &target {
            Some(RenameTarget::Chapter { dir_name, .. }) => {
                state::rename_chapter(dir_name, &title)
            }
            Some(RenameTarget::Tale {
                chapter_dir,
                file_name,
                ..
            }) => state::rename_tale(chapter_dir, file_name, &title),
            Some(RenameTarget::Material { file_name, .. }) => {
                state::rename_material(file_name, &title)
            }
            None => return,
        };
        match result {
            Ok(()) => state::close_dialog(),
            Err(message) => error.set(Some(message)),
        }
    };

    modal(
        "rename-dialog",
        view()
            .flex_col()
            .gap_3()
            .child(
                text(heading)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(move || theme().foreground),
            )
            .child(text_field("rename-input", value, "名前", false))
            .child(error_line(error))
            .child(
                view()
                    .flex_row()
                    .justify_between()
                    .gap_2()
                    .child(dialog_button("rename-cancel", "キャンセル", false, || {
                        state::close_dialog()
                    }))
                    .child(dialog_button("rename-ok", "変更", true, confirm)),
            ),
    )
}

// ── Delete confirmation ──

pub fn confirm_delete_dialog() -> impl IntoElement {
    let target = match state::dialog() {
        Some(Dialog::ConfirmDelete(target)) => Some(target),
        _ => None,
    };

    let (heading, subject, note) = match &target {
        Some(DeleteTarget::Chapter { title, .. }) => (
            "章を削除",
            format!("「{title}」と含まれる話をすべて削除します。"),
            true,
        ),
        Some(DeleteTarget::Tale { title, .. }) => (
            "話を削除",
            format!("「{title}」を削除します。"),
            true,
        ),
        Some(DeleteTarget::Material { title, .. }) => (
            "資料を削除",
            format!("「{title}」を削除します。"),
            true,
        ),
        Some(DeleteTarget::Project { name, .. }) => (
            "プロジェクトを削除",
            format!("「{name}」をディスクから削除します。"),
            true,
        ),
        None => ("削除", String::new(), false),
    };
    let error = signal(None::<String>);

    let confirm = move || {
        let result = match &target {
            Some(DeleteTarget::Chapter { dir_name, .. }) => state::delete_chapter(dir_name),
            Some(DeleteTarget::Tale {
                chapter_dir,
                file_name,
                ..
            }) => state::delete_tale(chapter_dir, file_name),
            Some(DeleteTarget::Material { file_name, .. }) => {
                state::delete_material(file_name)
            }
            Some(DeleteTarget::Project { path, .. }) => {
                state::open_project(path.clone()).and_then(|()| state::delete_current_project())
            }
            None => return,
        };
        match result {
            Ok(()) => state::close_dialog(),
            Err(message) => error.set(Some(message)),
        }
    };

    modal(
        "confirm-dialog",
        view()
            .flex_col()
            .gap_3()
            .child(
                text(heading)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(move || theme().foreground),
            )
            .child(text(subject).text_color(move || theme().foreground))
            .child(
                when(
                    move || note,
                    || {
                        text("この操作は元に戻せません。")
                            .text_color(move || theme().destructive)
                    },
                )
                .otherwise(|| view()),
            )
            .child(error_line(error))
            .child(
                view()
                    .flex_row()
                    .justify_between()
                    .gap_2()
                    .child(dialog_button("confirm-cancel", "キャンセル", false, || {
                        state::close_dialog()
                    }))
                    .child(dialog_button("confirm-ok", "削除", true, confirm)),
            ),
    )
}

// ── Unsaved changes ──

fn unsaved_prompt(
    test_id: &'static str,
    test_ids: (&'static str, &'static str, &'static str),
    subject: String,
    save: impl Fn() + 'static,
    discard: impl Fn() + 'static,
) -> impl IntoElement {
    let (save_id, discard_id, cancel_id) = test_ids;
    modal(
        test_id,
        view()
            .flex_col()
            .gap_3()
            .child(
                text("変更を保存しますか？")
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(move || theme().foreground),
            )
            .child(text(subject).text_color(move || theme().foreground))
            .child(
                view()
                    .flex_col()
                    .gap_2()
                    .child(dialog_button(save_id, "保存して閉じる", true, save))
                    .child(dialog_button(
                        discard_id,
                        "保存せずに閉じる",
                        false,
                        discard,
                    ))
                    .child(dialog_button(cancel_id, "キャンセル", false, || {
                        state::close_dialog()
                    })),
            ),
    )
}

pub fn close_tab_dialog() -> impl IntoElement {
    let doc = match state::dialog() {
        Some(Dialog::CloseTab(doc)) => Some(doc),
        _ => None,
    };
    let subject = doc
        .as_ref()
        .map(|doc| format!("「{}」を閉じます。", doc.short_label()))
        .unwrap_or_default();

    let prompt = unsaved_prompt(
        "close-tab-dialog",
        ("close-tab-save", "close-tab-discard", "close-tab-cancel"),
        subject,
        || state::close_tab_with(true),
        || state::close_tab_with(false),
    );
    view().child(prompt)
}

pub fn close_project_dialog() -> impl IntoElement {
    unsaved_prompt(
        "close-project-dialog",
        (
            "close-project-save",
            "close-project-discard",
            "close-project-cancel",
        ),
        "プロジェクトを閉じます。".to_string(),
        || state::close_project_with(true),
        || state::close_project_with(false),
    )
}
