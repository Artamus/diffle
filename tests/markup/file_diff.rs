use std::iter::zip;

use diffle::{Edit, EditKind, FileDiff, FilePair, Segment};

pub fn render_files(files: &[FilePair], file_diffs: &[FileDiff]) -> String {
    let rendered_files: Vec<(usize, String)> = zip(files, file_diffs)
        .enumerate()
        .map(|(idx, (file, file_diff))| (idx, render_file(file, file_diff)))
        .collect();

    if rendered_files.len() == 1 {
        rendered_files[0].1.clone()
    } else {
        rendered_files
            .iter()
            .map(|(idx, file)| format!("=== {idx}\n{file}"))
            .collect()
    }
}

fn render_file(file: &FilePair, file_diff: &FileDiff) -> String {
    let mut rendered = String::new();

    let mut prev_unchanged_bytes_end = 0;
    for edit in &file_diff.edits {
        // Push everything between this edit and the previous.
        let common_lines = file
            .before
            .lines_text((prev_unchanged_bytes_end..edit.before.start).into());
        rendered.push_str(common_lines);

        let rendered_edit = render_edit(file, edit);
        rendered.push_str(&rendered_edit);

        prev_unchanged_bytes_end = edit.before.end;
    }
    rendered.push_str(
        file.before
            .lines_text((prev_unchanged_bytes_end..file.before.line_count()).into()),
    );

    rendered
}

fn render_edit(file: &FilePair, edit: &Edit) -> String {
    match &edit.kind {
        EditKind::Refined { segments } => segments
            .iter()
            .map(|segment| render_segment(file, segment))
            .collect::<String>(),
        EditKind::MovedOut { index } => {
            format!("[>{index} {}>]", file.before.lines_text(edit.before))
        }
        EditKind::MovedIn { index } => {
            format!("{{<{index} {}<}}", file.after.lines_text(edit.after))
        }
    }
}

fn render_segment(file: &FilePair, segment: &Segment) -> String {
    match *segment {
        Segment::Unchanged {
            before: u_before,
            after: u_after,
        } => {
            let text_before = &file.before.content()[u_before];
            let text_after = &file.after.content()[u_after];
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
                let removed = &file.before.content()[c_before];
                format!("[-{}-]", removed)
            };

            let added_text = if c_after.is_empty() {
                String::new()
            } else {
                let added = &file.after.content()[c_after];
                format!("{{+{}+}}", added)
            };

            format!("{}{}", removed_text, added_text)
        }
    }
}
