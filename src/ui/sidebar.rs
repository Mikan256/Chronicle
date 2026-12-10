//! Sidebar: project title, chapters/tales, and materials.

use nsh_base::{button, input, theme};
use nsh_core::prelude::*;

use crate::model::DocRef;
use crate::state;

pub(crate) fn sidebar() -> impl IntoElement {
    let new_chapter = signal(String::new());
    let error = signal(None::<String>);

    let add_chapter = move || match state::add_chapter(&new_chapter.get_untracked()) {
        Ok(()) => {
            new_chapter.set(String::new());
            error.set(None);
        }
        Err(message) => error.set(Some(message)),
    };

    view()
        .test_id("sidebar")
        .w(px(240.0))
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
                        .on_press(state::close_project)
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
                    .child(chapter_list(error))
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

fn chapter_list(error: Signal<Option<String>>) -> impl IntoElement {
    each(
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
            let tales_dir = dir.clone();
            let doc_dir = dir.clone();
            let doc_chapter_title = title.clone();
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
                            text(SharedString::from(title))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(move || theme().sidebar_foreground),
                        )
                        .child(
                            button()
                                .test_id(&format!("add-tale-{dir}"))
                                .on_press(move || {
                                    if let Err(message) = state::add_tale(&dir, "新しい話") {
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
                .child(each(
                    move || {
                        state::chapters()
                            .into_iter()
                            .find(|chapter| chapter.dir_name == tales_dir)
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
                        let doc = DocRef::Tale {
                            chapter_dir: doc_dir.clone(),
                            tale_file,
                            chapter_title: doc_chapter_title.clone(),
                            tale_title,
                        };
                        let press_doc = doc.clone();
                        let active_doc = doc.clone();
                        let label = doc.short_label();
                        button()
                            .on_press(move || state::select_doc(press_doc.clone()))
                            .w_full()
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
                            )
                    },
                ))
        },
    )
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
                    .map(|entry| (entry.file_name, entry.title))
                    .collect::<Vec<(String, String)>>()
            },
            |entry: &(String, String)| entry.0.clone(),
            move |entry, _index| {
                let (file_name, title) = entry.get_untracked();
                let doc = DocRef::Material { file_name, title };
                let press_doc = doc.clone();
                let active_doc = doc.clone();
                let label = doc.short_label();
                button()
                    .on_press(move || state::select_doc(press_doc.clone()))
                    .w_full()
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
                    )
            },
        ))
}
