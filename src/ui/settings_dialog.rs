//! Settings dialog.
//!
//! Shown by `ui::mod` while `state::dialog()` is `Dialog::Settings`. Every
//! field is edited on a local copy; "保存" writes the global settings and the
//! project settings at once, "キャンセル" (or Escape) throws the copy away.

use nsh_base::{button, dialog, input, theme};
use nsh_core::prelude::*;

use crate::model::version::VERSION;
use crate::model::{PanelPosition, SidebarPosition, WritingMode};
use crate::state::{self, DeleteTarget, Dialog};

/// `(internal value, button test id, label)` for the font choices.
const FONT_FAMILIES: [(&str, &str, &str); 5] = [
    (
        "Noto Serif JP",
        "settings-font-family-noto-serif-jp",
        "Noto Serif JP",
    ),
    (
        "Noto Sans JP",
        "settings-font-family-noto-sans-jp",
        "Noto Sans JP",
    ),
    ("Yu Mincho", "settings-font-family-yu-mincho", "游明朝"),
    ("Yu Gothic", "settings-font-family-yu-gothic", "游ゴシック"),
    ("monospace", "settings-font-family-monospace", "等幅"),
];

/// Entry point used by `ui::mod`; the component gets its own scope so the
/// local working copy is fresh each time the dialog opens.
pub fn settings_dialog() -> impl IntoElement {
    settings_dialog_view()
}

