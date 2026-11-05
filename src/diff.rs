use imara_diff::{
    Diff, IndentHeuristic, IndentLevel, InternedInput, SliderHeuristic, Token, TokenSource,
    sources::{Lines, lines},
};

use crate::{
    ByteRange, Edit, FileDiff, LineRange, Options, Whitespace, cleanup_chaff,
    word_diff::refine_edit,
};

pub(super) fn diff_file(before: &str, after: &str, options: Options) -> FileDiff {
    let diff = match options.whitespace {
        Whitespace::Exact => {
            let input = InternedInput::new(before, after);
            let mut diff = Diff::compute(imara_diff::Algorithm::Histogram, &input);
            diff.postprocess_lines(&input);

            diff
        }
        Whitespace::IgnoreLayout => {
            let input = InternedInput::new(IgnoreLayoutLines(before), IgnoreLayoutLines(after));
            let mut diff = Diff::compute(imara_diff::Algorithm::Histogram, &input);
            // The heuristic doesn't work with trimmed indentation.

            let heuristic = LayoutIndent::new(before, after, &input);
            diff.postprocess_with_heuristic(&input, heuristic);

            diff
        }
    };

    // Get line starts from text the same way that imara does (for consistency)
    // Take the edits we computed and extract their contents.
    let before_starts = line_starts(before);
    let after_starts = line_starts(after);

    let edits: Vec<Edit> = diff
        .hunks()
        .map(|hunk| {
            let before_lines = LineRange::from(hunk.before);
            let after_lines = LineRange::from(hunk.after);
            let before_bytes = byte_range(&before_starts, before_lines);
            let after_bytes = byte_range(&after_starts, after_lines);

            let tokens = refine_edit(before, after, before_bytes, after_bytes);

            // Refinements:
            // - diff-match-patch chaff cleanup;
            // - TODO "overlap extraction" from diff-match-patch;
            // - TODO jj's "word-anchored refinement".
            let cleaned_tokens = cleanup_chaff::cleanup_chaff(before, tokens);

            Edit {
                before: before_lines,
                after: after_lines,
                tokens: cleaned_tokens,
            }
        })
        .collect();

    FileDiff {
        before_lines: (before_starts.len() - 1) as u32,
        after_lines: (after_starts.len() - 1) as u32,
        edits,
    }
}

// Compute the indices for line starts, useful for being able to get the byte indices for changed lines.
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

struct IgnoreLayoutLines<'a>(&'a str);

impl<'a> TokenSource for IgnoreLayoutLines<'a> {
    type Token = String;

    type Tokenizer = std::iter::Map<Lines<'a>, fn(&'a str) -> String>;

    fn tokenize(&self) -> Self::Tokenizer {
        lines(self.0).map(trim_line)
    }

    fn estimate_tokens(&self) -> u32 {
        lines(self.0).estimate_tokens()
    }
}

fn trim_line(line: &str) -> String {
    let (content, terminator) = match line.strip_suffix('\n') {
        Some(rest) => match rest.strip_suffix('\r') {
            Some(rest) => (rest, "\r\n"),
            None => (rest, "\n"),
        },
        None => (line, ""),
    };

    let mut trimmed_line = String::with_capacity(line.len());
    let whitespaceless_content = content.split_ascii_whitespace();

    for line_part in whitespaceless_content {
        if !trimmed_line.is_empty() {
            trimmed_line.push(' ');
        }
        trimmed_line.push_str(line_part);
    }
    trimmed_line.push_str(terminator);

    trimmed_line
}

/// Run imara's ` IndentHeuristic` on the original lines, not the whitespace-ignoring "keys".
struct LayoutIndent<'a> {
    before_lines: Vec<&'a str>,
    after_lines: Vec<&'a str>,
    before_positions: Vec<Token>,
    after_positions: Vec<Token>,
    after_tokens: &'a [Token],
}

impl<'a> LayoutIndent<'a> {
    fn new(before: &'a str, after: &'a str, input: &'a InternedInput<String>) -> Self {
        let before_lines: Vec<&str> = lines(before).collect();
        let before_positions: Vec<Token> = (0..before_lines.len() as u32).map(Token).collect();
        let after_lines: Vec<&str> = lines(after).collect();
        let after_positions: Vec<Token> = (0..after_lines.len() as u32).map(Token).collect();
        LayoutIndent {
            before_lines,
            after_lines,
            before_positions,
            after_positions,
            after_tokens: &input.after,
        }
    }
}

impl SliderHeuristic for LayoutIndent<'_> {
    /// Picks where an ambiguous one-sided hunk ends.
    fn best_slider_end(
        &mut self,
        tokens: &[Token],
        hunk: std::ops::Range<u32>,
        earliest_end: u32,
    ) -> u32 {
        // imara scores insertions in input.after and deletions in input.before.
        // Select the original lines whose indexes match this call's hunk range.
        let (lines, positions) = if std::ptr::eq(tokens, self.after_tokens) {
            (&self.after_lines, &self.after_positions)
        } else {
            (&self.before_lines, &self.before_positions)
        };

        // Each synthetic token stores a line index. Normalized token IDs cannot provide this lookup.
        let mut indent = IndentHeuristic::new(|token: Token| {
            IndentLevel::for_ascii_line(lines[token.0 as usize].bytes(), 8)
        });
        indent.best_slider_end(positions, hunk, earliest_end)
    }
}
