use std::range::Range;

mod cleanup_chaff;
mod diff;
mod word_diff;

#[derive(PartialEq, Debug)]
pub struct FileDiff {
    pub edits: Vec<Edit>,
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

pub fn diff_file(before: &str, after: &str) -> FileDiff {
    diff::diff_file(before, after)
}