#[component]
fn SettingsDialogView() -> impl IntoElement {
    let globals = state::global_settings();
    let project = state::project_settings();

    // Local working copy: nothing is persisted until "保存".
    let name = signal(state::project_title());
    let author = signal(project.author.clone());
    let description = signal(project.description.clone());
    let goal = signal(project.daily_goal.to_string());
    let font_family = signal(globals.font_family.clone());
    let font_size = signal(globals.font_size.to_string());
    let line_height = signal(format!("{:.1}", globals.line_height));
    let max_width = signal(globals.max_width.to_string());
    let writing_mode = signal(project.writing_mode);
    let preview_position = signal(project.preview_position);
    let sidebar_position = signal(project.sidebar_position);
    let indent = signal(project.indent_paragraphs);
    let auto_save = signal(globals.auto_save);
    let error = signal(None::<String>);

    let save = move || {
        let mut settings = state::global_settings();
        settings.font_family = font_family.get_untracked();
        settings.font_size = font_size
            .get_untracked()
            .trim()
            .parse::<u32>()
            .unwrap_or(16)
            .clamp(8, 32);
        settings.line_height = line_height
            .get_untracked()
            .trim()
            .parse::<f32>()
            .unwrap_or(2.0)
            .clamp(1.0, 4.0);
        settings.max_width = max_width
            .get_untracked()
            .trim()
            .parse::<u32>()
            .unwrap_or(800)
            .clamp(400, 2000);
        settings.auto_save = auto_save.get_untracked();

        if let Err(message) = state::save_global_settings(settings) {
            error.set(Some(message));
            return;
        }

        let mut project = state::project_settings();
        project.daily_goal = goal.get_untracked().trim().parse::<usize>().unwrap_or(1000);
        project.writing_mode = writing_mode.get_untracked();
        project.preview_position = preview_position.get_untracked();
        project.sidebar_position = sidebar_position.get_untracked();
        project.indent_paragraphs = indent.get_untracked();

        // Save the settings first: `update_project_info` then writes the
        // name/author/description on top of them (the reverse order would
        // replace the settings captured above, losing the author fields).
        if let Err(message) = state::update_project_settings(project) {
            error.set(Some(message));
            return;
        }
        if let Err(message) = state::update_project_info(
            &name.get_untracked(),
            &author.get_untracked(),
            &description.get_untracked(),
        ) {
            error.set(Some(message));
            return;
        }

        state::close_dialog();
        state::notify("設定を保存しました");
    };

    let cancel = move || state::close_dialog();

    let delete_project = move || {
        let Some(path) = state::project_root() else {
            return;
        };
        state::open_dialog(Dialog::ConfirmDelete(DeleteTarget::Project {
            name: state::project_title(),
            path,
        }));
    };

    let body = view()
        .flex_col()
        .gap_3()
        .p_4()
        .child(section_title("作品情報"))
        .child(field_label("作品名"))
        .child(field("settings-name", name, false))
        .child(field_label("作者名"))
        .child(field("settings-author", author, false))
        .child(field_label("説明"))
        .child(field("settings-description", description, true))
        .child(section_title("執筆目標"))
        .child(field_label("1日の目標文字数"))
        .child(numeric_field(
            "settings-goal", goal, 0.0, 100_000.0, 100.0, false,
        ))
        .child(section_title("エディタ"))
        .child(field_label("フォント"))
        .child(
            view()
                .test_id("settings-font-family")
                .flex_row()
                .gap_1()
                .children(FONT_FAMILIES.iter().map(|(value, id, label)| {
                    let value: &'static str = value;
                    choice(
                        id,
                        label,
                        move || font_family.with(|current| current == value),
                        move || font_family.set(value.to_string()),
                    )
                })),
        )
        .child(field_label("フォントサイズ (8-32)"))
        .child(numeric_field(
            "settings-font-size",
            font_size,
            8.0,
            32.0,
            1.0,
            false,
        ))
        .child(field_label("行間 (1.0-4.0)"))
        .child(numeric_field(
            "settings-line-height",
            line_height,
            1.0,
            4.0,
            0.1,
            true,
        ))
        .child(field_label("最大幅 (400-2000)"))
        .child(numeric_field(
            "settings-max-width",
            max_width,
            400.0,
            2000.0,
            50.0,
            false,
        ))
        .child(section_title("表示"))
        .child(
            view()
                .flex_row()
                .gap_4()
                .child(
                    view()
                        .flex_col()
                        .gap_1()
                        .child(field_label("書字方向"))
                        .child(
                            view()
                                .test_id("settings-writing-mode")
                                .flex_row()
                                .gap_1()
                                .child(choice(
                                    "settings-writing-mode-vertical",
                                    "縦書き",
                                    move || {
                                        writing_mode.with(|mode| *mode == WritingMode::Vertical)
                                    },
                                    move || writing_mode.set(WritingMode::Vertical),
                                ))
                                .child(choice(
                                    "settings-writing-mode-horizontal",
                                    "横書き",
                                    move || {
                                        writing_mode.with(|mode| *mode == WritingMode::Horizontal)
                                    },
                                    move || writing_mode.set(WritingMode::Horizontal),
                                )),
                        ),
                )
                .child(
                    view()
                        .flex_col()
                        .gap_1()
                        .child(field_label("プレビュー位置"))
                        .child(
                            view()
                                .test_id("settings-preview-position")
                                .flex_row()
                                .gap_1()
                                .child(choice(
                                    "settings-preview-position-right",
                                    "右",
                                    move || {
                                        preview_position
                                            .with(|position| *position == PanelPosition::Right)
                                    },
                                    move || preview_position.set(PanelPosition::Right),
                                ))
                                .child(choice(
                                    "settings-preview-position-bottom",
                                    "下",
                                    move || {
                                        preview_position
                                            .with(|position| *position == PanelPosition::Bottom)
                                    },
                                    move || preview_position.set(PanelPosition::Bottom),
                                )),
                        ),
                ),
        )
        .child(
            view()
                .flex_row()
                .gap_4()
                .child(
                    view()
                        .flex_col()
                        .gap_1()
                        .child(field_label("サイドバー位置"))
                        .child(
                            view()
                                .test_id("settings-sidebar-position")
                                .flex_row()
                                .gap_1()
                                .child(choice(
                                    "settings-sidebar-position-left",
                                    "左",
                                    move || {
                                        sidebar_position
                                            .with(|position| *position == SidebarPosition::Left)
                                    },
                                    move || sidebar_position.set(SidebarPosition::Left),
                                ))
                                .child(choice(
                                    "settings-sidebar-position-right",
                                    "右",
                                    move || {
                                        sidebar_position
                                            .with(|position| *position == SidebarPosition::Right)
                                    },
                                    move || sidebar_position.set(SidebarPosition::Right),
                                )),
                        ),
                )
                .child(
                    view()
                        .flex_col()
                        .gap_1()
                        .child(field_label("段落の字下げ"))
                        .child(
                            view()
                                .flex_row()
                                .gap_1()
                                .child(choice(
                                    "settings-indent",
                                    "字下げ",
                                    move || indent.get(),
                                    move || indent.update(|value| *value = !*value),
                                ))
                                .child(choice(
                                    "settings-auto-save",
                                    "自動保存",
                                    move || auto_save.get(),
                                    move || auto_save.update(|value| *value = !*value),
                                )),
                        ),
                ),
        )
        .child(section_title("危険な操作"))
        .child(
            text("プロジェクトを完全に削除します。この操作は元に戻せません。")
                .text_sm()
                .text_color(move || theme().muted_foreground),
        )
        .child(
            button()
                .test_id("settings-delete-project")
                .on_press(delete_project)
                .px_3()
                .py_1()
                .rounded(move || theme().radius)
                .bg(move || theme().destructive)
                .active(|style| style.opacity(0.6))
                .child(
                    text("プロジェクトを削除")
                        .text_color(move || theme().primary_foreground),
                ),
        );

    dialog()
        .close_on_escape(true)
        .close_on_backdrop_press(false)
        .on_cancel(move || state::close_dialog())
        .child(
            view()
                .absolute()
                .top(px(0.0))
                .left(px(0.0))
                .right(px(0.0))
                .bottom(px(0.0))
                .flex_col()
                .items_center()
                .justify_center()
                // Backdrop: a press outside the card dismisses the dialog.
                .child(
                    view()
                        .absolute()
                        .top(px(0.0))
                        .left(px(0.0))
                        .right(px(0.0))
                        .bottom(px(0.0))
                        .bg(AdaptiveColor::rgb(0x000000, 0x000000).opacity(0.45))
                        .on_press(move |_: &PressEvent| state::close_dialog()),
                )
                .child(
                    view()
                        .test_id("settings-dialog")
                        .w(px(620.0))
                        .h(px(560.0))
                        .flex_col()
                        .rounded(move || theme().radius)
                        .border_1()
                        .border_color(move || theme().border)
                        .bg(move || theme().card)
                        .child(
                            view()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .px_4()
                                .py_3()
                                .border_b_1()
                                .border_b_color(move || theme().border)
                                .child(
                                    text("設定")
                                        .font_weight(FontWeight::BOLD)
                                        .text_lg()
                                        .text_color(move || theme().card_foreground),
                                )
                                .child(
                                    text(SharedString::from(format!("Chronicle v{VERSION}")))
                                        .text_sm()
                                        .text_color(move || theme().muted_foreground),
                                ),
                        )
                        .child(
                            scroll()
                                .flex_1()
                                .min_h(px(0.0))
                                .child(body),
                        )
                        .child(
                            view()
                                .flex_col()
                                .gap_2()
                                .px_4()
                                .py_3()
                                .border_t_1()
                                .border_t_color(move || theme().border)
                                .child(
                                    text(move || {
                                        SharedString::from(error.get().unwrap_or_default())
                                    })
                                    .text_sm()
                                    .text_color(move || theme().destructive),
                                )
                                .child(
                                    view()
                                        .flex_row()
                                        .justify_between()
                                        .items_center()
                                        .gap_2()
                                        .child(
                                            text("保存するとアプリ全体と作品の設定に反映されます。")
                                                .text_sm()
                                                .text_color(move || theme().muted_foreground),
                                        )
                                        .child(
                                            view()
                                                .flex_row()
                                                .gap_2()
                                                .child(
                                                    button()
                                                        .test_id("settings-cancel")
                                                        .on_press(cancel)
                                                        .px_3()
                                                        .py_1()
                                                        .rounded(move || theme().radius)
                                                        .bg(move || theme().muted)
                                                        .active(|style| style.opacity(0.6))
                                                        .child(
                                                            text("キャンセル").text_color(
                                                                move || theme().muted_foreground,
                                                            ),
                                                        ),
                                                )
                                                .child(
                                                    button()
                                                        .test_id("settings-save")
                                                        .on_press(save)
                                                        .px_3()
                                                        .py_1()
                                                        .rounded(move || theme().radius)
                                                        .bg(move || theme().primary)
                                                        .active(|style| style.opacity(0.6))
                                                        .child(text("保存").text_color(
                                                            move || theme().primary_foreground,
                                                        )),
                                                ),
                                        ),
                                ),
                        ),
                ),
        )
}

