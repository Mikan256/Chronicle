//! Sidebar: project title, the chapter/tale tree, and the materials list.

use nsh_base::{button, input, theme};
use nsh_core::prelude::*;

use crate::model::DocRef;
use crate::state::{self, DeleteTarget, Dialog, RenameTarget};

pub(crate) fn sidebar() -> impl IntoElement {
    let new_chapter = signal(String::new());
    let error = signal(None::<String>);
    // Chapters start expanded; their directory names are collected here when
    // the user collapses them.
    let collapsed = signal(Vec::<String>::new());

    let add_chapter = move || match state::add_chapter(&new_chapter.get_untracked()) {
        Ok(()) => {
            new_chapter.set(String::new());
            error.set(None);
        }
        Err(message) => error.set(Some(message)),
    };

    view()
        .test_id("sidebar")
        .w_full()
        .h_full()
        .flex_shrink_0()
        .flex_col()
        .border_r_1()
        .border_r_color(move || theme().border)
        .bg(move || theme().sidebar)
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .gap_2()
                .p_3()
                .border_b_1()
                .border_b_color(move || theme().border)
                .child(
                    text(move || SharedString::from(state::project_title()))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(move || theme().sidebar_foreground),
                )
                .child(
                    button()
                        .test_id("close-project")
                        // The old application saves pending edits before
                        // closing; only a failed save leaves the project open.
                        .on_press(move || {
                            let _ = state::save_now();
                            state::request_close_project();
                        })
                        .active(|s| s.opacity(0.6))
                        .child(
                            text("閉じる").text_color(move || theme().muted_foreground),
                        ),
                ),
        )
        .child(
            scroll().flex_1().min_h(px(0.0)).child(
                view()
                    .flex_col()
                    .gap_3()
                    .p_2()
                    .child(chapter_list(collapsed, error))
                    .child(
                        view()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            .child(
                                input()
                                    .test_id("new-chapter-title")
                                    .value(move || new_chapter.get())
                                    .on_change(move |value: &str| new_chapter.set(value.to_owned()))
                                    .on_submit(move |_: &str| add_chapter())
                                    .placeholder("新しい章")
                                    .flex_1()
                                    .min_w(px(0.0))
                                    .px_2()
                                    .py_1()
                                    .border_1()
                                    .border_color(move || theme().input)
                                    .rounded(move || theme().radius)
                                    .text_color(move || theme().foreground),
                            )
                            .child(
                                button()
                                    .test_id("add-chapter")
                                    .on_press(add_chapter)
                                    .px_2()
                                    .py_1()
                                    .rounded(move || theme().radius)
                                    .bg(move || theme().primary)
                                    .active(|s| s.opacity(0.6))
                                    .child(
                                        text("章を追加")
                                            .text_color(move || theme().primary_foreground),
                                    ),
                            ),
                    )
                    .child(
                        view()
                            .h(px(1.0))
                            .bg(move || theme().border),
                    )
                    .child(materials_section(error))
                    .child(
                        text(move || {
                            SharedString::from(error.get().unwrap_or_else(String::new))
                        })
                        .text_color(move || theme().destructive),
                    ),
            ),
        )
}

