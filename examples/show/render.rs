#![allow(dead_code)]
#![allow(unused_mut)]

use diffle::{FileDiff, Hunk, LineRange, Text};

use crate::Style;

mod edit;

pub fn render(
    before: &Text,
    after: &Text,
    diff: &FileDiff,
    style: Style,
    max_inline_alternations: u32,
) -> String {
    let mut rendered_until = 0;
    let mut rendered = String::new();
    for hunk in diff.hunks(before, after, 3) {
        if hunk.before.start > rendered_until {
            rendered.push_str("    ...\n");
        }

        let segments = segments(before, after, diff, &hunk);

        let rendered_hunk = render_rows(&hunk, &segments, style, max_inline_alternations);
        rendered.push_str(&rendered_hunk);

        rendered_until = hunk.before.end;
    }

    if rendered_until < before.line_count() {
        rendered.push_str("    ...\n");
    }

    rendered
}

/// The consecutive data inside one hunk, there should always be a context in
/// between two edits.
pub enum Segment<'a> {
    Context(&'a str),
    Edit {
        lines_before: LineRange,
        lines_after: LineRange,
        spans: Vec<Span<'a>>,
    },
}
/// A word level "run" inside an edit block.
#[derive(Clone, Copy, Debug)]
pub enum Span<'a> {
    Unchanged(&'a str),
    Removed(&'a str),
    Added(&'a str),
}

fn segments<'a>(
    before: &Text<'a>,
    after: &Text<'a>,
    diff: &FileDiff,
    hunk: &Hunk,
) -> Vec<Segment<'a>> {
    let mut segments = Vec::new();

    let hunk_edits = &diff.edits[hunk.edits];

    let mut context_cursor = hunk.before.start;
    for edit in hunk_edits {
        let pre_edit_context = before.lines_text((context_cursor..edit.before.start).into());
        if !pre_edit_context.is_empty() {
            segments.push(Segment::Context(pre_edit_context));
        }

        let diffle::EditKind::Refined {
            segments: edit_segments,
        } = &edit.kind
        else {
            continue;
        };

        let edit_spans = edit_segments
            .iter()
            .flat_map(|segment| spans_of_segment(before, after, segment))
            .collect();
        segments.push(Segment::Edit {
            lines_before: edit.before,
            lines_after: edit.after,
            spans: edit_spans,
        });

        context_cursor = edit.before.end;
    }

    let post_edit_context = before.lines_text((context_cursor..hunk.before.end).into());
    if !post_edit_context.is_empty() {
        segments.push(Segment::Context(post_edit_context));
    }

    segments
}

fn spans_of_segment<'a>(
    before: &Text<'a>,
    after: &Text<'a>,
    segment: &diffle::Segment,
) -> Vec<Span<'a>> {
    match *segment {
        diffle::Segment::Unchanged {
            before: u_before, ..
        } => vec![Span::Unchanged(&before.content()[u_before])],
        diffle::Segment::Changed {
            before: c_before,
            after: c_after,
        } => {
            let removed =
                (!c_before.is_empty()).then(|| Span::Removed(&before.content()[c_before]));
            let added = (!c_after.is_empty()).then(|| Span::Added(&after.content()[c_after]));

            [removed, added].into_iter().flatten().collect()
        }
    }
}

fn render_rows(
    hunk: &Hunk,
    segments: &[Segment],
    style: Style,
    max_inline_alternations: u32,
) -> String {
    let mut before_line = hunk.before.start + 1;
    let mut after_line = hunk.after.start + 1;

    let mut output_lines = String::new();
    for segment in segments {
        match segment {
            Segment::Context(content) => {
                for piece in content.split_inclusive('\n') {
                    let text = piece.strip_suffix('\n').unwrap_or(piece);
                    output_lines.push_str(&row(
                        Some(before_line),
                        Some(after_line),
                        RowKind::Context,
                        &escape(text),
                        style,
                    ));

                    before_line += 1;
                    after_line += 1;
                }
            }
            Segment::Edit {
                spans,
                lines_before,
                lines_after,
            } => {
                let unified_edit = if edit::change_crosses_line(spans)
                    || edit::alternations(spans) > max_inline_alternations
                {
                    edit::render_edit_unified(spans, *lines_before, *lines_after, style)
                } else {
                    edit::render_edit_inline(spans, *lines_before, *lines_after, style)
                };
                output_lines.push_str(&unified_edit);
                before_line = lines_before.end + 1;
                after_line = lines_after.end + 1;
            }
        }
    }

    output_lines
}

enum RowKind {
    Context,
    Changed,
}

fn row(
    before_line: Option<u32>,
    after_line: Option<u32>,
    row_kind: RowKind,
    content: &str,
    style: Style,
) -> String {
    let before_gutter = match before_line {
        Some(line) => match style {
            Style::Color => highlight_gutter(line, &row_kind, Side::Before),
            Style::Markup => format!("{:>4}", line),
        },
        None => "    ".to_owned(),
    };

    let after_gutter = match after_line {
        Some(line) => match style {
            Style::Color => highlight_gutter(line, &row_kind, Side::After),
            Style::Markup => format!("{:>4}", line),
        },
        None => "    ".to_owned(),
    };

    format!("{} {}: {}\n", before_gutter, after_gutter, content)
}

#[derive(Clone, Copy, PartialEq)]
enum Side {
    Before,
    After,
}

fn highlight_gutter(number: u32, row_kind: &RowKind, side: Side) -> String {
    match (side, row_kind) {
        (Side::Before, RowKind::Context) => format!("\x1b[2m\x1b[38;5;1m{number:>4}\x1b[0m"),
        (Side::Before, RowKind::Changed) => format!("\x1b[38;5;1m{number:>4}\x1b[39m"),
        (Side::After, RowKind::Context) => format!("\x1b[2m\x1b[38;5;2m{number:>4}\x1b[0m"),
        (Side::After, RowKind::Changed) => format!("\x1b[38;5;2m{number:>4}\x1b[39m"),
    }
}

fn escape(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            '\t' => c,
            '\0'..='\x1f' => char::from_u32(0x2400 + c as u32).unwrap(),
            '\x7f' => '\u{2421}', // DEL
            _ => c,
        })
        .collect()
}
