use std::{
    borrow::Cow,
    cmp::{Reverse, min},
    collections::HashMap,
    iter::zip,
    range::Range,
};

use crate::{
    FileLines, LineDiff, LineRange, Move, Options, Text, Whitespace, line_diff::trim_line,
};

pub fn detect_moves(
    files: &[(&Text, &Text)],
    line_diffs: &[LineDiff],
    options: Options,
) -> Vec<Move> {
    assert_eq!(
        files.len(),
        line_diffs.len(),
        "must have same number of file pairs and line diffs"
    );

    let after_texts: Vec<&Text> = files.iter().map(|(_, a)| *a).collect();
    let after_inverse_index = build_inverse_index(&after_texts, line_diffs, options.whitespace);

    let mut moves = Vec::new();

    for (file_idx, (file, line_diff)) in zip(files, line_diffs).enumerate() {
        for (edit_idx, edit) in line_diff.edits.iter().enumerate() {
            let source_edit_id = EditId { file_idx, edit_idx };

            for before_line in edit.before {
                let before_line_content = file.0.line(before_line);
                let normalized_content = normalize_line(before_line_content, options.whitespace);

                let Some(matching_after_lines) = after_inverse_index.get(&normalized_content)
                else {
                    // No candidates found.
                    continue;
                };

                let is_before_start = before_line == edit.before.start;

                for destination_line in matching_after_lines {
                    // We skip a candidate if it's in the same edit ..
                    if destination_line.edit == source_edit_id {
                        continue;
                    }

                    let destination_edit = line_diffs
                        .get(destination_line.edit.file_idx)
                        .expect("the index came from this files list")
                        .edits
                        .get(destination_line.edit.edit_idx)
                        .expect("the index came from this edit list");

                    // .. or if it's the continuation of an existing stored move.
                    let is_after_start = destination_line.line_idx == destination_edit.after.start;
                    let destination_text = files[destination_line.edit.file_idx];
                    if !is_before_start
                        && !is_after_start
                        && continues_previous_run(
                            file.0.line(before_line - 1),
                            destination_text.1.line(destination_line.line_idx - 1),
                            file.0.line(before_line),
                            destination_text.1.line(destination_line.line_idx),
                            options.whitespace,
                        )
                    {
                        continue;
                    }

                    let extracted_move = maybe_extract_move(
                        file.0,
                        destination_text.1,
                        LineRange {
                            start: before_line,
                            end: edit.before.end,
                        },
                        LineRange {
                            start: destination_line.line_idx,
                            end: destination_edit.after.end,
                        },
                        file_idx,
                        destination_line.edit.file_idx,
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
        .min_by_key(|(_, m)| Reverse(m.before.lines.len()))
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
                let source_before = files[m.before.file].0;
                m.slice_around(&to_keep)
                    .into_iter()
                    .filter(move |candidate| {
                        candidate == m || meets_threshold(candidate, source_before)
                    })
            })
            .collect();
    }

    kept.sort_by_key(|m| (m.before.file, m.before.lines.start));
    kept
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct EditId {
    file_idx: usize,
    edit_idx: usize,
}
struct IndexedLine {
    edit: EditId,
    line_idx: u32,
}

fn build_inverse_index<'a>(
    texts: &[&Text<'a>],
    line_diffs: &[LineDiff],
    whitespace: Whitespace,
) -> HashMap<Cow<'a, str>, Vec<IndexedLine>> {
    let mut inverse_index: HashMap<Cow<'a, str>, Vec<IndexedLine>> = HashMap::new();

    for (file_idx, (text, line_diff)) in zip(texts, line_diffs).enumerate() {
        for (edit_idx, edit) in line_diff.edits.iter().enumerate() {
            for line_number in edit.after {
                let line_content = text.line(line_number);

                let normalized_content = normalize_line(line_content, whitespace);

                inverse_index
                    .entry(normalized_content)
                    .or_default()
                    .push(IndexedLine {
                        edit: EditId { file_idx, edit_idx },
                        line_idx: line_number,
                    });
            }
        }
    }

    inverse_index
}

fn normalize_line<'a>(line: &'a str, whitespace: Whitespace) -> Cow<'a, str> {
    if is_blank(line) {
        return Cow::Borrowed("");
    }

    match whitespace {
        Whitespace::Exact => Cow::Borrowed(line.trim_start_matches([' ', '\t'])),
        Whitespace::IgnoreLayout => Cow::Owned(trim_line(line)),
    }
}

