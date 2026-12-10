//! Tab strip: one tab per open document.

use nsh_base::{button, theme};
use nsh_core::prelude::*;

use crate::model::DocRef;
use crate::state;

/// The original tab label: `章 / 話` for tales, the title for materials.
fn tab_label(doc: &DocRef) -> String {
    match doc {
        DocRef::Tale {
            chapter_title,
            tale_title,
            ..
        } => format!("{chapter_title} / {tale_title}"),
        DocRef::Material { title, .. } => title.clone(),
    }
}

pub(crate) fn tabs() -> impl IntoElement {
    when(
        move || !state::open_docs().is_empty(),
        || {
            view().test_id("tabs").flex_row().items_center().border_b_1().border_b_color(
                move || theme().border,
            ).child(each(
                move || state::open_docs(),
                |doc: &DocRef| doc.clone(),
                move |doc, index| {
                    let current = doc.get_untracked();
                    let label = tab_label(&current);
                    let press_doc = current.clone();
                    let active_border = current.clone();
                    let active_bg = current.clone();
                    let close_doc = current.clone();
                    let close_active = current.clone();
                    view()
                        .flex_row()
                        .items_center()
                        .border_b_1()
                        .border_b_color(move || {
                            if state::active_doc().as_ref() == Some(&active_border) {
                                theme().primary
                            } else {
                                theme().border
                            }
                        })
                        .bg(move || {
                            if state::active_doc().as_ref() == Some(&active_bg) {
                                theme().card
                            } else {
                                theme().background
                            }
                        })
                        .child(
                            button()
                                .test_id(&format!("tab-{}", index.get_untracked()))
                                .on_press(move || state::select_doc(press_doc.clone()))
                                .px_3()
                                .py_2()
                                .active(|s| s.opacity(0.6))
                                .child(
                                    text(SharedString::from(label))
                                        .text_color(move || theme().foreground),
                                ),
                        )
                        .child(
                            button()
                                .test_id(&format!("tab-close-{}", index.get_untracked()))
                                .on_press(move || state::request_close_tab(close_doc.clone()))
                                .px_2()
                                .py_1()
                                .rounded(move || theme().radius)
                                .active(|s| s.opacity(0.6))
                                .child(
                                    text("×").text_color(move || {
                                        if state::active_doc().as_ref() == Some(&close_active) {
                                            theme().foreground
                                        } else {
                                            theme().muted_foreground
                                        }
                                    }),
                                ),
                        )
                },
            ))
        },
    )
    .otherwise(|| view().test_id("tabs").h(px(0.0)))
}
