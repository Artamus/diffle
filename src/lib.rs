use std::range::Range;

mod cleanup_chaff;
mod hunks;
mod line_diff;
mod moves;
mod range;
mod text;
mod word_diff;

pub use range::{ByteRange, LineRange};
pub use text::Text;

/// Matches the lines of `before` and `after` and returns what changed ([LineDiff]).
pub fn match_lines(before: &Text, after: &Text, options: Options) -> LineDiff {
    line_diff::match_lines(before, after, options)
}

/// Which lines of the two texts changed, without word-level detail.
/// Can also be considered an "alignment" between the two texts.
/// The edits are sorted and never overlap on either side, outside the edits the
/// lines pair up 1:1.
/// Pass to [refine] for word-level changes.
#[derive(Debug, Clone, PartialEq)]
pub struct LineDiff {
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
    before: &Text,
    after: &Text,
    line_diff: &LineDiff,
    options: Options,
) -> Vec<Move> {
    moves::detect_moves(before, after, line_diff, options)
}

/// 0-based indices into the original texts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Move {
    pub before: LineRange,
    pub after: LineRange,
}

pub fn refine(before: &Text, after: &Text, line_diff: &LineDiff) -> FileDiff {
    word_diff::refine(before, after, line_diff)
}

pub fn diff_file(before: &Text, after: &Text, options: Options) -> FileDiff {
    let line_diff = match_lines(before, after, options);
    refine(before, after, &line_diff)
}

#[derive(PartialEq, Debug)]
pub struct FileDiff {
    pub edits: Vec<Edit>,
}

impl FileDiff {
    pub fn hunks(&self, before: &Text, after: &Text, context: u32) -> Vec<Hunk> {
        hunks::hunks(self, before, after, context)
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

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Whitespace {
    /// Every byte counts.
    #[default]
    Exact,
    /// Ignores indentation, trailing whitespace and the "width" of whitespace runs (ASCII only).
    IgnoreLayout,
}
