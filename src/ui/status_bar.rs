//! The status bar: character count and save state.

use nsh_base::theme;
use nsh_core::prelude::*;

use crate::state;

/// The bar below the editor area.
pub fn status_bar() -> impl IntoElement {
    view()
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
            text(move || SharedString::from(format!("文字数: {}", state::char_count())))
                .test_id("char-count")
                .text_sm()
                .text_color(move || theme().muted_foreground),
        )
        .child(
            text(move || SharedString::from(state::save_status()))
                .test_id("save-status")
                .text_sm()
                .text_color(move || theme().muted_foreground),
        )
}
