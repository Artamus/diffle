use diffle::{Options, Text};
use indoc::indoc;

use crate::markup::{assert_diff, assert_diff_across};

mod markup;

#[test]
fn refining_with_an_empty_move_table_matches_refine() {
    let before = indoc! {"
        keep 1
        to be removed
        keep 2
        some text about to be changed
        keep 3
        end
    "};
    let before_text = Text::new(before);
    let after = indoc! {"
        keep 1
        keep 2
        some text was changed
        keep 3
        was added
        end
    "};
    let after_text = Text::new(after);
    let line_diff = diffle::match_lines(&before_text, &after_text, Options::default());

    assert_eq!(
        diffle::refine(&before_text, &after_text, &line_diff),
        diffle::refine_with_moves(&before_text, &after_text, &line_diff, &[], 0)
    );
}

#[test]
fn block_moved_within_a_file_becomes_moved_out_and_moved_in_edits() {
    let before = indoc! {"
        kept line 1
        moved line 1
        moved line 2
        moved line 3
        kept line 2
        kept line 3
        kept line 4
        kept line 5
        kept line 6
    "};
    let after = indoc! {"
        kept line 1
        kept line 2
        kept line 3
        kept line 4
        kept line 5
        moved line 1
        moved line 2
        moved line 3
        kept line 6
    "};

    let expected = indoc! {"
        kept line 1
        [>0 moved line 1
        moved line 2
        moved line 3
        >]kept line 2
        kept line 3
        kept line 4
        kept line 5
        {<0 moved line 1
        moved line 2
        moved line 3
        <}kept line 6
    "};

    assert_diff(before, after, expected, Options::default());
}

#[test]
fn block_moved_to_another_file_becomes_a_moved_edit_in_each_file() {
    let a_before = indoc! {"
        a kept line 1
        moved from a 1
        moved from a 2
        moved from a 3
        a kept line 2
        a kept line 3
        a kept line 4
    "};
    let a_after = indoc! {"
        a kept line 1
        a kept line 2
        a kept line 3
        a kept line 4
    "};
    let b_before = indoc! {"
        b kept line 1
        b kept line 2
        b kept line 3
        b kept line 4
        b kept line 5
    "};
    let b_after = indoc! {"
        b kept line 1
        b kept line 2
        b kept line 3
        b kept line 4
        moved from a 1
        moved from a 2
        moved from a 3
        b kept line 5
    "};

    let expected = indoc! {"
        === 0
        a kept line 1
        [>0 moved from a 1
        moved from a 2
        moved from a 3
        >]a kept line 2
        a kept line 3
        a kept line 4
        === 1
        b kept line 1
        b kept line 2
        b kept line 3
        b kept line 4
        {<0 moved from a 1
        moved from a 2
        moved from a 3
        <}b kept line 5
    "};

    assert_diff_across(
        &[(a_before, a_after), (b_before, b_after)],
        expected,
        Options::default(),
    );
}

#[test]
fn lines_added_in_place_of_a_moved_block_come_before_the_moved_out_edit() {
    let a_before = indoc! {"
        a kept line 1
        moved from a 1
        moved from a 2
        moved from a 3
        a kept line 2
        a kept line 3
        a kept line 4
    "};
    let a_after = indoc! {"
        a kept line 1
        a added line
        a kept line 2
        a kept line 3
        a kept line 4
    "};
    let b_before = indoc! {"
        b kept line 1
        b kept line 2
        b kept line 3
        b kept line 4
        b kept line 5
    "};
    let b_after = indoc! {"
        b kept line 1
        b kept line 2
        b kept line 3
        b kept line 4
        moved from a 1
        moved from a 2
        moved from a 3
        b kept line 5
    "};

    let expected = indoc! {"
        === 0
        a kept line 1
        {+a added line
        +}[>0 moved from a 1
        moved from a 2
        moved from a 3
        >]a kept line 2
        a kept line 3
        a kept line 4
        === 1
        b kept line 1
        b kept line 2
        b kept line 3
        b kept line 4
        {<0 moved from a 1
        moved from a 2
        moved from a 3
        <}b kept line 5
    "};

    assert_diff_across(
        &[(a_before, a_after), (b_before, b_after)],
        expected,
        Options::default(),
    );
}

#[test]
fn lines_removed_in_place_of_a_moved_block_come_before_the_moved_in_edit() {
    let a_before = indoc! {"
        a kept line 1
        moved from a 1
        moved from a 2
        moved from a 3
        a kept line 2
        a kept line 3
        a kept line 4
    "};
    let a_after = indoc! {"
        a kept line 1
        a kept line 2
        a kept line 3
        a kept line 4
    "};
    let b_before = indoc! {"
        b kept line 1
        b kept line 2
        b kept line 3
        b removed line
        b kept line 4
    "};
    let b_after = indoc! {"
        b kept line 1
        b kept line 2
        b kept line 3
        moved from a 1
        moved from a 2
        moved from a 3
        b kept line 4
    "};

    let expected = indoc! {"
        === 0
        a kept line 1
        [>0 moved from a 1
        moved from a 2
        moved from a 3
        >]a kept line 2
        a kept line 3
        a kept line 4
        === 1
        b kept line 1
        b kept line 2
        b kept line 3
        [-b removed line
        -]{<0 moved from a 1
        moved from a 2
        moved from a 3
        <}b kept line 4
    "};

    assert_diff_across(
        &[(a_before, a_after), (b_before, b_after)],
        expected,
        Options::default(),
    );
}

#[test]
fn move_in_the_middle_of_an_edit_splits_the_other_side_where_the_words_match() {
    let a_before = indoc! {"
        a kept line 1
        a line that will be changed 1
        moved from a 1
        moved from a 2
        moved from a 3
        a line that will be changed 2
        a kept line 2
        a kept line 3
        a kept line 4
    "};
    let a_after = indoc! {"
        a kept line 1
        a line that was changed 1
        a line that was changed 2
        a kept line 2
        a kept line 3
        a kept line 4
    "};
    let b_before = indoc! {"
        b kept line 1
        b kept line 2
        b kept line 3
        b kept line 4
    "};
    let b_after = indoc! {"
        b kept line 1
        b kept line 2
        b kept line 3
        b kept line 4
        moved from a 1
        moved from a 2
        moved from a 3
    "};

    let expected = indoc! {"
        === 0
        a kept line 1
        a line that [-will be-]{+was+} changed 1
        [>0 moved from a 1
        moved from a 2
        moved from a 3
        >]a line that [-will be-]{+was+} changed 2
        a kept line 2
        a kept line 3
        a kept line 4
        === 1
        b kept line 1
        b kept line 2
        b kept line 3
        b kept line 4
        {<0 moved from a 1
        moved from a 2
        moved from a 3
        <}"};

    assert_diff_across(
        &[(a_before, a_after), (b_before, b_after)],
        expected,
        Options::default(),
    );
}

#[test]
fn move_into_the_middle_of_an_edit_splits_the_other_side_where_the_words_match() {
    let a_before = indoc! {"
        a kept line 1
        moved from a 1
        moved from a 2
        moved from a 3
        a kept line 2
        a kept line 3
        a kept line 4
    "};
    let a_after = indoc! {"
        a kept line 1
        a kept line 2
        a kept line 3
        a kept line 4
    "};
    let b_before = indoc! {"
        b kept line 1
        b kept line 2
        b line that will be changed 1
        b line that will be changed 2
        b kept line 3
        b kept line 4
    "};
    let b_after = indoc! {"
        b kept line 1
        b kept line 2
        b line that was changed 1
        moved from a 1
        moved from a 2
        moved from a 3
        b line that was changed 2
        b kept line 3
        b kept line 4
    "};

    let expected = indoc! {"
        === 0
        a kept line 1
        [>0 moved from a 1
        moved from a 2
        moved from a 3
        >]a kept line 2
        a kept line 3
        a kept line 4
        === 1
        b kept line 1
        b kept line 2
        b line that [-will be-]{+was+} changed 1
        {<0 moved from a 1
        moved from a 2
        moved from a 3
        <}b line that [-will be-]{+was+} changed 2
        b kept line 3
        b kept line 4
    "};

    assert_diff_across(
        &[(a_before, a_after), (b_before, b_after)],
        expected,
        Options::default(),
    );
}

#[test]
fn moved_out_block_comes_before_moved_in_block_at_the_same_spot() {
    let a_before = indoc! {"
        a kept line 1
        moved from a 1
        moved from a 2
        moved from a 3
        a kept line 2
        a kept line 3
        a kept line 4
        a kept line 5
    "};
    let a_after = indoc! {"
        a kept line 1
        moved from b 1
        moved from b 2
        moved from b 3
        a kept line 2
        a kept line 3
        a kept line 4
        a kept line 5
    "};
    let b_before = indoc! {"
        b kept line 1
        b kept line 2
        b kept line 3
        b kept line 4
        moved from b 1
        moved from b 2
        moved from b 3
        b kept line 5
    "};

    let b_after = indoc! {"
        b kept line 1
        b kept line 2
        b kept line 3
        b kept line 4
        b kept line 5
        moved from a 1
        moved from a 2
        moved from a 3
    "};

    let expected = indoc! {"
        === 0
        a kept line 1
        [>0 moved from a 1
        moved from a 2
        moved from a 3
        >]{<1 moved from b 1
        moved from b 2
        moved from b 3
        <}a kept line 2
        a kept line 3
        a kept line 4
        a kept line 5
        === 1
        b kept line 1
        b kept line 2
        b kept line 3
        b kept line 4
        [>1 moved from b 1
        moved from b 2
        moved from b 3
        >]b kept line 5
        {<0 moved from a 1
        moved from a 2
        moved from a 3
        <}"};

    assert_diff_across(
        &[(a_before, a_after), (b_before, b_after)],
        expected,
        Options::default(),
    );
}

#[test]
fn moves_on_both_sides_of_an_edit_pair_the_remaining_lines_in_order() {
    let a_before = indoc! {"
        a kept line 1
        a line that will be changed 1
        moved from a 1
        moved from a 2
        moved from a 3
        a line that will be changed 2
        a kept line 2
        a kept line 3
        a kept line 4
    "};
    let a_after = indoc! {"
        a kept line 1
        a line that was changed 1
        moved from b 1
        moved from b 2
        moved from b 3
        a line that was changed 2
        a kept line 2
        a kept line 3
        a kept line 4
    "};
    let b_before = indoc! {"
        b kept line 1
        b kept line 2
        b kept line 3
        b kept line 4
        moved from b 1
        moved from b 2
        moved from b 3
        b kept line 5
    "};
    let b_after = indoc! {"
        b kept line 1
        b kept line 2
        b kept line 3
        b kept line 4
        b kept line 5
        moved from a 1
        moved from a 2
        moved from a 3
    "};

    let expected = indoc! {"
        === 0
        a kept line 1
        a line that [-will be-]{+was+} changed 1
        [>0 moved from a 1
        moved from a 2
        moved from a 3
        >]{<1 moved from b 1
        moved from b 2
        moved from b 3
        <}a line that [-will be-]{+was+} changed 2
        a kept line 2
        a kept line 3
        a kept line 4
        === 1
        b kept line 1
        b kept line 2
        b kept line 3
        b kept line 4
        [>1 moved from b 1
        moved from b 2
        moved from b 3
        >]b kept line 5
        {<0 moved from a 1
        moved from a 2
        moved from a 3
        <}"};

    assert_diff_across(
        &[(a_before, a_after), (b_before, b_after)],
        expected,
        Options::default(),
    );
}

#[test]
fn border_inside_a_line_rounds_to_the_nearest_line_start() {
    let a_before = indoc! {"
        some fairly long line with text
        moved from a 1
        moved from a 2
        moved from a 3
        short line
    "};
    let a_after = indoc! {"
        some fairly long line with text short line
    "};
    let b_before = "";
    let b_after = indoc! {"
        moved from a 1
        moved from a 2
        moved from a 3
    "};

    let expected = indoc! {"
        === 0
        some fairly long line with text{+ short line+}
        [>0 moved from a 1
        moved from a 2
        moved from a 3
        >][-short line
        -]=== 1
        {<0 moved from a 1
        moved from a 2
        moved from a 3
        <}"};

    assert_diff_across(
        &[(a_before, a_after), (b_before, b_after)],
        expected,
        Options::default(),
    );
}
