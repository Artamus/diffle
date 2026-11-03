use std::range::Range;

use diffle::{Edit, FileDiff, Options, Token, Whitespace, diff_file};

mod word_refinement {
    use super::*;

    #[test]
    fn words_include_letters_digits_and_underscores() {
        assert_eq!(
            diff_file("retry_count2", "retry_count3", Options::default()),
            FileDiff {
                before_lines: 1,
                after_lines: 1,
                edits: vec![Edit {
                    before: Range::from(0..1),
                    after: Range::from(0..1),
                    tokens: vec![Token::Novel {
                        before: Range::from(0..12),
                        after: Range::from(0..12),
                    }],
                }],
            },
        );
    }

    #[test]
    fn changing_a_word_and_removing_a_space_preserves_surrounding_punctuation() {
        assert_eq!(
            diff_file("send(old,  next)", "send(new, next)", Options::default()),
            FileDiff {
                before_lines: 1,
                after_lines: 1,
                edits: vec![Edit {
                    before: Range::from(0..1),
                    after: Range::from(0..1),
                    tokens: vec![
                        Token::Unchanged {
                            before: Range::from(0..5),
                            after: Range::from(0..5),
                        },
                        Token::Novel {
                            before: Range::from(5..8),
                            after: Range::from(5..8)
                        },
                        Token::Unchanged {
                            before: Range::from(8..10),
                            after: Range::from(8..10)
                        },
                        Token::Novel {
                            before: Range::from(10..11),
                            after: Range::from(10..10)
                        },
                        Token::Unchanged {
                            before: Range::from(11..16),
                            after: Range::from(10..15)
                        }
                    ]
                }]
            },
        );
    }

    #[test]
    fn tokenizing_unicode_preserves_text_and_utf8_boundaries() {
        assert_eq!(
            diff_file("send(café, 你好)", "send(thé, 你好)", Options::default()),
            FileDiff {
                before_lines: 1,
                after_lines: 1,
                edits: vec![Edit {
                    before: Range::from(0..1),
                    after: Range::from(0..1),
                    tokens: vec![
                        Token::Unchanged {
                            before: Range::from(0..5),
                            after: Range::from(0..5)
                        },
                        Token::Novel {
                            before: Range::from(5..10),
                            after: Range::from(5..9)
                        },
                        Token::Unchanged {
                            before: Range::from(10..19),
                            after: Range::from(9..18)
                        },
                    ],
                }],
            },
        );
    }

    #[test]
    fn word_changes_use_byte_offsets_in_the_original_inputs() {
        assert_eq!(
            diff_file(
                "// café\nsend(old)\n",
                "// café\nsend(new)\n",
                Options::default()
            ),
            FileDiff {
                before_lines: 2,
                after_lines: 2,
                edits: vec![Edit {
                    before: Range::from(1..2),
                    after: Range::from(1..2),
                    tokens: vec![
                        Token::Unchanged {
                            before: Range::from(9..14),
                            after: Range::from(9..14)
                        },
                        Token::Novel {
                            before: Range::from(14..17),
                            after: Range::from(14..17)
                        },
                        Token::Unchanged {
                            before: Range::from(17..19),
                            after: Range::from(17..19)
                        },
                    ],
                }],
            },
        );
    }

    #[test]
    fn unchanged_text_before_and_after_a_changed_word_is_preserved() {
        assert_eq!(
            diff_file("call(old);\n", "call(new);\n", Options::default()),
            FileDiff {
                before_lines: 1,
                after_lines: 1,
                edits: vec![Edit {
                    before: Range::from(0..1),
                    after: Range::from(0..1),
                    tokens: vec![
                        Token::Unchanged {
                            before: Range::from(0..5),
                            after: Range::from(0..5)
                        },
                        Token::Novel {
                            before: Range::from(5..8),
                            after: Range::from(5..8)
                        },
                        Token::Unchanged {
                            before: Range::from(8..11),
                            after: Range::from(8..11)
                        },
                    ],
                }],
            },
        );
    }

