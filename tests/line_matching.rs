use diffle::{LineDiff, LineEdit, LineRange, Options, Text, Whitespace, match_lines};

mod markup;

#[test]
fn inserted_lines_have_empty_before_ranges() {
    assert_eq!(
        match_lines(
            &Text::new("head\ntail\n"),
            &Text::new("head\nbody\ntail\n"),
            Options::default()
        ),
        LineDiff {
            edits: vec![LineEdit {
                before: LineRange::from(1..1),
                after: LineRange::from(1..2),
            }],
        },
    );
}

#[test]
fn deleted_lines_have_empty_after_ranges() {
    assert_eq!(
        match_lines(
            &Text::new("head\nbody\ntail\n"),
            &Text::new("head\ntail\n"),
            Options::default()
        ),
        LineDiff {
            edits: vec![LineEdit {
                before: LineRange::from(1..2),
                after: LineRange::from(1..1),
            }],
        },
    );
}

mod exact {
    use crate::markup::assert_line_diff;

    use super::*;

    const OPTIONS_EXACT: Options = Options {
        whitespace: Whitespace::Exact,
    };

    #[test]
    fn preserves_layout_only_changes() {
        assert_line_diff(
            "    let value = 1;  \n",
            "\tlet  value = 1;\n",
            "[-    let value = 1;  \n-]{+\tlet  value = 1;\n+}",
            OPTIONS_EXACT,
        )
    }

    #[test]
    fn inserting_a_test_keeps_its_annotation_with_its_function() {
        let before = concat!(
            "#[test]\nfn accepts_valid_input() {\n    accept(42);\n}\n\n",
            "#[test]\nfn rejects_invalid_input() {\n    reject(-1);\n}\n",
        );
        let after = concat!(
            "#[test]\nfn accepts_valid_input() {\n    accept(42);\n}\n\n",
            "#[test]\nfn handles_empty_input() {\n    check_empty();\n}\n\n",
            "#[test]\nfn rejects_invalid_input() {\n    reject(-1);\n}\n",
        );

        let expected = concat!(
            "#[test]\nfn accepts_valid_input() {\n    accept(42);\n}\n\n",
            "{+#[test]\nfn handles_empty_input() {\n    check_empty();\n}\n\n+}",
            "#[test]\nfn rejects_invalid_input() {\n    reject(-1);\n}\n",
        );

        assert_line_diff(before, after, expected, OPTIONS_EXACT);
    }
}

mod ignore_layout {
    use super::*;
    use crate::markup::assert_line_diff;

    const OPTIONS_IGNORE_LAYOUT: diffle::Options = Options {
        whitespace: Whitespace::IgnoreLayout,
    };

    #[test]
    fn matches_fields_realigned_by_a_longer_field() {
        assert_line_diff(
            "type Record struct {\n\tA  int\n\tBB int\n}\n",
            "type Record struct {\n\tA          int\n\tBB         int\n\tLongerName int\n}\n",
            "type Record struct {\n\tA  int\n\tBB int\n{+\tLongerName int\n+}}\n",
            OPTIONS_IGNORE_LAYOUT,
        );
    }

    #[test]
    fn unwraps_a_block_without_editing_its_contents() {
        assert_line_diff(
            "head\nif ready {\n    work();\n    done();\n}\ntail\n",
            "head\nwork();\ndone();\ntail\n",
            "head\n[-if ready {\n-]    work();\n    done();\n[-}\n-]tail\n",
            OPTIONS_IGNORE_LAYOUT,
        );
    }

    #[test]
    fn ignores_indentation() {
        let diff = match_lines(
            &Text::new("    work();\n"),
            &Text::new("\twork();\n"),
            OPTIONS_IGNORE_LAYOUT,
        );

        assert!(diff.edits.is_empty());
    }

    #[test]
    fn ignores_trailing_whitespace() {
        let diff = match_lines(
            &Text::new("work(); \t \n"),
            &Text::new("work();\n"),
            OPTIONS_IGNORE_LAYOUT,
        );

        assert!(diff.edits.is_empty());
    }

    #[test]
    fn collapses_internal_ascii_whitespace_runs() {
        let diff = match_lines(
            &Text::new("let \t value   =\t1;\n"),
            &Text::new("let value = 1;\n"),
            OPTIONS_IGNORE_LAYOUT,
        );

        assert!(diff.edits.is_empty());
    }

    #[test]
    fn preserves_word_boundaries() {
        assert_line_diff("a b\n", "ab\n", "[-a b\n-]{+ab\n+}", OPTIONS_IGNORE_LAYOUT);
    }

    #[test]
    fn preserves_non_ascii_whitespace() {
        assert_line_diff(
            "\u{00a0}work();\n",
            "work();\n",
            "[-\u{a0}work();\n-]{+work();\n+}",
            OPTIONS_IGNORE_LAYOUT,
        );
    }

    #[test]
    fn matches_layout_changes_in_crlf_lines() {
        let diff = match_lines(
            &Text::new("head\r\n    work();  \r\n"),
            &Text::new("head\r\n\twork();\r\n"),
            OPTIONS_IGNORE_LAYOUT,
        );

        assert!(diff.edits.is_empty());
    }

    #[test]
    fn preserves_line_ending_changes() {
        assert_line_diff(
            "work();\r\n",
            "work();\n",
            "[-work();\r\n-]{+work();\n+}",
            OPTIONS_IGNORE_LAYOUT,
        );
    }

    #[test]
    fn matches_layout_changes_on_an_unterminated_last_line() {
        let diff = match_lines(
            &Text::new("head\n    work();  "),
            &Text::new("head\n\twork();"),
            OPTIONS_IGNORE_LAYOUT,
        );

        assert!(diff.edits.is_empty());
    }

    #[test]
    fn preserves_a_missing_final_newline() {
        assert_line_diff(
            "work();\n",
            "work();",
            "[-work();\n-]{+work();+}",
            OPTIONS_IGNORE_LAYOUT,
        );
    }

    #[test]
    fn inserting_a_test_keeps_its_annotation_with_its_function() {
        let before = concat!(
            "#[test]\nfn accepts_valid_input() {\n    accept(42);\n}\n\n",
            "#[test]\nfn rejects_invalid_input() {\n    reject(-1);\n}\n",
        );
        let after = concat!(
            "#[test]\nfn accepts_valid_input() {\n    accept(42);\n}\n\n",
            "#[test]\nfn handles_empty_input() {\n    check_empty();\n}\n\n",
            "#[test]\nfn rejects_invalid_input() {\n    reject(-1);\n}\n",
        );

        let expected = concat!(
            "#[test]\nfn accepts_valid_input() {\n    accept(42);\n}\n\n",
            "{+#[test]\nfn handles_empty_input() {\n    check_empty();\n}\n\n+}",
            "#[test]\nfn rejects_invalid_input() {\n    reject(-1);\n}\n",
        );

        assert_line_diff(before, after, expected, OPTIONS_IGNORE_LAYOUT);
    }
}

mod weak_anchors {
    use super::*;
    use crate::markup::assert_line_diff;

    #[test]
    fn dissolves_a_closing_brace_between_two_replacements() {
        assert_line_diff(
            "let alpha = old_alpha();\n}\nlet bravo = old_bravo();\n",
            "let alpha = new_alpha();\n}\nlet bravo = new_bravo();\n",
            concat!(
                "[-let alpha = old_alpha();\n}\nlet bravo = old_bravo();\n-]",
                "{+let alpha = new_alpha();\n}\nlet bravo = new_bravo();\n+}",
            ),
            Options::default(),
        )
    }
}
