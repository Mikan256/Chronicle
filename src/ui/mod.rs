//! The UI shell: welcome screen or sidebar + tabs + editor area.

mod editor;
mod preview;
mod sidebar;
mod status_bar;
mod tabs;
mod toolbar;
mod welcome;

use nsh_base::theme;
use nsh_core::prelude::*;

use crate::state;

/// The whole app below the window: welcome until a project is open.
pub fn shell() -> impl IntoElement {
    view()
        .flex_1()
        .flex_col()
        .bg(move || theme().background)
        .text_color(move || theme().foreground)
        .child(
            when(
                move || state::project().is_some(),
                || workspace(),
            )
            .otherwise(welcome::welcome),
        )
}

fn workspace() -> impl IntoElement {
    // Ctrl+S (Cmd+S on macOS) saves the active document.
    on_key("mod+s", move |_stroke: &str| {
        let _ = state::save_now();
    });

    view()
        .flex_1()
        .flex_row()
        .child(sidebar::sidebar())
        .child(
            view()
                .flex_1()
                .min_w(px(0.0))
                .flex_col()
                .child(tabs::tabs())
                .child(toolbar::toolbar())
                .child(
                    view()
                        .flex_1()
                        .flex_row()
                        .min_h(px(0.0))
                        .child(editor::editor())
                        .child(
                            when(move || state::preview_visible(), preview::preview)
                                .otherwise(|| view()),
                        ),
                )
                .child(status_bar::status_bar()),
        )
}
