use imara_diff::sources::lines;

use crate::{ByteRange, LineRange};

/// A wrapper for the borrowed string that diffing operations run on.
///
/// Lines are terminated with LF, but the line terminator stays as part of the
/// line (CRLF included). A final LF doesn't create an empty extra line.
#[derive(Debug, Clone)]
pub struct Text<'a> {
    content: &'a str,
    line_starts: Vec<u32>,
}

impl<'a> Text<'a> {
    pub fn new(text: &'a str) -> Self {
        let line_starts = line_starts(text);
        Text {
            content: text,
            line_starts,
        }
    }

    pub fn content(&self) -> &'a str {
        self.content
    }

    pub fn line_count(&self) -> u32 {
        (self.line_starts.len() - 1) as u32
    }

    /// Converts a line range of the text into the byte range into the original string reference.
    /// # Panics
    /// Panics if either end of the range ends past [`Self::line_count()`].
    pub fn byte_range(&self, line_range: LineRange) -> ByteRange {
        ByteRange {
            start: self.line_starts[line_range.start as usize],
            end: self.line_starts[line_range.end as usize],
        }
    }

    /// Returns a specific line of text.
    /// # Panics
    /// Panics if the index is not less than [`Self::line_count()`].
    pub fn line(&self, index: u32) -> &'a str {
        let range = self.byte_range((index..(index + 1)).into());

        &self.content[range]
    }

    /// Returns a range of lines of text.
    /// # Panics
    /// Panics if either end of the range ends past [`Self::line_count()`]
    /// or the range is inverted.
    pub fn lines_text(&self, line_range: LineRange) -> &'a str {
        let byte_range = self.byte_range(line_range);
        &self.content[byte_range]
    }
}

fn line_starts(text: &str) -> Vec<u32> {
    let mut starts = vec![0];
    for line in lines(text) {
        starts.push(starts.last().unwrap() + line.len() as u32);
    }
    starts
}