fn section_title(label: &'static str) -> impl IntoElement {
    text(label)
        .font_weight(FontWeight::BOLD)
        .text_color(move || theme().foreground)
}

fn field_label(label: &'static str) -> impl IntoElement {
    text(label)
        .text_sm()
        .text_color(move || theme().muted_foreground)
}

fn field(id: &'static str, value: Signal<String>, multiline: bool) -> impl IntoElement {
    input()
        .test_id(id)
        .value(move || value.get())
        .on_change(move |text: &str| value.set(text.to_owned()))
        .multiline(multiline)
        .px_2()
        .py_1()
        .border_1()
        .border_color(move || theme().input)
        .rounded(move || theme().radius)
        .bg(move || theme().background)
        .text_color(move || theme().foreground)
}

/// A text input with − / + buttons. The text stays as typed while editing
/// and is parsed and clamped on save; the buttons clamp immediately.
fn numeric_field(
    id: &'static str,
    value: Signal<String>,
    min: f32,
    max: f32,
    step: f32,
    decimals: bool,
) -> impl IntoElement {
    let format_value = move |number: f32| -> String {
        if decimals {
            format!("{number:.1}")
        } else {
            format!("{}", number as u32)
        }
    };
    let decrease = move || {
        let current = value.get_untracked().trim().parse::<f32>().unwrap_or(min);
        value.set(format_value((current - step).clamp(min, max)));
    };
    let increase = move || {
        let current = value.get_untracked().trim().parse::<f32>().unwrap_or(min);
        value.set(format_value((current + step).clamp(min, max)));
    };

    view()
        .flex_row()
        .items_center()
        .gap_1()
        .child(
            button()
                .test_id(&format!("{id}-decrease"))
                .on_press(decrease)
                .px_2()
                .py_1()
                .rounded(move || theme().radius)
                .bg(move || theme().muted)
                .active(|style| style.opacity(0.6))
                .child(text("-").text_color(move || theme().muted_foreground)),
        )
        .child(
            input()
                .test_id(id)
                .value(move || value.get())
                .on_change(move |text: &str| value.set(text.to_owned()))
                .w(px(96.0))
                .px_2()
                .py_1()
                .border_1()
                .border_color(move || theme().input)
                .rounded(move || theme().radius)
                .bg(move || theme().background)
                .text_color(move || theme().foreground),
        )
        .child(
            button()
                .test_id(&format!("{id}-increase"))
                .on_press(increase)
                .px_2()
                .py_1()
                .rounded(move || theme().radius)
                .bg(move || theme().muted)
                .active(|style| style.opacity(0.6))
                .child(text("+").text_color(move || theme().muted_foreground)),
        )
}

fn choice(
    id: &'static str,
    label: &'static str,
    selected: impl Fn() -> bool + Copy + 'static,
    press: impl Fn() + 'static,
) -> impl IntoElement {
    button()
        .test_id(id)
        .on_press(press)
        .px_2()
        .py_1()
        .rounded(move || theme().radius)
        .bg(move || {
            if selected() {
                theme().primary
            } else {
                theme().muted
            }
        })
        .active(|style| style.opacity(0.6))
        .child(text(label).text_color(move || {
            if selected() {
                theme().primary_foreground
            } else {
                theme().muted_foreground
            }
        }))
}
