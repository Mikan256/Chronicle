//! The text editor for the active document.

use nsh_base::{input, theme};
use nsh_core::element::{Composition, ElementRef, Selection};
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

/// Where the caret is in the active document, as a fraction `0.0..=1.0`.
///
/// This mirrors the old preview scroll sync (`app.rs:508-521`), which used
/// `selectionStart / value.length`. The caret is the selection's `end`, and
/// the length is in UTF-16 units like [`Editing`]. An empty document is `0.0`.
///
/// It reads the signals reactively (no `_untracked`), so a preview effect can
/// follow typing and caret movement.
pub(crate) fn caret_ratio() -> f32 {
    let end = editing().with(|editing| editing.end);
    let len = state::active_text().encode_utf16().count();
    if len == 0 {
        0.0
    } else {
        (end as f32 / len as f32).min(1.0)
    }
}

/// Whether an input method is composing in the editor.
///
/// While it is, the composition owns the caret and the text it is about to
/// commit, so the original editor left formatting and its shortcuts alone
/// (port gap E16, old `editor.rs:97-100, 220-233`).
#[derive(Clone, Copy, Default, PartialEq)]
struct Composing(bool);

fn composing() -> Signal<Composing> {
    global::<Composing>()
}

/// The IME guard: formatting must leave the document alone while a
/// composition is in progress. Pure, so the guard is testable without a
/// platform input method.
pub(crate) fn should_skip_format(composing: bool) -> bool {
    composing
}

/// Whether the editor is composing right now.
fn is_composing() -> bool {
    composing().with_untracked(|composing| should_skip_format(composing.0))
}

/// Applies a formatting action to the active document through the pure
/// [`apply_format`], then restores the caret the formatter asked for.
pub(crate) fn apply(kind: FormatKind) {
    // The formatting bar and `mod+b`/`mod+i` both come here: one guard
    // covers every route.
    if is_composing() {
        return;
    }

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
            if is_composing() {
                return;
            }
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
            if is_composing() {
                return;
            }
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
            if is_composing() {
                return;
            }
            state::redo();
        },
    );
    // Esc drops the focus, matching the original editor. While composing it
    // cancels the composition instead, and the keymap does not see it.
    on_key("escape", move |_stroke: &str| {
        if is_composing() {
            return;
        }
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
                        // An IME's composition: the text is the input's only
                        // once committed (reported by `on_change` first), so
                        // nothing here touches the document's text.
                        .on_composition_change(move |composition: &Composition| {
                            composing().set(Composing(composition.composing));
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

/// After `」` the original editor inserts a blank line on Enter. While an
/// IME composes, Enter commits the composition instead (E16).
fn enter_after_quote(key: &str) {
    if key != "Enter" || is_composing() {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formatting_skips_only_while_composing() {
        assert!(should_skip_format(true));
        assert!(!should_skip_format(false));
    }

    #[test]
    fn composition_phase_sets_the_guard() {
        // The `Composition` event reports the phase itself; the flag mirrors
        // it, so an end (`composing: false`, empty text) returns to normal.
        // (`Composition` is `#[non_exhaustive]`: build it from `default`.)
        let mut composing = Composition::default();
        composing.composing = true;
        composing.text = "にほん".to_owned();
        assert!(should_skip_format(composing.composing));

        let ended = Composition::default();
        assert!(!should_skip_format(ended.composing));
    }
}
