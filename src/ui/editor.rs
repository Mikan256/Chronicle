//! The text editor for the active document.

use nsh_base::{input, theme};
use nsh_core::prelude::*;

use crate::state;

/// The editable area of the workspace.
pub fn editor() -> impl IntoElement {
    view()
        .flex_1()
        .min_w(px(0.0))
        .min_h(px(0.0))
        .flex_col()
        .bg(move || theme().background)
        .child(
            when(move || state::active_doc().is_some(), editor_input).otherwise(empty_hint),
        )
}

fn editor_input() -> impl IntoElement {
    input()
        .test_id("editor")
        .multiline(true)
        .value(move || state::active_text())
        .on_change(|value: &str| state::set_active_text(value.to_owned()))
        .flex_1()
        .min_h(px(0.0))
        .p_6()
        .bg(move || theme().background)
        .text_color(move || theme().foreground)
}

fn empty_hint() -> impl IntoElement {
    view()
        .flex_1()
        .items_center()
        .justify_center()
        .p_4()
        .child(
            text("話を選択してください")
                .test_id("editor-empty")
                .text_color(move || theme().muted_foreground),
        )
}
