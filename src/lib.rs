use std::range::Range;

mod cleanup_chaff;
mod diff;
mod hunks;
mod word_diff;

pub fn diff_file(before: &str, after: &str) -> FileDiff {
    diff::diff_file(before, after)
}

#[derive(PartialEq, Debug)]
pub struct FileDiff {
    pub before_lines: u32,
    pub after_lines: u32,
    pub edits: Vec<Edit>,
}

impl FileDiff {
    pub fn hunks(&self, context: u32) -> Vec<Hunk> {
        hunks::hunks(self, context)
    }
}

#[derive(PartialEq, Debug)]
pub struct Edit {
    pub before: Range<u32>,
    pub after: Range<u32>,
    pub tokens: Vec<Token>,
}

#[derive(PartialEq, Debug, Clone)]
pub enum Token {
    Unchanged {
        before: Range<u32>,
        after: Range<u32>,
    },
    Novel {
        before: Range<u32>,
        after: Range<u32>,
    },
}

#[derive(PartialEq, Debug, Clone)]
pub struct Hunk {
    pub before: Range<u32>, // lines with context
    pub after: Range<u32>,
    pub edits: Range<usize>, // indices into FileDiff's edits
}
