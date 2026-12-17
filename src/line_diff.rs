use std::cmp::max;

use imara_diff::{
    Diff, IndentHeuristic, IndentLevel, InternedInput, SliderHeuristic, Token, TokenSource,
    sources::{Lines, lines},
};

use crate::{FilePair, LineDiff, LineEdit, LineRange, Options, Whitespace, text::Text};

pub fn match_lines(file: &FilePair, options: Options) -> LineDiff {
    let (diff, before_tokens, after_tokens) = match options.whitespace {
        Whitespace::Exact => {
            let input = InternedInput::new(file.before.content(), file.after.content());
            let mut diff = Diff::compute(imara_diff::Algorithm::Histogram, &input);
            diff.postprocess_lines(&input);

            (diff, input.before, input.after)
        }
        Whitespace::IgnoreLayout => {
            let input = InternedInput::new(
                IgnoreLayoutLines(file.before.content()),
                IgnoreLayoutLines(file.after.content()),
            );
            let mut diff = Diff::compute(imara_diff::Algorithm::Histogram, &input);
            // The heuristic doesn't work with trimmed indentation.

            let heuristic = LayoutIndent::new(&file.before, &file.after, &input);
            diff.postprocess_with_heuristic(&input, heuristic);

            (diff, input.before, input.after)
        }
    };

    let line_edits: Vec<LineEdit> = diff
        .hunks()
        .map(|hunk| LineEdit {
            before: LineRange::from(hunk.before),
            after: LineRange::from(hunk.after),
        })
        .collect();

    let line_edits = merge_weak_anchors(&file.before, &before_tokens, &after_tokens, line_edits);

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

/// Merge two neighbouring edits when the context lines between them are a "weak anchor".
/// Line-level equivalent to "chaff cleanup".
/// We count repeated lines as well, not just blank lines and braces.
/// Pure deletions or additions are never merged either, as its nicer to render pure
/// removals or additions.
fn merge_weak_anchors(
    before: &Text,
    before_tokens: &[Token],
    after_tokens: &[Token],
    edits: Vec<LineEdit>,
) -> Vec<LineEdit> {
    const MIN_ORIENTING_ALPHANUMERICS: usize = 6;

    if edits.len() < 2 {
        return edits;
    }

    // Count how often each distinct line occurs: [num in before, num in after].
    // A token is the imara ID for a line's content, so equal lines have the same one.
    let distinct_lines = before_tokens
        .iter()
        .chain(after_tokens)
        .map(|t| t.0 as usize + 1)
        .max()
        .unwrap_or(0);
    let mut occurrences = vec![[0u32; 2]; distinct_lines];
    for token in before_tokens {
        occurrences[token.0 as usize][0] += 1;
    }
    for token in after_tokens {
        occurrences[token.0 as usize][1] += 1;
    }

    let mut merged_edits: Vec<LineEdit> = Vec::with_capacity(edits.len());
    for edit in edits {
        let Some(prev_edit) = merged_edits.last_mut() else {
            merged_edits.push(edit);
            continue;
        };

        let anchor_len = edit.before.start - prev_edit.before.end;
        let is_short_anchor = anchor_len <= 3;
        let is_anchor_shorter_than_edits = anchor_len <= max(edit.before.len(), edit.after.len())
            && anchor_len <= max(prev_edit.before.len(), prev_edit.after.len());

        let has_only_nonorienting_lines = || {
            (prev_edit.before.end..edit.before.start).all(|line| {
                let is_short = before
                    .line(line)
                    .chars()
                    .filter(|c| c.is_alphanumeric())
                    .count()
                    < MIN_ORIENTING_ALPHANUMERICS;
                let is_unique = occurrences[before_tokens[line as usize].0 as usize] == [1, 1];
                is_short || !is_unique
            })
        };

        let both_only_remove = prev_edit.after.is_empty() && edit.after.is_empty();
        let both_only_add = prev_edit.before.is_empty() && edit.before.is_empty();

        let is_weak_anchor = is_short_anchor
            && is_anchor_shorter_than_edits
            && !(both_only_remove || both_only_add)
            && has_only_nonorienting_lines();

        if is_weak_anchor {
            prev_edit.before.end = edit.before.end;
            prev_edit.after.end = edit.after.end;
        } else {
            merged_edits.push(edit);
        }
    }

    merged_edits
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
