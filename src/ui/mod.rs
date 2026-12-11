//! The UI shell: welcome screen or sidebar + tabs + editor area.

mod dialogs;
mod editor;
mod export_dialog;
mod formatting_bar;
mod preview;
mod settings_dialog;
mod sidebar;
mod status_bar;
mod tabs;
mod toolbar;
mod welcome;

use nsh_base::{button, h_resizable, resizable_panel, theme, v_resizable};
use nsh_core::prelude::*;

use crate::model::{MobilePage, PanelPosition, SidebarPosition};
use crate::state::{self, Dialog};

/// The page shown by the narrow (phone) layout.
#[derive(Clone, Copy, PartialEq)]
struct MobileNav(MobilePage);

impl Default for MobileNav {
    fn default() -> Self {
        Self(MobilePage::Editor)
    }
}

fn mobile_page() -> MobilePage {
    global::<MobileNav>().with(|nav| nav.0)
}

fn set_mobile_page(page: MobilePage) {
    global::<MobileNav>().update(|nav| nav.0 = page);
}

/// Below this width the app uses the phone layout (files / editor / preview).
fn narrow() -> bool {
    window().width.0 < 700.0
}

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
                workspace,
            )
            .otherwise(welcome::welcome),
        )
        .child(
            when(move || state::dialog().is_some(), dialog_layer)
                .otherwise(|| view()),
        )
        .child(toast())
}

fn workspace() -> impl IntoElement {
    // Ctrl+S (Cmd+S on macOS) saves the active document.
    on_key("mod+s", move |_stroke: &str| {
        if state::save_now().is_ok() {
            state::notify("保存しました");
        }
    });
    // Undo / redo, matching the original application's shortcuts.
    on_key("mod+z", move |_stroke: &str| {
        state::undo();
    });
    on_key("mod+y", move |_stroke: &str| {
        state::redo();
    });
    on_key("mod+shift+z", move |_stroke: &str| {
        state::redo();
    });

    when(narrow, mobile_workspace).otherwise(desktop_workspace)
}

fn desktop_workspace() -> impl IntoElement {
    view()
        .flex_1()
        .flex_row()
        .min_h(px(0.0))
        .child(
            when(sidebar_on_left, || {
                h_resizable()
                    .flex_1()
                    .min_h(px(0.0))
                    .on_resize(|sizes: &Vec<Points>| {
                        if let Some(size) = sizes.first() {
                            state::set_panel_sizes(size.0, state::preview_size());
                        }
                    })
                    .child(sidebar_panel())
                    .child(resizable_panel().child(main_column()))
            })
            .otherwise(|| view()),
        )
        .child(
            when(
                move || !sidebar_on_left() && !sidebar_on_right(),
                main_column,
            )
            .otherwise(|| view()),
        )
        .child(
            when(sidebar_on_right, || {
                h_resizable()
                    .flex_1()
                    .min_h(px(0.0))
                    .on_resize(|sizes: &Vec<Points>| {
                        if let Some(size) = sizes.last() {
                            state::set_panel_sizes(size.0, state::preview_size());
                        }
                    })
                    .child(resizable_panel().child(main_column()))
                    .child(sidebar_panel())
            })
            .otherwise(|| view()),
        )
}

fn sidebar_panel() -> impl IntoElement {
    resizable_panel()
        .size(px(state::sidebar_width()))
        .size_range(px(150.0)..px(500.0))
        .child(sidebar::sidebar())
}

/// The phone layout: one of files, editor or preview, with a bottom nav.
///
/// The safe area keeps the pages clear of the notch, the status bar and (in
/// landscape) the rounded corners; the bottom inset is the nav bar's, so its
/// background still reaches the surface's edge.
fn mobile_workspace() -> impl IntoElement {
    view()
        .flex_1()
        .flex_col()
        .min_h(px(0.0))
        .px_safe_area()
        .pt_safe_area()
        .child(when(
            move || mobile_page() == MobilePage::Files,
            mobile_files,
        ))
        .child(when(
            move || mobile_page() == MobilePage::Editor,
            mobile_editor,
        ))
        .child(when(
            move || mobile_page() == MobilePage::Preview,
            mobile_preview,
        ))
        .child(mobile_nav_bar())
}

fn mobile_files() -> impl IntoElement {
    view()
        .test_id("mobile-files-page")
        .flex_1()
        .min_h(px(0.0))
        .child(sidebar::sidebar())
}

fn mobile_editor() -> impl IntoElement {
    view()
        .test_id("mobile-editor-page")
        .flex_1()
        .min_h(px(0.0))
        .flex_col()
        // Keep the document above the software keyboard while it shows.
        .pb_keyboard()
        .child(tabs::tabs())
        .child(toolbar::toolbar())
        .child(
            when(move || !state::focus_mode(), formatting_bar::formatting_bar)
                .otherwise(|| view()),
        )
        .child(view().flex_1().min_h(px(0.0)).child(editor::editor()))
        .child(status_bar::status_bar())
}

fn mobile_preview() -> impl IntoElement {
    view()
        .test_id("mobile-preview-page")
        .flex_1()
        .min_h(px(0.0))
        .flex_col()
        .child(view().flex_1().min_h(px(0.0)).child(preview::preview()))
        .child(status_bar::status_bar())
}

