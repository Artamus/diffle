use std::{ops::Index, range::Range};

mod cleanup_chaff;
mod hunks;
mod line_diff;
mod moves;
mod word_diff;

/// Matches the lines of `before` and `after` and returns what changed ([LineDiff]).
pub fn match_lines(before: &str, after: &str, options: Options) -> LineDiff {
    line_diff::match_lines(before, after, options)
}

/// Which lines of the two texts changed, without word-level detail.
/// Can also be considered an "alignment" between the two texts.
/// The edits are sorted and never overlap on either side, outside the edits the
/// lines pair up 1:1.
/// Pass to [refine] for word-level changes.
#[derive(Debug, Clone, PartialEq)]
pub struct LineDiff {
    pub before_line_count: u32,
    pub after_line_count: u32,
    pub edits: Vec<LineEdit>,
}

/// 0-based indices into the original texts.
#[derive(Debug, Clone, PartialEq)]
pub struct LineEdit {
    pub before: LineRange,
    pub after: LineRange,
}

/// A move is a set of lines removed from one place and added to another.
/// The moves are sorted by before.start.
pub fn detect_moves(
    before: &str,
    after: &str,
    line_diff: &LineDiff,
    options: Options,
) -> Vec<Move> {
    moves::detect_moves(before, after, line_diff, options)
}

/// 0-based indices into the original texts.
#[derive(Debug, Clone, PartialEq)]
pub struct Move {
    pub before: LineRange,
    pub after: LineRange,
}

pub fn refine(before: &str, after: &str, line_diff: &LineDiff) -> FileDiff {
    word_diff::refine(before, after, line_diff)
}

pub fn diff_file(before: &str, after: &str, options: Options) -> FileDiff {
    let line_diff = match_lines(before, after, options);
    refine(before, after, &line_diff)
}

#[derive(PartialEq, Debug)]
pub struct FileDiff {
    pub before_line_count: u32,
    pub after_line_count: u32,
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
    pub segments: Vec<Segment>,
}

/// A maximal run of words with the same type (changed/unchanged) as byte ranges
/// into the original text.
#[derive(PartialEq, Debug, Clone)]
pub enum Segment {
    Unchanged { before: ByteRange, after: ByteRange },
    Changed { before: ByteRange, after: ByteRange },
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

impl IntoIterator for LineRange {
    type Item = u32;

    type IntoIter = std::ops::Range<u32>;

    fn into_iter(self) -> Self::IntoIter {
        self.start..self.end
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
