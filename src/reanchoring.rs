use crate::{
    Annotation::{self},
    FilePair, LineDiff, LineEdit, LineRange, anchor_matching,
};

pub fn reanchor(
    file: &FilePair,
    annotations: &[Annotation],
    line_diff: &LineDiff,
) -> Vec<Option<Annotation>> {
    let mut reanchored_annotations: Vec<Option<Annotation>> = Vec::new();

    let mut before_start = 0;
    let mut after_start = 0;
    let mut edit_idx = 0;
    for annotation in annotations {
        // Skip all edits that end before the current annotation even starts.
        let annotation_start = match annotation {
            Annotation::Line(line) => *line,
            Annotation::LineRange(line_range) => line_range.start,
        };
        while let Some(edit) = line_diff.edits.get(edit_idx)
            && edit.before.end <= annotation_start
        {
            before_start = edit.before.end;
            after_start = edit.after.end;
            edit_idx += 1;
        }

        let annotation_after = reanchor_annotation(
            *annotation,
            file,
            &line_diff.edits[edit_idx..],
            before_start,
            after_start,
        );
        reanchored_annotations.push(annotation_after);
    }

    reanchored_annotations
}

pub(super) fn reanchor_annotation(
    annotation: Annotation,
    file: &FilePair,
    edits: &[LineEdit],
    before_start: u32,
    after_start: u32,
) -> Option<Annotation> {
    match annotation {
        Annotation::Line(line) => {
            let current_edit = edits.first();

            let after_line = match current_edit {
                // As we've already filtered out the edits that _end_ before the line,
                // this edit must overlap with it.
                Some(edit) if edit.before.start <= line => anchor_matching::find_matching_line(
                    file.before.line(line),
                    &file.after,
                    edit.after,
                ),
                // Either there are no more edits or they come after our line,
                // so we just cap to the text itself.
                _ => {
                    let after_end = file.after.line_count();
                    let after_line = after_line_of(line, before_start, after_start);
                    (after_line < after_end).then_some(after_line)
                }
            };

            after_line.map(Annotation::Line)
        }
        Annotation::LineRange(line_range) => {
            let annotation_after =
                reanchor_range(line_range, file, edits, before_start, after_start);
            annotation_after.map(Annotation::LineRange)
        }
    }
}

/// Reanchors a range by reanchoring the start and end points.
fn reanchor_range(
    range: LineRange,
    file: &FilePair,
    edits: &[LineEdit],
    before_start: u32,
    after_start: u32,
) -> Option<LineRange> {
    let (matched_before_start, matched_after_start) =
        find_range_start(range, file, edits, before_start, after_start)?;

    let end_search_range: LineRange = (matched_before_start + 1..range.end).into();
    let matched_after_end = find_range_end(
        end_search_range,
        file,
        edits,
        before_start,
        after_start,
        matched_after_start,
    );

    Some(LineRange {
        start: matched_after_start,
        end: matched_after_end + 1,
    })
}

fn find_range_start(
    range: LineRange,
    file: &FilePair,
    edits: &[LineEdit],
    before_start: u32,
    after_start: u32,
) -> Option<(u32, u32)> {
    let mut context_before_start = before_start;
    let mut context_after_start = after_start;
    let mut start_edit_idx = 0;

    range.into_iter().find_map(|before_line| {
        // Skip the edits that end before our current line to be checked.
        while let Some(edit) = edits.get(start_edit_idx)
            && edit.before.end <= before_line
        {
            context_before_start = edit.before.end;
            context_after_start = edit.after.end;
            start_edit_idx += 1;
        }

        let after_line = match edits.get(start_edit_idx) {
            // If the line falls into an edit, we use the same matching machinery we use for single lines.
            Some(edit) if edit.before.start <= before_line => anchor_matching::find_matching_line(
                file.before.line(before_line),
                &file.after,
                edit.after,
            ),
            // Otherwise it's a context line, which is a shoe-in.
            _ => Some(after_line_of(
                before_line,
                context_before_start,
                context_after_start,
            )),
        };

        after_line.map(|matched_after_line| (before_line, matched_after_line))
    })
}

// Finding the range end is a reversed process, comparable to finding the start,
// simply starting from the end.
fn find_range_end(
    search_range: LineRange,
    file: &FilePair,
    edits: &[LineEdit],
    before_start: u32,
    after_start: u32,
    matched_after_start: u32,
) -> u32 {
    // As we walk edits backwards, we need to find the starting point.
    let mut end_edit_idx = edits.partition_point(|edit| edit.before.end < search_range.end);

    search_range
        .into_iter()
        .rev()
        .find_map(|before_line| {
            // Find the edit that overlaps with our line.
            while end_edit_idx > 0 && edits[end_edit_idx - 1].before.end > before_line {
                end_edit_idx -= 1;
            }

            let checkpoints = if end_edit_idx > 0 {
                let edit = &edits[end_edit_idx - 1];
                (edit.before.end, edit.after.end)
            } else {
                // We've exhausted the edits, so no adjustment needs to be made.
                (before_start, after_start)
            };
            let (context_before_start, context_after_start) = checkpoints;

            match edits.get(end_edit_idx) {
                // If the line falls into an edit, we use the same matching machinery we use for single lines.
                Some(edit) if edit.before.start <= before_line => {
                    anchor_matching::find_matching_line(
                        file.before.line(before_line),
                        &file.after,
                        (edit.after.start.max(matched_after_start)..edit.after.end).into(),
                    )
                }
                // Otherwise it's again a context line.
                _ => Some(after_line_of(
                    before_line,
                    context_before_start,
                    context_after_start,
                )),
            }
        })
        .unwrap_or(matched_after_start)
}

pub(super) fn after_line_of(line: u32, before_start: u32, after_start: u32) -> u32 {
    after_start + (line - before_start)
}

pub(super) fn after_range_of(
    before_range: LineRange,
    before_start: u32,
    after_start: u32,
) -> LineRange {
    LineRange {
        start: after_line_of(before_range.start, before_start, after_start),
        end: after_line_of(before_range.end, before_start, after_start),
    }
}
