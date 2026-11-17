#![allow(dead_code)]

use diffle::{LineDiff, Move, Options, Text, Whitespace};

mod file_diff;
mod line_diff;

#[track_caller]
pub fn assert_line_diff(before: &str, after: &str, expected: &str, options: Options) {
    let before_text = Text::new(before);
    let after_text = Text::new(after);
    let line_diff = diffle::match_lines(&before_text, &after_text, options);

    let rendered = line_diff::render_files(&[(&before_text, &after_text)], &[line_diff], &[]);

    assert_eq!(rendered, expected)
}

#[track_caller]
pub fn assert_moves(before: &str, after: &str, expected: &str, options: Options) {
    assert_moves_across(&[(&before, &after)], expected, options);
}

#[track_caller]
pub fn assert_moves_across(files: &[(&str, &str)], expected: &str, options: Options) {
    let texts: Vec<(Text, Text)> = files
        .iter()
        .map(|(before, after)| (Text::new(before), Text::new(after)))
        .collect();
    let text_refs: Vec<(&Text, &Text)> = texts
        .iter()
        .map(|(before, after)| (before, after))
        .collect();
    let line_diffs: Vec<LineDiff> = text_refs
        .iter()
        .map(|(before, after)| diffle::match_lines(before, after, options))
        .collect();
    let moves = diffle::detect_moves(&text_refs, &line_diffs, options);
    assert_moves_pair(&text_refs, &moves, options.whitespace);

    let rendered = line_diff::render_files(&text_refs, &line_diffs, &moves);

    assert_eq!(rendered, expected)
}

#[track_caller]
pub fn assert_diff(before: &str, after: &str, expected: &str, options: Options) {
    assert_diff_across(&[(&before, &after)], expected, options);
}

#[track_caller]
pub fn assert_diff_across(files: &[(&str, &str)], expected: &str, options: Options) {
    let texts: Vec<(Text, Text)> = files
        .iter()
        .map(|(before, after)| (Text::new(before), Text::new(after)))
        .collect();
    let text_refs: Vec<(&Text, &Text)> = texts
        .iter()
        .map(|(before, after)| (before, after))
        .collect();
    let diff = diffle::diff_files(&text_refs, options);

    let rendered = file_diff::render_files(&text_refs, &diff.files);

    assert_eq!(rendered, expected)
}

#[track_caller]
fn assert_moves_pair(files: &[(&Text, &Text)], moves: &[Move], whitespace: Whitespace) {
    for m in moves {
        let move_before_text = files[m.before.file].0.lines_text(m.before.lines);
        let move_before_lines = move_before_text
            .split_inclusive('\n')
            .map(|s| match whitespace {
                Whitespace::Exact => s.trim_start_matches([' ', '\t']).to_owned(),
                Whitespace::IgnoreLayout => s.split_whitespace().collect::<Vec<_>>().join(" "),
            });

        let move_after_text = files[m.after.file].1.lines_text(m.after.lines);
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
