//! Formatting bar above the editor.
//!
//! The buttons apply Markdown formatting to the active document through
//! [`super::editor::apply`]. All of the text maths lives in the pure
//! [`apply_format`] function so it can be tested without a UI.

use nsh_base::{button, theme};
use nsh_core::prelude::*;

use crate::state;

/// The formatting actions of the original Dioxus application.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormatKind {
    Bold,
    Italic,
    H1,
    H2,
    H3,
    Quote,
    Bullet,
    Numbered,
    Link,
    Hr,
    Ruby,
}

/// Formats `text` around `selection` (UTF-16 offsets) the way the original
/// application did, returning the new text and the new selection.
///
/// Inline formats wrap the selection (or insert a sample when nothing is
/// selected); the heading, quote and list formats insert a line between two
/// newlines, keeping any selected text after it. `Hr` inserts `---`.
pub fn apply_format(
    text: &str,
    selection: (u32, u32),
    kind: FormatKind,
) -> (String, (u32, u32)) {
    let total = utf16_len(text) as u32;
    let start = selection.0.min(total);
    let end = selection.1.clamp(start, total);
    let start_byte = byte_at_utf16(text, start);
    let end_byte = byte_at_utf16(text, end);
    let before = &text[..start_byte];
    let selected = &text[start_byte..end_byte];
    let after = &text[end_byte..];
    let before_len = utf16_len(before) as u32;
    let selected_len = utf16_len(selected) as u32;
    let empty = selected.is_empty();

    match kind {
        FormatKind::Bold => {
            if empty {
                inline(before, "**太文字**", 2, 5, after, before_len)
            } else {
                let cursor = 2 + selected_len + 2;
                let formatted = format!("**{selected}**");
                inline(before, &formatted, cursor, cursor, after, before_len)
            }
        }
        FormatKind::Italic => {
            if empty {
                inline(before, "*斜体*", 1, 3, after, before_len)
            } else {
                let cursor = 1 + selected_len + 1;
                let formatted = format!("*{selected}*");
                inline(before, &formatted, cursor, cursor, after, before_len)
            }
        }
        FormatKind::H1 => block(before, selected, after, "# 見出し", before_len),
        FormatKind::H2 => block(before, selected, after, "## 見出し", before_len),
        FormatKind::H3 => block(before, selected, after, "### 見出し", before_len),
        FormatKind::Quote => block(before, selected, after, "> 引用文", before_len),
        FormatKind::Bullet => block(before, selected, after, "- 箇条書き", before_len),
        FormatKind::Numbered => block(before, selected, after, "1. 番号付き", before_len),
        FormatKind::Link => {
            if empty {
                inline(before, "[リンクテキスト](url)", 1, 7, after, before_len)
            } else {
                let formatted = format!("[{selected}](url)");
                inline(before, &formatted, 1, 1 + selected_len, after, before_len)
            }
        }
        FormatKind::Ruby => {
            if empty {
                inline(before, "{漢字|かんじ}", 1, 3, after, before_len)
            } else {
                // `{選択|ルビ}` with `ルビ` selected.
                let formatted = format!("{{{selected}|ルビ}}");
                let cursor = 1 + selected_len + 1;
                inline(before, &formatted, cursor, cursor + 2, after, before_len)
            }
        }
        FormatKind::Hr => {
            let new_text = format!("{before}\n---\n{selected}{after}");
            let cursor = before_len + 1 + 3 + 1;
            (new_text, (cursor, cursor))
        }
    }
}

fn inline(
    before: &str,
    formatted: &str,
    start: u32,
    end: u32,
    after: &str,
    before_len: u32,
) -> (String, (u32, u32)) {
    (
        format!("{before}{formatted}{after}"),
        (before_len + start, before_len + end),
    )
}

fn block(
    before: &str,
    selected: &str,
    after: &str,
    formatted: &str,
    before_len: u32,
) -> (String, (u32, u32)) {
    let new_text = format!("{before}\n{formatted}\n{selected}{after}");
    // The caret sits on the inserted line, after its marker.
    let cursor = before_len + 1 + marker_len(formatted);
    (new_text, (cursor, cursor))
}

