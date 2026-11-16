use diffle::{
    FileLines, LineDiff, LineEdit, Move, Options, Text, Whitespace, detect_moves, match_lines,
};

use crate::markup::assert_moves_with;

use indoc::indoc;

mod markup;

const OPTIONS_IGNORE_LAYOUT: diffle::Options = Options {
    whitespace: Whitespace::IgnoreLayout,
};

#[test]
fn moved_block_is_marked_on_both_sides() {
    let before = indoc! {"
        moved one
        moved two
        moved three
        stay one
        stay two
        stay three
        stay four
        stay five
    "};
    let after = indoc! {"
        stay one
        stay two
        stay three
        stay four
        stay five
        moved one
        moved two
        moved three
    "};

    let expected = indoc! {"
        [>moved one
        moved two
        moved three
        >]stay one
        stay two
        stay three
        stay four
        stay five
        {<moved one
        moved two
        moved three
        <}"};

    assert_moves_with(before, after, expected, Options::default());
}

#[test]
fn moved_block_is_reported_once() {
    let before = indoc! {"
        moved one
        moved two
        moved three
        stay one
        stay two
        stay three
        stay four
        stay five
    "};
    let after = indoc! {"
        stay one
        stay two
        stay three
        stay four
        stay five
        moved one
        moved two
        moved three
    "};

    let line_diff = match_lines(&Text::new(before), &Text::new(after), Options::default());
    let moves = detect_moves(
        &[(&Text::new(before), &Text::new(after))],
        &[line_diff],
        Options::default(),
    );
    assert_eq!(
        moves,
        vec![Move {
            before: FileLines {
                file: 0,
                lines: (0..3).into()
            },
            after: FileLines {
                file: 0,
                lines: (5..8).into()
            },
        }]
    );
}

#[test]
fn only_the_moved_part_of_an_edit_is_marked() {
    let before = indoc! {"
        changed old
        moved one
        moved two
        moved three
        stay one
        stay two
        stay three
        stay four
        stay five
    "};
    let after = indoc! {"
        changed new
        stay one
        stay two
        stay three
        stay four
        stay five
        moved one
        moved two
        moved three
    "};

    let expected = indoc! {"
        [-changed old
        -][>moved one
        moved two
        moved three
        >]{+changed new
        +}stay one
        stay two
        stay three
        stay four
        stay five
        {<moved one
        moved two
        moved three
        <}"};

    assert_moves_with(before, after, expected, Options::default());
}

#[test]
fn longer_copy_is_chosen_as_the_destination() {
    let before = indoc! {"
        block one
        block two
        block three
        block four
        stay one
        stay two
        stay three
        stay four
        stay five
    "};
    let after = indoc! {"
        stay one
        stay two
        stay three
        stay four
        stay five
        block one
        block two
        unrelated
        block one
        block two
        block three
        block four
    "};

    let expected = indoc! {"
        [>block one
        block two
        block three
        block four
        >]stay one
        stay two
        stay three
        stay four
        stay five
        {+block one
        block two
        unrelated
        +}{<block one
        block two
        block three
        block four
        <}"};

    assert_moves_with(before, after, expected, Options::default());
}

#[test]
fn equal_sources_are_not_a_move() {
    let before = indoc! {"
        copy one
        copy two
        copy three
        stay one
        stay two
        stay three
        stay four
        stay five
        stay six
        stay seven
        stay eight
        copy one
        copy two
        copy three
    "};
    let after = indoc! {"
        stay one
        stay two
        stay three
        stay four
        copy one
        copy two
        copy three
        stay five
        stay six
        stay seven
        stay eight
    "};

    let expected = indoc! {"
        [-copy one
        copy two
        copy three
        -]stay one
        stay two
        stay three
        stay four
        {+copy one
        copy two
        copy three
        +}stay five
        stay six
        stay seven
        stay eight
        [-copy one
        copy two
        copy three
        -]"};

    assert_moves_with(before, after, expected, Options::default());
}

#[test]
fn equal_destinations_are_not_a_move() {
    let before = indoc! {"
        copy one
        copy two
        copy three
        stay one
        stay two
        stay three
        stay four
        stay five
        stay six
        stay seven
        stay eight
    "};
    let after = indoc! {"
        stay one
        stay two
        stay three
        stay four
        copy one
        copy two
        copy three
        stay five
        stay six
        stay seven
        stay eight
        copy one
        copy two
        copy three
    "};

    let expected = indoc! {"
        [-copy one
        copy two
        copy three
        -]stay one
        stay two
        stay three
        stay four
        {+copy one
        copy two
        copy three
        +}stay five
        stay six
        stay seven
        stay eight
        {+copy one
        copy two
        copy three
        +}"};

    assert_moves_with(before, after, expected, Options::default());
}

#[test]
fn lines_reordered_within_one_edit_are_not_a_move() {
    let before = indoc! {"
        moved one
        moved two
        moved three
        other
    "};
    let after = indoc! {"
        other
        moved one
        moved two
        moved three
    "};
    let line_diff = LineDiff {
        edits: vec![LineEdit {
            before: (0..4).into(),
            after: (0..4).into(),
        }],
    };

    let moves = diffle::detect_moves(
        &[(&Text::new(before), &Text::new(after))],
        &[line_diff],
        Options::default(),
    );
    assert_eq!(moves, vec![]);
}

#[test]
fn changed_lines_are_not_moves() {
    let before = indoc! {"
        head
        old line
        tail
    "};
    let after = indoc! {"
        head
        new line
        tail
    "};

    let expected = indoc! {"
        head
        [-old line
        -]{+new line
        +}tail
    "};

    assert_moves_with(before, after, expected, Options::default());
}

#[test]
fn block_with_too_few_alphanumerics_is_not_a_move() {
    let before = indoc! {"
        a
        b
        c
        stay one
        stay two
        stay three
        stay four
        stay five
    "};
    let after = indoc! {"
        stay one
        stay two
        stay three
        stay four
        stay five
        a
        b
        c
    "};

    let expected = indoc! {"
        [-a
        b
        c
        -]stay one
        stay two
        stay three
        stay four
        stay five
        {+a
        b
        c
        +}"};

    assert_moves_with(before, after, expected, Options::default());
}

#[test]
fn two_long_lines_are_not_a_move() {
    let before = indoc! {"
        aflongaflongkong
        beeline
        stay one
        stay two
        stay three
        stay four
        stay five
    "};
    let after = indoc! {"
        stay one
        stay two
        stay three
        stay four
        stay five
        aflongaflongkong
        beeline
    "};

    let expected = indoc! {"
        [-aflongaflongkong
        beeline
        -]stay one
        stay two
        stay three
        stay four
        stay five
        {+aflongaflongkong
        beeline
        +}"};

    assert_moves_with(before, after, expected, Options::default());
}

#[test]
fn blank_padding_does_not_make_a_short_block_a_move() {
    let before = indoc! {"

        thishereisalongenoughmovedline

        stay one
        stay two
        stay three
        stay four
        stay five
    "};
    let after = indoc! {"
        stay one
        stay two
        stay three
        stay four
        stay five

        thishereisalongenoughmovedline

        "};

    let expected = indoc! {"
        [-
        thishereisalongenoughmovedline
        
        -]stay one
        stay two
        stay three
        stay four
        stay five
        {+
        thishereisalongenoughmovedline
        
        +}"};

    assert_moves_with(before, after, expected, Options::default());
}

#[test]
fn internal_blank_lines_do_not_count_toward_minimum_move_length() {
    let before = indoc! {"
        thishereisalongenoughmovedline

        thisisanotherlongmovedline
        stay one
        stay two
        stay three
        stay four
        stay five
    "};
    let after = indoc! {"
        stay one
        stay two
        stay three
        stay four
        stay five
        thishereisalongenoughmovedline

        thisisanotherlongmovedline
        "};

    let expected = indoc! {"
        [-thishereisalongenoughmovedline

        thisisanotherlongmovedline
        -]stay one
        stay two
        stay three
        stay four
        stay five
        {+thishereisalongenoughmovedline
        
        thisisanotherlongmovedline
        +}"};

    assert_moves_with(before, after, expected, Options::default());
}

#[test]
fn punctuation_only_lines_count_toward_minimum_move_length() {
    let before = indoc! {"
        function someFunction() {
            return 'a';
        }
        stay one
        stay two
        stay three
        stay four
        stay five
    "};
    let after = indoc! {"
        stay one
        stay two
        stay three
        stay four
        stay five
        function someFunction() {
            return 'a';
        }
        "};

    let expected = indoc! {"
        [>function someFunction() {
            return 'a';
        }
        >]stay one
        stay two
        stay three
        stay four
        stay five
        {<function someFunction() {
            return 'a';
        }
        <}"};

    assert_moves_with(before, after, expected, Options::default());
}

#[test]
fn move_sharing_its_last_line_with_a_longer_move_keeps_the_rest() {
    let before = indoc! {"
        beta one
        beta two
        beta three
        {
        filler
        {
        alpha one
        alpha two
        alpha three
        alpha four
        stay one
        stay two
        stay three
        stay four
        stay five
        stay six
        stay seven
        stay eight
        stay nine
        stay ten
    "};
    let after = indoc! {"
        stay one
        stay two
        stay three
        stay four
        stay five
        stay six
        stay seven
        stay eight
        stay nine
        stay ten
        beta one
        beta two
        beta three
        {
        alpha one
        alpha two
        alpha three
        alpha four
    "};

    let expected = indoc! {"
        [>beta one
        beta two
        beta three
        >][-{
        filler
        -][>{
        alpha one
        alpha two
        alpha three
        alpha four
        >]stay one
        stay two
        stay three
        stay four
        stay five
        stay six
        stay seven
        stay eight
        stay nine
        stay ten
        {<beta one
        beta two
        beta three
        {
        alpha one
        alpha two
        alpha three
        alpha four
        <}"};

    assert_moves_with(before, after, expected, Options::default());
}

#[test]
fn move_sharing_its_first_line_with_a_longer_move_keeps_the_rest() {
    let before = indoc! {"
        alpha one
        alpha two
        alpha three
        alpha four
        }
        filler
        }
        beta one
        beta two
        beta three
        stay one
        stay two
        stay three
        stay four
        stay five
        stay six
        stay seven
        stay eight
        stay nine
        stay ten
    "};
    let after = indoc! {"
        stay one
        stay two
        stay three
        stay four
        stay five
        stay six
        stay seven
        stay eight
        stay nine
        stay ten
        alpha one
        alpha two
        alpha three
        alpha four
        }
        beta one
        beta two
        beta three
    "};

    let expected = indoc! {"
        [>alpha one
        alpha two
        alpha three
        alpha four
        }
        >][-filler
        }
        -][>beta one
        beta two
        beta three
        >]stay one
        stay two
        stay three
        stay four
        stay five
        stay six
        stay seven
        stay eight
        stay nine
        stay ten
        {<alpha one
        alpha two
        alpha three
        alpha four
        }
        beta one
        beta two
        beta three
        <}"};

    assert_moves_with(before, after, expected, Options::default());
}

#[test]
fn uniformly_reindented_block_is_a_move() {
    let before = indoc! {"
        moved one
        moved two
        moved three
        stay one
        stay two
        stay three
        stay four
        stay five
    "};
    let after = indoc! {"
        stay one
        stay two
        stay three
        stay four
        stay five
            moved one
            moved two
            moved three
    "};

    let expected = indoc! {"
        [>moved one
        moved two
        moved three
        >]stay one
        stay two
        stay three
        stay four
        stay five
        {<    moved one
            moved two
            moved three
        <}"};

    assert_moves_with(before, after, expected, Options::default());
}

#[test]
fn unevenly_reindented_block_is_not_a_move() {
    let before = indoc! {"
        moved one
        moved two
        moved three
        stay one
        stay two
        stay three
        stay four
        stay five
    "};
    let after = indoc! {"
        stay one
        stay two
        stay three
        stay four
        stay five
            moved one
                moved two
            moved three
    "};

    let expected = indoc! {"
        [-moved one
        moved two
        moved three
        -]stay one
        stay two
        stay three
        stay four
        stay five
        {+    moved one
                moved two
            moved three
        +}"};

    assert_moves_with(before, after, expected, Options::default());
}

#[test]
fn blank_lines_do_not_break_a_reindented_move() {
    let before = indoc! {"
        moved one
        moved two

        moved three
        moved four
        stay one
        stay two
        stay three
        stay four
        stay five
    "};
    let after = indoc! {"
        stay one
        stay two
        stay three
        stay four
        stay five
            moved one
            moved two

            moved three
            moved four
    "};

    let expected = indoc! {"
        [>moved one
        moved two

        moved three
        moved four
        >]stay one
        stay two
        stay three
        stay four
        stay five
        {<    moved one
            moved two

            moved three
            moved four
        <}"};

    assert_moves_with(before, after, expected, Options::default());
}

#[test]
fn realigned_struct_fields_are_not_a_move_in_exact_mode() {
    let before = indoc! {"
        Name string
        Age int
        Email string
        Phone string
        stay one
        stay two
        stay three
        stay four
        stay five
        stay six
    "};
    let after = indoc! {"
        stay one
        stay two
        stay three
        stay four
        stay five
        stay six
        Name   string
        Age    int
        Email  string
        Phone  string
    "};

    let expected = indoc! {"
        [-Name string
        Age int
        Email string
        Phone string
        -]stay one
        stay two
        stay three
        stay four
        stay five
        stay six
        {+Name   string
        Age    int
        Email  string
        Phone  string
        +}"};

    assert_moves_with(before, after, expected, Options::default());
}

#[test]
fn realigned_struct_fields_are_a_move_when_ignoring_layout() {
    let before = indoc! {"
        Name string
        Age int
        Email string
        Phone string
        stay one
        stay two
        stay three
        stay four
        stay five
        stay six
    "};
    let after = indoc! {"
        stay one
        stay two
        stay three
        stay four
        stay five
        stay six
        Name   string
        Age    int
        Email  string
        Phone  string
    "};

    let expected = indoc! {"
        [>Name string
        Age int
        Email string
        Phone string
        >]stay one
        stay two
        stay three
        stay four
        stay five
        stay six
        {<Name   string
        Age    int
        Email  string
        Phone  string
        <}"};

    assert_moves_with(before, after, expected, OPTIONS_IGNORE_LAYOUT);
}

#[test]
fn unevenly_reindented_block_is_a_move_when_ignoring_layout() {
    let before = indoc! {"
        moved one
        moved two
        moved three
        stay one
        stay two
        stay three
        stay four
        stay five
    "};
    let after = indoc! {"
        stay one
        stay two
        stay three
        stay four
        stay five
            moved one
                moved two
            moved three
    "};

    let expected = indoc! {"
        [>moved one
        moved two
        moved three
        >]stay one
        stay two
        stay three
        stay four
        stay five
        {<    moved one
                moved two
            moved three
        <}"};

    assert_moves_with(before, after, expected, OPTIONS_IGNORE_LAYOUT);
}