fn chapter_list(
    collapsed: Signal<Vec<String>>,
    error: Signal<Option<String>>,
) -> impl IntoElement {
    view().flex_col().gap_2().child(
        // With no chapters yet, a tale button is still reachable: it creates
        // the "本編" chapter first, matching the original application.
        when(
            move || state::chapters().is_empty(),
            move || {
                let add_error = error;
                button()
                    .test_id("add-tale")
                    .on_press(move || {
                        if let Err(message) =
                            state::add_tale_to_first_or_new_chapter("新しい話")
                        {
                            add_error.set(Some(message));
                        }
                    })
                    .px_2()
                    .py_1()
                    .rounded(move || theme().radius)
                    .active(|s| s.opacity(0.6))
                    .child(
                        text("+ 話を追加")
                            .text_color(move || theme().muted_foreground),
                    )
            },
        )
        .otherwise(|| view()),
    )
    .child(each(
        move || {
            state::chapters()
                .into_iter()
                .map(|chapter| (chapter.dir_name, chapter.title))
                .collect::<Vec<(String, String)>>()
        },
        |chapter: &(String, String)| chapter.0.clone(),
        move |chapter, _index| {
            let (dir, title) = chapter.get_untracked();
            let add_error = error;
            let add_dir = dir.clone();
            let doc_dir = dir.clone();
            let toggle_dir = dir.clone();
            let rename_dir = dir.clone();
            let rename_title = title.clone();
            let delete_dir = dir.clone();
            let delete_title = title.clone();
            let open_dir = dir.clone();
            let collapsed_for_toggle = collapsed;
            let collapsed_for_label = collapsed;
            let dir_for_label = dir.clone();
            let collapsed_for_body = collapsed;
            let dir_for_body = dir.clone();
            view()
                .flex_col()
                .gap_1()
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_1()
                        .child(
                            button()
                                .test_id(&format!("toggle-chapter-{dir}"))
                                .on_press(move || {
                                    collapsed_for_toggle.update(|list| {
                                        if let Some(position) =
                                            list.iter().position(|entry| entry == &toggle_dir)
                                        {
                                            list.remove(position);
                                        } else {
                                            list.push(toggle_dir.clone());
                                        }
                                    });
                                })
                                .px_1()
                                .rounded(move || theme().radius)
                                .active(|s| s.opacity(0.6))
                                .child(
                                    text(move || {
                                        SharedString::from(
                                            if collapsed_for_label
                                                .with(|list| list.contains(&dir_for_label))
                                            {
                                                "▸"
                                            } else {
                                                "▾"
                                            },
                                        )
                                    })
                                    .text_color(move || theme().muted_foreground),
                                ),
                        )
                        .child(
                            button()
                                .on_press(move || {
                                    if let Some(chapter) = state::chapters()
                                        .into_iter()
                                        .find(|chapter| chapter.dir_name == open_dir)
                                    {
                                        if let Some(tale) = chapter.tales.into_iter().next() {
                                            state::select_doc(DocRef::Tale {
                                                chapter_dir: chapter.dir_name,
                                                tale_file: tale.file_name,
                                                chapter_title: chapter.title,
                                                tale_title: tale.title,
                                            });
                                        }
                                    }
                                })
                                .flex_1()
                                .min_w(px(0.0))
                                .active(|s| s.opacity(0.6))
                                .child(
                                    text(SharedString::from(title))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(move || theme().sidebar_foreground),
                                ),
                        )
                        .child(
                            button()
                                .test_id(&format!("rename-chapter-{rename_dir}"))
                                .on_press(move || {
                                    state::open_dialog(Dialog::Rename(RenameTarget::Chapter {
                                        dir_name: rename_dir.clone(),
                                        title: rename_title.clone(),
                                    }));
                                })
                                .px_1()
                                .rounded(move || theme().radius)
                                .active(|s| s.opacity(0.6))
                                .child(
                                    text("✎")
                                        .text_color(move || theme().muted_foreground),
                                ),
                        )
                        .child(
                            button()
                                .test_id(&format!("delete-chapter-{delete_dir}"))
                                .on_press(move || {
                                    state::open_dialog(Dialog::ConfirmDelete(
                                        DeleteTarget::Chapter {
                                            dir_name: delete_dir.clone(),
                                            title: delete_title.clone(),
                                        },
                                    ));
                                })
                                .px_1()
                                .rounded(move || theme().radius)
                                .active(|s| s.opacity(0.6))
                                .child(
                                    text("×")
                                        .text_color(move || theme().destructive),
                                ),
                        )
                        .child(
                            button()
                                .test_id(&format!("add-tale-{add_dir}"))
                                .on_press(move || {
                                    if let Err(message) = state::add_tale(&add_dir, "新しい話") {
                                        add_error.set(Some(message));
                                    }
                                })
                                .px_2()
                                .py_1()
                                .rounded(move || theme().radius)
                                .active(|s| s.opacity(0.6))
                                .child(
                                    text("+ 話")
                                        .text_color(move || theme().muted_foreground),
                                ),
                        ),
                )
                .child(when(
                    move || collapsed_for_body.with(|list| !list.contains(&dir_for_body)),
                    move || tales_list(doc_dir.clone()),
                ))
        },
    ))
}

