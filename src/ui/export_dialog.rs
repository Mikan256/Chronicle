//! Export dialog: choose a format, then a destination through `pick_save_path`.
//!
//! `ui::mod` presents this while `state::dialog()` is `Dialog::Export`. The
//! hierarchy mirrors the original Dioxus dialog: the four top-level formats,
//! plus the manuscript (txt/html) and platform (narou/kakuyomu/hameln) sub
//! choices.

use nsh_base::{button, theme};
use nsh_core::file_dialog::{FileFilter, SaveDialog};
use nsh_core::keymap::When;
use nsh_core::prelude::*;

use crate::export::ExportFormat;
use crate::state;

/// Which level of the format hierarchy is showing.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    Root,
    Manuscript,
    Platform,
}

pub fn export_dialog() -> impl IntoElement {
    let step = signal(Step::Root);
    let error = signal(None::<String>);
    let busy = signal(false);

    // Escape closes the dialog, like the original overlay. `When::Always`
    // makes it win over the focused input, which also handles Escape.
    on_key_with(
        "escape",
        KeyOptions {
            when: When::Always,
            ..Default::default()
        },
        move |_| {
            if matches!(state::dialog(), Some(state::Dialog::Export)) {
                state::close_dialog();
            }
        },
    );

    view()
        .test_id("export-dialog")
        .absolute()
        .top(px(0.0))
        .right(px(0.0))
        .bottom(px(0.0))
        .left(px(0.0))
        .flex_col()
        .items_center()
        .justify_center()
        .bg(move || theme().background)
        .child(card(step, error, busy))
}

fn card(
    step: Signal<Step>,
    error: Signal<Option<String>>,
    busy: Signal<bool>,
) -> impl IntoElement {
    view()
        .test_id("export-card")
        .w(px(480.0))
        .flex_col()
        .gap_3()
        .p_5()
        .rounded(move || theme().radius)
        .border_1()
        .border_color(move || theme().border)
        .bg(move || theme().card)
        .child(
            text(move || {
                SharedString::from(match step.get() {
                    Step::Root => "エクスポート",
                    Step::Manuscript => "原稿の出力形式",
                    Step::Platform => "投稿サイトを選択",
                })
            })
            .font_weight(FontWeight::BOLD)
            .text_lg()
            .text_color(move || theme().foreground),
        )
        .child(
            when(move || step.get() == Step::Root, move || root_options(step, error, busy))
                .otherwise(|| view()),
        )
        .child(
            when(
                move || step.get() == Step::Manuscript,
                move || manuscript_options(error, busy),
            )
            .otherwise(|| view()),
        )
        .child(
            when(
                move || step.get() == Step::Platform,
                move || platform_options(error, busy),
            )
            .otherwise(|| view()),
        )
        .child(
            when(move || busy.get(), || {
                text("出力中...")
                    .test_id("export-busy")
                    .text_sm()
                    .text_color(move || theme().muted_foreground)
            })
            .otherwise(|| view()),
        )
        .child(
            when(
                move || error.get().is_some(),
                move || {
                    text(move || SharedString::from(error.get().unwrap_or_default()))
                        .test_id("export-error")
                        .text_sm()
                        .text_color(move || theme().destructive)
                },
            )
            .otherwise(|| view()),
        )
        .child(
            view().flex_row().justify_end().child(
                button()
                    .test_id("export-cancel")
                    .on_press(state::close_dialog)
                    .px_3()
                    .py_1()
                    .rounded(move || theme().radius)
                    .border_1()
                    .border_color(move || theme().border)
                    .active(|s| s.opacity(0.6))
                    .child(text("キャンセル").text_color(move || theme().foreground)),
            ),
        )
}

fn root_options(
    step: Signal<Step>,
    error: Signal<Option<String>>,
    busy: Signal<bool>,
) -> impl IntoElement {
    view()
        .flex_col()
        .gap_2()
        .child(option_button(
            "export-project",
            "プロジェクト丸ごと (ZIP)",
            "プロジェクトの全ファイルを ZIP にまとめます。バックアップに最適です。",
            move || {
                start_export(
                    ExportFormat::ProjectZip,
                    format!("{}-backup.zip", state::project_title()),
                    error,
                    busy,
                )
            },
        ))
        .child(option_button(
            "export-site",
            "サイト出力 (ZIP)",
            "HTML サイト形式で出力します。index.html が含まれます。",
            move || start_export(ExportFormat::SiteZip, "site.zip".to_string(), error, busy),
        ))
        .child(option_button(
            "export-manuscript",
            "章・話ごとに分ける (ZIP)",
            "章ごとにフォルダを分け、各話をファイルとしてまとめます。",
            move || step.set(Step::Manuscript),
        ))
        .child(option_button(
            "export-platform",
            "投稿サイト用に出力 (ZIP)",
            "各投稿サイトの書式に変換してテキストファイルを出力します。",
            move || step.set(Step::Platform),
        ))
}

