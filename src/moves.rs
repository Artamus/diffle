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
    while let Some(winner_idx) = moves
        .iter()
        .enumerate()
        .min_by_key(|(_, m)| Reverse(m.before.len()))
        .map(|(i, _)| i)
    {
        let to_keep = moves.remove(winner_idx);

        kept.push(to_keep);
        moves = moves
            .iter()
            .filter_map(|m| {
                let new_candidate = m.excluding(&to_keep);
                if new_candidate.before.len() == m.before.len() {
                    Some(*m)
                } else {
                    meets_threshold(&new_candidate, before).then_some(new_candidate)
                }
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

impl Move {
    fn excluding(&self, kept: &Move) -> Move {
        let before_intersection = self.before.intersection(&kept.before);
        let after_intersection = self.after.intersection(&kept.after);

        let safe_before_lines =
            before_intersection.map_or(self.before.len(), |range| range.start - self.before.start);
        let safe_after_lines =
            after_intersection.map_or(self.after.len(), |range| range.start - self.after.start);
        let kept_length = safe_before_lines.min(safe_after_lines);

        Move {
            before: LineRange {
                start: self.before.start,
                end: self.before.start + kept_length,
            },
            after: LineRange {
                start: self.after.start,
                end: self.after.start + kept_length,
            },
        }
    }
}
