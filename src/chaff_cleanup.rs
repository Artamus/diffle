use std::cmp::max;

use crate::{Segment, Text};

/// Merges semantic chaff: an unchanged piece no longer than the change on
/// each side of it is considered a coincidental match and is therefore merged.
/// Follows the chaff rule of diff-match-patch `diff_cleanupSemantic`,
/// described in Neil Fraser's "Diff Strategies" (<https://neil.fraser.name/writing/diff/>)
pub fn cleanup_chaff(before: &Text, segments: Vec<Segment>) -> Vec<Segment> {
    if segments.len() < 3 {
        return segments;
    }

    // Loop over segments, look at combinations of Changed-Unchanged-Changed.
    let mut output: Vec<Segment> = Vec::with_capacity(segments.len());
    for segment in segments {
        output.push(segment);

        while let [
            ..,
            Segment::Changed {
                before: a_before,
                after: a_after,
            },
            Segment::Unchanged { before: u, .. },
            Segment::Changed {
                before: b_before,
                after: b_after,
            },
        ] = output.as_slice()
        {
            let a_len = max(a_before.len(), a_after.len());
            let b_len = max(b_before.len(), b_after.len());
            let is_chaff =
                u.len() <= a_len && u.len() <= b_len && !before.content()[*u].contains('\n');

            if is_chaff {
                let merged_changed = Segment::Changed {
                    before: (a_before.start..b_before.end).into(),
                    after: (a_after.start..b_after.end).into(),
                };
                output.truncate(output.len() - 3);
                output.push(merged_changed);
            } else {
                break;
            }
        }
    }

    output
}
