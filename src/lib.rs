use std::{ops::Index, range::Range};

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
    pub before: LineRange,
    pub after: LineRange,
    pub tokens: Vec<Token>,
}

#[derive(PartialEq, Debug, Clone)]
pub enum Token {
    Unchanged { before: ByteRange, after: ByteRange },
    Novel { before: ByteRange, after: ByteRange },
}

#[derive(PartialEq, Debug, Clone)]
pub struct Hunk {
    /// Lines including context.
    pub before: LineRange,
    pub after: LineRange,
    /// Indices into FileDiff::edits.
    pub edits: Range<usize>,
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

/// Half-open, 0-based line indices for the original text.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct LineRange {
    pub start: u32,
    pub end: u32,
}

impl LineRange {
    pub fn len(self) -> u32 {
        self.end - self.start
    }

    pub fn is_empty(self) -> bool {
        self.len() == 0
    }
}

impl From<std::ops::Range<u32>> for LineRange {
    fn from(value: std::ops::Range<u32>) -> Self {
        Self {
            start: value.start,
            end: value.end,
        }
    }
}

/// Half-open, 0-based byte indices into the full original text.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct ByteRange {
    pub start: u32,
    pub end: u32,
}

impl ByteRange {
    pub fn len(self) -> u32 {
        self.end - self.start
    }

    pub fn is_empty(self) -> bool {
        self.len() == 0
    }
}

impl From<std::ops::Range<u32>> for ByteRange {
    fn from(value: std::ops::Range<u32>) -> Self {
        Self {
            start: value.start,
            end: value.end,
        }
    }
}

impl Index<ByteRange> for str {
    type Output = str;

    fn index(&self, range: ByteRange) -> &Self::Output {
        &self[range.start as usize..range.end as usize]
    }
}
