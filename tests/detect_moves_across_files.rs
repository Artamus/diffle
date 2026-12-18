mod markup;

use diffle::{FilePair, Options, detect_moves, match_lines};
use indoc::indoc;

use crate::markup::{assert_moves_across, assert_moves_across_excluding};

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
fn excluded_file_cannot_be_a_move_source() {
    let a_before = indoc! {"
        source head
        moved one
        moved two
        moved three
        source tail
    "};
    let a_after = indoc! {"
        source head
        source tail
    "};
    let b_before = indoc! {"
        destination head
        destination tail
    "};
    let b_after = indoc! {"
        destination head
        moved one
        moved two
        moved three
        destination tail
    "};

    let expected = indoc! {"
        === 0
        source head
        [-moved one
        moved two
        moved three
        -]source tail
        === 1
        destination head
        {+moved one
        moved two
        moved three
        +}destination tail
    "};

    assert_moves_across_excluding(
        &[(a_before, a_after), (b_before, b_after)],
        &[0],
        expected,
        Options::default(),
    );
}

#[test]
fn excluded_file_cannot_be_a_move_destination() {
    let a_before = indoc! {"
        source head
        moved one
        moved two
        moved three
        source tail
    "};
    let a_after = indoc! {"
        source head
        source tail
    "};
    let b_before = indoc! {"
        destination head
        destination tail
    "};
    let b_after = indoc! {"
        destination head
        moved one
        moved two
        moved three
        destination tail
    "};

    let expected = indoc! {"
        === 0
        source head
        [-moved one
        moved two
        moved three
        -]source tail
        === 1
        destination head
        {+moved one
        moved two
        moved three
        +}destination tail
    "};

    assert_moves_across_excluding(
        &[(a_before, a_after), (b_before, b_after)],
        &[1],
        expected,
        Options::default(),
    );
}

#[test]
fn excluding_files_preserves_original_file_indices() {
    let a_before = indoc! {"
        source head
        moved one
        moved two
        moved three
        source tail
    "};
    let a_after = indoc! {"
        source head
        source tail
    "};
    let b_before = indoc! {"
        destination head
        destination tail
    "};
    let b_after = indoc! {"
        destination head
        moved one
        moved two
        moved three
        destination tail
    "};
    let files = [
        FilePair::new(a_before, a_after),
        FilePair::new(b_before, b_after),
        FilePair::new(b_before, b_after),
    ];

    let line_diffs = files
        .each_ref()
        .map(|file| match_lines(file, Options::default()));
    let moves = detect_moves(&files, &line_diffs, &[1], Options::default());

    assert_eq!(moves.len(), 1);
    assert_eq!(moves[0].before.file_idx, 0);
    assert_eq!(moves[0].after.file_idx, 2);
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
