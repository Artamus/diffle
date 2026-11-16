use std::{
    cmp::{Reverse, min},
    range::Range,
};

use crate::{LineDiff, LineRange, Move, Options, Text, Whitespace, line_diff::trim_line};

pub fn detect_moves(
    before: &Text,
    after: &Text,
    line_diff: &LineDiff,
    options: Options,
) -> Vec<Move> {
    let mut moves = Vec::new();
    for (idx, outer_edit) in line_diff.edits.iter().enumerate() {
        for (jdx, inner_edit) in line_diff.edits.iter().enumerate() {
            if idx == jdx {
                continue;
            }

            for before_line in outer_edit.before {
                for after_line in inner_edit.after {
                    // Skip starting points that are continuations of a previously detected run.
                    if before_line != outer_edit.before.start
                        && after_line != inner_edit.after.start
                        && continues_previous_run(
                            before.line(before_line - 1),
                            after.line(after_line - 1),
                            before.line(before_line),
                            after.line(after_line),
                            options.whitespace,
                        )
                    {
                        continue;
                    }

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
                        options.whitespace,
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
    while let Some(winner_idx) = moves
        .iter()
        .enumerate()
        .min_by_key(|(_, m)| Reverse(m.before.len()))
        .map(|(i, _)| i)
    {
        let to_keep = moves.remove(winner_idx);

        let any_ties = moves.iter().any(|m| is_tie(m, &to_keep));
        if any_ties {
            moves.retain(|m| !is_tie(m, &to_keep));
            continue;
        }

        kept.push(to_keep);

        // "Refresh" the remaining moves by slicing "away" the kept move.
        moves = moves
            .iter()
            .flat_map(|m| {
                m.slice_around(&to_keep)
                    .into_iter()
                    .filter(move |candidate| candidate == m || meets_threshold(candidate, before))
            })
            .collect();
    }

    kept.sort_by_key(|m| m.before.start);
    kept
}

fn maybe_extract_move(
    before: &Text,
    after: &Text,
    before_range: LineRange,
    after_range: LineRange,
    whitespace: Whitespace,
) -> Option<Move> {
    let mut found_move_length = 0u32;

    let limit = min(before_range.len(), after_range.len());

    let mut indent_shift: Option<IndentShift> = None;
    while found_move_length < limit {
        let before_line = before.line(before_range.start + found_move_length);
        let after_line = after.line(after_range.start + found_move_length);
        if before_line.trim().is_empty() && after_line.trim().is_empty() {
            found_move_length += 1;
            continue;
        }

        let Some(shift) = matching_shift(before_line, after_line, indent_shift, whitespace) else {
            break;
        };
        indent_shift = Some(shift);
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

fn meets_threshold(candidate: &Move, before: &Text) -> bool {
    let minimum_nonblank_lines = 3;
    let minimum_alphanumerics = 20;

    // We can exclude short moves before looking at the text.
    if candidate.before.len() < minimum_nonblank_lines {
        return false;
    }

    let text = before.lines_text(candidate.before);

    let has_enough_lines = text
        .split_inclusive('\n')
        .filter(|l| !l.trim().is_empty())
        .nth((minimum_nonblank_lines - 1) as usize)
        .is_some();
    if !has_enough_lines {
        return false;
    }

    text.chars()
        .filter(|c| c.is_alphanumeric())
        .nth(minimum_alphanumerics - 1)
        .is_some()
}

impl Move {
    fn sub_move_at(&self, offset: Range<u32>) -> Move {
        Move {
            before: LineRange {
                start: self.before.start + offset.start,
                end: self.before.start + offset.end,
            },
            after: LineRange {
                start: self.after.start + offset.start,
                end: self.after.start + offset.end,
            },
        }
    }

    /// Makes new, smaller moves, that are not covered by the already `kept` move.
    /// Unfortunately I did not know how to make this any simpler.
    fn slice_around(&self, kept: &Move) -> Vec<Move> {
        let taken_before = self.before.intersection(&kept.before).map(|range| Range {
            start: range.start - self.before.start,
            end: range.end - self.before.start,
        });

        split_offsets(self.before.len(), taken_before)
            .into_iter()
            .flatten()
            .map(|offset| self.sub_move_at(offset))
            .flat_map(|before_trimmed| {
                let taken_after =
                    before_trimmed
                        .after
                        .intersection(&kept.after)
                        .map(|range| Range {
                            start: range.start - before_trimmed.after.start,
                            end: range.end - before_trimmed.after.start,
                        });

                split_offsets(before_trimmed.after.len(), taken_after)
                    .into_iter()
                    .flatten()
                    .map(move |offset| before_trimmed.sub_move_at(offset))
            })
            .collect()
    }
}

/// Takes a length and splits in two based on the exclusion range.
fn split_offsets(candidate_length: u32, exclude: Option<Range<u32>>) -> [Option<Range<u32>>; 2] {
    match exclude {
        None => [
            Some(Range {
                start: 0,
                end: candidate_length,
            }),
            None,
        ],
        Some(exclude) => {
            let front = Range {
                start: 0,
                end: exclude.start,
            };
            let rear = Range {
                start: exclude.end,
                end: candidate_length,
            };

            [
                (!front.is_empty()).then_some(front),
                (!rear.is_empty()).then_some(rear),
            ]
        }
    }
}

fn is_tie(this: &Move, that: &Move) -> bool {
    this != that
        && this.before.len() == that.before.len()
        && this.after.len() == that.after.len()
        && (this.before.overlaps(&that.before) || this.after.overlaps(&that.after))
}

#[derive(Clone, Copy, PartialEq)]
enum IndentShift<'a> {
    Ignored,
    Unchanged,
    IndentationAdded(&'a str),
    IndentationRemoved(&'a str),
}
fn matching_shift<'a>(
    before: &'a str,
    after: &'a str,
    shift: Option<IndentShift<'a>>,
    whitespace: Whitespace,
) -> Option<IndentShift<'a>> {
    match whitespace {
        Whitespace::IgnoreLayout => {
            (trim_line(before) == trim_line(after)).then_some(IndentShift::Ignored)
        }
        Whitespace::Exact => match shift {
            None => {
                if before == after {
                    Some(IndentShift::Unchanged)
                } else if let Some(added) = after.strip_suffix(before)
                    && added.trim_start_matches([' ', '\t']).is_empty()
                {
                    Some(IndentShift::IndentationAdded(added))
                } else if let Some(removed) = before.strip_suffix(after)
                    && removed.trim_start_matches([' ', '\t']).is_empty()
                {
                    Some(IndentShift::IndentationRemoved(removed))
                } else {
                    None
                }
            }
            Some(IndentShift::Unchanged) => (before == after).then_some(IndentShift::Unchanged),
            Some(IndentShift::IndentationAdded(added)) => after
                .strip_prefix(added)
                .is_some_and(|a| a == before)
                .then_some(IndentShift::IndentationAdded(added)),
            Some(IndentShift::IndentationRemoved(removed)) => before
                .strip_prefix(removed)
                .is_some_and(|b| b == after)
                .then_some(IndentShift::IndentationRemoved(removed)),
            Some(IndentShift::Ignored) => {
                unreachable!("IndentShift::Ignored is only produced in IgnoreLayout mode")
            }
        },
    }
}

fn continues_previous_run(
    prev_before: &str,
    prev_after: &str,
    before: &str,
    after: &str,
    whitespace: Whitespace,
) -> bool {
    if prev_before.trim().is_empty() && prev_after.trim().is_empty() {
        return false;
    }

    if before.trim().is_empty() && after.trim().is_empty() {
        return false;
    }

    let Some(prev_shift) = matching_shift(prev_before, prev_after, None, whitespace) else {
        return false;
    };
    let Some(cur_shift) = matching_shift(before, after, None, whitespace) else {
        return false;
    };

    prev_shift == cur_shift
}