    #[test]
    fn inserted_lines_have_empty_before_ranges() {
        assert_eq!(
            diff_file("head\ntail\n", "head\nbody\ntail\n", Options::default()),
            FileDiff {
                before_lines: 2,
                after_lines: 3,
                edits: vec![Edit {
                    before: Range::from(1..1),
                    after: Range::from(1..2),
                    tokens: vec![Token::Novel {
                        before: Range::from(5..5),
                        after: Range::from(5..10),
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
                before_lines: 3,
                after_lines: 2,
                edits: vec![Edit {
                    before: Range::from(1..2),
                    after: Range::from(1..1),
                    tokens: vec![Token::Novel {
                        before: Range::from(5..10),
                        after: Range::from(5..5),
                    }],
                }],
            },
        );
    }

    #[test]
    fn words_can_match_across_line_breaks() {
        assert_eq!(
            diff_file("alpha beta\n", "alpha\nbeta\n", Options::default()),
            FileDiff {
                before_lines: 1,
                after_lines: 2,
                edits: vec![Edit {
                    before: Range::from(0..1),
                    after: Range::from(0..2),
                    tokens: vec![
                        Token::Unchanged {
                            before: Range::from(0..5),
                            after: Range::from(0..5)
                        },
                        Token::Novel {
                            before: Range::from(5..6),
                            after: Range::from(5..6)
                        },
                        Token::Unchanged {
                            before: Range::from(6..11),
                            after: Range::from(6..11)
                        },
                    ],
                }],
            },
        );
    }

    #[test]
    fn word_changes_in_separate_edits_use_their_own_file_offsets() {
        assert_eq!(
            diff_file(
                "head\nold\nmiddle\nend\n",
                "head\nnew text\nmiddle\nlast\n",
                Options::default()
            ),
            FileDiff {
                before_lines: 4,
                after_lines: 4,
                edits: vec![
                    Edit {
                        before: Range::from(1..2),
                        after: Range::from(1..2),
                        tokens: vec![
                            Token::Novel {
                                before: Range::from(5..8), // old
                                after: Range::from(5..13), // new text
                            },
                            Token::Unchanged {
                                before: Range::from(8..9), // newline
                                after: Range::from(13..14),
                            },
                        ],
                    },
                    Edit {
                        before: Range::from(3..4),
                        after: Range::from(3..4),
                        tokens: vec![
                            Token::Novel {
                                before: Range::from(16..19), // end
                                after: Range::from(21..25),  // last
                            },
                            Token::Unchanged {
                                before: Range::from(19..20), // newline
                                after: Range::from(25..26),
                            },
                        ],
                    },
                ],
            },
        );
    }

    #[test]
    fn unchanged_spans_after_different_length_words_use_correct_byte_offsets() {
        assert_eq!(
            diff_file(
                "send(café, destination, old);\n",
                "send(thé, destination, new);\n",
                Options::default()
            ),
            FileDiff {
                before_lines: 1,
                after_lines: 1,
                edits: vec![Edit {
                    before: Range::from(0..1),
                    after: Range::from(0..1),
                    tokens: vec![
                        Token::Unchanged {
                            before: Range::from(0..5), // send(
                            after: Range::from(0..5),
                        },
                        Token::Novel {
                            before: Range::from(5..10), // café
                            after: Range::from(5..9),   // thé
                        },
                        Token::Unchanged {
                            before: Range::from(10..25), // , destination,
                            after: Range::from(9..24),
                        },
                        Token::Novel {
                            before: Range::from(25..28), // old
                            after: Range::from(24..27),  // new
                        },
                        Token::Unchanged {
                            before: Range::from(28..31), // ); and newline
                            after: Range::from(27..30),
                        },
                    ],
                }],
            },
        );
    }
}

mod chaff_cleanup {
    use super::*;

    #[test]
    fn short_matches_between_changes_are_merged() {
        assert_eq!(
            diff_file("send(old,next);", "send(new,last);", Options::default()),
            FileDiff {
                before_lines: 1,
                after_lines: 1,
                edits: vec![Edit {
                    before: Range::from(0..1),
                    after: Range::from(0..1),
                    tokens: vec![
                        Token::Unchanged {
                            before: Range::from(0..5), // send(
                            after: Range::from(0..5),
                        },
                        Token::Novel {
                            before: Range::from(5..13), // old,next
                            after: Range::from(5..13),  // new,last
                        },
                        Token::Unchanged {
                            before: Range::from(13..15), // );
                            after: Range::from(13..15),
                        },
                    ],
                }],
            },
        );
    }

    #[test]
    fn matches_longer_than_one_neighbor_are_preserved() {
        assert_eq!(
            diff_file("a, long", "b, replacement", Options::default()),
            FileDiff {
                before_lines: 1,
                after_lines: 1,
                edits: vec![Edit {
                    before: Range::from(0..1),
                    after: Range::from(0..1),
                    tokens: vec![
                        Token::Novel {
                            before: Range::from(0..1), // a
                            after: Range::from(0..1),  // b
                        },
                        Token::Unchanged {
                            before: Range::from(1..3), // comma and space
                            after: Range::from(1..3),
                        },
                        Token::Novel {
                            before: Range::from(3..7), // long
                            after: Range::from(3..14), // replacement
                        },
                    ],
                }],
            },
        );
    }

    #[test]
    fn merging_rechecks_earlier_matches_after_a_neighbor_grows() {
        assert_eq!(
            diff_file("aaaa...b,c", "xxxx...y,z", Options::default()),
            FileDiff {
                before_lines: 1,
                after_lines: 1,
                edits: vec![Edit {
                    before: Range::from(0..1),
                    after: Range::from(0..1),
                    tokens: vec![Token::Novel {
                        before: Range::from(0..10),
                        after: Range::from(0..10),
                    }],
                }],
            },
        );
    }
}

mod hunks {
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
        assert_eq!(hunks[0].before, Range::from(0..7));
        assert_eq!(hunks[0].after, Range::from(0..8));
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
        assert_eq!(hunks[0].before, Range::from(0..3));
        assert_eq!(hunks[0].after, Range::from(0..4));
        assert_eq!(hunks[0].edits, Range::from(0..1));
        assert_eq!(hunks[1].before, Range::from(4..7));
        assert_eq!(hunks[1].after, Range::from(5..8));
        assert_eq!(hunks[1].edits, Range::from(1..2));
    }
}

mod whitespace {
    use super::*;

    mod exact {
        use super::*;

        #[test]
        fn preserves_layout_only_changes() {
            let diff = diff_file(
                "    let value = 1;  \n",
                "\tlet  value = 1;\n",
                Options {
                    whitespace: Whitespace::Exact,
                },
            );

            assert_eq!(diff.edits.len(), 1);
            assert_eq!(diff.edits[0].before, Range::from(0..1));
            assert_eq!(diff.edits[0].after, Range::from(0..1));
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

            let diff = diff_file(
                before,
                after,
                Options {
                    whitespace: Whitespace::Exact,
                },
            );

            assert_eq!(diff.edits.len(), 1);
            assert_eq!(diff.edits[0].before, Range::from(5..5));
            assert_eq!(diff.edits[0].after, Range::from(5..10));
        }
    }

    mod ignore_layout {
        use super::*;

        #[test]
        fn matches_fields_realigned_by_a_longer_field() {
            let diff = diff_file(
                "type Record struct {\n\tA  int\n\tBB int\n}\n",
                "type Record struct {\n\tA          int\n\tBB         int\n\tLongerName int\n}\n",
                Options {
                    whitespace: Whitespace::IgnoreLayout,
                },
            );

            assert_eq!(diff.edits.len(), 1);
            assert_eq!(diff.edits[0].before, Range::from(3..3));
            assert_eq!(diff.edits[0].after, Range::from(3..4));
        }

        #[test]
        fn unwraps_a_block_without_editing_its_contents() {
            let diff = diff_file(
                "head\nif ready {\n    work();\n    done();\n}\ntail\n",
                "head\nwork();\ndone();\ntail\n",
                Options {
                    whitespace: Whitespace::IgnoreLayout,
                },
            );

            assert_eq!(diff.edits.len(), 2);
            assert_eq!(diff.edits[0].before, Range::from(1..2));
            assert_eq!(diff.edits[0].after, Range::from(1..1));
            assert_eq!(diff.edits[1].before, Range::from(4..5));
            assert_eq!(diff.edits[1].after, Range::from(3..3));
        }

        #[test]
        fn keeps_line_ranges_and_token_offsets_in_the_original_text() {
            assert_eq!(
                diff_file(
                    "// café\n    keep();  \n    send(old);\n",
                    "// café\n\tkeep();\n    send(new);\n",
                    Options {
                        whitespace: Whitespace::IgnoreLayout,
                    },
                ),
                FileDiff {
                    before_lines: 3,
                    after_lines: 3,
                    edits: vec![Edit {
                        before: Range::from(2..3),
                        after: Range::from(2..3),
                        tokens: vec![
                            Token::Unchanged {
                                before: Range::from(23..32), // indentation and send(
                                after: Range::from(18..27),
                            },
                            Token::Novel {
                                before: Range::from(32..35), // old
                                after: Range::from(27..30),  // new
                            },
                            Token::Unchanged {
                                before: Range::from(35..38), // ); and newline
                                after: Range::from(30..33),
                            },
                        ],
                    }],
                },
            );
        }

        #[test]
        fn ignores_indentation() {
            let diff = diff_file(
                "    work();\n",
                "\twork();\n",
                Options {
                    whitespace: Whitespace::IgnoreLayout,
                },
            );

            assert!(diff.edits.is_empty());
        }

        #[test]
        fn ignores_trailing_whitespace() {
            let diff = diff_file(
                "work(); \t \n",
                "work();\n",
                Options {
                    whitespace: Whitespace::IgnoreLayout,
                },
            );

            assert!(diff.edits.is_empty());
        }

        #[test]
        fn collapses_internal_ascii_whitespace_runs() {
            let diff = diff_file(
                "let \t value   =\t1;\n",
                "let value = 1;\n",
                Options {
                    whitespace: Whitespace::IgnoreLayout,
                },
            );

            assert!(diff.edits.is_empty());
        }

        #[test]
        fn preserves_word_boundaries() {
            let diff = diff_file(
                "a b\n",
                "ab\n",
                Options {
                    whitespace: Whitespace::IgnoreLayout,
                },
            );

            assert_eq!(diff.edits.len(), 1);
            assert_eq!(diff.edits[0].before, Range::from(0..1));
            assert_eq!(diff.edits[0].after, Range::from(0..1));
        }

        #[test]
        fn preserves_non_ascii_whitespace() {
            let diff = diff_file(
                "\u{00a0}work();\n",
                "work();\n",
                Options {
                    whitespace: Whitespace::IgnoreLayout,
                },
            );

            assert_eq!(diff.edits.len(), 1);
        }

        #[test]
        fn matches_layout_changes_in_crlf_lines() {
            let diff = diff_file(
                "head\r\n    work();  \r\n",
                "head\r\n\twork();\r\n",
                Options {
                    whitespace: Whitespace::IgnoreLayout,
                },
            );

            assert_eq!(diff.before_lines, 2);
            assert_eq!(diff.after_lines, 2);
            assert!(diff.edits.is_empty());
        }

        #[test]
        fn preserves_line_ending_changes() {
            let diff = diff_file(
                "work();\r\n",
                "work();\n",
                Options {
                    whitespace: Whitespace::IgnoreLayout,
                },
            );

            assert_eq!(diff.edits.len(), 1);
            assert_eq!(diff.edits[0].before, Range::from(0..1));
            assert_eq!(diff.edits[0].after, Range::from(0..1));
        }

        #[test]
        fn matches_layout_changes_on_an_unterminated_last_line() {
            let diff = diff_file(
                "head\n    work();  ",
                "head\n\twork();",
                Options {
                    whitespace: Whitespace::IgnoreLayout,
                },
            );

            assert_eq!(diff.before_lines, 2);
            assert_eq!(diff.after_lines, 2);
            assert!(diff.edits.is_empty());
        }

        #[test]
        fn preserves_a_missing_final_newline() {
            let diff = diff_file(
                "work();\n",
                "work();",
                Options {
                    whitespace: Whitespace::IgnoreLayout,
                },
            );

            assert_eq!(diff.edits.len(), 1);
            assert_eq!(diff.edits[0].before, Range::from(0..1));
            assert_eq!(diff.edits[0].after, Range::from(0..1));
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

            let diff = diff_file(
                before,
                after,
                Options {
                    whitespace: Whitespace::IgnoreLayout,
                },
            );

            assert_eq!(diff.edits.len(), 1);
            assert_eq!(diff.edits[0].before, Range::from(5..5));
            assert_eq!(diff.edits[0].after, Range::from(5..10));
        }
    }
}
