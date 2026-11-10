use imara_diff::{
    Diff, IndentHeuristic, IndentLevel, InternedInput, SliderHeuristic, Token, TokenSource,
    sources::{Lines, lines},
};

use crate::{LineDiff, LineEdit, LineRange, Options, Whitespace, text::Text};

pub fn match_lines(before: &Text, after: &Text, options: Options) -> LineDiff {
    let diff = match options.whitespace {
        Whitespace::Exact => {
            let input = InternedInput::new(before.content(), after.content());
            let mut diff = Diff::compute(imara_diff::Algorithm::Histogram, &input);
            diff.postprocess_lines(&input);

            diff
        }
        Whitespace::IgnoreLayout => {
            let input = InternedInput::new(
                IgnoreLayoutLines(before.content()),
                IgnoreLayoutLines(after.content()),
            );
            let mut diff = Diff::compute(imara_diff::Algorithm::Histogram, &input);
            // The heuristic doesn't work with trimmed indentation.

            let heuristic = LayoutIndent::new(before, after, &input);
            diff.postprocess_with_heuristic(&input, heuristic);

            diff
        }
    };

    let line_edits: Vec<LineEdit> = diff
        .hunks()
        .map(|hunk| LineEdit {
            before: LineRange::from(hunk.before),
            after: LineRange::from(hunk.after),
        })
        .collect();

    LineDiff { edits: line_edits }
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

pub(crate) fn trim_line(line: &str) -> String {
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
    before_text: &'a Text<'a>,
    after_text: &'a Text<'a>,
    before_positions: Vec<Token>,
    after_positions: Vec<Token>,
    after_tokens: &'a [Token],
}

impl<'a> LayoutIndent<'a> {
    fn new(before_text: &'a Text, after_text: &'a Text, input: &'a InternedInput<String>) -> Self {
        let before_positions: Vec<Token> = (0..before_text.line_count()).map(Token).collect();
        let after_positions: Vec<Token> = (0..after_text.line_count()).map(Token).collect();
        LayoutIndent {
            before_text,
            after_text,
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
        let (text, positions) = if std::ptr::eq(tokens, self.after_tokens) {
            (self.after_text, &self.after_positions)
        } else {
            (self.before_text, &self.before_positions)
        };

        // Each synthetic token stores a line index. Normalized token IDs cannot provide this lookup.
        let mut indent = IndentHeuristic::new(|token: Token| {
            IndentLevel::for_ascii_line(text.line(token.0).bytes(), 8)
        });
        indent.best_slider_end(positions, hunk, earliest_end)
    }
}
