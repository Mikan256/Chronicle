//! Welcome screen: create a project or open an existing one.

use std::path::PathBuf;

use nsh_base::{button, input, theme};
use nsh_core::prelude::*;

use crate::state;

pub(crate) fn welcome() -> impl IntoElement {
    let name = signal(String::new());
    let error = signal(None::<String>);

    let create = move || match state::create_project(&name.get_untracked()) {
        Ok(()) => {
            name.set(String::new());
            error.set(None);
        }
        Err(message) => error.set(Some(message)),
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
                        .child(text("作成").text_color(move || theme().primary_foreground)),
                ),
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
                        let path = item.get_untracked().1;
                        let open_error = error;
                        button()
                            .test_id(&format!("project-{}", index.get_untracked()))
                            .on_press(move || {
                                if let Err(message) = state::open_project(path.clone()) {
                                    open_error.set(Some(message));
                                }
                            })
                            .w_full()
                            .px_3()
                            .py_2()
                            .rounded(move || theme().radius)
                            .bg(move || theme().card)
                            .active(|s| s.opacity(0.6))
                            .child(
                                text(move || SharedString::from(item.get().0))
                                    .text_color(move || theme().card_foreground),
                            )
                    },
                )),
        )
}
