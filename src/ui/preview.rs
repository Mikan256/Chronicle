//! Markdown preview of the active document.

use nsh_base::{text_view, theme};
use nsh_core::prelude::*;

use crate::state;

/// The preview panel shown to the right of the editor.
pub fn preview() -> impl IntoElement {
    view()
        .flex_1()
        .min_w(px(0.0))
        .min_h(px(0.0))
        .flex_col()
        .border_l_1()
        .border_l_color(move || theme().border)
        .bg(move || theme().card)
        .child(
            when(move || state::active_doc().is_some(), preview_body).otherwise(empty_hint),
        )
}

fn preview_body() -> impl IntoElement {
    scroll()
        .test_id("preview-scroll")
        .flex_1()
        .min_h(px(0.0))
        .p_4()
        .child(
            text_view()
                .test_id("preview")
                .markdown(move || Some(SharedString::from(state::active_text())))
                .selectable(true),
        )
}

fn empty_hint() -> impl IntoElement {
    view()
        .flex_1()
        .items_center()
        .justify_center()
        .p_4()
        .child(
            text("プレビューする話を選択してください")
                .test_id("preview-empty")
                .text_color(move || theme().muted_foreground),
        )
}
