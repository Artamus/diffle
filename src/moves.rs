use std::cmp::{Reverse, min};

use imara_diff::sources::lines;

use crate::{ByteRange, LineDiff, LineRange, Move, Options};

pub fn detect_moves(
    before: &str,
    after: &str,
    line_diff: &LineDiff,
    _options: Options,
) -> Vec<Move> {
    let before_starts = line_starts(before);
    let after_starts = line_starts(after);

    let mut moves = Vec::new();
    for (idx, outer_edit) in line_diff.edits.iter().enumerate() {
        for (jdx, inner_edit) in line_diff.edits.iter().enumerate() {
            if idx == jdx {
                continue;
            }

            for before_line in outer_edit.before.start..outer_edit.before.end {
                for after_line in inner_edit.after.start..inner_edit.after.end {
                    let extracted_move = maybe_extract_move(
                        IndexedText {
                            text: before,
                            line_starts: &before_starts,
                        },
                        IndexedText {
                            text: after,
                            line_starts: &after_starts,
                        },
                        LineRange {
                            start: before_line,
                            end: outer_edit.before.end,
                        },
                        LineRange {
                            start: after_line,
                            end: inner_edit.after.end,
                        },
                    );

                    if let Some(detected_move) = extracted_move {
                        moves.push(detected_move);
                    }
                }
            }
        }
    }

    // Select "survivors".
    let mut kept: Vec<Move> = Vec::new();
    moves.sort_by_key(|m| Reverse(m.before.end - m.before.start));
    for move_candidate in moves {
        let clashes = kept.iter().any(|k| {
            overlaps(move_candidate.before, k.before) || overlaps(move_candidate.after, k.after)
        });
        if !clashes {
            kept.push(move_candidate);
        }
    }

    kept.sort_by_key(|m| m.before.start);
    kept
}

fn line_starts(text: &str) -> Vec<u32> {
    let mut starts = vec![0];
    for line in lines(text) {
        starts.push(starts.last().unwrap() + line.len() as u32);
    }
    starts
}

fn byte_range_line(line_starts: &[u32], line: u32) -> ByteRange {
    let start = line_starts[line as usize];
    let end = line_starts[(line + 1) as usize];
    ByteRange { start, end }
}

fn byte_range_lines(line_starts: &[u32], lines: LineRange) -> ByteRange {
    let start = line_starts[lines.start as usize];
    let end = line_starts[lines.end as usize];

    ByteRange { start, end }
}

struct IndexedText<'a> {
    text: &'a str,
    line_starts: &'a [u32],
}
fn maybe_extract_move<'a>(
    before: IndexedText<'a>,
    after: IndexedText<'a>,
    before_range: LineRange,
    after_range: LineRange,
) -> Option<Move> {
    let mut found_move_length = 0u32;

    let limit = min(before_range.len(), after_range.len());

    while found_move_length < limit {
        let before_text = &before.text
            [byte_range_line(before.line_starts, before_range.start + found_move_length)];
        let after_text =
            &after.text[byte_range_line(after.line_starts, after_range.start + found_move_length)];

        if before_text == after_text {
            found_move_length += 1;
        } else {
            break;
        }
    }

    let candidate_move = Move {
        before: LineRange {
            start: before_range.start,
            end: before_range.start + found_move_length,
        },
        after: LineRange {
            start: after_range.start,
            end: after_range.start + found_move_length,
        },
    };

    if meets_threshold(&candidate_move, before.text, before.line_starts) {
        Some(candidate_move)
    } else {
        None
    }
}

fn overlaps(this: LineRange, that: LineRange) -> bool {
    this.start < that.end && that.start < this.end
}

fn meets_threshold(candidate: &Move, before: &str, before_starts: &[u32]) -> bool {
    if candidate.before.len() < 3 {
        return false;
    }

    let text = &before[byte_range_lines(before_starts, candidate.before)];

    text.chars()
        .filter(|c| c.is_alphanumeric())
        .nth(19)
        .is_some()
}
