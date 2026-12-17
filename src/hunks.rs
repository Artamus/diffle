use std::cmp::min;

use crate::{FileDiff, FilePair, Hunk, LineRange};

pub fn hunks(file_diff: &FileDiff, file: &FilePair, context: u32) -> Vec<Hunk> {
    let Some(first) = file_diff.edits.first() else {
        return Vec::new();
    };

    let mut hunks = vec![];

    let clamped_before_end = min(
        first.before.end.saturating_add(context),
        file.before.line_count(),
    );
    let clamped_after_end = min(
        first.after.end.saturating_add(context),
        file.after.line_count(),
    );
    let mut open_hunk = Hunk {
        before: (first.before.start.saturating_sub(context)..clamped_before_end).into(),
        after: (first.after.start.saturating_sub(context)..clamped_after_end).into(),
        edits: (0..1).into(),
    };

    for (idx, edit) in file_diff.edits.iter().enumerate().skip(1) {
        // Take the edit, see if it merges with the last one. If it does, modify the open hunk. If it doesn't, commit the open hunk and start a new one.
        if edit.before.start.saturating_sub(context) <= open_hunk.before.end {
            // Merge the edit into the existing hunk.

            let clamped_before_end = min(
                edit.before.end.saturating_add(context),
                file.before.line_count(),
            );
            let before = LineRange {
                start: open_hunk.before.start,
                end: clamped_before_end,
            };
            let clamped_after_end = min(
                edit.after.end.saturating_add(context),
                file.after.line_count(),
            );
            let after = LineRange {
                start: open_hunk.after.start,
                end: clamped_after_end,
            };

            open_hunk = Hunk {
                before,
                after,
                edits: (open_hunk.edits.start..(idx + 1)).into(),
            }
        } else {
            // Start a new disjoint hunk.
            hunks.push(open_hunk);

            let clamped_before_end = min(
                edit.before.end.saturating_add(context),
                file.before.line_count(),
            );
            let before = LineRange {
                start: edit.before.start.saturating_sub(context),
                end: clamped_before_end,
            };
            let clamped_after_end = min(
                edit.after.end.saturating_add(context),
                file.after.line_count(),
            );
            let after = LineRange {
                start: edit.after.start.saturating_sub(context),
                end: clamped_after_end,
            };

            open_hunk = Hunk {
                before,
                after,
                edits: (idx..(idx + 1)).into(),
            }
        }
    }
    hunks.push(open_hunk);

    hunks
}
