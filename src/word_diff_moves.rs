use std::cmp::max;

use crate::{
    Edit, EditKind, FileDiff, LineDiff, LineEdit, LineRange, Move, Text, word_diff::refine_edit,
};

pub fn refine(
    before: &Text,
    after: &Text,
    line_diff: &LineDiff,
    moves: &[Move],
    file: usize,
) -> FileDiff {
    let moved_out = {
        let mut before_moves: Vec<(usize, LineRange)> = moves
            .iter()
            .enumerate()
            .filter(|(_, m)| m.before.file == file)
            .map(|(idx, m)| (idx, m.before.lines))
            .collect();
        before_moves.sort_by_key(|(_, m)| m.start);
        before_moves
    };

    let moved_in = {
        let mut after_moves: Vec<(usize, LineRange)> = moves
            .iter()
            .enumerate()
            .filter(|(_, m)| m.after.file == file)
            .map(|(idx, m)| (idx, m.after.lines))
            .collect();
        after_moves.sort_by_key(|(_, m)| m.start);
        after_moves
    };

    let edits = line_diff
        .edits
        .iter()
        .flat_map(|line_edit| {
            let edit_moved_out: Vec<&(usize, LineRange)> = moved_out
                .iter()
                .filter(|(_, lines)| lines.overlaps(&line_edit.before))
                .collect();
            let unmoved_before = subtract(line_edit.before, edit_moved_out.iter().map(|(_, m)| *m));

            let edit_moved_in: Vec<&(usize, LineRange)> = moved_in
                .iter()
                .filter(|(_, lines)| lines.overlaps(&line_edit.after))
                .collect();
            let unmoved_after = subtract(line_edit.after, edit_moved_in.iter().map(|(_, m)| *m));

            let pairs = pair_in_order(line_edit, &unmoved_before, &unmoved_after);

            let refined = pairs
                .iter()
                .map(|pair| refine_edit(before, after, pair))
                .collect();

            interleave_moves(line_edit, refined, &edit_moved_out, &edit_moved_in)
        })
        .collect();

    FileDiff { edits }
}

/// Splits an edit's line range into subranges by removing the lines already
/// claimed by moves. The claimed line ranges must be sorted, not overlap and
/// must lie inside the checked line range.
fn subtract(lines: LineRange, claimed: impl IntoIterator<Item = LineRange>) -> Vec<LineRange> {
    let mut ranges = Vec::new();
    let mut piece_start = lines.start;
    for claim in claimed {
        ranges.push(LineRange {
            start: piece_start,
            end: claim.start,
        });

        piece_start = claim.end;
    }
    ranges.push(LineRange {
        start: piece_start,
        end: lines.end,
    });

    ranges.into_iter().filter(|r| !r.is_empty()).collect()
}

/// Combines unmoved edits pairwise. An unmoved edit on one side that does not
/// have a corresponding other side simply gets an empty range at the end of
/// the other side.
fn pair_in_order(
    line_edit: &LineEdit,
    unmoved_before: &[LineRange],
    unmoved_after: &[LineRange],
) -> Vec<LineEdit> {
    let before_end = unmoved_before
        .last()
        .map_or(line_edit.before.start, |piece| piece.end);

    let after_end = unmoved_after
        .last()
        .map_or(line_edit.after.start, |piece| piece.end);

    let pair_count = max(unmoved_before.len(), unmoved_after.len());
    let mut line_edits: Vec<LineEdit> = Vec::new();

    for idx in 0..pair_count {
        let before_edit_part = unmoved_before.get(idx);
        let after_edit_part = unmoved_after.get(idx);

        let pair = match (before_edit_part, after_edit_part) {
            (None, None) => unreachable!(
                "index is below the length of longer list, so at least one side has a piece"
            ),
            (Some(before_piece), Some(after_piece)) => LineEdit {
                before: *before_piece,
                after: *after_piece,
            },
            (None, Some(after_piece)) => LineEdit {
                before: (before_end..before_end).into(),
                after: *after_piece,
            },
            (Some(before_piece), None) => LineEdit {
                before: *before_piece,
                after: (after_end..after_end).into(),
            },
        };

        line_edits.push(pair);
    }

    line_edits
}

/// Merges refined edits and moved ranges into a single list of edits that
/// covers the entire line_edit on both sides.
/// If there are several items on the same position, refined edits go first,
/// then moved-out, then moved-in. All inputs must be sorted.
fn interleave_moves(
    line_edit: &LineEdit,
    refined: Vec<Edit>,
    moved_out: &[&(usize, LineRange)],
    moved_in: &[&(usize, LineRange)],
) -> Vec<Edit> {
    let mut refined = refined.into_iter().peekable();
    let mut moved_out = moved_out.iter().peekable();
    let mut moved_in = moved_in.iter().peekable();

    let mut before_line = line_edit.before.start;
    let mut after_line = line_edit.after.start;
    let mut edits: Vec<Edit> = Vec::new();
    loop {
        if let Some(edit) =
            refined.next_if(|e| e.before.start == before_line && e.after.start == after_line)
        {
            before_line = edit.before.end;
            after_line = edit.after.end;

            edits.push(edit);
        } else if let Some((index, move_out)) = moved_out.next_if(|(_, m)| m.start == before_line) {
            before_line = move_out.end;

            edits.push(Edit {
                before: *move_out,
                after: (after_line..after_line).into(),
                kind: EditKind::MovedOut { index: *index },
            });
        } else if let Some((index, move_in)) = moved_in.next_if(|(_, m)| m.start == after_line) {
            after_line = move_in.end;

            edits.push(Edit {
                before: (before_line..before_line).into(),
                after: *move_in,
                kind: EditKind::MovedIn { index: *index },
            });
        } else {
            break;
        }
    }
    debug_assert!(
        refined.peek().is_none(),
        "unprocessed refined edits left: {:?}",
        refined.peek()
    );
    debug_assert!(
        moved_out.peek().is_none(),
        "unprocessed moves out left: {:?}",
        moved_out.peek()
    );
    debug_assert!(
        moved_in.peek().is_none(),
        "unprocessed moves in left: {:?}",
        moved_in.peek()
    );
    debug_assert_eq!(
        before_line, line_edit.before.end,
        "edit before side was not fully covered: {:?}",
        line_edit
    );
    debug_assert_eq!(
        after_line, line_edit.after.end,
        "edit after side was not fully covered: {:?}",
        line_edit
    );

    edits
}
