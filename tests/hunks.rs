use std::range::Range;

use diffle::{FileDiff, FilePair, LineRange, Options, match_lines, refine};

fn two_edits() -> (FilePair<'static>, FileDiff) {
    let file = FilePair::new(
        "head\nold\nmiddle\nbridge\nspacer\nend\ntail\n",
        "head\nnew\nextra\nmiddle\nbridge\nspacer\nlast\ntail\n",
    );
    let line_diff = match_lines(&file, Options::default());
    let file_diff = refine(&file, &line_diff);

    (file, file_diff)
}

#[test]
fn edits_with_overlapping_context_are_grouped_into_one_hunk() {
    let (file, file_diff) = two_edits();

    let hunks = file_diff.hunks(&file, 2);

    assert_eq!(hunks.len(), 1);
    assert_eq!(hunks[0].before, LineRange::from(0..7));
    assert_eq!(hunks[0].after, LineRange::from(0..8));
    assert_eq!(hunks[0].edits, Range::from(0..2));
}

#[test]
fn edits_with_separated_context_produce_two_hunks() {
    let (file, file_diff) = two_edits();

    let hunks = file_diff.hunks(&file, 1);

    assert_eq!(hunks.len(), 2);
    assert_eq!(hunks[0].before, LineRange::from(0..3));
    assert_eq!(hunks[0].after, LineRange::from(0..4));
    assert_eq!(hunks[0].edits, Range::from(0..1));
    assert_eq!(hunks[1].before, LineRange::from(4..7));
    assert_eq!(hunks[1].after, LineRange::from(5..8));
    assert_eq!(hunks[1].edits, Range::from(1..2));
}