fn mobile_nav_bar() -> impl IntoElement {
    let item = |id: &'static str, label: &'static str, page: MobilePage| {
        button()
            .test_id(id)
            .flex_1()
            .py_3()
            .items_center()
            .on_press(move || set_mobile_page(page))
            .bg(move || {
                if mobile_page() == page {
                    theme().card
                } else {
                    theme().background
                }
            })
            .child(text(label).text_color(move || {
                if mobile_page() == page {
                    theme().primary
                } else {
                    theme().muted_foreground
                }
            }))
    };
    view()
        .test_id("mobile-nav")
        .flex_shrink_0()
        .flex_col()
        // The row keeps its height; the inset below it clears the home
        // indicator while the bar's background still reaches the edge.
        .pb_safe_area()
        .border_t_1()
        .border_t_color(move || theme().border)
        .bg(move || theme().background)
        .child(
            view()
                .test_id("mobile-nav-row")
                .h(px(52.0))
                .flex_row()
                .items_center()
                .child(item("mobile-files", "ファイル", MobilePage::Files))
                .child(item("mobile-editor", "編集", MobilePage::Editor))
                .child(item("mobile-preview", "プレビュー", MobilePage::Preview)),
        )
}

fn sidebar_on_left() -> bool {
    !state::focus_mode()
        && state::sidebar_visible()
        && state::sidebar_position() == SidebarPosition::Left
}

fn sidebar_on_right() -> bool {
    !state::focus_mode()
        && state::sidebar_visible()
        && state::sidebar_position() == SidebarPosition::Right
}

fn main_column() -> impl IntoElement {
    view()
        .flex_1()
        .min_w(px(0.0))
        .min_h(px(0.0))
        .flex_col()
        .child(tabs::tabs())
        .child(toolbar::toolbar())
        .child(
            when(move || !state::focus_mode(), formatting_bar::formatting_bar)
                .otherwise(|| view()),
        )
        .child(body())
        .child(status_bar::status_bar())
}

fn body() -> impl IntoElement {
    view().flex_1().min_h(px(0.0)).child(
        when(
            move || state::preview_visible() && !state::focus_mode(),
            preview_layout,
        )
        .otherwise(editor_area),
    )
}

fn preview_layout() -> impl IntoElement {
    when(
        move || state::preview_position() == PanelPosition::Right,
        || {
            h_resizable()
                .flex_1()
                .min_h(px(0.0))
                .on_resize(|sizes: &Vec<Points>| {
                    if let Some(size) = sizes.get(1) {
                        state::set_panel_sizes(state::sidebar_width(), size.0);
                    }
                })
                .child(resizable_panel().child(editor_area()))
                .child(
                    resizable_panel()
                        .size(px(state::preview_size()))
                        .size_range(px(200.0)..px(800.0))
                        .child(preview::preview()),
                )
        },
    )
    .otherwise(|| {
        v_resizable()
            .flex_1()
            .min_h(px(0.0))
            .on_resize(|sizes: &Vec<Points>| {
                if let Some(size) = sizes.get(1) {
                    state::set_panel_sizes(state::sidebar_width(), size.0);
                }
            })
            .child(resizable_panel().child(editor_area()))
            .child(
                resizable_panel()
                    .size(px(state::preview_size()))
                    .size_range(px(200.0)..px(800.0))
                    .child(preview::preview()),
            )
    })
}

fn editor_area() -> impl IntoElement {
    when(move || state::editor_visible(), editor::editor).otherwise(|| view())
}

fn dialog_layer() -> impl IntoElement {
    view()
        // A full-window overlay: custom dialogs (export, rename, ...) position
        // themselves against it, and it keeps them above the workspace.
        .absolute()
        .top(px(0.0))
        .right(px(0.0))
        .bottom(px(0.0))
        .left(px(0.0))
        .child(
            when(
                move || matches!(state::dialog(), Some(Dialog::NewProject)),
                dialogs::new_project_dialog,
            )
            .otherwise(|| view()),
        )
        .child(
            when(
                move || matches!(state::dialog(), Some(Dialog::Settings)),
                settings_dialog::settings_dialog,
            )
            .otherwise(|| view()),
        )
        .child(
            when(
                move || matches!(state::dialog(), Some(Dialog::Export)),
                export_dialog::export_dialog,
            )
            .otherwise(|| view()),
        )
        .child(
            when(
                move || matches!(state::dialog(), Some(Dialog::Rename(_))),
                dialogs::rename_dialog,
            )
            .otherwise(|| view()),
        )
        .child(
            when(
                move || matches!(state::dialog(), Some(Dialog::ConfirmDelete(_))),
                dialogs::confirm_delete_dialog,
            )
            .otherwise(|| view()),
        )
        .child(
            when(
                move || matches!(state::dialog(), Some(Dialog::CloseTab(_))),
                dialogs::close_tab_dialog,
            )
            .otherwise(|| view()),
        )
        .child(
            when(
                move || matches!(state::dialog(), Some(Dialog::CloseProject)),
                dialogs::close_project_dialog,
            )
            .otherwise(|| view()),
        )
}

fn toast() -> impl IntoElement {
    when(
        move || state::notification().is_some(),
        || {
            view().absolute().top(px(12.0)).left(px(12.0)).child(
                view()
                    .test_id("toast")
                    .px_4()
                    .py_2()
                    .rounded(move || theme().radius)
                    .bg(move || theme().card)
                    .child(
                        text(move || {
                            SharedString::from(state::notification().unwrap_or_default())
                        })
                        .text_color(move || theme().card_foreground),
                    ),
            )
        },
    )
    .otherwise(|| view())
}
