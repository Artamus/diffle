mod markup;

use diffle::Options;
use indoc::indoc;

use crate::markup::assert_moves_across;

#[test]
fn block_moved_to_another_file_is_a_move() {
    let a_before = indoc! {"
        stay one a
        moved one
        moved two
        moved three
        stay two a
    "};
    let a_after = indoc! {"
        stay one a
        stay two a
    "};
    let b_before = indoc! {"
        stay one b
        stay two b
    "};
    let b_after = indoc! {"
        stay one b
        stay two b
        moved one
        moved two
        moved three
    "};

    let expected = indoc! {"
        === 0
        stay one a
        [>0 moved one
        moved two
        moved three
        >]stay two a
        === 1
        stay one b
        stay two b
        {<0 moved one
        moved two
        moved three
        <}"};

    assert_moves_across(
        &[(a_before, a_after), (b_before, b_after)],
        expected,
        Options::default(),
    );
}

#[test]
fn moves_in_different_files_do_not_cut_each_other() {
    let a_before = indoc! {"
        keep
        alpha one
        alpha two
        alpha three
        alpha four
        alpha five
        keep
    "};
    let a_after = indoc! {"
        keep
        keep
    "};
    let b_before = indoc! {"
        keep
        keep
        beta one
        beta two
        beta three
        keep
    "};
    let b_after = indoc! {"
        keep
        keep
        keep
    "};
    let c_before = indoc! {"
        keep
        keep
        keep
    "};
    let c_after = indoc! {"
        keep
        alpha one
        alpha two
        alpha three
        alpha four
        alpha five
        keep
        beta one
        beta two
        beta three
        keep
    "};

    let expected = indoc! {"
        === 0
        keep
        [>0 alpha one
        alpha two
        alpha three
        alpha four
        alpha five
        >]keep
        === 1
        keep
        keep
        [>1 beta one
        beta two
        beta three
        >]keep
        === 2
        keep
        {<0 alpha one
        alpha two
        alpha three
        alpha four
        alpha five
        <}keep
        {<1 beta one
        beta two
        beta three
        <}keep
    "};

    assert_moves_across(
        &[
            (a_before, a_after),
            (b_before, b_after),
            (c_before, c_after),
        ],
        expected,
        Options::default(),
    );
}

#[test]
fn equal_line_numbers_in_different_files_are_not_a_tie() {
    let a_before = indoc! {"
        keep
        alpha one
        alpha two
        alpha three
        keep
    "};
    let a_after = indoc! {"
        keep
        keep
    "};
    let b_before = indoc! {"
        keep
        beta one
        beta two
        beta three
        keep
    "};
    let b_after = indoc! {"
        keep
        keep
    "};
    let c_before = indoc! {"
        keep
        keep
        keep
    "};
    let c_after = indoc! {"
        keep
        alpha one
        alpha two
        alpha three
        keep
        beta one
        beta two
        beta three
        keep
    "};

    let expected = indoc! {"
        === 0
        keep
        [>0 alpha one
        alpha two
        alpha three
        >]keep
        === 1
        keep
        [>1 beta one
        beta two
        beta three
        >]keep
        === 2
        keep
        {<0 alpha one
        alpha two
        alpha three
        <}keep
        {<1 beta one
        beta two
        beta three
        <}keep
    "};

    assert_moves_across(
        &[
            (a_before, a_after),
            (b_before, b_after),
            (c_before, c_after),
        ],
        expected,
        Options::default(),
    );
}

#[test]
fn moves_are_ordered_by_file_then_line() {
    let a_before = indoc! {"
        first stable line
        second stable line
        third stable line
        alpha one
        alpha two
        alpha three
        fourth stable line
    "};
    let a_after = indoc! {"
        first stable line
        beta one
        beta two
        beta three
        second stable line
        third stable line
        fourth stable line
    "};
    let b_before = indoc! {"
        beta one
        beta two
        beta three
        fifth stable line
    "};
    let b_after = indoc! {"
        fifth stable line
        alpha one
        alpha two
        alpha three
    "};

    let expected = indoc! {"
        === 0
        first stable line
        {<1 beta one
        beta two
        beta three
        <}second stable line
        third stable line
        [>0 alpha one
        alpha two
        alpha three
        >]fourth stable line
        === 1
        [>1 beta one
        beta two
        beta three
        >]fifth stable line
        {<0 alpha one
        alpha two
        alpha three
        <}"};

    assert_moves_across(
        &[(a_before, a_after), (b_before, b_after)],
        expected,
        Options::default(),
    );
}

#[test]
fn block_moved_out_of_a_deleted_file_is_a_move() {
    let a_before = indoc! {"
        delete
        alpha one
        alpha two
        alpha three
    "};
    let a_after = "";
    let b_before = indoc! {"
        keep
        keep
        keep
    "};
    let b_after = indoc! {"
        keep
        keep
        alpha one
        alpha two
        alpha three
        keep
        "};

    let expected = indoc! {"
        === 0
        [-delete
        -][>0 alpha one
        alpha two
        alpha three
        >]=== 1
        keep
        keep
        {<0 alpha one
        alpha two
        alpha three
        <}keep
    "};

    assert_moves_across(
        &[(a_before, a_after), (b_before, b_after)],
        expected,
        Options::default(),
    );
}

#[test]
fn block_moved_into_an_added_file_is_a_move() {
    let a_before = indoc! {"
        keep
        alpha one
        alpha two
        alpha three
    "};
    let a_after = indoc! {"
        keep
    "};
    let b_before = "";
    let b_after = indoc! {"
        alpha one
        alpha two
        alpha three
        added
    "};

    let expected = indoc! {"
        === 0
        keep
        [>0 alpha one
        alpha two
        alpha three
        >]=== 1
        {<0 alpha one
        alpha two
        alpha three
        <}{+added
        +}"};

    assert_moves_across(
        &[(a_before, a_after), (b_before, b_after)],
        expected,
        Options::default(),
    );
}