fn is_blank(text: &str) -> bool {
    text.trim().is_empty()
}

fn continues_previous_run(
    prev_before: &str,
    prev_after: &str,
    before: &str,
    after: &str,
    whitespace: Whitespace,
) -> bool {
    if is_blank(prev_before) && is_blank(prev_after) {
        return false;
    }

    if is_blank(before) && is_blank(after) {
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

fn maybe_extract_move(
    before: &Text,
    after: &Text,
    before_range: LineRange,
    after_range: LineRange,
    before_file_idx: usize,
    after_file_idx: usize,
    whitespace: Whitespace,
) -> Option<Move> {
    let mut found_move_length = 0u32;

    let limit = min(before_range.len(), after_range.len());

    let mut indent_shift: Option<IndentShift> = None;
    while found_move_length < limit {
        let before_line = before.line(before_range.start + found_move_length);
        let after_line = after.line(after_range.start + found_move_length);
        if is_blank(before_line) && is_blank(after_line) {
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
        before: FileLines {
            file: before_file_idx,
            lines: LineRange {
                start: before_range.start,
                end: before_range.start + found_move_length,
            },
        },
        after: FileLines {
            file: after_file_idx,
            lines: LineRange {
                start: after_range.start,
                end: after_range.start + found_move_length,
            },
        },
    };

    if meets_threshold(&candidate_move, before) {
        Some(candidate_move)
    } else {
        None
    }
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

fn meets_threshold(candidate: &Move, before: &Text) -> bool {
    let minimum_nonblank_lines = 3;
    let minimum_alphanumerics = 20;

    // We can exclude short moves before looking at the text.
    if candidate.before.lines.len() < minimum_nonblank_lines {
        return false;
    }

    let text = before.lines_text(candidate.before.lines);

    let has_enough_lines = text
        .split_inclusive('\n')
        .filter(|l| !is_blank(l))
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

fn is_tie(this: &Move, that: &Move) -> bool {
    this != that
        && this.before.lines.len() == that.before.lines.len()
        && this.after.lines.len() == that.after.lines.len()
        && (this.before.overlaps(&that.before) || this.after.overlaps(&that.after))
}

impl Move {
    /// Makes new, smaller moves, that are not covered by the already `kept` move.
    /// Unfortunately I did not know how to make this any simpler.
    fn slice_around(&self, kept: &Move) -> Vec<Move> {
        let taken_before = self.before.intersection(&kept.before).map(|range| Range {
            start: range.start - self.before.lines.start,
            end: range.end - self.before.lines.start,
        });

        split_offsets(self.before.lines.len(), taken_before)
            .into_iter()
            .flatten()
            .map(|offset| self.sub_move_at(offset))
            .flat_map(|before_trimmed| {
                let taken_after =
                    before_trimmed
                        .after
                        .intersection(&kept.after)
                        .map(|range| Range {
                            start: range.start - before_trimmed.after.lines.start,
                            end: range.end - before_trimmed.after.lines.start,
                        });

                split_offsets(before_trimmed.after.lines.len(), taken_after)
                    .into_iter()
                    .flatten()
                    .map(move |offset| before_trimmed.sub_move_at(offset))
            })
            .collect()
    }

    fn sub_move_at(&self, offset: Range<u32>) -> Move {
        Move {
            before: FileLines {
                lines: LineRange {
                    start: self.before.lines.start + offset.start,
                    end: self.before.lines.start + offset.end,
                },
                ..self.before
            },
            after: FileLines {
                lines: LineRange {
                    start: self.after.lines.start + offset.start,
                    end: self.after.lines.start + offset.end,
                },
                ..self.after
            },
        }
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

impl FileLines {
    fn overlaps(&self, other: &FileLines) -> bool {
        self.file == other.file && self.lines.overlaps(&other.lines)
    }

    fn intersection(&self, other: &FileLines) -> Option<LineRange> {
        (self.file == other.file)
            .then_some(self.lines.intersection(&other.lines))
            .flatten()
    }
}