fn tales_list(chapter_dir: String) -> impl IntoElement {
    let list_dir = chapter_dir.clone();
    view().flex_col().gap_1().pl_4().child(each(
        move || {
            state::chapters()
                .into_iter()
                .find(|chapter| chapter.dir_name == list_dir)
                .map(|chapter| {
                    chapter
                        .tales
                        .into_iter()
                        .map(|tale| (tale.file_name, tale.title))
                        .collect::<Vec<(String, String)>>()
                })
                .unwrap_or_default()
        },
        |tale: &(String, String)| tale.0.clone(),
        move |tale, _index| {
            let (tale_file, tale_title) = tale.get_untracked();
            let chapter_title = state::chapters()
                .into_iter()
                .find(|chapter| chapter.dir_name == chapter_dir)
                .map(|chapter| chapter.title)
                .unwrap_or_default();
            let doc = DocRef::Tale {
                chapter_dir: chapter_dir.clone(),
                tale_file: tale_file.clone(),
                chapter_title,
                tale_title: tale_title.clone(),
            };
            // The label is resolved from the live chapter list so a renamed
            // chapter is reflected without remounting.
            let chapter_for_doc = chapter_dir.clone();
            let file_for_doc = tale_file.clone();
            let title_for_doc = tale_title.clone();
            let label = tale_title.clone();
            let active_doc = doc.clone();
            let rename_dir = chapter_dir.clone();
            let rename_file = tale_file.clone();
            let rename_title = tale_title.clone();
            let delete_dir = chapter_dir.clone();
            let delete_file = tale_file.clone();
            let delete_title = tale_title.clone();
            view()
                .flex_row()
                .items_center()
                .gap_1()
                .child(
                    button()
                        .on_press(move || {
                            let chapter = state::chapters()
                                .into_iter()
                                .find(|chapter| chapter.dir_name == chapter_for_doc);
                            let chapter_title = chapter
                                .as_ref()
                                .map(|chapter| chapter.title.clone())
                                .unwrap_or_default();
                            state::select_doc(DocRef::Tale {
                                chapter_dir: chapter_for_doc.clone(),
                                tale_file: file_for_doc.clone(),
                                chapter_title,
                                tale_title: title_for_doc.clone(),
                            });
                        })
                        .flex_1()
                        .min_w(px(0.0))
                        .px_2()
                        .py_1()
                        .rounded(move || theme().radius)
                        .bg(move || {
                            if state::active_doc().as_ref() == Some(&active_doc) {
                                theme().accent
                            } else {
                                theme().sidebar
                            }
                        })
                        .active(|s| s.opacity(0.6))
                        .child(
                            text(SharedString::from(label))
                                .text_color(move || theme().sidebar_foreground),
                        ),
                )
                .child(
                    button()
                        .test_id(&format!("rename-tale-{rename_dir}-{rename_file}"))
                        .on_press(move || {
                            state::open_dialog(Dialog::Rename(RenameTarget::Tale {
                                chapter_dir: rename_dir.clone(),
                                file_name: rename_file.clone(),
                                title: rename_title.clone(),
                            }));
                        })
                        .px_1()
                        .rounded(move || theme().radius)
                        .active(|s| s.opacity(0.6))
                        .child(
                            text("✎")
                                .text_color(move || theme().muted_foreground),
                        ),
                )
                .child(
                    button()
                        .test_id(&format!("delete-tale-{delete_dir}-{delete_file}"))
                        .on_press(move || {
                            state::open_dialog(Dialog::ConfirmDelete(DeleteTarget::Tale {
                                chapter_dir: delete_dir.clone(),
                                file_name: delete_file.clone(),
                                title: delete_title.clone(),
                            }));
                        })
                        .px_1()
                        .rounded(move || theme().radius)
                        .active(|s| s.opacity(0.6))
                        .child(
                            text("×")
                                .text_color(move || theme().destructive),
                        ),
                )
        },
    ))
}

