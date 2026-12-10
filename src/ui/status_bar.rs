//! The status bar below the editor: active document, character count, save
//! state, auto-save, font size and reading time.

use nsh_base::theme;
use nsh_core::prelude::*;

use crate::model::DocRef;
use crate::state;

/// The bar below the editor area.
pub fn status_bar() -> impl IntoElement {
    // Keyboard route to the export dialog, alongside the toolbar's
    // `open-export` button (owned by another task).
    on_key("mod+shift+e", move |_| {
        state::open_dialog(state::Dialog::Export);
    });

    view()
        .test_id("status-bar")
        .h(px(24.0))
        .flex_row()
        .items_center()
        .justify_between()
        .px_3()
        .gap_3()
        .border_t_1()
        .border_t_color(move || theme().border)
        .bg(move || theme().card)
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_3()
                .child(
                    when(move || state::active_doc().is_some(), active_label)
                        .otherwise(|| view()),
                )
                .child(
                    text(move || SharedString::from(format!("文字数: {}", state::char_count())))
                        .test_id("char-count")
                        .text_sm()
                        .text_color(move || theme().muted_foreground),
                )
                // Kept in the leading group so narrow (mobile) windows always
                // show the save state; the extra statistics may scroll off.
                .child(
                    text(move || SharedString::from(state::save_status()))
                        .test_id("save-status")
                        .text_sm()
                        .text_color(move || theme().muted_foreground),
                ),
        )
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_3()
                .child(
                    text(move || {
                        SharedString::from(format!(
                            "自動保存 {}",
                            if state::global_settings().auto_save {
                                "ON"
                            } else {
                                "OFF"
                            }
                        ))
                    })
                    .test_id("autosave-status")
                    .text_sm()
                    .text_color(move || theme().muted_foreground),
                )
                .child(
                    text(move || {
                        SharedString::from(format!(
                            "フォントサイズ: {}px",
                            state::global_settings().font_size
                        ))
                    })
                    .test_id("font-size-status")
                    .text_sm()
                    .text_color(move || theme().muted_foreground),
                )
                .child(
                    text(move || {
                        SharedString::from(format!(
                            "読了時間: 約{}分",
                            state::reading_minutes()
                        ))
                    })
                    .test_id("reading-time-status")
                    .text_sm()
                    .text_color(move || theme().muted_foreground),
                ),
        )
}

fn active_label() -> impl IntoElement {
    text(move || {
        SharedString::from(match state::active_doc() {
            Some(DocRef::Tale {
                chapter_title,
                tale_title,
                ..
            }) => format!("{chapter_title} / {tale_title}"),
            Some(DocRef::Material { title, .. }) => title,
            None => String::new(),
        })
    })
    .test_id("active-doc-label")
    .text_sm()
    .text_color(move || theme().muted_foreground)
}
