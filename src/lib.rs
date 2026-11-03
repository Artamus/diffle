use std::range::Range;

mod diff;

#[derive(PartialEq, Debug)]
pub struct FileDiff {
    pub edits: Vec<Edit>,
}

#[derive(PartialEq, Debug)]
pub struct Edit {
    pub before: Range<u32>,
    pub after: Range<u32>,
}

pub fn diff_file(before: &str, after: &str) -> FileDiff {
    diff::diff_file(before, after)
}
