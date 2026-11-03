use imara_diff::{Diff, InternedInput};

use crate::{Edit, FileDiff};

pub(super) fn diff_file(before: &str, after: &str) -> FileDiff {
    let input = InternedInput::new(before, after);

    let mut diff = Diff::compute(imara_diff::Algorithm::Histogram, &input);
    diff.postprocess_lines(&input);

    let edits = diff
        .hunks()
        .into_iter()
        .map(|hunk| Edit {
            before: hunk.before.into(),
            after: hunk.after.into(),
        })
        .collect();
    FileDiff { edits }
}