fn manuscript_options(error: Signal<Option<String>>, busy: Signal<bool>) -> impl IntoElement {
    view()
        .flex_col()
        .gap_2()
        .child(choice_button(
            "export-manuscript-txt",
            "テキスト (.txt)",
            move || {
                start_export(
                    ExportFormat::ManuscriptZipTxt,
                    "原稿_テキスト.zip".to_string(),
                    error,
                    busy,
                )
            },
        ))
        .child(choice_button(
            "export-manuscript-html",
            "HTML (.html)",
            move || {
                start_export(
                    ExportFormat::ManuscriptZipHtml,
                    "原稿_HTML.zip".to_string(),
                    error,
                    busy,
                )
            },
        ))
}

fn platform_options(error: Signal<Option<String>>, busy: Signal<bool>) -> impl IntoElement {
    view()
        .flex_col()
        .gap_2()
        .child(choice_button(
            "export-narou",
            "小説家になろう",
            move || {
                start_export(
                    ExportFormat::NarouZip,
                    "なろう投稿用.zip".to_string(),
                    error,
                    busy,
                )
            },
        ))
        .child(choice_button(
            "export-kakuyomu",
            "カクヨム",
            move || {
                start_export(
                    ExportFormat::KakuyomuZip,
                    "カクヨム投稿用.zip".to_string(),
                    error,
                    busy,
                )
            },
        ))
        .child(choice_button(
            "export-hameln",
            "ハーメルン",
            move || {
                start_export(
                    ExportFormat::HamelnZip,
                    "ハーメルン投稿用.zip".to_string(),
                    error,
                    busy,
                )
            },
        ))
}

fn option_button(
    test_id: &'static str,
    title: &'static str,
    description: &'static str,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    button()
        .test_id(test_id)
        .on_press(on_press)
        .w_full()
        .flex_col()
        .gap_1()
        .px_3()
        .py_2()
        .rounded(move || theme().radius)
        .border_1()
        .border_color(move || theme().border)
        .bg(move || theme().muted)
        .active(|s| s.opacity(0.6))
        .child(
            text(title)
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(move || theme().card_foreground),
        )
        .child(
            text(description)
                .text_sm()
                .text_color(move || theme().muted_foreground),
        )
}

fn choice_button(
    test_id: &'static str,
    label: &'static str,
    on_press: impl Fn() + 'static,
) -> impl IntoElement {
    button()
        .test_id(test_id)
        .on_press(on_press)
        .w_full()
        .px_3()
        .py_2()
        .rounded(move || theme().radius)
        .bg(move || theme().primary)
        .active(|s| s.opacity(0.6))
        .child(text(label).text_color(move || theme().primary_foreground))
}

/// Asks for a destination, then runs `state::export_project`.
///
/// `pick_save_path` is asynchronous; the answer arrives on `spawn`. A
/// cancelled pick (`Ok(None)`) leaves the dialog open and writes nothing.
fn start_export(
    format: ExportFormat,
    file_name: String,
    error: Signal<Option<String>>,
    busy: Signal<bool>,
) {
    error.set(None);
    busy.set(true);
    let answer = pick_save_path(
        SaveDialog::new()
            .file_name(file_name)
            .filter(FileFilter::new("ZIP", ["zip"])),
    );
    spawn(async move {
        match answer.await {
            Ok(Some(path)) => match state::export_project(format, &path) {
                Ok(()) => {
                    busy.set(false);
                    state::close_dialog();
                }
                Err(message) => {
                    busy.set(false);
                    error.set(Some(format!("エクスポートエラー: {message}")));
                }
            },
            Ok(None) => {
                // Cancelled: nothing is written and the dialog stays open.
                busy.set(false);
            }
            Err(message) => {
                busy.set(false);
                let message = format!("エクスポートエラー: {message}");
                state::notify(message.clone());
                error.set(Some(message));
            }
        }
    });
}
