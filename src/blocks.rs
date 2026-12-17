use crate::{Block, FileDiff};

pub fn blocks(file_diff: &FileDiff) -> impl Iterator<Item = Block<'_>> {
    let mut before = 0;
    let mut after = 0;
    let mut edits = file_diff.edits.iter().peekable();
    std::iter::from_fn(move || {
        let (before_end, after_end) = match edits.peek() {
            Some(edit) => (edit.before.start, edit.after.start),
            None => (file_diff.before_line_count, file_diff.after_line_count),
        };

        debug_assert_eq!(before_end - before, after_end - after);
        if before < before_end {
            let block = Block::Unchanged {
                before: (before..before_end).into(),
                after: (after..after_end).into(),
            };
            before = before_end;
            after = after_end;
            return Some(block);
        }

        let edit = edits.next()?;
        before = edit.before.end;
        after = edit.after.end;
        Some(Block::Changed(edit))
    })
}
