use diffle::LineRange;

use crate::{
    Style,
    render::{RowKind, Side, Span, escape, row},
};

pub fn change_crosses_line(spans: &[Span]) -> bool {
    spans
        .iter()
        .any(|span| matches!(span, Span::Removed(text) | Span::Added(text) if text.contains('\n')))
}

pub fn alternations(spans: &[Span]) -> u32 {
    spans
        .split(|span| matches!(span, Span::Unchanged(text) if text.contains('\n')))
        .map(|row| {
            row.iter()
                .filter_map(|span| text_of_span(span).1)
                .fold((0u32, None), |(count, last), change| {
                    if last == Some(change) {
                        (count, Some(change))
                    } else {
                        (count + 1, Some(change))
                    }
                })
                .0
        })
        .max()
        .unwrap_or(0)
}

pub fn render_edit_inline(
    spans: &[Span],
    before_lines: LineRange,
    after_lines: LineRange,
    style: Style,
) -> String {
    let mut output_rows = String::new();
    let mut before_line = before_lines.start + 1;
    let mut after_line = after_lines.start + 1;
    let mut row_before = false;
    let mut row_after = false;
    let mut current_row = String::new();

    for span in spans {
        let (content, change) = text_of_span(span);
        let (on_before, on_after) = sides_of_change(change);

        for piece in content.split_inclusive('\n') {
            let text = piece.strip_suffix('\n');
            current_row.push_str(&display_text(text.unwrap_or(piece), change, style, false));

            row_before |= on_before;
            row_after |= on_after;

            if text.is_some() {
                output_rows.push_str(&row(
                    row_before.then_some(before_line),
                    row_after.then_some(after_line),
                    RowKind::Changed,
                    &current_row,
                    style,
                ));

                if on_before {
                    before_line += 1;
                }
                if on_after {
                    after_line += 1;
                }
                row_before = false;
                row_after = false;
                current_row.clear();
            }
        }
    }

    if !current_row.is_empty() {
        output_rows.push_str(&row(
            row_before.then_some(before_line),
            row_after.then_some(after_line),
            RowKind::Changed,
            &current_row,
            style,
        ));
    }

    output_rows
}

pub fn render_edit_unified(
    spans: &[Span],
    before_lines: LineRange,
    after_lines: LineRange,
    style: Style,
) -> String {
    let before_rows = render_unified_side(spans, Side::Before, before_lines.start, style);
    let after_rows = render_unified_side(spans, Side::After, after_lines.start, style);

    [before_rows, after_rows].concat()
}

fn text_of_span<'a>(span: &Span<'a>) -> (&'a str, Option<Change>) {
    match span {
        Span::Unchanged(content) => (content, None),
        Span::Removed(removed_content) => (removed_content, Some(Change::Removed)),
        Span::Added(added_content) => (added_content, Some(Change::Added)),
    }
}

fn sides_of_change(change: Option<Change>) -> (bool, bool) {
    match change {
        None => (true, true),
        Some(Change::Removed) => (true, false),
        Some(Change::Added) => (false, true),
    }
}

fn render_unified_side(spans: &[Span], side: Side, starting_row_num: u32, style: Style) -> String {
    let mut output_rows = String::new();
    let mut current_row = String::new();
    let mut row_num = starting_row_num + 1;

    for span in spans {
        let Some((content, maybe_change)) = side_text_of_span(span, side) else {
            continue;
        };

        for piece in content.split_inclusive("\n") {
            let text = piece.strip_suffix('\n');
            current_row.push_str(&display_text(
                text.unwrap_or(piece),
                maybe_change,
                style,
                true,
            ));

            if text.is_some() {
                let (before_line, after_line) = before_after_row_nums(row_num, side);

                output_rows.push_str(&row(
                    before_line,
                    after_line,
                    RowKind::Changed,
                    &tint_row(&current_row, style, side),
                    style,
                ));

                row_num += 1;
                current_row.clear();
            }
        }
    }

    if !current_row.is_empty() {
        let (before_line, after_line) = before_after_row_nums(row_num, side);

        output_rows.push_str(&row(
            before_line,
            after_line,
            RowKind::Changed,
            &tint_row(&current_row, style, side),
            style,
        ));
    }

    output_rows
}

fn tint_row(text: &str, style: Style, side: Side) -> String {
    match style {
        Style::Markup => text.to_owned(),
        Style::Color => match side {
            Side::Before => format!("\x1b[38;5;1m{text}\x1b[39m"),
            Side::After => format!("\x1b[38;5;2m{text}\x1b[39m"),
        },
    }
}

fn before_after_row_nums(row_num: u32, side: Side) -> (Option<u32>, Option<u32>) {
    match side {
        Side::Before => (Some(row_num), None),
        Side::After => (None, Some(row_num)),
    }
}

fn display_text(text: &str, change: Option<Change>, style: Style, tinted: bool) -> String {
    match change {
        None => escape(text),
        Some(change) => highlight(text, change, style, tinted),
    }
}

fn side_text_of_span<'a>(span: &Span<'a>, side: Side) -> Option<(&'a str, Option<Change>)> {
    match (span, side) {
        (Span::Unchanged(content), _) => Some((content, None)),
        (Span::Removed(removed_content), Side::Before) => {
            Some((removed_content, Some(Change::Removed)))
        }
        (Span::Removed(_), Side::After) => None,
        (Span::Added(_), Side::Before) => None,
        (Span::Added(added_content), Side::After) => Some((added_content, Some(Change::Added))),
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Change {
    Removed,
    Added,
}

fn highlight(text: &str, change: Change, style: Style, tinted: bool) -> String {
    let shown = match text {
        "" => "⏎",
        other => other,
    };
    let shown = escape(shown);

    match (change, style, tinted) {
        (Change::Removed, Style::Markup, _) => format!("[-{shown}-]"),
        (Change::Added, Style::Markup, _) => format!("{{+{shown}+}}"),
        (Change::Removed, Style::Color, true) => format!("\x1b[4m{shown}\x1b[24m"),
        (Change::Removed, Style::Color, false) => {
            format!("\x1b[4m\x1b[38;5;1m{shown}\x1b[24m\x1b[39m")
        }
        (Change::Added, Style::Color, true) => format!("\x1b[4m{shown}\x1b[24m"),
        (Change::Added, Style::Color, false) => {
            format!("\x1b[4m\x1b[38;5;2m{shown}\x1b[24m\x1b[39m")
        }
    }
}
