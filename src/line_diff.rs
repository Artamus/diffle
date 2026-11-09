use imara_diff::{
    Diff, IndentHeuristic, IndentLevel, InternedInput, SliderHeuristic, Token, TokenSource,
    sources::{Lines, lines},
};

use crate::{LineDiff, LineEdit, LineRange, Options, Whitespace};

pub fn match_lines(before: &str, after: &str, options: Options) -> LineDiff {
    let (diff, before_lines, after_lines) = match options.whitespace {
        Whitespace::Exact => {
            let input = InternedInput::new(before, after);
            let mut diff = Diff::compute(imara_diff::Algorithm::Histogram, &input);
            diff.postprocess_lines(&input);

            (diff, input.before.len() as u32, input.after.len() as u32)
        }
        Whitespace::IgnoreLayout => {
            let input = InternedInput::new(IgnoreLayoutLines(before), IgnoreLayoutLines(after));
            let mut diff = Diff::compute(imara_diff::Algorithm::Histogram, &input);
            // The heuristic doesn't work with trimmed indentation.

            let heuristic = LayoutIndent::new(before, after, &input);
            diff.postprocess_with_heuristic(&input, heuristic);

            (diff, input.before.len() as u32, input.after.len() as u32)
        }
    };

    let line_edits: Vec<LineEdit> = diff
        .hunks()
        .map(|hunk| LineEdit {
            before: LineRange::from(hunk.before),
            after: LineRange::from(hunk.after),
        })
        .collect();

    LineDiff {
        before_line_count: before_lines,
        after_line_count: after_lines,
        edits: line_edits,
    }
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
