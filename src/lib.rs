use std::{iter::zip, range::Range};

mod anchor_matching;
mod blocks;
mod chaff_cleanup;
mod hunks;
mod line_diff;
mod move_detection;
mod range;
mod reanchoring;
mod reanchoring_with_moves;
mod text;
mod word_diff;
mod word_diff_with_moves;
mod words;

pub use range::{ByteRange, LineRange};
pub use text::Text;

pub struct FilePair<'a> {
    pub before: Text<'a>,
    pub after: Text<'a>,
}

impl<'a> FilePair<'a> {
    pub fn new(before: &'a str, after: &'a str) -> Self {
        Self {
            before: Text::new(before),
            after: Text::new(after),
        }
    }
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

/// Matches the lines of `before` and `after` and returns what changed ([`LineDiff`]).
pub fn match_lines(file: &FilePair, options: Options) -> LineDiff {
    line_diff::match_lines(file, options)
}

/// Which lines of the two texts changed, without word-level detail.
/// Can also be considered an "alignment" between the two texts.
/// The edits are sorted and never overlap on either side, outside the edits the
/// lines pair up 1:1.
/// Pass to [`refine`] for word-level changes.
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

/// A move is a substantial span of lines removed from one edit and added to another,
/// computed between the files passed as arguments.
/// `line_diffs` must correspond to the files at the same index, panics if lengths differ.
/// Files whose indices appear in `excluded` cannot be move sources or destinations.
/// Duplicate and out-of-bounds indices are ignored.
pub fn detect_moves(
    files: &[FilePair],
    line_diffs: &[LineDiff],
    excluded: &[usize],
    options: Options,
) -> Vec<Move> {
    move_detection::detect_moves(files, line_diffs, excluded, options)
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
    pub file_idx: usize,
    pub lines: LineRange,
}

/// Turn each line edit of the [`LineDiff`] into word-level changes.
/// Produces one [`Edit`] per [`LineEdit`].
pub fn refine(file: &FilePair, line_diff: &LineDiff) -> FileDiff {
    word_diff::refine(file, line_diff)
}

/// Similar to [`refine`], but moved lines become [`EditKind::MovedOut`] or
/// [`EditKind::MovedIn`] blocks in the output and only the rest is refined.
/// `moves` must be the full table from move detection, in order to be able to
/// refer back to move indices. `file_idx` is this file's position in the slice passed
/// to [`detect_moves`]. Result is the same as [`refine`] if no move touches the file.
pub fn refine_with_moves(
    file: &FilePair,
    line_diff: &LineDiff,
    moves: &[Move],
    file_idx: usize,
) -> FileDiff {
    word_diff_with_moves::refine(file, line_diff, moves, file_idx)
}

#[derive(Debug, Clone, PartialEq)]
pub struct FileDiff {
    pub before_line_count: u32,
    pub after_line_count: u32,
    pub edits: Vec<Edit>,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Annotation {
    Line(u32),
    LineRange(LineRange),
}

/// Compute the destination lines in the after text for every annotation in the before text.
/// Annotations must be sorted in nondecreasing order and output will be in input order.
/// Output ranges might be smaller than input ranges. None if no match can be found.
pub fn reanchor_annotations(
    file: &FilePair,
    annotations: &[Annotation],
    line_diff: &LineDiff,
) -> Vec<Option<Annotation>> {
    reanchoring::reanchor(file, annotations, line_diff)
}

pub fn reanchor_annotations_with_moves(
    file: &FilePair,
    annotations: &[Annotation],
    line_diff: &LineDiff,
    moves: &[Move],
    file_idx: usize,
) -> Vec<Option<FileAnnotation>> {
    reanchoring_with_moves::reanchor(file, annotations, line_diff, moves, file_idx)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FileAnnotation {
    pub file_idx: usize,
    pub annotation: Annotation,
}

impl FileDiff {
    pub fn blocks(&self) -> impl Iterator<Item = Block<'_>> {
        blocks::blocks(self)
    }

    pub fn hunks(&self, file: &FilePair, context: u32) -> Vec<Hunk> {
        hunks::hunks(self, file, context)
    }
}

pub enum Block<'a> {
    Unchanged { before: LineRange, after: LineRange },
    Changed(&'a Edit),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hunk {
    /// Lines including context.
    pub before: LineRange,
    pub after: LineRange,
    /// Indices into FileDiff::edits.
    pub edits: Range<usize>,
}

/// Convenience API for running line matching, move detection, and refinement
/// in one go.
pub fn diff_files(files: &[FilePair], options: Options) -> Diff {
    let line_diffs: Vec<LineDiff> = files
        .iter()
        .map(|file| match_lines(file, options))
        .collect();

    let moves = detect_moves(files, &line_diffs, &[], options);

    let file_diffs: Vec<FileDiff> = zip(files, line_diffs)
        .enumerate()
        .map(|(file_idx, (file, line_diff))| refine_with_moves(file, &line_diff, &moves, file_idx))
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
