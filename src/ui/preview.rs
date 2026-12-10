//! Markdown preview of the active document.
//!
//! Horizontal preview is HTML rendered by [`crate::markdown::renderer`], so
//! the custom ruby syntax `{漢字|かんじ}` becomes a `<ruby>` element and
//! paragraph indentation can be added to `<p>` blocks.
//!
//! nsh 0.9 has no `writing-mode` / `vertical-rl`, so vertical writing is an
//! approximation: the text is split into fixed-length columns (about 24–30
//! characters, estimated from the font settings) and the columns are laid
//! out right-to-left as `text` elements, each with a line break between
//! characters. This is *not* true Japanese vertical typesetting: punctuation,
//! ruby and line breaking (kinsoku) are only approximated.

use nsh_base::{text_view, theme};
use nsh_core::LineHeight;
use nsh_core::prelude::*;

use crate::markdown::renderer;
use crate::model::WritingMode;
use crate::state;

/// Full-width space, the Japanese first-line indent.
const INDENT: char = '\u{3000}';

/// Height assumed when estimating how many characters fit in one vertical
/// column (the real height is only known after layout).
const COLUMN_ASSUMED_HEIGHT: f32 = 600.0;

/// The preview panel shown to the right of the editor.
pub fn preview() -> impl IntoElement {
    view()
        .flex_1()
        .min_w(px(0.0))
        .min_h(px(0.0))
        .flex_col()
        .border_l_1()
        .border_l_color(move || theme().border)
        .bg(move || theme().card)
        .child(when(move || state::active_doc().is_some(), preview_body).otherwise(empty_hint))
}

fn preview_body() -> impl IntoElement {
    when(vertical_mode, vertical_body).otherwise(horizontal_body)
}

fn vertical_mode() -> bool {
    state::project_settings().writing_mode == WritingMode::Vertical
}

// ── Horizontal (default) ──

fn horizontal_body() -> impl IntoElement {
    let settings = move || state::global_settings();
    scroll()
        .test_id("preview-scroll")
        .flex_1()
        .min_h(px(0.0))
        .p_4()
        .child(
            view()
                .flex_1()
                .min_w(px(0.0))
                .flex_col()
                .items_center()
                .child(
                    // The id lives on the wrapper so an empty document still
                    // has a laid-out, pressable-by-selector panel.
                    view()
                        .test_id("preview")
                        .flex_1()
                        .min_h(px(0.0))
                        .w_full()
                        .child(
                            text_view()
                                .html(move || Some(SharedString::from(preview_html())))
                                .selectable(true)
                                .w_full()
                                .max_w(move || px(settings().max_width as f32))
                                .font_family(move || SharedString::from(settings().font_family))
                                .text_size(move || px(settings().font_size as f32))
                                .line_height(move || LineHeight::Multiple(settings().line_height)),
                        ),
                ),
        )
}

fn empty_hint() -> impl IntoElement {
    view().flex_1().items_center().justify_center().p_4().child(
        text("プレビューする話を選択してください")
            .test_id("preview-empty")
            .text_color(move || theme().muted_foreground),
    )
}

/// The preview HTML for the current document and settings.
fn preview_html() -> String {
    let indent = state::project_settings().indent_paragraphs;
    preview_html_of(&state::active_text(), indent)
}

/// Renders `markdown` to HTML and applies the preview-only adjustments.
///
/// The renderer wraps punctuation in `<span class="punct">` for the old web
/// CSS; nsh has no stylesheet for it and the extra spans split one paragraph
/// into several text nodes, so they are unwrapped here. `indent` puts the
/// full-width first-line indent inside every `<p>`.
pub(crate) fn preview_html_of(markdown: &str, indent: bool) -> String {
    let html = strip_punct_spans(&renderer::render_to_html(markdown));
    if indent {
        indent_paragraphs_html(&html)
    } else {
        html
    }
}

fn strip_punct_spans(html: &str) -> String {
    html.replace("<span class=\"punct\">", "")
        .replace("</span>", "")
}

