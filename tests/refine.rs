use std::{iter::zip, mem::discriminant};

use diffle::{
    ByteRange, Edit, EditKind, FileDiff, FilePair, LineDiff, LineEdit, LineRange, Options, Segment,
    Whitespace, match_lines, refine,
};
use proptest::{prelude::*, test_runner::TestCaseResult};

use crate::markup::assert_diff;

mod markup;

#[test]
fn inserted_lines_have_an_empty_before_range_at_the_insertion_point() {
    let file = FilePair::new("head\ntail\n", "head\nbody\ntail\n");
    let line_diff = LineDiff {
        edits: vec![LineEdit {
            before: LineRange::from(1..1),
            after: LineRange::from(1..2),
        }],
    };

    let diff = refine(&file, &line_diff);
    assert_eq!(
        diff,
        FileDiff {
            before_line_count: 2,
            after_line_count: 3,
            edits: vec![Edit {
                before: LineRange::from(1..1),
                after: LineRange::from(1..2),
                kind: EditKind::Refined {
                    segments: vec![Segment::Changed {
                        before: ByteRange::from(5..5),
                        after: ByteRange::from(5..10),
                    }]
                }
            }]
        }
    )
}

#[test]
fn deleted_lines_have_an_empty_after_range_at_the_deletion_point() {
    let file = FilePair::new("head\nbody\ntail\n", "head\ntail\n");
    let line_diff = LineDiff {
        edits: vec![LineEdit {
            before: LineRange::from(1..2),
            after: LineRange::from(1..1),
        }],
    };

    let diff = refine(&file, &line_diff);
    assert_eq!(
        diff,
        FileDiff {
            before_line_count: 3,
            after_line_count: 2,
            edits: vec![Edit {
                before: LineRange::from(1..2),
                after: LineRange::from(1..1),
                kind: EditKind::Refined {
                    segments: vec![Segment::Changed {
                        before: ByteRange::from(5..10),
                        after: ByteRange::from(5..5),
                    }]
                }
            }]
        }
    )
}

#[test]
fn words_include_letters_digits_and_underscores() {
    assert_diff(
        "retry_count2",
        "retry_count3",
        "[-retry_count2-]{+retry_count3+}",
        Options::default(),
    );
}

#[test]
fn changing_a_word_and_removing_a_space_preserves_surrounding_punctuation() {
    assert_diff(
        "send(old,  next)",
        "send(new, next)",
        "send([-old-]{+new+}, [- -]next)",
        Options::default(),
    );
}

#[test]
fn tokenizing_unicode_preserves_text_and_utf8_boundaries() {
    assert_diff(
        "send(café, 你好)",
        "send(thé, 你好)",
        "send([-café-]{+thé+}, 你好)",
        Options::default(),
    );
}

#[test]
fn word_changes_use_byte_offsets_in_the_original_inputs() {
    assert_diff(
        "// café\nsend(old)\n",
        "// café\nsend(new)\n",
        "// café\nsend([-old-]{+new+})\n",
        Options::default(),
    );
}

#[test]
fn ignoring_layout_preserves_original_byte_offsets() {
    assert_diff(
        "// café\n    keep();  \n    send(old);\n",
        "// café\n\tkeep();\n    send(new);\n",
        "// café\n    keep();  \n    send([-old-]{+new+});\n",
        Options {
            whitespace: Whitespace::IgnoreLayout,
        },
    );
}

#[test]
fn words_can_match_across_line_breaks() {
    assert_diff(
        "alpha beta\n",
        "alpha\nbeta\n",
        "alpha[- -]{+\n+}beta\n",
        Options::default(),
    );
}

#[test]
fn word_changes_in_separate_edits_use_their_own_file_offsets() {
    assert_diff(
        "head\nold\nmiddle\nend\n",
        "head\nnew text\nmiddle\nlast\n",
        "head\n[-old-]{+new text+}\nmiddle\n[-end-]{+last+}\n",
        Options::default(),
    );
}

#[test]
fn unchanged_spans_after_different_length_words_use_correct_byte_offsets() {
    assert_diff(
        "send(café, destination, old);\n",
        "send(thé, destination, new);\n",
        "send([-café-]{+thé+}, destination, [-old-]{+new+});\n",
        Options::default(),
    );
}

mod chaff_cleanup {
    use super::*;

    #[test]
    fn short_matches_between_changes_are_merged() {
        assert_diff(
            "send(old,next);",
            "send(new,last);",
            "send([-old,next-]{+new,last+});",
            Options::default(),
        );
    }

