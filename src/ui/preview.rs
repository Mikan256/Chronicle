//! Markdown preview of the active document.
//!
//! Horizontal preview is HTML rendered by [`crate::markdown::renderer`], so
//! the custom ruby syntax `{漢字|かんじ}` becomes a `<ruby>` element and
//! paragraph indentation can be added to `<p>` blocks.
//!
//! nsh 0.9 has no `writing-mode` / `vertical-rl`, so vertical writing is an
//! approximation: the text is split into fixed-length columns (about 24–30
//! characters, estimated from the font settings) and the columns are laid
//! out right-to-left as stacks of per-character cells, each carrying its own
//! ruby. This is *not* true Japanese vertical typesetting: punctuation and
//! line breaking (kinsoku) are only approximated.
//!
//! Both bodies follow the caret: an effect reads
//! [`crate::ui::editor::caret_ratio`] and scrolls the preview to the matching
//! offset (vertical for horizontal writing, horizontal for vertical writing),
//! matching the old `app.rs:508-521` MutationObserver.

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

/// Gap between vertical columns (matches the `gap_3` on the column row).
const COLUMN_GAP: f32 = 12.0;

/// Upper bound on an estimated content size, so a huge document cannot make
/// the preview scroll to an absurd offset.
const MAX_CONTENT: f32 = 100_000.0;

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
    let handle = element_ref();
    effect(move || {
        let settings = state::global_settings();
        let font_size = settings.font_size as f32;
        // Approximate how many characters fit on one rendered line.
        let line_chars = (settings.max_width as f32 / font_size.max(1.0)).floor() as usize;
        let height = estimated_content_height(
            &state::active_text(),
            font_size,
            settings.line_height,
            line_chars.max(1),
        );
        let offset = sync_offset(super::editor::caret_ratio(), height);
        handle.scroll_to_offset(px(offset), false);
    });
    scroll()
        .test_id("preview-scroll")
        .element_ref(&handle)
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
    let handle = element_ref();
    effect(move || {
        let settings = state::global_settings();
        let font_size = settings.font_size as f32;
        let capacity = column_capacity(settings.font_size, settings.line_height);
        let columns = split_vertical_cells(&state::active_text(), capacity).len();
        let column_width = font_size * settings.line_height.max(1.0) + COLUMN_GAP;
        let content_width = (columns as f32 * column_width).clamp(0.0, MAX_CONTENT);
        // The old preview scrolled horizontally from the right
        // (`(1 - r) * scrollWidth`): ratio 0 is the first (rightmost) column.
        let offset = sync_offset(1.0 - super::editor::caret_ratio(), content_width);
        handle.scroll_to_offset(px(offset), false);
    });
    scroll()
        .horizontal()
        .test_id("preview-vertical-scroll")
        .element_ref(&handle)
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
                        column_element(column)
                    },
                )),
        )
}

/// One vertical column: cells read top to bottom, with the reading shoten
/// next to its base character.
fn column_element(column: ReadSignal<Column>) -> impl IntoElement {
    let font_size = state::global_settings().font_size as f32;
    let mut root = view().flex_shrink_0().flex_col().items_center();
    for cell in column.get().cells {
        root = root.child(vertical_cell(&cell, font_size));
    }
    root
}

/// One cell of a vertical column: the base glyph and, on the first cell of a
/// ruby run, its reading to the right (as a small `text`).
fn vertical_cell(cell: &Cell, font_size: f32) -> impl IntoElement {
    let mut row = view().flex_row().items_center();
    // Approximate vertical punctuation placement: `。`/`、` sit at the top of
    // their box rather than its centre.
    if matches!(cell.ch, '。' | '、' | '，' | '．') {
        row = row.items_start();
    }
    row = row.child(
        text(cell.ch.to_string())
            .flex_shrink_0()
            .text_size(px(font_size))
            .text_color(move || theme().foreground),
    );
    if let Some(ruby) = &cell.ruby {
        row = row.child(
            text(ruby.clone())
                .flex_shrink_0()
                .text_size(px(font_size * 0.5))
                .text_color(move || theme().muted_foreground),
        );
    }
    row
}

/// One vertical column, keyed by its position (the first is the rightmost).
#[derive(Clone, PartialEq)]
struct Column {
    index: usize,
    cells: Vec<Cell>,
}

/// One glyph in a vertical column. `ruby` is set on the first cell of a
/// `{base|ruby}` run.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Cell {
    pub(crate) ch: char,
    pub(crate) ruby: Option<String>,
}

