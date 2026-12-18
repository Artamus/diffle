use std::{
    borrow::Cow,
    cmp::{Reverse, min},
    collections::HashMap,
    range::Range,
};

use crate::{
    FileLines, FilePair, LineDiff, LineEdit, LineRange, Move, Options, Text, Whitespace,
    line_diff::trim_line,
};

pub fn detect_moves(
    files: &[FilePair],
    line_diffs: &[LineDiff],
    excluded: &[usize],
    options: Options,
) -> Vec<Move> {
    assert_eq!(
        files.len(),
        line_diffs.len(),
        "must have same number of file pairs and line diffs"
    );

    let search = MoveSearch {
        files,
        line_diffs,
        whitespace: options.whitespace,
    };

    let after_inverse_index = build_inverse_index(files, line_diffs, excluded, options.whitespace);

    let mut moves = Vec::new();

    for source_line in all_changed_lines(line_diffs, excluded, Side::Before) {
        let source_text = &files[source_line.file].before;
        let source_content = source_text.line(source_line.line);
        let normalized_content = normalize_line(source_content, options.whitespace);

        let Some(destinations) = after_inverse_index.get(&normalized_content) else {
            // No matching after lines found.
            continue;
        };

        for destination_line in destinations {
            if let Some(detected_move) = search.extract_move(&source_line, destination_line) {
                moves.push(detected_move);
            }
        }
    }

    select_survivors(moves, files)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ChangedLine {
    file: usize,
    edit: usize,
    line: u32,
}
impl ChangedLine {
    fn same_edit(&self, other: &ChangedLine) -> bool {
        self.file == other.file && self.edit == other.edit
    }
}

fn build_inverse_index<'a>(
    files: &'a [FilePair],
    line_diffs: &[LineDiff],
    excluded: &[usize],
    whitespace: Whitespace,
) -> HashMap<Cow<'a, str>, Vec<ChangedLine>> {
    let mut inverse_index: HashMap<Cow<'a, str>, Vec<ChangedLine>> = HashMap::new();

    for after_line in all_changed_lines(line_diffs, excluded, Side::After) {
        let after = &files[after_line.file].after;
        let line_content = after.line(after_line.line);

        let normalized_content = normalize_line(line_content, whitespace);

        inverse_index
            .entry(normalized_content)
            .or_default()
            .push(after_line);
    }

    inverse_index
}

#[derive(Clone, Copy)]
enum Side {
    Before,
    After,
}

fn all_changed_lines(
    line_diffs: &[LineDiff],
    excluded: &[usize],
    side: Side,
) -> impl Iterator<Item = ChangedLine> {
    line_diffs
        .iter()
        .enumerate()
        .filter(move |(file_idx, _)| !excluded.contains(file_idx))
        .flat_map(move |(file_idx, line_diff)| {
            line_diff
                .edits
                .iter()
                .enumerate()
                .flat_map(move |(edit_idx, edit)| {
                    let line_range = match side {
                        Side::Before => edit.before,
                        Side::After => edit.after,
                    };

                    line_range.into_iter().map(move |line_idx| ChangedLine {
                        file: file_idx,
                        edit: edit_idx,
                        line: line_idx,
                    })
                })
        })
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

struct MoveSearch<'a> {
    files: &'a [FilePair<'a>],
    line_diffs: &'a [LineDiff],
    whitespace: Whitespace,
}

impl<'a> MoveSearch<'a> {
    fn extract_move(&self, source: &ChangedLine, destination: &ChangedLine) -> Option<Move> {
        // We skip a candidate if it's in the same edit ..
        if source.same_edit(destination) {
            return None;
        }

        let source_edit = self.edit(source);
        let destination_edit = self.edit(destination);

        // .. or if it's the continuation of an existing stored move.
        let is_source_start = source.line == source_edit.before.start;
        let is_destination_start = destination.line == destination_edit.after.start;
        let source_text = &self.files[source.file].before;
        let destination_text = &self.files[destination.file].after;
        if !is_source_start
            && !is_destination_start
            && continues_previous_run(
                source_text.line(source.line - 1),
                destination_text.line(destination.line - 1),
                source_text.line(source.line),
                destination_text.line(destination.line),
                self.whitespace,
            )
        {
            return None;
        }

        let found_move_length = count_matching_lines(
            source_text,
            destination_text,
            LineRange {
                start: source.line,
                end: source_edit.before.end,
            },
            LineRange {
                start: destination.line,
                end: destination_edit.after.end,
            },
            self.whitespace,
        );

        let candidate_move = Move {
            before: FileLines {
                file_idx: source.file,
                lines: LineRange {
                    start: source.line,
                    end: source.line + found_move_length,
                },
            },
            after: FileLines {
                file_idx: destination.file,
                lines: LineRange {
                    start: destination.line,
                    end: destination.line + found_move_length,
                },
            },
        };

        meets_threshold(&candidate_move, source_text).then_some(candidate_move)
    }

    fn edit(&self, id: &ChangedLine) -> &LineEdit {
        &self.line_diffs[id.file].edits[id.edit]
    }
}

fn count_matching_lines(
    source_text: &Text,
    destination_text: &Text,
    source_range: LineRange,
    destination_range: LineRange,
    whitespace: Whitespace,
) -> u32 {
    let mut found_move_length = 0u32;

    let limit = min(source_range.len(), destination_range.len());

    let mut indent_shift: Option<IndentShift> = None;
    while found_move_length < limit {
        let source_line = source_text.line(source_range.start + found_move_length);
        let destination_line = destination_text.line(destination_range.start + found_move_length);
        if is_blank(source_line) && is_blank(destination_line) {
            found_move_length += 1;
            continue;
        }

        let Some(shift) = matching_shift(source_line, destination_line, indent_shift, whitespace)
        else {
            break;
        };
        indent_shift = Some(shift);
        found_move_length += 1;
    }

    found_move_length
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

fn meets_threshold(candidate: &Move, source_text: &Text) -> bool {
    let minimum_nonblank_lines = 3;
    let minimum_alphanumerics = 20;

    // We can exclude short moves before looking at the text.
    if candidate.before.lines.len() < minimum_nonblank_lines {
        return false;
    }

    let text = source_text.lines_text(candidate.before.lines);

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
        self.file_idx == other.file_idx && self.lines.overlaps(other.lines)
    }

    fn intersection(&self, other: &FileLines) -> Option<LineRange> {
        (self.file_idx == other.file_idx)
            .then_some(self.lines.intersection(other.lines))
            .flatten()
    }
}

fn select_survivors(mut moves: Vec<Move>, files: &[FilePair]) -> Vec<Move> {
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
                let source_text = &files[m.before.file_idx].before;
                m.slice_around(&to_keep)
                    .into_iter()
                    .filter(move |candidate| {
                        candidate == m || meets_threshold(candidate, source_text)
                    })
            })
            .collect();
    }

    kept.sort_by_key(|m| (m.before.file_idx, m.before.lines.start));
    kept
}
