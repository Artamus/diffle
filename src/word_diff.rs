use imara_diff::{Algorithm, Diff, InternedInput, Interner, TokenSource, sources::lines};

use crate::{ByteRange, Edit, FileDiff, LineDiff, LineRange, Segment, cleanup_chaff};

pub fn refine(before: &str, after: &str, line_diff: &LineDiff) -> FileDiff {
    let before_starts = line_starts(before);
    let after_starts = line_starts(after);

    let edits = line_diff
        .edits
        .iter()
        .map(|edit| {
            let before_bytes = byte_range(&before_starts, edit.before);
            let after_bytes = byte_range(&after_starts, edit.after);

            let segments = refine_edit(before, after, before_bytes, after_bytes);

            // Refinements:
            // - diff-match-patch chaff cleanup;
            // - TODO "overlap extraction" from diff-match-patch;
            // - TODO jj's "word-anchored refinement".
            let cleaned_segments = cleanup_chaff::cleanup_chaff(before, segments);

            Edit {
                before: edit.before,
                after: edit.after,
                segments: cleaned_segments,
            }
        })
        .collect();

    FileDiff {
        before_line_count: line_diff.before_line_count,
        after_line_count: line_diff.after_line_count,
        edits,
    }
}

fn line_starts(text: &str) -> Vec<u32> {
    let mut starts = vec![0];
    for line in lines(text) {
        starts.push(starts.last().unwrap() + line.len() as u32);
    }
    starts
}

fn byte_range(line_starts: &[u32], lines: LineRange) -> ByteRange {
    let start = line_starts[lines.start as usize];
    let end = line_starts[lines.end as usize];
    ByteRange { start, end }
}

fn refine_edit(
    before: &str,
    after: &str,
    before_bytes: ByteRange,
    after_bytes: ByteRange,
) -> Vec<Segment> {
    let edit_before = &before[before_bytes];
    let edit_after = &after[after_bytes];

    let words = InternedInput::new(Words(edit_before), Words(edit_after));
    let mut word_diff = Diff::compute(Algorithm::Histogram, &words);
    // Custom heuristics might be useful for something down the line.
    word_diff.postprocess_no_heuristic(&words);

    let before_word_starts = token_starts(&words.before, &words.interner, before_bytes.start);
    let after_word_starts = token_starts(&words.after, &words.interner, after_bytes.start);

    let mut segments = Vec::new();
    let (mut bef, mut aft) = (0, 0);
    for word_hunk in word_diff.hunks() {
        // Unchanged words matched before *this* hunk and in between hunks as well.
        if bef < word_hunk.before.start {
            let before = bytes(&before_word_starts, bef..word_hunk.before.start);
            let after = bytes(&after_word_starts, aft..word_hunk.after.start);

            segments.push(Segment::Unchanged { before, after });
        }

        // Either of the two sides may be empty (word only removed or added).
        segments.push(Segment::Changed {
            before: bytes(&before_word_starts, word_hunk.before.clone()),
            after: bytes(&after_word_starts, word_hunk.after.clone()),
        });

        (bef, aft) = (word_hunk.before.end, word_hunk.after.end);
    }

    // Any unchanged words matched after the last hunk.
    let (before_end, after_end) = (words.before.len() as u32, words.after.len() as u32);
    if bef < before_end {
        segments.push(Segment::Unchanged {
            before: bytes(&before_word_starts, bef..before_end),
            after: bytes(&after_word_starts, aft..after_end),
        })
    }

    segments
}

fn token_starts(tokens: &[imara_diff::Token], interner: &Interner<&str>, offset: u32) -> Vec<u32> {
    let mut starts = vec![offset];
    for &token in tokens {
        starts.push(starts.last().unwrap() + interner[token].len() as u32);
    }
    starts
}

// Custom tokenizer for imara that follows jujutsu word diffing logic.
struct Words<'a>(&'a str);

impl<'a> Iterator for Words<'a> {
    type Item = &'a str;
    fn next(&mut self) -> Option<&'a str> {
        let bytes = self.0.as_bytes();
        let first = *bytes.first()?;

        // Same word-byte definition as jj's is_word_byte():
        // https://github.com/jj-vcs/jj/blob/8cb11061a9bbe1dbf9331c206e844284e0ccdd28/core/src/diff.rs#L44-L52
        let is_word = |b: u8| b.is_ascii_alphanumeric() || b == b'_' || b >= 0x80;

        let len = if is_word(first) {
            bytes
                .iter()
                .position(|&b| !is_word(b))
                .unwrap_or(bytes.len())
        } else {
            1
        };
        let (token, rest) = self.0.split_at(len);
        self.0 = rest;
        Some(token)
    }
}

impl<'a> TokenSource for Words<'a> {
    type Token = &'a str;

    type Tokenizer = Self;

    fn tokenize(&self) -> Self::Tokenizer {
        Words(self.0)
    }

    fn estimate_tokens(&self) -> u32 {
        (self.0.len() / 3) as u32
    }
}

fn bytes(starts: &[u32], tokens: std::ops::Range<u32>) -> ByteRange {
    ByteRange {
        start: starts[tokens.start as usize],
        end: starts[tokens.end as usize],
    }
}
