use std::iter::zip;

use std::fmt::Write;

use diffle::{FilePair, LineDiff, LineRange, Move};

pub fn render_files(files: &[FilePair], line_diffs: &[LineDiff], moves: &[Move]) -> String {
    let rendered_files: Vec<(usize, String)> = zip(files, line_diffs)
        .enumerate()
        .map(|(idx, (file, line_diff))| (idx, render_file(file, line_diff, idx, moves)))
        .collect();

    if rendered_files.len() == 1 {
        rendered_files[0].1.clone()
    } else {
        rendered_files
            .iter()
            .map(|(idx, file)| format!("=== {idx}\n{file}"))
            .collect()
    }
}

fn render_file(file: &FilePair, line_diff: &LineDiff, file_idx: usize, moves: &[Move]) -> String {
    let moves_before: Vec<(usize, LineRange)> = moves
        .iter()
        .enumerate()
        .filter(|(_, m)| m.before.file_idx == file_idx)
        .map(|(idx, m)| (idx, m.before.lines))
        .collect();
    let moves_after: Vec<(usize, LineRange)> = moves
        .iter()
        .enumerate()
        .filter(|(_, m)| m.after.file_idx == file_idx)
        .map(|(idx, m)| (idx, m.after.lines))
        .collect();

    let mut rendered = String::new();
    let mut prev_unchanged_bytes_end = 0;

    for edit in &line_diff.edits {
        // Push everything between this edit and the previous.
        let common_lines = file
            .before
            .lines_text((prev_unchanged_bytes_end..edit.before.start).into());
        rendered.push_str(common_lines);

        // Compute "runs" for the before side, split by matched moves.
        let before_runs = split_by_move(edit.before, &moves_before);
        for (matched_move, lines) in before_runs {
            let text = file.before.lines_text(lines);
            match matched_move {
                None => write!(rendered, "[-{text}-]").unwrap(),
                Some(move_idx) => write!(rendered, "[>{move_idx} {text}>]").unwrap(),
            };
        }

        // Compute "runs" for the after side, split by matched moves.
        let after_runs = split_by_move(edit.after, &moves_after);
        for (matched_move, lines) in after_runs {
            let text = file.after.lines_text(lines);
            match matched_move {
                None => write!(rendered, "{{+{text}+}}").unwrap(),
                Some(move_idx) => write!(rendered, "{{<{move_idx} {text}<}}").unwrap(),
            };
        }

        prev_unchanged_bytes_end = edit.before.end;
    }
    rendered.push_str(
        file.before
            .lines_text((prev_unchanged_bytes_end..file.before.line_count()).into()),
    );

    rendered
}

fn split_by_move(
    edit_lines: LineRange,
    moves: &[(usize, LineRange)],
) -> Vec<(Option<usize>, LineRange)> {
    // Associate lines with moves they belong to ..
    let lines_with_move: Vec<(u32, Option<usize>)> = edit_lines
        .into_iter()
        .map(|line| {
            let matching_move = moves
                .iter()
                .find_map(|m| contains(&m.1, line).then_some(m.0));
            (line, matching_move)
        })
        .collect();

    // .. and then combine them to ranges where the move number is the same (or None) throughout.
    lines_with_move
        .chunk_by(|a, b| a.1 == b.1)
        .map(|run| {
            (
                run[0].1,
                LineRange::from(run[0].0..run[run.len() - 1].0 + 1),
            )
        })
        .collect()
}

fn contains(move_lines: &LineRange, line_num: u32) -> bool {
    line_num >= move_lines.start && line_num < move_lines.end
}