    #[test]
    fn matches_longer_than_one_neighbor_are_preserved() {
        assert_diff(
            "a, long",
            "b, replacement",
            "[-a-]{+b+}, [-long-]{+replacement+}",
            Options::default(),
        );
    }

    #[test]
    fn earlier_short_match_is_merged_once_its_neighbor_grows() {
        assert_diff(
            "aaaa...b,c",
            "xxxx...y,z",
            "[-aaaa...b,c-]{+xxxx...y,z+}",
            Options::default(),
        );
    }

    #[test]
    fn matches_containing_a_line_break_are_preserved() {
        assert_diff(
            "old\nold\n",
            "new\nnew\n",
            "[-old-]{+new+}\n[-old-]{+new+}\n",
            Options::default(),
        );
    }
}

proptest! {
    #[test]
    fn segments_cover_each_edit_without_gaps_or_overlaps(before in "(?s).*", after in "(?s).*") {
        let file = FilePair::new(&before, &after);
        let line_diff = match_lines(&file, Options::default());
        let file_diff = refine(&file, &line_diff);

        for edit in file_diff.edits {
            check_segment_partition(&file, &edit)?;
        }
    }

    #[test]
    fn unchanged_segments_have_identical_content(before in "[a-c0-2_ ,().\n]{0,200}", after in "[a-c0-2_ ,().\n]{0,200}") {
        let file = FilePair::new(&before, &after);
        let line_diff = match_lines(&file, Options::default());
        let file_diff = refine(&file, &line_diff);

        for edit in file_diff.edits {
            check_unchanged_segments(&file, &edit)?;
        }
    }

    #[test]
    fn refinement_preserves_line_edits(before in "[a-c \n]{0,200}", after in "[a-c \n]{0,200}") {
        let file = FilePair::new(&before, &after);
        let line_diff = match_lines(&file, Options::default());
        let file_diff = refine(&file, &line_diff);

        prop_assert_eq!(line_diff.edits.len(), file_diff.edits.len());

        for (line_edit, file_edit) in zip(line_diff.edits, file_diff.edits) {
            prop_assert_eq!(line_edit.before, file_edit.before);
            prop_assert_eq!(line_edit.after, file_edit.after);
        }
    }

    #[test]
    fn adjacent_segments_have_different_kinds(before in "[a-c0-2_ ,().\n]{0,200}", after in "[a-c0-2_ ,().\n]{0,200}") {
        let file = FilePair::new(&before, &after);
        let line_diff = match_lines(&file, Options::default());
        let file_diff = refine(&file, &line_diff);

        for edit in file_diff.edits {
            for pair in refined_segments(&edit).windows(2) {
                prop_assert_ne!(discriminant(&pair[0]), discriminant(&pair[1]));
            }
        }
    }
}

fn check_segment_partition(file: &FilePair, edit: &Edit) -> TestCaseResult {
    let before_range = file.before.byte_range(edit.before);
    let after_range = file.after.byte_range(edit.after);

    let segments = refined_segments(edit);

    let mut covered_before = ByteRange::from(before_range.start..before_range.start);
    let mut covered_after = ByteRange::from(after_range.start..after_range.start);

    for segment in segments {
        let (before_bytes, after_bytes) = match segment {
            Segment::Unchanged { before, after } | Segment::Changed { before, after } => {
                (before, after)
            }
        };

        // Ensure the ranges are valid. `content` panics with invalid ranges.
        let _ = &file.before.content()[*before_bytes];
        let _ = &file.after.content()[*after_bytes];

        prop_assert_eq!(covered_before.end, before_bytes.start);
        prop_assert_eq!(covered_after.end, after_bytes.start);

        covered_before.end = before_bytes.end;
        covered_after.end = after_bytes.end;
    }
    prop_assert_eq!(covered_before, before_range);
    prop_assert_eq!(covered_after, after_range);

    Ok(())
}

fn check_unchanged_segments(file: &FilePair, edit: &Edit) -> TestCaseResult {
    let segments = refined_segments(edit);

    for segment in segments {
        if let Segment::Unchanged { before, after } = segment {
            // Unchanged segments must refer to identical text regardless of their byte offsets.
            prop_assert_eq!(
                &file.before.content()[*before],
                &file.after.content()[*after]
            );
        }
    }

    Ok(())
}

fn refined_segments(edit: &Edit) -> &[Segment] {
    let EditKind::Refined { segments } = &edit.kind else {
        unreachable!("refine should only produce refined edits")
    };

    segments
}
