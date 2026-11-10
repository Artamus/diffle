use std::cmp::{Reverse, min};

use crate::{LineDiff, LineRange, Move, Options, Text};

pub fn detect_moves(
    before: &Text,
    after: &Text,
    line_diff: &LineDiff,
    _options: Options,
) -> Vec<Move> {
    let mut moves = Vec::new();
    for (idx, outer_edit) in line_diff.edits.iter().enumerate() {
        for (jdx, inner_edit) in line_diff.edits.iter().enumerate() {
            if idx == jdx {
                continue;
            }

            for before_line in outer_edit.before {
                for after_line in inner_edit.after {
                    let extracted_move = maybe_extract_move(
                        before,
                        after,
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
    moves.sort_by_key(|m| Reverse(m.before.len()));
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

fn maybe_extract_move(
    before: &Text,
    after: &Text,
    before_range: LineRange,
    after_range: LineRange,
) -> Option<Move> {
    let mut found_move_length = 0u32;

    let limit = min(before_range.len(), after_range.len());

    while found_move_length < limit
        && before.line(before_range.start + found_move_length)
            == after.line(after_range.start + found_move_length)
    {
        found_move_length += 1;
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

    if meets_threshold(&candidate_move, before) {
        Some(candidate_move)
    } else {
        None
    }
}

fn overlaps(this: LineRange, that: LineRange) -> bool {
    this.start < that.end && that.start < this.end
}

fn meets_threshold(candidate: &Move, before: &Text) -> bool {
    if candidate.before.len() < 3 {
        return false;
    }

    let text = before.lines_text(candidate.before);

    text.chars()
        .filter(|c| c.is_alphanumeric())
        .nth(19)
        .is_some()
}
