#![allow(dead_code)]

use diffle::{FileDiff, FilePair, LineDiff, Move, Options, Whitespace};

mod file_diff;
mod line_diff;

#[track_caller]
pub fn assert_line_diff(before: &str, after: &str, expected: &str, options: Options) {
    let file = FilePair::new(before, after);
    let line_diff = diffle::match_lines(&file, options);

    let rendered = line_diff::render_files(&[file], &[line_diff], &[]);

    assert_eq!(rendered, expected)
}

#[track_caller]
pub fn assert_moves(before: &str, after: &str, expected: &str, options: Options) {
    assert_moves_across_excluding(&[(before, after)], &[], expected, options);
}

#[track_caller]
pub fn assert_moves_across(files: &[(&str, &str)], expected: &str, options: Options) {
    assert_moves_across_excluding(files, &[], expected, options);
}

#[track_caller]
pub fn assert_moves_across_excluding(
    files: &[(&str, &str)],
    excluded: &[usize],
    expected: &str,
    options: Options,
) {
    let files: Vec<FilePair> = files
        .iter()
        .map(|(before, after)| FilePair::new(before, after))
        .collect();
    let line_diffs: Vec<LineDiff> = files
        .iter()
        .map(|file| diffle::match_lines(file, options))
        .collect();
    let moves = diffle::detect_moves(&files, &line_diffs, excluded, options);
    assert_moves_pair(&files, &moves, options.whitespace);

    let rendered = line_diff::render_files(&files, &line_diffs, &moves);

    assert_eq!(rendered, expected)
}

#[track_caller]
pub fn assert_diff(before: &str, after: &str, expected: &str, options: Options) {
    assert_diff_across(&[(before, after)], expected, options);
}

#[track_caller]
pub fn assert_diff_across(files: &[(&str, &str)], expected: &str, options: Options) {
    let files: Vec<FilePair> = files
        .iter()
        .map(|(before, after)| FilePair::new(before, after))
        .collect();
    let line_diffs: Vec<LineDiff> = files
        .iter()
        .map(|file| diffle::match_lines(file, options))
        .collect();
    let moves = diffle::detect_moves(&files, &line_diffs, &[], options);
    let file_diffs: Vec<FileDiff> = files
        .iter()
        .zip(line_diffs)
        .enumerate()
        .map(|(file_idx, (file, line_diff))| {
            diffle::refine_with_moves(file, &line_diff, &moves, file_idx)
        })
        .collect();

    let rendered = file_diff::render_files(&files, &file_diffs);

    assert_eq!(rendered, expected)
}

#[track_caller]
fn assert_moves_pair(files: &[FilePair], moves: &[Move], whitespace: Whitespace) {
    for m in moves {
        let move_before_text = files[m.before.file_idx].before.lines_text(m.before.lines);
        let move_before_lines = move_before_text
            .split_inclusive('\n')
            .map(|s| match whitespace {
                Whitespace::Exact => s.trim_start_matches([' ', '\t']).to_owned(),
                Whitespace::IgnoreLayout => s.split_whitespace().collect::<Vec<_>>().join(" "),
            });

        let move_after_text = files[m.after.file_idx].after.lines_text(m.after.lines);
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
