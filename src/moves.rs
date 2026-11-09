use std::cmp::Reverse;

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
                    // It checks from the starting point to the end of the block. So it takes both string refs, both ranges, prolly line_starts as well.
                    let extracted_move = maybe_extract_move(
                        Foo {
                            range_to_check: LineRange {
                                start: before_line,
                                end: outer_edit.before.end,
                            },
                            text: before,
                            line_starts: &before_starts,
                        },
                        Foo {
                            range_to_check: LineRange {
                                start: after_line,
                                end: inner_edit.after.end,
                            },
                            text: after,
                            line_starts: &after_starts,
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

fn byte_range(line_starts: &[u32], line: u32) -> ByteRange {
    let start = line_starts[line as usize];
    let end = line_starts[(line + 1) as usize];
    ByteRange { start, end }
}

struct Foo<'a> {
    range_to_check: LineRange,
    text: &'a str,
    line_starts: &'a [u32],
}
fn maybe_extract_move<'a>(before: Foo<'a>, after: Foo<'a>) -> Option<Move> {
    let mut found_move: Option<Move> = None;

    let mut before_line = before.range_to_check.start;
    let mut after_line = after.range_to_check.start;

    while before_line < before.range_to_check.end && after_line < after.range_to_check.end {
        let before_text = &before.text[byte_range(before.line_starts, before_line)];
        let after_text = &after.text[byte_range(after.line_starts, after_line)];

        if before_text == after_text {
            match found_move {
                Some(ongoing_move) => {
                    found_move = Some(Move {
                        before: LineRange {
                            start: ongoing_move.before.start,
                            end: before_line + 1,
                        },
                        after: LineRange {
                            start: ongoing_move.after.start,
                            end: after_line + 1,
                        },
                    })
                }
                None => {
                    found_move = Some(Move {
                        before: LineRange {
                            start: before_line,
                            end: before_line + 1,
                        },
                        after: LineRange {
                            start: after_line,
                            end: after_line + 1,
                        },
                    })
                }
            }

            before_line += 1;
            after_line += 1;
        } else {
            return found_move;
        }
    }

    found_move
}

fn overlaps(this: LineRange, that: LineRange) -> bool {
    this.start < that.end && that.start < this.end
}
