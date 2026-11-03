use std::range::Range;

use imara_diff::{Algorithm, Diff, InternedInput, Interner, TokenSource, sources::lines};

use crate::{Edit, FileDiff, Token};

pub(super) fn diff_file(before: &str, after: &str) -> FileDiff {
    let input = InternedInput::new(before, after);

    let mut diff = Diff::compute(imara_diff::Algorithm::Histogram, &input);
    diff.postprocess_lines(&input);

    // Get line starts from text the same way that imara does (for consistency)
    // Take the edits we computed and extract their contents.
    let before_starts = line_starts(before);
    let after_starts = line_starts(after);

    let edits: Vec<Edit> = diff
        .hunks()
        .map(|hunk| {
            let before_bytes =
                before_starts[hunk.before.start as usize]..before_starts[hunk.before.end as usize];
            let before_slice = &before[before_bytes.clone()];

            let after_bytes =
                after_starts[hunk.after.start as usize]..after_starts[hunk.after.end as usize];
            let after_slice = &after[after_bytes.clone()];

            let words = InternedInput::new(Words(before_slice), Words(after_slice));
            let mut word_diff = Diff::compute(Algorithm::Histogram, &words);
            // Custom heuristics might be useful for something down the line.
            word_diff.postprocess_no_heuristic(&words);

            let before_word_starts =
                token_starts(&words.before, &words.interner, before_bytes.start);
            let after_word_starts = token_starts(&words.after, &words.interner, after_bytes.start);

            let mut tokens = Vec::new();
            let (mut bef, mut aft) = (0, 0);
            for word_hunk in word_diff.hunks() {
                // Unchanged words matched before *this* hunk and in between hunks as well.
                if bef < word_hunk.before.start {
                    let before = bytes(&before_word_starts, bef..word_hunk.before.start);
                    let after = bytes(&after_word_starts, aft..word_hunk.after.start);

                    tokens.push(Token::Unchanged { before, after });
                }

                // Either of the two sides may be empty (word only removed or added).
                tokens.push(Token::Novel {
                    before: bytes(&before_word_starts, word_hunk.before.clone()),
                    after: bytes(&after_word_starts, word_hunk.after.clone()),
                });

                (bef, aft) = (word_hunk.before.end, word_hunk.after.end);
            }

            // Any unchanged words matched after the last hunk.
            let (before_end, after_end) = (words.before.len() as u32, words.after.len() as u32);
            if bef < before_end {
                tokens.push(Token::Unchanged {
                    before: bytes(&before_word_starts, bef..before_end),
                    after: bytes(&after_word_starts, aft..after_end),
                })
            }

            Edit {
                before: hunk.before.into(),
                after: hunk.after.into(),
                tokens,
            }
        })
        .collect();

    FileDiff { edits }
}

// Compute the indices for line starts, useful for being able to get the byte indices for changed lines.
fn line_starts(text: &str) -> Vec<usize> {
    let mut starts = vec![0];
    for line in lines(text) {
        starts.push(starts.last().unwrap() + line.len());
    }
    starts
}

fn token_starts(
    tokens: &[imara_diff::Token],
    interner: &Interner<&str>,
    offset: usize,
) -> Vec<usize> {
    let mut starts = vec![offset];
    for &token in tokens {
        starts.push(starts.last().unwrap() + interner[token].len());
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

fn bytes(starts: &[usize], tokens: std::ops::Range<u32>) -> Range<u32> {
    Range {
        start: starts[tokens.start as usize] as u32,
        end: starts[tokens.end as usize] as u32,
    }
}

