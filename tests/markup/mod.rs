#![allow(dead_code)]

use diffle::{Diff, Edit, EditKind, LineDiff, LineRange, Move, Options, Segment, Text, Whitespace};

#[track_caller]
pub fn assert_line_diff_with(before: &str, after: &str, expected: &str, options: Options) {
    let before_text = Text::new(before);
    let after_text = Text::new(after);
    let line_diff = diffle::match_lines(&before_text, &after_text, options);

    let rendered = render_lines(&before_text, &after_text, &line_diff, &[]);

    assert_eq!(rendered, expected)
}

#[track_caller]
pub fn assert_moves_with(before: &str, after: &str, expected: &str, options: Options) {
    let before_text = Text::new(before);
    let after_text = Text::new(after);
    let line_diff = diffle::match_lines(&before_text, &after_text, options);
    let moves = diffle::detect_moves(
        &[(&before_text, &after_text)],
        &[line_diff.clone()],
        options,
    );
    assert_moves_pair(&before_text, &after_text, &moves, options.whitespace);

    let rendered = render_lines(&before_text, &after_text, &line_diff, &moves);

    assert_eq!(rendered, expected)
}

#[track_caller]
fn assert_moves_pair(before: &Text, after: &Text, moves: &[Move], whitespace: Whitespace) {
    for m in moves {
        let move_before_text = before.lines_text(m.before.lines);
        let move_before_lines = move_before_text
            .split_inclusive('\n')
            .map(|s| match whitespace {
                Whitespace::Exact => s.trim_start_matches([' ', '\t']).to_owned(),
                Whitespace::IgnoreLayout => s.split_whitespace().collect::<Vec<_>>().join(" "),
            });

        let move_after_text = after.lines_text(m.after.lines);
        let move_after_lines = move_after_text
            .split_inclusive('\n')
            .map(|s| match whitespace {
                Whitespace::Exact => s.trim_start_matches([' ', '\t']).to_owned(),
                Whitespace::IgnoreLayout => s.split_whitespace().collect::<Vec<_>>().join(" "),
            });

        assert!(
            move_before_lines.eq(move_after_lines),
            "a move's before and after lines must be equal under {whitespace:?}: {move_before_text:?} / {move_after_text:?}; {m:?}"
        )
    }
}

fn render_lines(before: &Text, after: &Text, line_diff: &LineDiff, moves: &[Move]) -> String {
    let moves_before: Vec<LineRange> = moves.iter().map(|m| m.before.lines).collect();
    let moves_after: Vec<LineRange> = moves.iter().map(|m| m.after.lines).collect();

    let mut prev_unchanged_bytes_end = 0;
    let mut rendered = String::new();

    for edit in &line_diff.edits {
        // Push everything between this edit and the previous.
        let common_lines = before.lines_text((prev_unchanged_bytes_end..edit.before.start).into());
        rendered.push_str(common_lines);

        let before_runs = runs(edit.before, &moves_before);
        for (moved, lines) in before_runs {
            let (open_marker, close_marker) = if moved { ("[>", ">]") } else { ("[-", "-]") };
            rendered.push_str(&format!(
                "{}{}{}",
                open_marker,
                before.lines_text(lines),
                close_marker
            ));
        }

        let after_runs = runs(edit.after, &moves_after);
        for (moved, lines) in after_runs {
            let (open_marker, close_marker) = if moved { ("{<", "<}") } else { ("{+", "+}") };

            rendered.push_str(&format!(
                "{}{}{}",
                open_marker,
                after.lines_text(lines),
                close_marker
            ));
        }

        prev_unchanged_bytes_end = edit.before.end;
    }
    rendered.push_str(before.lines_text((prev_unchanged_bytes_end..before.line_count()).into()));

    rendered
}

fn runs(edit_lines: LineRange, moves: &[LineRange]) -> Vec<(bool, LineRange)> {
    let flagged: Vec<(u32, bool)> = edit_lines
        .into_iter()
        .map(|line| (line, moves.iter().any(|m| contains(line, m))))
        .collect();

    flagged
        .chunk_by(|a, b| a.1 == b.1)
        .map(|run| {
            (
                run[0].1,
                LineRange::from(run[0].0..run[run.len() - 1].0 + 1),
            )
        })
        .collect()
}

fn contains(line_num: u32, move_lines: &LineRange) -> bool {
    line_num >= move_lines.start && line_num < move_lines.end
}

#[track_caller]
pub fn assert_word_diff(before: &str, after: &str, expected: &str) {
    assert_word_diff_with(before, after, expected, Options::default());
}

#[track_caller]
pub fn assert_word_diff_with(before: &str, after: &str, expected: &str, options: Options) {
    let before_text = Text::new(before);
    let after_text = Text::new(after);
    let diff = diffle::diff_files(&[(&before_text, &after_text)], options);

    let rendered = render(&before_text, &after_text, &diff);

    assert_eq!(rendered, expected)
}

fn render(before: &Text, after: &Text, diff: &Diff) -> String {
    let mut rendered = String::new();

    let mut prev_unchanged_bytes_end = 0;
    let first_file = &diff.files[0];
    for edit in &first_file.edits {
        // Push everything between this edit and the previous.
        let common_lines = before.lines_text((prev_unchanged_bytes_end..edit.before.start).into());
        rendered.push_str(common_lines);

        let rendered_edit = render_edit(before, after, edit);
        rendered.push_str(&rendered_edit);

        prev_unchanged_bytes_end = edit.before.end;
    }
    rendered.push_str(before.lines_text((prev_unchanged_bytes_end..before.line_count()).into()));

    rendered
}

fn render_edit(before: &Text, after: &Text, edit: &Edit) -> String {
    match &edit.kind {
        EditKind::Refined { segments } => segments
            .iter()
            .map(|segment| render_segment(before, after, segment))
            .collect::<String>(),
        EditKind::MovedOut { index: _ } => todo!(),
        EditKind::MovedIn { index: _ } => todo!(),
    }
}

fn render_segment(before: &Text, after: &Text, segment: &Segment) -> String {
    match *segment {
        Segment::Unchanged {
            before: u_before,
            after: u_after,
        } => {
            let text_before = &before.content()[u_before];
            let text_after = &after.content()[u_after];
            assert_eq!(
                text_before, text_after,
                "unchanged segment {u_before:?}/{u_after:?}"
            );

            text_before.to_owned()
        }
        Segment::Changed {
            before: c_before,
            after: c_after,
        } => {
            let removed_text = if c_before.is_empty() {
                String::new()
            } else {
                let removed = &before.content()[c_before];
                format!("[-{}-]", removed)
            };

            let added_text = if c_after.is_empty() {
                String::new()
            } else {
                let added = &after.content()[c_after];
                format!("{{+{}+}}", added)
            };

            format!("{}{}", removed_text, added_text)
        }
    }
}
