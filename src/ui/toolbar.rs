//! The document toolbar: file actions, view toggles, dark mode, font size
//! and today's writing statistics.
//!
//! The component runs once, so every value shown here is a binding (a
//! closure) and every handler reads the current state when it runs.

use nsh_base::{button, theme};
use nsh_core::prelude::*;

use crate::model::version::VERSION;
use crate::state::{self, Dialog};

fn is_dark() -> bool {
    state::global_settings().theme_dark
}

fn font_size() -> u32 {
    state::global_settings().font_size
}

fn has_doc() -> bool {
    state::active_doc().is_some()
}

/// The bar above the editor area. It scrolls horizontally on narrow windows.
pub fn toolbar() -> impl IntoElement {
    scroll()
        .horizontal()
        .h(px(40.0))
        .flex_shrink_0()
        .border_b_1()
        .border_b_color(move || theme().border)
        .bg(move || theme().card)
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_1()
                .px_2()
                .child(tool(
                    "save",
                    || SharedString::from("保存"),
                    || false,
                    || !has_doc(),
                    || {
                        if state::save_now().is_ok() {
                            state::notify("保存しました");
                        }
                    },
                ))
                .child(tool(
                    "undo",
                    || SharedString::from("↶"),
                    || false,
                    || !has_doc() || !state::can_undo(),
                    || {
                        state::undo();
                    },
                ))
                .child(tool(
                    "redo",
                    || SharedString::from("↷"),
                    || false,
                    || !has_doc() || !state::can_redo(),
                    || {
                        state::redo();
                    },
                ))
                .child(separator())
                .child(tool(
                    "open-settings",
                    || SharedString::from("設定"),
                    || false,
                    || false,
                    || state::open_dialog(Dialog::Settings),
                ))
                .child(tool(
                    "exit-project",
                    || SharedString::from("閉じる"),
                    || false,
                    || false,
                    state::request_close_project,
                ))
                .child(separator())
                .child(tool(
                    "toggle-dark",
                    || {
                        SharedString::from(if is_dark() {
                            "☀ ライト"
                        } else {
                            "☾ ダーク"
                        })
                    },
                    is_dark,
                    || false,
                    || {
                        let _ = state::set_dark_mode(!is_dark());
                    },
                ))
                .child(tool(
                    "toggle-sidebar",
                    || SharedString::from("☰"),
                    state::sidebar_visible,
                    || false,
                    state::toggle_sidebar,
                ))
                .child(tool(
                    "toggle-editor",
                    || SharedString::from("E"),
                    state::editor_visible,
                    || false,
                    state::toggle_editor,
                ))
                .child(tool(
                    "toggle-preview",
                    || {
                        SharedString::from(if state::preview_visible() {
                            "プレビュー ON"
                        } else {
                            "プレビュー"
                        })
                    },
                    state::preview_visible,
                    || false,
                    state::toggle_preview,
                ))
                .child(tool(
                    "toggle-focus",
                    || SharedString::from("集中"),
                    state::focus_mode,
                    || false,
                    state::toggle_focus_mode,
                ))
                .child(separator())
                .child(tool(
                    "font-decrease",
                    || SharedString::from("A-"),
                    || false,
                    || font_size() <= 8,
                    || {
                        let _ = state::set_font_size(font_size().saturating_sub(1));
                    },
                ))
                .child(
                    text(move || SharedString::from(font_size().to_string()))
                        .text_sm()
                        .text_color(move || theme().muted_foreground),
                )
                .child(tool(
                    "font-increase",
                    || SharedString::from("A+"),
                    || false,
                    || font_size() >= 32,
                    || {
                        let _ = state::set_font_size(font_size().saturating_add(1));
                    },
                ))
                .child(separator())
                .child(tool(
                    "open-export",
                    || SharedString::from("出力"),
                    || false,
                    || !has_doc(),
                    || state::open_dialog(Dialog::Export),
                ))
                .child(separator())
                .child(stat("today-count", || {
                    SharedString::from(format!("今日 {}字", state::today_char_count()))
                }))
                .child(stat("goal-percent", || {
                    SharedString::from(format!("目標 {}%", state::daily_progress_percent()))
                }))
                .child(stat("reading-time", || {
                    SharedString::from(format!("読了 {}分", state::reading_minutes()))
                }))
                .child(
                    view()
                        .test_id("progress-bar")
                        .w(px(96.0))
                        .h(px(6.0))
                        .rounded(px(3.0))
                        .bg(move || theme().muted)
                        .child(
                            view()
                                .w(move || {
                                    px(96.0 * state::daily_progress_percent() as f32 / 100.0)
                                })
                                .h(px(6.0))
                                .rounded(px(3.0))
                                .bg(move || theme().primary),
                        ),
                )
                .child(separator())
                .child(
                    text(SharedString::from(format!("Chronicle v{VERSION}")))
                        .test_id("version-label")
                        .text_sm()
                        .text_color(move || theme().muted_foreground),
                ),
        )
}

fn tool(
    id: &'static str,
    label: impl Fn() -> SharedString + Copy + 'static,
    active: impl Fn() -> bool + Copy + 'static,
    disabled: impl Fn() -> bool + Copy + 'static,
    press: impl Fn() + 'static,
) -> impl IntoElement {
    button()
        .test_id(id)
        .disabled(disabled)
        .on_press(press)
        .px_2()
        .py_1()
        .rounded(move || theme().radius)
        .bg(move || {
            if active() {
                theme().primary
            } else {
                theme().muted
            }
        })
        .active(|style| style.opacity(0.6))
        .disabled_style(|style| style.opacity(0.4))
        .child(
            text(label).text_color(move || {
                if active() {
                    theme().primary_foreground
                } else {
                    theme().muted_foreground
                }
            }),
        )
}

fn separator() -> impl IntoElement {
    view()
        .w(px(1.0))
        .h(px(20.0))
        .flex_shrink_0()
        .bg(move || theme().border)
}

fn stat(
    id: &'static str,
    label: impl Fn() -> SharedString + Copy + 'static,
) -> impl IntoElement {
    text(label)
        .test_id(id)
        .text_sm()
        .text_color(move || theme().muted_foreground)
}
