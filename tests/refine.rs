use diffle::{ByteRange, Edit, FileDiff, LineDiff, LineEdit, LineRange, Segment, refine};

use crate::markup::assert_word_diff;

mod markup;

#[test]
fn inserted_lines_have_an_empty_before_range_at_the_insertion_point() {
    let before = "head\ntail\n";
    let after = "head\nbody\ntail\n";
    let line_diff = LineDiff {
        before_line_count: 2,
        after_line_count: 3,
        edits: vec![LineEdit {
            before: LineRange::from(1..1),
            after: LineRange::from(1..2),
        }],
    };

    let diff = refine(before, after, &line_diff);
    assert_eq!(
        diff,
        FileDiff {
            before_line_count: 2,
            after_line_count: 3,
            edits: vec![Edit {
                before: LineRange::from(1..1),
                after: LineRange::from(1..2),
                segments: vec![Segment::Changed {
                    before: ByteRange::from(5..5),
                    after: ByteRange::from(5..10),
                }]
            }]
        }
    )
}

#[test]
fn deleted_lines_have_an_empty_after_range_at_the_deletion_point() {
    let before = "head\nbody\ntail\n";
    let after = "head\ntail\n";
    let line_diff = LineDiff {
        before_line_count: 3,
        after_line_count: 2,
        edits: vec![LineEdit {
            before: LineRange::from(1..2),
            after: LineRange::from(1..1),
        }],
    };

    let diff = refine(before, after, &line_diff);
    assert_eq!(
        diff,
        FileDiff {
            before_line_count: 3,
            after_line_count: 2,
            edits: vec![Edit {
                before: LineRange::from(1..2),
                after: LineRange::from(1..1),
                segments: vec![Segment::Changed {
                    before: ByteRange::from(5..10),
                    after: ByteRange::from(5..5),
                }]
            }]
        }
    )
}

#[test]
fn words_include_letters_digits_and_underscores() {
    assert_word_diff(
        "retry_count2",
        "retry_count3",
        "[-retry_count2-]{+retry_count3+}",
    );
}

#[test]
fn changing_a_word_and_removing_a_space_preserves_surrounding_punctuation() {
    assert_word_diff(
        "send(old,  next)",
        "send(new, next)",
        "send([-old-]{+new+}, [- -]next)",
    );
}

#[test]
fn tokenizing_unicode_preserves_text_and_utf8_boundaries() {
    assert_word_diff(
        "send(café, 你好)",
        "send(thé, 你好)",
        "send([-café-]{+thé+}, 你好)",
    );
}

#[test]
fn word_changes_use_byte_offsets_in_the_original_inputs() {
    assert_word_diff(
        "// café\nsend(old)\n",
        "// café\nsend(new)\n",
        "// café\nsend([-old-]{+new+})\n",
    );
}

#[test]
fn words_can_match_across_line_breaks() {
    assert_word_diff("alpha beta\n", "alpha\nbeta\n", "alpha[- -]{+\n+}beta\n");
}

#[test]
fn word_changes_in_separate_edits_use_their_own_file_offsets() {
    assert_word_diff(
        "head\nold\nmiddle\nend\n",
        "head\nnew text\nmiddle\nlast\n",
        "head\n[-old-]{+new text+}\nmiddle\n[-end-]{+last+}\n",
    );
}

#[test]
fn unchanged_spans_after_different_length_words_use_correct_byte_offsets() {
    assert_word_diff(
        "send(café, destination, old);\n",
        "send(thé, destination, new);\n",
        "send([-café-]{+thé+}, destination, [-old-]{+new+});\n",
    );
}

mod chaff_cleanup {
    use super::*;

    #[test]
    fn short_matches_between_changes_are_merged() {
        assert_word_diff(
            "send(old,next);",
            "send(new,last);",
            "send([-old,next-]{+new,last+});",
        );
    }

    #[test]
    fn matches_longer_than_one_neighbor_are_preserved() {
        assert_word_diff(
            "a, long",
            "b, replacement",
            "[-a-]{+b+}, [-long-]{+replacement+}",
        );
    }

    #[test]
    fn merging_rechecks_earlier_matches_after_a_neighbor_grows() {
        assert_word_diff("aaaa...b,c", "xxxx...y,z", "[-aaaa...b,c-]{+xxxx...y,z+}");
    }

    #[test]
    fn matches_containing_a_line_break_are_preserved() {
        assert_word_diff(
            "old\nold\n",
            "new\nnew\n",
            "[-old-]{+new+}\n[-old-]{+new+}\n",
        );
    }
}
