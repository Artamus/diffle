use imara_diff::{Algorithm, Diff, InternedInput, Interner};

use crate::{
    ByteRange, Edit, EditKind, FileDiff, FilePair, LineDiff, LineEdit, Segment, cleanup_chaff,
    words::Words,
};

pub fn refine(file: &FilePair, line_diff: &LineDiff) -> FileDiff {
    let edits = line_diff
        .edits
        .iter()
        .map(|edit| refine_edit(file, edit))
        .collect();

    FileDiff {
        edits,
        before_line_count: file.before.line_count(),
        after_line_count: file.after.line_count(),
    }
}

pub(crate) fn refine_edit(file: &FilePair, line_edit: &LineEdit) -> Edit {
    let edit_before = file.before.lines_text(line_edit.before);
    let edit_before_range = file.before.byte_range(line_edit.before);

    let edit_after = file.after.lines_text(line_edit.after);
    let edit_after_range = file.after.byte_range(line_edit.after);

    let segments = diff_words(
        edit_before,
        edit_before_range.start,
        edit_after,
        edit_after_range.start,
    );

    // Refinements:
    // - diff-match-patch chaff cleanup;
    // - TODO "overlap extraction" from diff-match-patch;
    // - TODO jj's "word-anchored refinement".
    let cleaned_segments = cleanup_chaff::cleanup_chaff(&file.before, segments);

    Edit {
        before: line_edit.before,
        after: line_edit.after,
        kind: EditKind::Refined {
            segments: cleaned_segments,
        },
    }
}

pub(crate) fn diff_words(
    before_text: &str,
    before_offset: u32,
    after_text: &str,
    after_offset: u32,
) -> Vec<Segment> {
    let words = InternedInput::new(Words(before_text), Words(after_text));
    let mut word_diff = Diff::compute(Algorithm::Histogram, &words);
    // Custom heuristics might be useful for something down the line.
    word_diff.postprocess_no_heuristic(&words);

    let before_word_starts = token_starts(&words.before, &words.interner, before_offset);
    let after_word_starts = token_starts(&words.after, &words.interner, after_offset);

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

fn bytes(starts: &[u32], tokens: std::ops::Range<u32>) -> ByteRange {
    ByteRange {
        start: starts[tokens.start as usize],
        end: starts[tokens.end as usize],
    }
}
