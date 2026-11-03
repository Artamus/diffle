use imara_diff::{
    Diff, InternedInput, TokenSource,
    sources::{Lines, lines},
};

use crate::{Edit, FileDiff, Options, Whitespace, cleanup_chaff, word_diff::refine_edit};

pub(super) fn diff_file(before: &str, after: &str, options: Options) -> FileDiff {
    let diff = match options.whitespace {
        Whitespace::Exact => {
            let input = InternedInput::new(before, after);
            let mut diff = Diff::compute(imara_diff::Algorithm::Histogram, &input);
            diff.postprocess_lines(&input);

            diff
        }
        Whitespace::IgnoreLayout => {
            let input = InternedInput::new(IgnoreLayoutLines(before), IgnoreLayoutLines(after));
            let mut diff = Diff::compute(imara_diff::Algorithm::Histogram, &input);
            // The heuristic doesn't work with trimmed indentation.
            diff.postprocess_no_heuristic(&input);

            diff
        }
    };

    // Get line starts from text the same way that imara does (for consistency)
    // Take the edits we computed and extract their contents.
    let before_starts = line_starts(before);
    let after_starts = line_starts(after);

    let edits: Vec<Edit> = diff
        .hunks()
        .map(|hunk| {
            let before_bytes =
                before_starts[hunk.before.start as usize]..before_starts[hunk.before.end as usize];
            let before_slice = &before[before_bytes.clone()];

            let after_bytes =
                after_starts[hunk.after.start as usize]..after_starts[hunk.after.end as usize];
            let after_slice = &after[after_bytes.clone()];

            let tokens = refine_edit(
                before_slice,
                after_slice,
                before_bytes.start,
                after_bytes.start,
            );

            // Refinements:
            // - diff-match-patch chaff cleanup;
            // - TODO "overlap extraction" from diff-match-patch;
            // - TODO jj's "word-anchored refinement".
            let cleaned_tokens = cleanup_chaff::cleanup_chaff(tokens);

            Edit {
                before: hunk.before.into(),
                after: hunk.after.into(),
                tokens: cleaned_tokens,
            }
        })
        .collect();

    FileDiff {
        before_lines: (before_starts.len() - 1) as u32,
        after_lines: (after_starts.len() - 1) as u32,
        edits,
    }
}

// Compute the indices for line starts, useful for being able to get the byte indices for changed lines.
fn line_starts(text: &str) -> Vec<usize> {
    let mut starts = vec![0];
    for line in lines(text) {
        starts.push(starts.last().unwrap() + line.len());
    }
    starts
}

struct IgnoreLayoutLines<'a>(&'a str);

impl<'a> TokenSource for IgnoreLayoutLines<'a> {
    type Token = String;

    type Tokenizer = std::iter::Map<Lines<'a>, fn(&'a str) -> String>;

    fn tokenize(&self) -> Self::Tokenizer {
        lines(self.0).map(trim_line)
    }

    fn estimate_tokens(&self) -> u32 {
        lines(self.0).estimate_tokens()
    }
}

fn trim_line(line: &str) -> String {
    let (content, terminator) = match line.strip_suffix('\n') {
        Some(rest) => match rest.strip_suffix('\r') {
            Some(rest) => (rest, "\r\n"),
            None => (rest, "\n"),
        },
        None => (line, ""),
    };

    let mut trimmed_line = String::with_capacity(line.len());
    let whitespaceless_content = content.split_ascii_whitespace();

    for line_part in whitespaceless_content {
        if !trimmed_line.is_empty() {
            trimmed_line.push(' ');
        }
        trimmed_line.push_str(line_part);
    }
    trimmed_line.push_str(terminator);

    trimmed_line
}
