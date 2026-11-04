use diffle::{FileDiff, Hunk, Token};

use crate::Style;

pub fn render(before: &str, after: &str, diff: &FileDiff, style: Style) -> String {
    let before_lines = line_starts(before);

    let mut rendered_until = 0;
    let mut rendered = String::new();
    for hunk in diff.hunks(3) {
        if hunk.before.start > rendered_until {
            rendered.push_str("    ...\n");
        }

        let segments = segments(before, after, &before_lines, diff, &hunk);

        let rendered_hunk = render_rows(&hunk, &segments, style);
        rendered.push_str(&rendered_hunk);

        rendered_until = hunk.before.end;
    }

    if rendered_until < diff.before_lines {
        rendered.push_str("    ...\n");
    }

    rendered
}

#[derive(Clone, Copy, Debug)]
pub enum Segment<'a> {
    Context(&'a str),
    Unchanged(&'a str),
    Removed(&'a str),
    Added(&'a str),
}
fn segments<'a>(
    before: &'a str,
    after: &'a str,
    before_lines: &[usize],
    diff: &FileDiff,
    hunk: &Hunk,
) -> Vec<Segment<'a>> {
    let mut segments = Vec::new();

    let hunk_edits = &diff.edits[hunk.edits];

    let mut context_cursor = before_lines[hunk.before.start as usize];
    for edit in hunk_edits {
        let edit_start = before_lines[edit.before.start as usize];
        let pre_edit_context = &before[context_cursor..edit_start];
        if !pre_edit_context.is_empty() {
            segments.push(Segment::Context(pre_edit_context));
        }

        let edit_segments = edit
            .tokens
            .iter()
            .flat_map(|token| segment_of_token(before, after, token));
        segments.extend(edit_segments);

        context_cursor = before_lines[edit.before.end as usize];
    }

    let context_end = before_lines[hunk.before.end as usize];
    let post_edit_context = &before[context_cursor..context_end];
    if !post_edit_context.is_empty() {
        segments.push(Segment::Context(post_edit_context));
    }

    segments
}

// Compute the indices for line starts, useful for being able to get the byte indices for changed lines.
fn line_starts(text: &str) -> Vec<usize> {
    let mut starts = vec![0];
    for line in text.split_inclusive("\n") {
        starts.push(starts.last().unwrap() + line.len());
    }
    starts
}

fn segment_of_token<'a>(before: &'a str, after: &'a str, token: &Token) -> Vec<Segment<'a>> {
    match *token {
        Token::Unchanged {
            before: u_before, ..
        } => vec![Segment::Unchanged(&before[u_before])],
        Token::Novel {
            before: n_before,
            after: n_after,
        } => {
            let removed = (!n_before.is_empty()).then(|| Segment::Removed(&before[n_before]));
            let added = (!n_after.is_empty()).then(|| Segment::Added(&after[n_after]));

            [removed, added].into_iter().flatten().collect()
        }
    }
}

fn render_rows(hunk: &Hunk, segments: &[Segment], style: Style) -> String {
    let mut before_line = hunk.before.start + 1;
    let mut after_line = hunk.after.start + 1;
    let mut row_before = false;
    let mut row_after = false;
    let mut current_row = String::new();

    let mut output_lines = String::new();
    for segment in segments {
        match *segment {
            Segment::Context(content) => {
                for piece in content.split_inclusive("\n") {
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
            Segment::Unchanged(content) => {
                for piece in content.split_inclusive("\n") {
                    let text = piece.strip_suffix('\n');
                    current_row.push_str(&escape(text.unwrap_or(piece)));

                    row_before = true;
                    row_after = true;

                    if text.is_some() {
                        output_lines.push_str(&row(
                            row_before.then_some(before_line),
                            row_after.then_some(after_line),
                            RowKind::Changed,
                            &current_row,
                            style,
                        ));

                        row_before = false;
                        row_after = false;
                        before_line += 1;
                        after_line += 1;
                        current_row.clear();
                    }
                }
            }
            Segment::Removed(removed_content) => {
                for piece in removed_content.split_inclusive("\n") {
                    let text = piece.strip_suffix('\n');
                    current_row.push_str(&highlight(text.unwrap_or(piece), Change::Removed, style));

                    row_before = true;

                    if text.is_some() {
                        output_lines.push_str(&row(
                            row_before.then_some(before_line),
                            row_after.then_some(after_line),
                            RowKind::Changed,
                            &current_row,
                            style,
                        ));

                        row_before = false;
                        row_after = false;
                        before_line += 1;
                        current_row.clear();
                    }
                }
            }
            Segment::Added(added_content) => {
                for piece in added_content.split_inclusive('\n') {
                    let text = piece.strip_suffix('\n');
                    current_row.push_str(&highlight(text.unwrap_or(piece), Change::Added, style));

                    row_after = true;

                    if text.is_some() {
                        output_lines.push_str(&row(
                            row_before.then_some(before_line),
                            row_after.then_some(after_line),
                            RowKind::Changed,
                            &current_row,
                            style,
                        ));

                        row_before = false;
                        row_after = false;
                        after_line += 1;
                        current_row.clear();
                    }
                }
            }
        }
    }

    if !current_row.is_empty() {
        output_lines.push_str(&row(
            row_before.then_some(before_line),
            row_after.then_some(after_line),
            RowKind::Changed,
            &current_row,
            style,
        ));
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

enum Change {
    Removed,
    Added,
}

fn highlight(text: &str, change: Change, style: Style) -> String {
    let shown = match text {
        "" => "⏎",
        other => other,
    };
    let shown = escape(shown);

    match (change, style) {
        (Change::Removed, Style::Markup) => format!("[-{shown}-]"),
        (Change::Removed, Style::Color) => format!("\x1b[4m\x1b[38;5;1m{shown}\x1b[24m\x1b[39m"),
        (Change::Added, Style::Markup) => format!("{{+{shown}+}}"),
        (Change::Added, Style::Color) => format!("\x1b[4m\x1b[38;5;2m{shown}\x1b[24m\x1b[39m"),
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
