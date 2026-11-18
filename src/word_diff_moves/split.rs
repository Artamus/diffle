use std::iter::{once, zip};

use crate::{LineRange, Segment, Text, word_diff::diff_words};

/// Cuts `single_range` apart to match `multi_ranges` for word diffing.
pub fn match_ranges(
    multi: &Text,
    single: &Text,
    multi_ranges: &[LineRange],
    single_range: LineRange,
) -> Vec<(LineRange, LineRange)> {
    // Merge text from the multi side and word diff it with the single side.
    let mut joined_text = String::new();
    for line_range in multi_ranges {
        let before_text = multi.lines_text(*line_range);

        joined_text.push_str(before_text);
    }

    let single_text = single.lines_text(single_range);
    let segments = diff_words(&joined_text, 0, single_text, 0);

    // Map the joined side borders to the single side borders.
    let joined_borders = joined_borders(multi, multi_ranges);
    let single_borders = single_borders(&joined_borders, &segments);

    // The first line starts at 0, and every other line starts after a newline,
    // so we add the 0 by hand ..
    let single_line_starts: Vec<u32> = once(0)
        .chain(
            single_text
                .match_indices('\n')
                .map(|(pos, _)| (pos + 1) as u32),
        )
        // The end of the text itself, if the text does not end in a new line.
        .chain((!single_text.ends_with('\n')).then_some(single_text.len() as u32))
        .collect();

    // .. and find the corresponding single border line starts.
    let single_line_numbers: Vec<u32> = single_borders
        .iter()
        .map(
            |single_border| match single_line_starts.binary_search(single_border) {
                Ok(line) => line as u32,
                Err(next_line) => nearest_line(&single_line_starts, *single_border, next_line),
            },
        )
        .collect();

    let single_bounds: Vec<u32> = once(0)
        .chain(single_line_numbers)
        .chain(once(single_range.len()))
        .collect();

    let split_single_ranges: Vec<LineRange> = single_bounds
        .windows(2)
        .map(|bounds| LineRange {
            start: single_range.start + bounds[0],
            end: single_range.start + bounds[1],
        })
        .collect();

    debug_assert_eq!(
        multi_ranges.len(),
        split_single_ranges.len(),
        "unequal number of elements in multi and single-split: {:?} {:?}",
        multi_ranges,
        split_single_ranges
    );
    zip(multi_ranges, split_single_ranges)
        .map(|(joined, single)| (*joined, single))
        .collect()
}

/// Computes the starts (byte indices in the joined text) of unmoved ranges
/// (except for the first).
fn joined_borders(text: &Text, unmoved_ranges: &[LineRange]) -> Vec<u32> {
    let mut borders: Vec<u32> = Vec::new();
    let mut joined_len = 0u32;
    for unmoved_range in unmoved_ranges {
        let byte_range = text.byte_range(*unmoved_range);
        joined_len += byte_range.len();
        borders.push(joined_len);
    }
    // The last sum is the end of the joined text, where no unmoved range starts.
    borders.pop();

    borders
}

/// Maps each border from the joined text to the matching byte position in the
/// single text. A border inside a changed segment maps to where that change
/// starts in the single text instead.
fn single_borders(joined_borders: &[u32], segments: &[Segment]) -> Vec<u32> {
    let mut single_borders: Vec<u32> = Vec::new();
    for border in joined_borders {
        let matching_segment = segments
            .iter()
            .find(|segment| match segment {
                Segment::Unchanged { before, .. } | Segment::Changed { before, .. } => {
                    *border >= before.start && *border < before.end
                }
            })
            .expect("segments cover the whole joined text, so every border lies inside one");

        let single_border = match matching_segment {
            Segment::Unchanged {
                before: joined,
                after: s,
            } => s.start + (border - joined.start),
            Segment::Changed { after: s, .. } => s.start,
        };
        single_borders.push(single_border);
    }

    single_borders
}

/// Chooses the line whose start is nearest to the border, ties pick earlier line.
fn nearest_line(line_starts: &[u32], border: u32, next_line: usize) -> u32 {
    let current_start = line_starts[next_line - 1];
    let to_current = border - current_start;

    let next_start = line_starts[next_line];
    let to_next = next_start - border;

    if to_current <= to_next {
        (next_line - 1) as u32
    } else {
        next_line as u32
    }
}
