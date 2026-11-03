use std::range::Range;

mod cleanup_chaff;
mod diff;
mod hunks;
mod word_diff;

pub fn diff_file(before: &str, after: &str, options: Options) -> FileDiff {
    diff::diff_file(before, after, options)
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
#[derive(Clone, Copy, Debug, Default)]
pub struct Options {
    /// Which whitespace differences are taken into account when comparing lines and words.
    pub whitespace: Whitespace,
}

#[derive(Clone, Copy, Debug, Default)]
pub enum Whitespace {
    /// Every byte counts.
    #[default]
    Exact,
    /// Ignores indentation, trailing whitespace and the "width" of whitespace runs (ASCII only).
    IgnoreLayout,
}
