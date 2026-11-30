use crate::{Options, Text, line_diff};

pub fn reanchor(
    before: &Text,
    after: &Text,
    annotations: &[u32],
    options: Options,
) -> Vec<Option<u32>> {
    let line_diff = line_diff::match_lines(before, after, options);

    let mut reanchored_annotations: Vec<Option<u32>> = Vec::new();

    let mut before_start = 0;
    let mut after_start = 0;
    let mut annotation_idx = 0;

    for edit in line_diff.edits {
        // Annotations before the current edit can simply be remapped.
        while let Some(before_line) = annotations.get(annotation_idx) {
            if before_line >= &edit.before.start {
                break;
            }

            let after_line = after_start + (before_line - before_start);
            reanchored_annotations.push(Some(after_line));

            annotation_idx += 1;
        }

        // Then any annotations falling inside the edit.
        while let Some(before_line) = annotations.get(annotation_idx) {
            if before_line >= &edit.before.end {
                break;
            }

            // Remap from before to after to the same relative lines.
            let after_line = edit.after.start + (before_line - edit.before.start);
            let after_line = if after_line < edit.after.end {
                Some(after_line)
            } else {
                None
            };
            reanchored_annotations.push(after_line);

            annotation_idx += 1;
        }

        before_start = edit.before.end;
        after_start = edit.after.end;
    }

    // Annotations after the last edit also get remapped.
    for before_line in &annotations[annotation_idx..] {
        let after_line = after_start + (before_line - before_start);

        let after_line = if after_line < after.line_count() {
            Some(after_line)
        } else {
            None
        };
        reanchored_annotations.push(after_line);
    }

    reanchored_annotations
}
