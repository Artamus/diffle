use std::cmp::min;

use crate::{
    Annotation::{self},
    LineDiff, LineEdit, LineRange, Text,
};

pub fn reanchor(
    before: &Text,
    after: &Text,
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
            &line_diff.edits[edit_idx..],
            before_start,
            after_start,
            before.line_count(),
            after.line_count(),
        );
        reanchored_annotations.push(annotation_after);
    }

    reanchored_annotations
}

pub(super) fn reanchor_annotation(
    annotation: Annotation,
    edits: &[LineEdit],
    before_start: u32,
    after_start: u32,
    before_line_count: u32,
    after_line_count: u32,
) -> Option<Annotation> {
    match annotation {
        Annotation::Line(line) => {
            let current_edit = edits.first();
            let after_line = reanchor_line(
                line,
                current_edit,
                before_start,
                after_start,
                after_line_count,
            );
            after_line.map(Annotation::Line)
        }
        Annotation::LineRange(line_range) => {
            let annotation_after = reanchor_range(
                line_range,
                &edits,
                before_start,
                after_start,
                before_line_count,
            );
            annotation_after.map(Annotation::LineRange)
        }
    }
}

fn reanchor_line(
    line: u32,
    edit: Option<&LineEdit>,
    before_start: u32,
    after_start: u32,
    after_line_count: u32,
) -> Option<u32> {
    let after_end = match edit {
        // As we've already filtered out the edits that _end_ before the line,
        // this edit must overlap with it.
        Some(edit) if edit.before.start <= line => edit.after.end,
        // Either there are no more edits or they come after our line,
        // so we just cap to the text itself.
        _ => after_line_count,
    };

    let after_line = after_line_of(line, before_start, after_start);
    (after_line < after_end).then_some(after_line)
}

fn reanchor_range(
    range: LineRange,
    edits: &[LineEdit],
    before_start: u32,
    after_start: u32,
    before_line_count: u32,
) -> Option<LineRange> {
    let mut annotation_after: Option<LineRange> = None;

    let mut local_before_start = before_start;
    let mut local_after_start = after_start;

    for edit in edits {
        if edit.before.start >= range.end {
            // We've exhausted the relevant edits.
            break;
        }

        // The pre-edit context candidate starts from the point we have already successfully
        // mapped to (on the before side), so instead of starting with the annotation
        // itself, we start with the local before-side checkpoint.
        let context_cand = LineRange {
            start: local_before_start,
            end: edit.before.start,
        };
        if let Some(context_before) = range.intersection(context_cand) {
            // If the candidate is part of the annotation range, we "collect" it.
            let context_after =
                after_range_of(context_before, local_before_start, local_after_start);

            let accumulated = annotation_after.get_or_insert(context_after);
            accumulated.end = context_after.end;
        }

        // Edit itself.
        if let Some(edit_before) = range.intersection(edit.before) {
            let mut edit_after = after_range_of(edit_before, edit.before.start, edit.after.start);
            edit_after.end = min(edit_after.end, edit.after.end);

            if edit_after.start < edit_after.end {
                let accumulated = annotation_after.get_or_insert(edit_after);
                accumulated.end = edit_after.end;
            }
        }

        local_before_start = edit.before.end;
        local_after_start = edit.after.end;
    }

    // The post-edit context candidate checks the last remaining context after edits.
    let context_cand = LineRange {
        start: local_before_start,
        end: before_line_count,
    };
    if let Some(context_before) = range.intersection(context_cand) {
        let context_after = after_range_of(context_before, local_before_start, local_after_start);

        let accumulated = annotation_after.get_or_insert(context_after);
        accumulated.end = context_after.end;
    }

    annotation_after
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