fn vertical_columns() -> Vec<Column> {
    let settings = state::global_settings();
    let capacity = column_capacity(settings.font_size, settings.line_height);
    split_vertical_cells(&state::active_text(), capacity)
        .into_iter()
        .enumerate()
        .map(|(index, cells)| Column { index, cells })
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

/// Splits `text` into columns of at most `per_column` cells.
///
/// A newline (a paragraph break) starts a new column; runs of blank lines
/// collapse. Ruby `{base|ruby}` becomes one cell per base character, with the
/// whole reading attached to the first, so a column can render the annotation
/// next to its base. Braces without a top-level `|` are kept literally
/// (matching the renderer's grammar).
///
/// Basic kinsoku: a closing punctuation mark never starts a column; it swaps
/// places with the previous column's last cell.
pub(crate) fn split_vertical_cells(text: &str, per_column: usize) -> Vec<Vec<Cell>> {
    if text.is_empty() {
        return Vec::new();
    }

    let per_column = per_column.max(1);
    let chars: Vec<char> = text.chars().collect();
    let mut columns: Vec<Vec<Cell>> = Vec::new();
    let mut current: Vec<Cell> = Vec::new();
    let mut index = 0;

    while index < chars.len() {
        match chars[index] {
            '\r' => index += 1,
            '\n' => {
                if !current.is_empty() {
                    columns.push(std::mem::take(&mut current));
                }
                index += 1;
                while matches!(chars.get(index), Some('\n' | '\r')) {
                    index += 1;
                }
            }
            '{' => match parse_ruby(&chars, index) {
                Some((base, ruby, consumed)) => {
                    for (offset, ch) in base.chars().enumerate() {
                        let ruby = if offset == 0 && !ruby.is_empty() {
                            Some(ruby.clone())
                        } else {
                            None
                        };
                        push_cell(&mut columns, &mut current, Cell { ch, ruby }, per_column);
                    }
                    index += consumed;
                }
                None => {
                    push_cell(
                        &mut columns,
                        &mut current,
                        Cell {
                            ch: '{',
                            ruby: None,
                        },
                        per_column,
                    );
                    index += 1;
                }
            },
            ch => {
                push_cell(&mut columns, &mut current, Cell { ch, ruby: None }, per_column);
                index += 1;
            }
        }
    }
    if !current.is_empty() {
        columns.push(current);
    }

    apply_kinsoku(&mut columns);
    columns
}

fn push_cell(
    columns: &mut Vec<Vec<Cell>>,
    current: &mut Vec<Cell>,
    cell: Cell,
    per_column: usize,
) {
    if current.len() >= per_column {
        columns.push(std::mem::take(current));
    }
    current.push(cell);
}

/// Parses `{base|ruby}` at `start`. Returns the base, the reading and how
/// many chars the run spans; `None` unless it is closed and has a top-level
/// `|`.
fn parse_ruby(chars: &[char], start: usize) -> Option<(String, String, usize)> {
    if chars.get(start) != Some(&'{') {
        return None;
    }

    let mut base = String::new();
    let mut ruby = String::new();
    let mut has_pipe = false;
    let mut depth = 1;
    let mut index = start + 1;

    while index < chars.len() {
        match chars[index] {
            '{' => {
                depth += 1;
                if has_pipe {
                    ruby.push('{');
                } else {
                    base.push('{');
                }
            }
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return has_pipe.then(|| (base, ruby, index - start + 1));
                }
                if has_pipe {
                    ruby.push('}');
                } else {
                    base.push('}');
                }
            }
            '|' if depth == 1 && !has_pipe => has_pipe = true,
            ch => {
                if has_pipe {
                    ruby.push(ch);
                } else {
                    base.push(ch);
                }
            }
        }
        index += 1;
    }
    None
}

/// Characters that may not start a line in Japanese typesetting (a subset).
fn starts_line_forbidden(ch: char) -> bool {
    matches!(ch, '、' | '。' | '，' | '．' | '」' | '』' | '）' | '】')
}

/// Pulls a line-starting punctuation mark back into the previous column.
fn apply_kinsoku(columns: &mut [Vec<Cell>]) {
    for index in 1..columns.len() {
        let Some(first) = columns[index].first().cloned() else {
            continue;
        };
        if !starts_line_forbidden(first.ch) || columns[index - 1].is_empty() {
            continue;
        }
        let last = columns[index - 1].pop().expect("column is not empty");
        columns[index][0] = last;
        columns[index - 1].push(first);
    }
}

