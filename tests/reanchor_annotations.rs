use diffle::{Options, Text, reanchor_annotations};

#[test]
fn unchanged_text_preserves_annotation_lines_and_duplicates() {
    let before = Text::new("head\nbody\ntail\n");
    let after = Text::new("head\nbody\ntail\n");
    let annotations = vec![0, 1, 1, 2];

    let after_annotations = reanchor_annotations(&before, &after, &annotations, Options::default());

    assert_eq!(after_annotations, vec![Some(0), Some(1), Some(1), Some(2)]);
}

#[test]
fn inserted_lines_shift_annotations_at_the_insertion_point() {
    let before = Text::new("head\ntail\n");
    let after = Text::new("head\nbody\ntail\n");
    let annotations = vec![0, 1];

    let after_annotations = reanchor_annotations(&before, &after, &annotations, Options::default());

    assert_eq!(after_annotations, vec![Some(0), Some(2)]);
}

#[test]
fn deleted_lines_leave_annotations_unmapped_and_shift_following_ones() {
    let before = Text::new("head\nbody\ntail\n");
    let after = Text::new("head\ntail\n");
    let annotations = vec![0, 1, 2];

    let after_annotations = reanchor_annotations(&before, &after, &annotations, Options::default());

    assert_eq!(after_annotations, vec![Some(0), None, Some(1)]);
}

#[test]
fn shrinking_replacements_map_annotations_by_offset_and_leave_surplus_unmapped() {
    let before = Text::new("head\nold_a\nold_b\ntail\n");
    let after = Text::new("head\nnew\ntail\n");
    let annotations = vec![0, 1, 2, 3];

    let after_annotations = reanchor_annotations(&before, &after, &annotations, Options::default());

    assert_eq!(after_annotations, vec![Some(0), Some(1), None, Some(2)]);
}