/// Length of the marker at the start of an inserted block line (`# `,
/// `## `, `> `, `- `, `1. `).
fn marker_len(formatted: &str) -> u32 {
    let marker = formatted
        .find(|c: char| !(matches!(c, '#' | '>' | '-' | '.' | ' ') || c.is_ascii_digit()))
        .unwrap_or(formatted.len());
    marker as u32
}

fn utf16_len(text: &str) -> usize {
    text.encode_utf16().count()
}

fn byte_at_utf16(text: &str, index: u32) -> usize {
    let mut units: u32 = 0;
    for (byte, ch) in text.char_indices() {
        if units >= index {
            return byte;
        }
        units += ch.len_utf16() as u32;
    }
    text.len()
}

// ── Help panel visibility (per surface) ──

#[derive(Clone, Copy, Default, PartialEq)]
struct HelpState(bool);

fn help_open() -> Signal<HelpState> {
    global::<HelpState>()
}

/// The bar of formatting buttons; nothing in focus mode.
pub fn formatting_bar() -> impl IntoElement {
    if state::focus_mode() {
        return view();
    }

    view()
        .flex_col()
        .border_b_1()
        .border_color(move || theme().border)
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_1()
                .px_2()
                .py_1()
                .child(fmt_button("fmt-bold", "太字", FormatKind::Bold))
                .child(fmt_button("fmt-italic", "斜体", FormatKind::Italic))
                .child(separator())
                .child(fmt_button("fmt-h1", "H1", FormatKind::H1))
                .child(fmt_button("fmt-h2", "H2", FormatKind::H2))
                .child(fmt_button("fmt-h3", "H3", FormatKind::H3))
                .child(separator())
                .child(fmt_button("fmt-quote", "引用", FormatKind::Quote))
                .child(fmt_button("fmt-bullet", "• 箇条書き", FormatKind::Bullet))
                .child(fmt_button("fmt-number", "1. 番号付き", FormatKind::Numbered))
                .child(fmt_button("fmt-link", "リンク", FormatKind::Link))
                .child(fmt_button("fmt-hr", "区切り線", FormatKind::Hr))
                .child(fmt_button("fmt-ruby", "ルビ", FormatKind::Ruby))
                .child(separator())
                .child(
                    button()
                        .test_id("fmt-help")
                        .on_press(move || {
                            help_open().update(|help| help.0 = !help.0);
                        })
                        .h(px(24.0))
                        .px_2()
                        .rounded(move || theme().radius)
                        .bg(move || {
                            if help_open().with(|help| help.0) {
                                theme().accent
                            } else {
                                theme().secondary
                            }
                        })
                        .child(text("?").text_sm()),
                ),
        )
        .child(
            when(
                move || help_open().with(|help| help.0),
                help_panel,
            )
            .otherwise(|| view()),
        )
}

fn fmt_button(test_id: &'static str, label: &'static str, kind: FormatKind) -> impl IntoElement {
    button()
        .test_id(test_id)
        .on_press(move || super::editor::apply(kind))
        .h(px(24.0))
        .px_2()
        .rounded(move || theme().radius)
        .bg(move || theme().secondary)
        .active(|style| style.opacity(0.6))
        .child(text(label).text_sm())
}

fn separator() -> impl IntoElement {
    view()
        .w(px(1.0))
        .h(px(18.0))
        .flex_shrink_0()
        .bg(move || theme().border)
}

fn help_panel() -> impl IntoElement {
    view()
        .test_id("fmt-help-panel")
        .flex_col()
        .gap_1()
        .px_3()
        .py_2()
        .bg(move || theme().muted)
        .child(help_line(
            "エディタで文字を入力し、範囲を選択してからボタンを押すとMarkdown書式が挿入されます",
        ))
        .child(help_line(
            "何も選択せずにボタンを押すと、その位置に見本テキストが挿入されます",
        ))
        .child(help_line(
            "ショートカット: Ctrl+B = 太字, Ctrl+I = 斜体, Ctrl+S = 保存, Ctrl+Z = 戻す, Ctrl+Y = やり直し",
        ))
        .child(help_line("Esc でフォーカスを外します"))
        .child(help_line("右側のプレビューでMarkdownの結果を確認できます"))
}

