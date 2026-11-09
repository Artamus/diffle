#![allow(dead_code)]

use diffle::{ByteRange, Edit, FileDiff, LineDiff, LineRange, Options, Segment};

#[track_caller]
pub fn assert_line_diff_with(before: &str, after: &str, expected: &str, options: Options) {
    let line_diff = diffle::match_lines(before, after, options);

    let rendered = render_lines(before, after, &line_diff);

    assert_eq!(rendered, expected)
}

fn render_lines(before: &str, after: &str, line_diff: &LineDiff) -> String {
    // For turning line indices to byte indices.
    let before_lines = line_starts(before);
    let after_lines = line_starts(after);

    let mut prev_unchanged_bytes_end: usize = 0;
    let mut rendered = String::new();

    for edit in &line_diff.edits {
        // Push everything between this edit and the previous.
        let common_lines_end_byte_idx = before_lines[edit.before.start as usize] as usize;
        let common_lines = before
            .get(prev_unchanged_bytes_end..common_lines_end_byte_idx)
            .unwrap();
        rendered.push_str(common_lines);

        if !edit.before.is_empty() {
            let before_bytes = byte_range(&before_lines, edit.before);
            rendered.push_str(&format!("[-{}-]", &before[before_bytes]));
        }
        if !edit.after.is_empty() {
            let after_bytes = byte_range(&after_lines, edit.after);
            rendered.push_str(&format!("{{+{}+}}", &after[after_bytes]));
        }

        prev_unchanged_bytes_end = before_lines[edit.before.end as usize] as usize;
    }
    rendered.push_str(&before[prev_unchanged_bytes_end..before.len()]);

    rendered
}

#[track_caller]
pub fn assert_word_diff(before: &str, after: &str, expected: &str) {
    assert_word_diff_with(before, after, expected, Options::default());
}

#[track_caller]
pub fn assert_word_diff_with(before: &str, after: &str, expected: &str, options: Options) {
    let diff = diffle::diff_file(before, after, options);

    let rendered = render(before, after, &diff);

    assert_eq!(rendered, expected)
}

fn render(before: &str, after: &str, diff: &FileDiff) -> String {
    let before_lines = line_starts(before); // For turning line indices to byte indices.

    let mut rendered = String::new();

    let mut prev_unchanged_bytes_end = 0;
    for edit in &diff.edits {
        // Push everything between this edit and the previous.
        let common_lines_end_byte_idx = before_lines[edit.before.start as usize] as usize;
        let common_lines = before
            .get(prev_unchanged_bytes_end..common_lines_end_byte_idx)
            .unwrap();
        rendered.push_str(common_lines);

        let rendered_edit = render_edit(before, after, edit);
        rendered.push_str(&rendered_edit);

        prev_unchanged_bytes_end = before_lines[edit.before.end as usize] as usize;
    }
    rendered.push_str(&before[prev_unchanged_bytes_end..before.len()]);

    rendered
}

fn render_edit(before: &str, after: &str, edit: &Edit) -> String {
    edit.segments
        .iter()
        .map(|segment| render_segment(before, after, segment))
        .collect::<String>()
}

fn render_segment(before: &str, after: &str, segment: &Segment) -> String {
    match *segment {
        Segment::Unchanged {
            before: u_before,
            after: u_after,
        } => {
            let text_before = &before[u_before];
            let text_after = &after[u_after];
            assert_eq!(
                text_before, text_after,
                "unchanged segment {u_before:?}/{u_after:?}"
            );

            text_before.to_owned()
        }
        Segment::Changed {
            before: c_before,
            after: c_after,
        } => {
            let removed_text = if c_before.is_empty() {
                String::new()
            } else {
                let removed = &before[c_before];
                format!("[-{}-]", removed)
            };

            let added_text = if c_after.is_empty() {
                String::new()
            } else {
                let added = &after[c_after];
                format!("{{+{}+}}", added)
            };

            format!("{}{}", removed_text, added_text)
        }
    }
}

// Compute the indices for line starts, useful for being able to get the byte indices for changed lines.
fn line_starts(text: &str) -> Vec<u32> {
    let mut starts = vec![0];
    for line in text.split_inclusive('\n') {
        starts.push(starts.last().unwrap() + line.len() as u32);
    }
    starts
}

fn byte_range(line_starts: &[u32], lines: LineRange) -> ByteRange {
    let start = line_starts[lines.start as usize];
    let end = line_starts[lines.end as usize];
    ByteRange { start, end }
}
