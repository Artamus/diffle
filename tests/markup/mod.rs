use diffle::{Edit, FileDiff, Options, Token};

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
        let common_lines_end_byte_idx = before_lines[edit.before.start as usize];
        let common_lines = before
            .get(prev_unchanged_bytes_end..common_lines_end_byte_idx)
            .unwrap();
        rendered.push_str(common_lines);

        let rendered_edit = render_edit(before, after, edit);
        rendered.push_str(&rendered_edit);

        prev_unchanged_bytes_end = before_lines[edit.before.end as usize];
    }
    rendered.push_str(&before[prev_unchanged_bytes_end..before.len()]);

    rendered
}

fn render_edit(before: &str, after: &str, edit: &Edit) -> String {
    let rendered_tokens: Vec<String> = edit
        .tokens
        .iter()
        .map(|token| render_token(before, after, token))
        .collect();

    rendered_tokens.join("")
}

fn render_token(before: &str, after: &str, token: &Token) -> String {
    match token {
        Token::Unchanged {
            before: u_before,
            after: u_after,
        } => {
            let text_before: &str = before
                .get(u_before.start as usize..u_before.end as usize)
                .unwrap();
            let text_after: &str = after
                .get(u_after.start as usize..u_after.end as usize)
                .unwrap();
            if text_before != text_after {
                panic!("before and after slices must be the same for unchanged token ranges")
            }

            text_before.to_owned()
        }
        Token::Novel {
            before: n_before,
            after: n_after,
        } => {
            let removed_text = if n_before.is_empty() {
                "".to_owned()
            } else {
                let removed = before
                    .get(n_before.start as usize..n_before.end as usize)
                    .unwrap();
                format!("[-{}-]", removed)
            };

            let added_text = if n_after.is_empty() {
                "".to_owned()
            } else {
                let added = after
                    .get(n_after.start as usize..n_after.end as usize)
                    .unwrap();
                format!("{{+{}+}}", added)
            };

            format!("{}{}", removed_text, added_text)
        }
    }
}

// Compute the indices for line starts, useful for being able to get the byte indices for changed lines.
fn line_starts(text: &str) -> Vec<usize> {
    let mut starts = vec![0];
    for line in text.split_inclusive("\n") {
        starts.push(starts.last().unwrap() + line.len());
    }
    starts
}