fn help_line(message: &'static str) -> impl IntoElement {
    text(message)
        .text_sm()
        .text_color(move || theme().muted_foreground)
}

#[cfg(test)]
mod tests {
    use super::{apply_format, FormatKind};

    #[test]
    fn bold_wraps_a_selection_and_puts_the_caret_after() {
        let (text, selection) = apply_format("hello", (0, 5), FormatKind::Bold);
        assert_eq!(text, "**hello**");
        assert_eq!(selection, (9, 9));
    }

    #[test]
    fn bold_without_a_selection_inserts_the_sample() {
        let (text, selection) = apply_format("abc", (3, 3), FormatKind::Bold);
        assert_eq!(text, "abc**太文字**");
        assert_eq!(selection, (5, 8));
    }

    #[test]
    fn italic_variants() {
        assert_eq!(
            apply_format("abc", (1, 2), FormatKind::Italic),
            ("a*b*c".to_string(), (4, 4))
        );
        assert_eq!(
            apply_format("", (0, 0), FormatKind::Italic),
            ("*斜体*".to_string(), (1, 3))
        );
    }

    #[test]
    fn headings_insert_a_line() {
        let (text, selection) = apply_format("abc", (3, 3), FormatKind::H1);
        assert_eq!(text, "abc\n# 見出し\n");
        assert_eq!(selection, (6, 6));

        let (text, selection) = apply_format("", (0, 0), FormatKind::H2);
        assert_eq!(text, "\n## 見出し\n");
        assert_eq!(selection, (4, 4));

        let (text, selection) = apply_format("", (0, 0), FormatKind::H3);
        assert_eq!(text, "\n### 見出し\n");
        assert_eq!(selection, (5, 5));
    }

    #[test]
    fn quote_bullet_and_numbered_lines() {
        assert_eq!(
            apply_format("", (0, 0), FormatKind::Quote),
            ("\n> 引用文\n".to_string(), (3, 3))
        );
        assert_eq!(
            apply_format("", (0, 0), FormatKind::Bullet),
            ("\n- 箇条書き\n".to_string(), (3, 3))
        );
        assert_eq!(
            apply_format("", (0, 0), FormatKind::Numbered),
            ("\n1. 番号付き\n".to_string(), (4, 4))
        );
    }

    #[test]
    fn link_variants() {
        assert_eq!(
            apply_format("", (0, 0), FormatKind::Link),
            ("[リンクテキスト](url)".to_string(), (1, 7))
        );
        assert_eq!(
            apply_format("選択", (0, 2), FormatKind::Link),
            ("[選択](url)".to_string(), (1, 3))
        );
    }

    #[test]
    fn separator_inserts_on_its_own_line() {
        assert_eq!(
            apply_format("abc", (3, 3), FormatKind::Hr),
            ("abc\n---\n".to_string(), (8, 8))
        );
    }

    #[test]
    fn ruby_variants() {
        assert_eq!(
            apply_format("", (0, 0), FormatKind::Ruby),
            ("{漢字|かんじ}".to_string(), (1, 3))
        );
        assert_eq!(
            apply_format("選択", (0, 2), FormatKind::Ruby),
            ("{選択|ルビ}".to_string(), (4, 6))
        );
    }

    #[test]
    fn utf16_offsets_survive_multibyte_text() {
        // An emoji is two UTF-16 units; the caret must land after `**`.
        let (text, selection) = apply_format("😀", (0, 2), FormatKind::Bold);
        assert_eq!(text, "**😀**");
        assert_eq!(selection, (6, 6));

        // A Japanese prefix shifts the selection by its UTF-16 length.
        let (text, selection) = apply_format("あい", (1, 2), FormatKind::Bold);
        assert_eq!(text, "あ**い**");
        assert_eq!(selection, (6, 6));
    }

    #[test]
    fn out_of_range_selection_is_clamped() {
        let (text, selection) = apply_format("abc", (99, 200), FormatKind::Bold);
        assert_eq!(text, "abc**太文字**");
        assert_eq!(selection, (5, 8));
    }
}
