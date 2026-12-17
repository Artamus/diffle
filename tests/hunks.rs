use std::range::Range;

use diffle::{FilePair, LineRange, Options, diff_files};

#[test]
fn edits_with_overlapping_context_are_grouped_into_one_hunk() {
    let file = FilePair::new(
        "head\nold\nmiddle\nbridge\nspacer\nend\ntail\n",
        "head\nnew\nextra\nmiddle\nbridge\nspacer\nlast\ntail\n",
    );
    let diff = &diff_files(std::slice::from_ref(&file), Options::default()).files[0];

    let hunks = diff.hunks(&file, 2);

    assert_eq!(hunks.len(), 1);
    assert_eq!(hunks[0].before, LineRange::from(0..7));
    assert_eq!(hunks[0].after, LineRange::from(0..8));
    assert_eq!(hunks[0].edits, Range::from(0..2));
}

#[test]
fn edits_with_separated_context_produce_two_hunks() {
    let file = FilePair::new(
        "head\nold\nmiddle\nbridge\nspacer\nend\ntail\n",
        "head\nnew\nextra\nmiddle\nbridge\nspacer\nlast\ntail\n",
    );
    let diff = &diff_files(std::slice::from_ref(&file), Options::default()).files[0];

    let hunks = diff.hunks(&file, 1);

    assert_eq!(hunks.len(), 2);
    assert_eq!(hunks[0].before, LineRange::from(0..3));
    assert_eq!(hunks[0].after, LineRange::from(0..4));
    assert_eq!(hunks[0].edits, Range::from(0..1));
    assert_eq!(hunks[1].before, LineRange::from(4..7));
    assert_eq!(hunks[1].after, LineRange::from(5..8));
    assert_eq!(hunks[1].edits, Range::from(1..2));
}