/// Inserts [`INDENT`] at the start of every `<p>` block (but never inside
/// `<pre>`).
pub(crate) fn indent_paragraphs_html(html: &str) -> String {
    let mut out = String::with_capacity(html.len() + 8);
    let mut in_pre = false;
    let mut rest = html;

    while let Some(open) = rest.find('<') {
        out.push_str(&rest[..open]);
        let tail = &rest[open..];
        let Some(close) = tail.find('>') else {
            out.push_str(tail);
            return out;
        };
        let tag = &tail[..=close];
        let name = tag_name(tag);

        match name.as_str() {
            "pre" => in_pre = true,
            "/pre" => in_pre = false,
            "p" if !in_pre => {
                out.push_str(tag);
                out.push(INDENT);
                rest = &tail[close + 1..];
                continue;
            }
            _ => {}
        }

        out.push_str(tag);
        rest = &tail[close + 1..];
    }

    out.push_str(rest);
    out
}

fn tag_name(tag: &str) -> String {
    let inner = tag.trim_start_matches('<');
    let (closing, inner) = match inner.strip_prefix('/') {
        Some(rest) => (true, rest),
        None => (false, inner),
    };
    let name: String = inner
        .chars()
        .take_while(|c| c.is_ascii_alphabetic())
        .flat_map(|c| c.to_lowercase())
        .collect();
    if closing { format!("/{name}") } else { name }
}

// ── Vertical (approximated with columns) ──

fn vertical_body() -> impl IntoElement {
    let settings = move || state::global_settings();
    scroll()
        .horizontal()
        .test_id("preview-vertical-scroll")
        .flex_1()
        .min_h(px(0.0))
        .p_4()
        .child(
            view()
                .test_id("preview-vertical")
                .flex_row_reverse()
                .items_start()
                .h_full()
                .gap_3()
                .child(each(
                    move || vertical_columns(),
                    |column: &Column| column.index,
                    move |column: ReadSignal<Column>, _: ReadSignal<usize>| {
                        text(move || SharedString::from(column.get().text))
                            .flex_shrink_0()
                            .font_family(move || SharedString::from(settings().font_family))
                            .text_size(move || px(settings().font_size as f32))
                            .line_height(move || LineHeight::Multiple(settings().line_height))
                            .text_color(move || theme().foreground)
                    },
                )),
        )
}

/// One vertical column, keyed by its position (the first is the rightmost).
#[derive(Clone, PartialEq)]
struct Column {
    index: usize,
    text: String,
}

fn vertical_columns() -> Vec<Column> {
    let settings = state::global_settings();
    let capacity = column_capacity(settings.font_size, settings.line_height);
    split_vertical_columns(&state::active_text(), capacity)
        .into_iter()
        .enumerate()
        .map(|(index, column)| Column {
            index,
            text: vertical_column_text(&column),
        })
        .collect()
}

/// How many characters to put in one column, from the font settings.
///
/// The real limit depends on the view's height, so this assumes a typical
/// preview height and clamps to a readable 24–30 characters.
pub(crate) fn column_capacity(font_size: u32, line_height: f32) -> usize {
    let line = font_size as f32 * line_height.max(1.0);
    let estimate = if line > 0.0 {
        (COLUMN_ASSUMED_HEIGHT / line).floor() as usize
    } else {
        26
    };
    estimate.clamp(24, 30)
}

/// Splits `text` into columns of at most `per_column` characters.
///
/// A newline (a paragraph break) always starts a new column; runs of blank
/// lines collapse. Ruby `{base|ruby}` is simplified to `base（ruby）`, since
/// a `text` column cannot show a ruby annotation.
pub(crate) fn split_vertical_columns(text: &str, per_column: usize) -> Vec<String> {
    if text.is_empty() {
        return Vec::new();
    }

    let per_column = per_column.max(1);
    let text = ruby_to_parentheses(text);
    let mut columns = Vec::new();
    let mut current = String::new();
    let mut chars = text.chars().peekable();

    while let Some(c) = chars.next() {
        match c {
            '\r' => {}
            '\n' => {
                if !current.is_empty() {
                    columns.push(std::mem::take(&mut current));
                }
                while matches!(chars.peek(), Some('\n' | '\r')) {
                    chars.next();
                }
            }
            _ => {
                current.push(c);
                if current.chars().count() >= per_column {
                    columns.push(std::mem::take(&mut current));
                }
            }
        }
    }
    if !current.is_empty() {
        columns.push(current);
    }
    columns
}

/// Lays one column out as a `text` that breaks after every character.
pub(crate) fn vertical_column_text(column: &str) -> String {
    let mut out = String::with_capacity(column.len() * 2);
    for (index, c) in column.chars().enumerate() {
        if index > 0 {
            out.push('\n');
        }
        out.push(c);
    }
    out
}