/// Estimated height in points of `text` at `font_size` and `line_height`,
/// wrapping every `line_chars` characters within each paragraph.
///
/// A pure approximation for the preview scroll sync: the real height is only
/// known after layout. Empty text is `0.0`; the result is clamped to
/// `0.0..=MAX_CONTENT` so a pathological document cannot scroll absurdly far.
pub(crate) fn estimated_content_height(
    text: &str,
    font_size: f32,
    line_height: f32,
    line_chars: usize,
) -> f32 {
    if text.is_empty() {
        return 0.0;
    }

    let line_chars = line_chars.max(1);
    let line = (font_size * line_height.max(1.0)).max(1.0);
    let lines: usize = text
        .split('\n')
        .map(|paragraph| {
            let chars = paragraph.chars().count();
            if chars == 0 {
                1
            } else {
                chars.div_ceil(line_chars)
            }
        })
        .sum();
    (lines as f32 * line).clamp(0.0, MAX_CONTENT)
}

/// The scroll offset for `ratio` (`0.0..=1.0`) through `content_height`.
pub(crate) fn sync_offset(ratio: f32, content_height: f32) -> f32 {
    let ratio = ratio.clamp(0.0, 1.0);
    let content = content_height.clamp(0.0, MAX_CONTENT);
    ratio * content
}

#[cfg(test)]
mod tests {
    use super::*;

    fn column_text(cells: &[Cell]) -> String {
        cells.iter().map(|cell| cell.ch).collect()
    }

    fn columns_text(columns: &[Vec<Cell>]) -> Vec<String> {
        columns.iter().map(|cells| column_text(cells)).collect()
    }

    #[test]
    fn splits_japanese_text_into_columns() {
        let columns = split_vertical_cells("あいうえおかきくけこ", 4);
        assert_eq!(columns_text(&columns), vec!["あいうえ", "おかきく", "けこ"]);
    }

    #[test]
    fn newline_starts_a_new_column() {
        let columns = split_vertical_cells("あいう\nかきく", 10);
        assert_eq!(columns_text(&columns), vec!["あいう", "かきく"]);
    }

    #[test]
    fn blank_lines_collapse_and_are_not_columns() {
        let columns = split_vertical_cells("あ\n\n\nい", 10);
        assert_eq!(columns_text(&columns), vec!["あ", "い"]);
    }

    #[test]
    fn empty_text_has_no_columns() {
        assert!(split_vertical_cells("", 24).is_empty());
        assert!(split_vertical_cells("\n\n", 24).is_empty());
    }

    #[test]
    fn ruby_is_attached_to_the_first_base_cell() {
        let columns = split_vertical_cells("{漢字|かんじ}です", 100);
        assert_eq!(columns.len(), 1);
        let cells = &columns[0];
        assert_eq!(column_text(cells), "漢字です");
        assert_eq!(cells[0].ruby.as_deref(), Some("かんじ"));
        assert!(cells[1].ruby.is_none());
        assert!(cells[2].ruby.is_none());
        assert!(cells[3].ruby.is_none());
    }

    #[test]
    fn braces_without_pipe_are_kept() {
        let columns = split_vertical_cells("{ただの波カッコ}", 100);
        assert_eq!(column_text(&columns[0]), "{ただの波カッコ}");
        assert!(columns[0].iter().all(|cell| cell.ruby.is_none()));
    }

    #[test]
    fn kin_soku_pulls_punctuation_off_a_column_start() {
        let columns = split_vertical_cells("あいう。", 3);
        assert_eq!(columns_text(&columns), vec!["あい。", "う"]);
    }

    #[test]
    fn kin_soku_leaves_leading_punctuation_alone() {
        let columns = split_vertical_cells("。あい", 3);
        assert_eq!(columns_text(&columns), vec!["。あい"]);
    }

    #[test]
    fn content_height_counts_wrapped_lines_and_paragraphs() {
        assert_eq!(estimated_content_height("", 16.0, 1.5, 40), 0.0);
        assert_eq!(estimated_content_height("あ", 16.0, 1.5, 40), 24.0);
        // Two paragraphs plus the blank line between them.
        assert_eq!(estimated_content_height("あ\n\nい", 16.0, 1.5, 40), 72.0);
        assert_eq!(
            estimated_content_height("あいうえおかきくけこ", 10.0, 1.0, 4),
            30.0
        );
    }

    #[test]
    fn content_height_is_clamped() {
        let huge = "あ".repeat(200_000);
        assert!(estimated_content_height(&huge, 32.0, 2.0, 1) <= 100_000.0);
    }

    #[test]
    fn sync_offset_maps_the_ratio_and_clamps() {
        assert_eq!(sync_offset(0.0, 240.0), 0.0);
        assert_eq!(sync_offset(0.5, 240.0), 120.0);
        assert_eq!(sync_offset(1.0, 240.0), 240.0);
        assert_eq!(sync_offset(2.0, 240.0), 240.0);
        assert_eq!(sync_offset(-1.0, 240.0), 0.0);
        assert_eq!(sync_offset(0.5, -10.0), 0.0);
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
