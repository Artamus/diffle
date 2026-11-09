use std::range::Range;

mod markup;
use diffle::{Edit, FileDiff, Options, Token, Whitespace, diff_file};

mod word_refinement {
    use diffle::{ByteRange, LineRange};

    use crate::markup::assert_word_diff;

    use super::*;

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
    fn inserted_lines_have_empty_before_ranges() {
        assert_eq!(
            diff_file("head\ntail\n", "head\nbody\ntail\n", Options::default()),
            FileDiff {
                before_line_count: 2,
                after_line_count: 3,
                edits: vec![Edit {
                    before: LineRange::from(1..1),
                    after: LineRange::from(1..2),
                    tokens: vec![Token::Novel {
                        before: ByteRange::from(5..5),
                        after: ByteRange::from(5..10),
                    }],
                }],
            },
        );
    }

    #[test]
    fn deleted_lines_have_empty_after_ranges() {
        assert_eq!(
            diff_file("head\nbody\ntail\n", "head\ntail\n", Options::default()),
            FileDiff {
                before_line_count: 3,
                after_line_count: 2,
                edits: vec![Edit {
                    before: LineRange::from(1..2),
                    after: LineRange::from(1..1),
                    tokens: vec![Token::Novel {
                        before: ByteRange::from(5..10),
                        after: ByteRange::from(5..5),
                    }],
                }],
            },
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
}

mod chaff_cleanup {
    use crate::markup::assert_word_diff;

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

mod hunks {
    use diffle::LineRange;

    use super::*;

    #[test]
    fn edits_with_overlapping_context_are_grouped_into_one_hunk() {
        let diff = diff_file(
            "head\nold\nmiddle\nbridge\nspacer\nend\ntail\n",
            "head\nnew\nextra\nmiddle\nbridge\nspacer\nlast\ntail\n",
            Options::default(),
        );

        let hunks = diff.hunks(2);

        assert_eq!(hunks.len(), 1);
        assert_eq!(hunks[0].before, LineRange::from(0..7));
        assert_eq!(hunks[0].after, LineRange::from(0..8));
        assert_eq!(hunks[0].edits, Range::from(0..2));
    }

    #[test]
    fn edits_with_separated_context_produce_two_hunks() {
        let diff = diff_file(
            "head\nold\nmiddle\nbridge\nspacer\nend\ntail\n",
            "head\nnew\nextra\nmiddle\nbridge\nspacer\nlast\ntail\n",
            Options::default(),
        );

        let hunks = diff.hunks(1);

        assert_eq!(hunks.len(), 2);
        assert_eq!(hunks[0].before, LineRange::from(0..3));
        assert_eq!(hunks[0].after, LineRange::from(0..4));
        assert_eq!(hunks[0].edits, Range::from(0..1));
        assert_eq!(hunks[1].before, LineRange::from(4..7));
        assert_eq!(hunks[1].after, LineRange::from(5..8));
        assert_eq!(hunks[1].edits, Range::from(1..2));
    }
}

mod whitespace {
    use crate::markup::assert_word_diff_with;

    use super::*;

    mod exact {
        use super::*;

        #[test]
        fn preserves_layout_only_changes() {
            assert_word_diff_with(
                "    let value = 1;  \n",
                "\tlet  value = 1;\n",
                "[-    -]{+\t+}let {+ +}value = 1;[-  -]\n",
                Options {
                    whitespace: Whitespace::Exact,
                },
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

            assert_word_diff_with(
                before,
                after,
                expected,
                Options {
                    whitespace: Whitespace::Exact,
                },
            );
        }
    }

    mod ignore_layout {
        use diffle::{ByteRange, LineRange};

        use super::*;

        const OPTIONS_IGNORE_LAYOUT: diffle::Options = Options {
            whitespace: Whitespace::IgnoreLayout,
        };

        #[test]
        fn matches_fields_realigned_by_a_longer_field() {
            let diff = diff_file(
                "type Record struct {\n\tA  int\n\tBB int\n}\n",
                "type Record struct {\n\tA          int\n\tBB         int\n\tLongerName int\n}\n",
                OPTIONS_IGNORE_LAYOUT,
            );

            assert_eq!(diff.edits.len(), 1);
            assert_eq!(diff.edits[0].before, LineRange::from(3..3));
            assert_eq!(diff.edits[0].after, LineRange::from(3..4));
        }

        #[test]
        fn unwraps_a_block_without_editing_its_contents() {
            let diff = diff_file(
                "head\nif ready {\n    work();\n    done();\n}\ntail\n",
                "head\nwork();\ndone();\ntail\n",
                OPTIONS_IGNORE_LAYOUT,
            );

            assert_eq!(diff.edits.len(), 2);
            assert_eq!(diff.edits[0].before, LineRange::from(1..2));
            assert_eq!(diff.edits[0].after, LineRange::from(1..1));
            assert_eq!(diff.edits[1].before, LineRange::from(4..5));
            assert_eq!(diff.edits[1].after, LineRange::from(3..3));
        }

        #[test]
        fn keeps_line_ranges_and_token_offsets_in_the_original_text() {
            assert_eq!(
                diff_file(
                    "// café\n    keep();  \n    send(old);\n",
                    "// café\n\tkeep();\n    send(new);\n",
                    OPTIONS_IGNORE_LAYOUT
                ),
                FileDiff {
                    before_line_count: 3,
                    after_line_count: 3,
                    edits: vec![Edit {
                        before: LineRange::from(2..3),
                        after: LineRange::from(2..3),
                        tokens: vec![
                            Token::Unchanged {
                                before: ByteRange::from(23..32), // indentation and send(
                                after: ByteRange::from(18..27),
                            },
                            Token::Novel {
                                before: ByteRange::from(32..35), // old
                                after: ByteRange::from(27..30),  // new
                            },
                            Token::Unchanged {
                                before: ByteRange::from(35..38), // ); and newline
                                after: ByteRange::from(30..33),
                            },
                        ],
                    }],
                },
            );
        }

        #[test]
        fn ignores_indentation() {
            let diff = diff_file("    work();\n", "\twork();\n", OPTIONS_IGNORE_LAYOUT);

            assert!(diff.edits.is_empty());
        }

        #[test]
        fn ignores_trailing_whitespace() {
            let diff = diff_file("work(); \t \n", "work();\n", OPTIONS_IGNORE_LAYOUT);

            assert!(diff.edits.is_empty());
        }

        #[test]
        fn collapses_internal_ascii_whitespace_runs() {
            let diff = diff_file(
                "let \t value   =\t1;\n",
                "let value = 1;\n",
                OPTIONS_IGNORE_LAYOUT,
            );

            assert!(diff.edits.is_empty());
        }

        #[test]
        fn preserves_word_boundaries() {
            assert_word_diff_with("a b\n", "ab\n", "[-a b-]{+ab+}\n", OPTIONS_IGNORE_LAYOUT);
        }

        #[test]
        fn preserves_non_ascii_whitespace() {
            assert_word_diff_with(
                "\u{00a0}work();\n",
                "work();\n",
                "[-\u{a0}work-]{+work+}();\n",
                OPTIONS_IGNORE_LAYOUT,
            );
        }

        #[test]
        fn matches_layout_changes_in_crlf_lines() {
            let diff = diff_file(
                "head\r\n    work();  \r\n",
                "head\r\n\twork();\r\n",
                OPTIONS_IGNORE_LAYOUT,
            );

            assert_eq!(diff.before_line_count, 2);
            assert_eq!(diff.after_line_count, 2);
            assert!(diff.edits.is_empty());
        }

        #[test]
        fn preserves_line_ending_changes() {
            assert_word_diff_with(
                "work();\r\n",
                "work();\n",
                "work();[-\r-]\n",
                OPTIONS_IGNORE_LAYOUT,
            );
        }

        #[test]
        fn matches_layout_changes_on_an_unterminated_last_line() {
            let diff = diff_file(
                "head\n    work();  ",
                "head\n\twork();",
                OPTIONS_IGNORE_LAYOUT,
            );

            assert_eq!(diff.before_line_count, 2);
            assert_eq!(diff.after_line_count, 2);
            assert!(diff.edits.is_empty());
        }

        #[test]
        fn preserves_a_missing_final_newline() {
            assert_word_diff_with(
                "work();\n",
                "work();",
                "work();[-\n-]",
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

            assert_word_diff_with(before, after, expected, OPTIONS_IGNORE_LAYOUT);
        }
    }
}