/// Rewrites every `{base|ruby}` to `base（ruby）`; braces without a `|` and
/// malformed input are left unchanged (matching the renderer's grammar).
pub(crate) fn ruby_to_parentheses(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();

    while let Some(c) = chars.next() {
        if c != '{' {
            out.push(c);
            continue;
        }

        let mut base = String::new();
        let mut ruby = String::new();
        let mut has_pipe = false;
        let mut depth = 1;
        let mut closed = false;

        while let Some(next) = chars.next() {
            match next {
                '{' => {
                    depth += 1;
                    if has_pipe {
                        ruby.push(next);
                    } else {
                        base.push(next);
                    }
                }
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        closed = true;
                        break;
                    }
                    if has_pipe {
                        ruby.push(next);
                    } else {
                        base.push(next);
                    }
                }
                '|' if depth == 1 && !has_pipe => has_pipe = true,
                _ => {
                    if has_pipe {
                        ruby.push(next);
                    } else {
                        base.push(next);
                    }
                }
            }
        }

        if closed && has_pipe {
            out.push_str(&base);
            out.push('（');
            out.push_str(&ruby);
            out.push('）');
        } else {
            out.push('{');
            if has_pipe {
                out.push_str(&base);
                out.push('|');
                out.push_str(&ruby);
            } else {
                out.push_str(&base);
                out.push_str(&ruby);
            }
            if closed {
                out.push('}');
            }
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_japanese_text_into_columns() {
        let columns = split_vertical_columns("あいうえおかきくけこ", 4);
        assert_eq!(columns, vec!["あいうえ", "おかきく", "けこ"]);
    }

    #[test]
    fn newline_starts_a_new_column() {
        let columns = split_vertical_columns("あいう\nかきく", 10);
        assert_eq!(columns, vec!["あいう", "かきく"]);
    }

    #[test]
    fn blank_lines_collapse_and_are_not_columns() {
        let columns = split_vertical_columns("あ\n\n\nい", 10);
        assert_eq!(columns, vec!["あ", "い"]);
    }

    #[test]
    fn empty_text_has_no_columns() {
        assert!(split_vertical_columns("", 24).is_empty());
        assert!(split_vertical_columns("\n\n", 24).is_empty());
    }

    #[test]
    fn ruby_becomes_parentheses() {
        let columns = split_vertical_columns("{漢字|かんじ}です", 100);
        assert_eq!(columns, vec!["漢字（かんじ）です"]);
        assert!(!columns[0].contains('{'));
        assert!(!columns[0].contains('|'));
    }

    #[test]
    fn braces_without_pipe_are_kept() {
        assert_eq!(ruby_to_parentheses("{ただの波カッコ}"), "{ただの波カッコ}");
    }

    #[test]
    fn column_text_breaks_after_every_character() {
        assert_eq!(vertical_column_text("あいう"), "あ\nい\nう");
        assert_eq!(vertical_column_text(""), "");
    }

    #[test]
    fn capacity_stays_between_24_and_30() {
        for (size, line) in [(8, 1.0), (16, 2.0), (32, 4.0)] {
            let capacity = column_capacity(size, line);
            assert!((24..=30).contains(&capacity), "capacity: {capacity}");
        }
    }

    #[test]
    fn indent_is_inserted_after_paragraph_tags() {
        let html = "<p>あ</p><p>い</p>";
        assert_eq!(indent_paragraphs_html(html), "<p>　あ</p><p>　い</p>");
    }

    #[test]
    fn indent_skips_preformatted_text() {
        let html = "<pre><p>そのまま</p></pre><p>本文</p>";
        assert_eq!(
            indent_paragraphs_html(html),
            "<pre><p>そのまま</p></pre><p>　本文</p>"
        );
    }

    #[test]
    fn indent_applies_to_rendered_markdown() {
        let html = preview_html_of("一段落目です。\n\n二段落目です。", true);
        assert!(html.contains("<p>　一段落目です。</p>"), "html: {html}");
        assert!(html.contains("<p>　二段落目です。</p>"), "html: {html}");
    }

    #[test]
    fn ruby_survives_preview_html() {
        let html = preview_html_of("{漢字|かんじ}", false);
        assert!(
            html.contains("<ruby>漢字<rt>かんじ</rt></ruby>"),
            "html: {html}"
        );
        assert!(!html.contains("{漢字|かんじ}"), "html: {html}");
    }
}
