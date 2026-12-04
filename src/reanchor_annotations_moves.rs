use std::cmp::min;

use crate::{
    Annotation, FileAnnotation, LineDiff, LineRange, Move, Text,
    reanchor_annotations::{after_line_of, after_range_of, reanchor_line, reanchor_range},
};

pub fn reanchor(
    before: &Text,
    after: &Text,
    annotations: &[Annotation],
    line_diff: &LineDiff,
    moves: &[Move],
    file: usize,
) -> Vec<Option<FileAnnotation>> {
    let moved_out = {
        let mut moved_out: Vec<&Move> = moves.iter().filter(|m| m.before.file == file).collect();
        moved_out.sort_by_key(|m| m.before.lines.start);
        moved_out
    };

    let mut reanchored_annotations: Vec<Option<FileAnnotation>> = Vec::new();

    let mut before_start = 0;
    let mut after_start = 0;
    let mut edit_idx = 0;
    let mut move_idx = 0;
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
        // Also skip the moves.
        while let Some(mov) = moved_out.get(move_idx)
            && mov.before.lines.end <= annotation_start
        {
            move_idx += 1;
        }

        let reanchored_annotation = match moved_out.get(move_idx) {
            Some(mov) if mov.before.lines.start <= annotation_start => {
                let annotation_after = match annotation {
                    Annotation::Line(line) => {
                        let after_line =
                            after_line_of(*line, mov.before.lines.start, mov.after.lines.start);
                        Annotation::Line(after_line)
                    }
                    Annotation::LineRange(line_range) => {
                        let after_range = after_range_of(
                            // Cap the end so the annotation does not extend past the moved block's end in the destination.
                            LineRange {
                                start: line_range.start,
                                end: min(line_range.end, mov.before.lines.end),
                            },
                            mov.before.lines.start,
                            mov.after.lines.start,
                        );
                        Annotation::LineRange(after_range)
                    }
                };
                Some(FileAnnotation {
                    file: mov.after.file,
                    annotation: annotation_after,
                })
            }
            _ => {
                let annotation_after = match annotation {
                    Annotation::Line(line) => {
                        let current_edit = line_diff.edits.get(edit_idx);
                        let after_line = reanchor_line(
                            *line,
                            current_edit,
                            before_start,
                            after_start,
                            after.line_count(),
                        );
                        after_line.map(Annotation::Line)
                    }
                    Annotation::LineRange(line_range) => {
                        let after_range = reanchor_range(
                            *line_range,
                            &line_diff.edits[edit_idx..],
                            before_start,
                            after_start,
                            before.line_count(),
                        );

                        after_range.map(Annotation::LineRange)
                    }
                };

                annotation_after.map(|annotation| FileAnnotation { file, annotation })
            }
        };
        reanchored_annotations.push(reanchored_annotation);
    }

    reanchored_annotations
}
