use std::{iter::zip, range::Range};

mod cleanup_chaff;
mod hunks;
mod line_diff;
mod moves;
mod range;
mod text;
mod word_diff;

pub use range::{ByteRange, LineRange};
pub use text::Text;

pub fn diff_files(files: &[(&Text, &Text)], options: Options) -> Diff {
    let line_diffs: Vec<LineDiff> = files
        .iter()
        .map(|(before, after)| match_lines(before, after, options))
        .collect();

    let moves = detect_moves(files, &line_diffs, options);

    let file_diffs: Vec<FileDiff> = zip(files, line_diffs)
        .enumerate()
        .map(|(file_idx, ((before, after), line_diff))| {
            refine_with_moves(before, after, &line_diff, &moves, file_idx)
        })
        .collect();

    Diff {
        files: file_diffs,
        moves,
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Diff {
    pub files: Vec<FileDiff>,
    pub moves: Vec<Move>,
}

/// Matches the lines of `before` and `after` and returns what changed ([LineDiff]).
pub fn match_lines(before: &Text, after: &Text, options: Options) -> LineDiff {
    line_diff::match_lines(before, after, options)
}

/// Which lines of the two texts changed, without word-level detail.
/// Can also be considered an "alignment" between the two texts.
/// The edits are sorted and never overlap on either side, outside the edits the
/// lines pair up 1:1.
/// Pass to [refine] for word-level changes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineDiff {
    pub edits: Vec<LineEdit>,
}

/// 0-based indices into the original texts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineEdit {
    pub before: LineRange,
    pub after: LineRange,
}

/// A move is a substantial span of lines removed from one edit and added to
/// another, computed between the files passed as arguments.
/// The line_diffs must correspond to the files at the same index,
/// panics if the lengths differ.
pub fn detect_moves(
    files: &[(&Text, &Text)],
    line_diffs: &[LineDiff],
    options: Options,
) -> Vec<Move> {
    moves::detect_moves(files, line_diffs, options)
}

/// A move is a range of lines that moved from one edit to another.
/// Both sides have equal length, and each lies in a single edit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Move {
    pub before: FileLines,
    pub after: FileLines,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FileLines {
    /// Which file the range belongs to (as passed into move detection).
    pub file: usize,
    pub lines: LineRange,
}

pub fn refine(before: &Text, after: &Text, line_diff: &LineDiff) -> FileDiff {
    word_diff::refine(before, after, line_diff, &[], 0)
}
pub fn refine_with_moves(
    before: &Text,
    after: &Text,
    line_diff: &LineDiff,
    moves: &[Move],
    file: usize,
) -> FileDiff {
    word_diff::refine(before, after, line_diff, moves, file)
}

#[derive(Debug, Clone, PartialEq)]
pub struct FileDiff {
    pub edits: Vec<Edit>,
}

impl FileDiff {
    pub fn hunks(&self, before: &Text, after: &Text, context: u32) -> Vec<Hunk> {
        hunks::hunks(self, before, after, context)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Edit {
    pub before: LineRange,
    pub after: LineRange,
    pub kind: EditKind,
}

#[derive(Debug, Clone, PartialEq)]
pub enum EditKind {
    Refined { segments: Vec<Segment> },
    MovedOut { index: usize }, // lines in `before`
    MovedIn { index: usize },  // lines in `after`
}

/// A maximal run of words with the same type (changed/unchanged) as byte ranges
/// into the original text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Segment {
    Unchanged { before: ByteRange, after: ByteRange },
    Changed { before: ByteRange, after: ByteRange },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hunk {
    /// Lines including context.
    pub before: LineRange,
    pub after: LineRange,
    /// Indices into FileDiff::edits.
    pub edits: Range<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Options {
    /// Which whitespace differences are taken into account when comparing lines and words.
    pub whitespace: Whitespace,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Whitespace {
    /// Every byte counts.
    #[default]
    Exact,
    /// Ignores indentation, trailing whitespace and the "width" of whitespace runs (ASCII only).
    IgnoreLayout,
}