fn materials_section(error: Signal<Option<String>>) -> impl IntoElement {
    let add_error = error;
    view()
        .flex_col()
        .gap_1()
        .child(
            view()
                .flex_row()
                .items_center()
                .justify_between()
                .gap_1()
                .child(
                    text("資料")
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(move || theme().sidebar_foreground),
                )
                .child(
                    button()
                        .test_id("add-material")
                        .on_press(move || {
                            if let Err(message) = state::add_material("新しい資料") {
                                add_error.set(Some(message));
                            }
                        })
                        .px_2()
                        .py_1()
                        .rounded(move || theme().radius)
                        .active(|s| s.opacity(0.6))
                        .child(
                            text("資料を追加")
                                .text_color(move || theme().muted_foreground),
                        ),
                ),
        )
        .child(each(
            move || {
                state::materials()
                    .into_iter()
                    .map(|entry| {
                        (
                            entry.file_name,
                            entry.title,
                            entry.category.label().to_string(),
                        )
                    })
                    .collect::<Vec<(String, String, String)>>()
            },
            |entry: &(String, String, String)| entry.0.clone(),
            move |entry, _index| {
                let (file_name, title, category) = entry.get_untracked();
                let doc = DocRef::Material {
                    file_name: file_name.clone(),
                    title: title.clone(),
                };
                let press_doc = doc.clone();
                let active_doc = doc.clone();
                let rename_file = file_name.clone();
                let rename_title = title.clone();
                let delete_file = file_name.clone();
                let delete_title = title.clone();
                view()
                    .flex_row()
                    .items_center()
                    .gap_1()
                    .child(
                        button()
                            .on_press(move || state::select_doc(press_doc.clone()))
                            .flex_1()
                            .min_w(px(0.0))
                            .px_2()
                            .py_1()
                            .rounded(move || theme().radius)
                            .bg(move || {
                                if state::active_doc().as_ref() == Some(&active_doc) {
                                    theme().accent
                                } else {
                                    theme().sidebar
                                }
                            })
                            .active(|s| s.opacity(0.6))
                            .child(
                                view()
                                    .flex_row()
                                    .items_center()
                                    .gap_1()
                                    .child(
                                        text(SharedString::from(category))
                                            .px_1()
                                            .rounded(move || theme().radius)
                                            .bg(move || theme().muted)
                                            .text_color(move || theme().muted_foreground),
                                    )
                                    .child(
                                        text(SharedString::from(title))
                                            .text_color(move || theme().sidebar_foreground),
                                    ),
                            ),
                    )
                    .child(
                        button()
                            .test_id(&format!("rename-material-{rename_file}"))
                            .on_press(move || {
                                state::open_dialog(Dialog::Rename(RenameTarget::Material {
                                    file_name: rename_file.clone(),
                                    title: rename_title.clone(),
                                }));
                            })
                            .px_1()
                            .rounded(move || theme().radius)
                            .active(|s| s.opacity(0.6))
                            .child(
                                text("✎")
                                    .text_color(move || theme().muted_foreground),
                            ),
                    )
                    .child(
                        button()
                            .test_id(&format!("delete-material-{delete_file}"))
                            .on_press(move || {
                                state::open_dialog(Dialog::ConfirmDelete(
                                    DeleteTarget::Material {
                                        file_name: delete_file.clone(),
                                        title: delete_title.clone(),
                                    },
                                ));
                            })
                            .px_1()
                            .rounded(move || theme().radius)
                            .active(|s| s.opacity(0.6))
                            .child(
                                text("×")
                                    .text_color(move || theme().destructive),
                            ),
                    )
            },
        ))
}
