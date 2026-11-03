use imara_diff::{Diff, InternedInput, sources::lines};

use crate::{Edit, FileDiff, cleanup_chaff, word_diff::refine_edit};

pub(super) fn diff_file(before: &str, after: &str) -> FileDiff {
    let input = InternedInput::new(before, after);

    let mut diff = Diff::compute(imara_diff::Algorithm::Histogram, &input);
    diff.postprocess_lines(&input);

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
        before_lines: input.before.len() as u32,
        after_lines: input.after.len() as u32,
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
