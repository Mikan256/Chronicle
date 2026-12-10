//! The document toolbar: save and preview toggle.

use nsh_base::{button, theme};
use nsh_core::prelude::*;

use crate::state;

/// The bar above the editor area.
pub fn toolbar() -> impl IntoElement {
    view()
        .h(px(40.0))
        .flex_row()
        .items_center()
        .px_3()
        .gap_2()
        .border_b_1()
        .border_b_color(move || theme().border)
        .bg(move || theme().card)
        .child(
            when(move || state::active_doc().is_some(), actions).otherwise(|| view()),
        )
}

fn actions() -> impl IntoElement {
    view()
        .flex_row()
        .items_center()
        .gap_2()
        .child(save_button())
        .child(preview_toggle())
}

fn save_button() -> impl IntoElement {
    button()
        .test_id("save")
        .on_press(move || {
            let _ = state::save_now();
        })
        .px_3()
        .py_1()
        .rounded(move || theme().radius)
        .bg(move || theme().primary)
        .active(|style| style.opacity(0.6))
        .child(text("保存").text_color(move || theme().primary_foreground))
}

fn preview_toggle() -> impl IntoElement {
    button()
        .test_id("toggle-preview")
        .on_press(move || state::toggle_preview())
        .px_3()
        .py_1()
        .rounded(move || theme().radius)
        .bg(move || {
            if state::preview_visible() {
                theme().primary
            } else {
                theme().muted
            }
        })
        .active(|style| style.opacity(0.6))
        .child(
            text(move || {
                if state::preview_visible() {
                    SharedString::from("プレビュー ON")
                } else {
                    SharedString::from("プレビュー")
                }
            })
            .text_color(move || {
                if state::preview_visible() {
                    theme().primary_foreground
                } else {
                    theme().muted_foreground
                }
            }),
        )
}
