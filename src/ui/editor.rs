//! The text editor for the active document.

use nsh_base::{input, theme};
use nsh_core::element::{ElementRef, Selection};
use nsh_core::keymap::When;
use nsh_core::LineHeight;
use nsh_core::prelude::*;

use crate::model::DocRef;
use crate::state;

use super::formatting_bar::{apply_format, FormatKind};

/// Where the caret or selection is in the active document (UTF-16 units).
#[derive(Clone, Copy, Default, PartialEq)]
struct Editing {
    start: u32,
    end: u32,
}

fn editing() -> Signal<Editing> {
    global::<Editing>()
}

/// The input's handle, kept so the formatting bar and shortcuts can move the
/// caret after replacing the text.
#[derive(Clone, Default, PartialEq)]
struct EditorTarget(Option<ElementRef>);

fn editor_target() -> Signal<EditorTarget> {
    global::<EditorTarget>()
}

/// The current selection of the active input, as `(start, end)`.
fn selection() -> (u32, u32) {
    editing().with_untracked(|editing| (editing.start, editing.end))
}

/// Applies a formatting action to the active document through the pure
/// [`apply_format`], then restores the caret the formatter asked for.
pub(crate) fn apply(kind: FormatKind) {
    let text = state::active_text();
    let (new_text, (start, end)) = apply_format(&text, selection(), kind);

    editing().set(Editing { start, end });
    state::set_active_text(new_text);

    if let Some(handle) = editor_target().with_untracked(|target| target.0) {
        handle.set_selection(start, end);
        handle.focus();
    }
}

/// The editable area of the workspace.
pub fn editor() -> impl IntoElement {
    let handle = element_ref();
    let target = editor_target();
    if target.with_untracked(|target| target.0) != Some(handle) {
        target.set(EditorTarget(Some(handle)));
    }

    // Ctrl+B / Ctrl+I. The keymap takes these before the focused input, as
    // it does for Ctrl+S in the shell.
    on_key("mod+b", move |_stroke: &str| apply(FormatKind::Bold));
    on_key("mod+i", move |_stroke: &str| apply(FormatKind::Italic));
    // Undo/redo. A focused input uses these keystrokes for its own editing,
    // so the default bindings never fire; `When::Always` makes the app
    // history win over the platform's (the shell's Auto bindings stay for
    // when nothing is being edited).
    on_key_with(
        "mod+z",
        KeyOptions {
            when: When::Always,
            ..Default::default()
        },
        move |_stroke: &str| {
            state::undo();
        },
    );
    on_key_with(
        "mod+y",
        KeyOptions {
            when: When::Always,
            ..Default::default()
        },
        move |_stroke: &str| {
            state::redo();
        },
    );
    on_key_with(
        "mod+shift+z",
        KeyOptions {
            when: When::Always,
            ..Default::default()
        },
        move |_stroke: &str| {
            state::redo();
        },
    );
    // Esc drops the focus, matching the original editor.
    on_key("escape", move |_stroke: &str| {
        if let Some(handle) = editor_target().with_untracked(|target| target.0) {
            handle.blur();
        }
    });

    view()
        .flex_1()
        .min_w(px(0.0))
        .min_h(px(0.0))
        .flex_col()
        .bg(move || theme().background)
        .child(
            when(move || state::active_doc().is_some(), move || {
                editor_input(handle)
            })
            .otherwise(empty_hint),
        )
}

fn editor_input(handle: ElementRef) -> impl IntoElement {
    view()
        .flex_1()
        .min_h(px(0.0))
        .flex_col()
        .items_center()
        .child(
            view()
                .w_full()
                .flex_1()
                .min_h(px(0.0))
                .max_w(move || px(state::global_settings().max_width as f32))
                .flex_col()
                .child(
                    input()
                        .test_id("editor")
                        .element_ref(&handle)
                        .multiline(true)
                        .value(move || state::active_text())
                        .placeholder(move || placeholder())
                        .on_change(|value: &str| state::set_active_text(value.to_owned()))
                        .on_selection_change(move |selection: &Selection| {
                            editing().set(Editing {
                                start: selection.start,
                                end: selection.end,
                            });
                        })
                        .on_key_press(move |key: &str| enter_after_quote(key))
                        .flex_1()
                        .min_h(px(0.0))
                        .p_4()
                        .font_family(move || SharedString::from(state::global_settings().font_family))
                        .text_size(move || px(state::global_settings().font_size as f32))
                        .line_height(move || {
                            LineHeight::Multiple(state::global_settings().line_height)
                        })
                        .bg(move || theme().background)
                        .text_color(move || theme().foreground),
                ),
        )
}

/// After `」` the original editor inserts a blank line on Enter.
fn enter_after_quote(key: &str) {
    if key != "Enter" {
        return;
    }
    let text = state::active_text();
    if !text.ends_with('」') && !text.ends_with("」\n") {
        return;
    }
    let (start, _end) = selection();
    if start as usize != text.encode_utf16().count() {
        return;
    }
    let Some(handle) = editor_target().with_untracked(|target| target.0) else {
        return;
    };
    if text.ends_with("」\n") {
        handle.insert_text("\n");
    } else {
        handle.insert_text("\n\n");
    }
}

/// `「{tale}」を書き始めましょう...`, `「{material}」の内容を入力...`, or the
/// hint when no document is open.
fn placeholder() -> String {
    match state::active_doc() {
        Some(DocRef::Tale { tale_title, .. }) => {
            format!("「{tale_title}」を書き始めましょう...")
        }
        Some(DocRef::Material { title, .. }) => {
            format!("「{title}」の内容を入力...")
        }
        None => "章・話を選択してください".to_string(),
    }
}

fn empty_hint() -> impl IntoElement {
    view()
        .flex_1()
        .items_center()
        .justify_center()
        .p_4()
        .child(
            text("章・話を選択してください")
                .test_id("editor-empty")
                .text_color(move || theme().muted_foreground),
        )
}
