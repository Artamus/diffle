use std::range::Range;

use diffle::{Edit, FileDiff, Token, diff_file};

#[test]
fn words_include_letters_digits_and_underscores() {
    assert_eq!(
        diff_file("retry_count2", "retry_count3"),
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
        diff_file("send(old,  next)", "send(new, next)"),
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
        diff_file("send(café, 你好)", "send(thé, 你好)"),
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
        diff_file("// café\nsend(old)\n", "// café\nsend(new)\n"),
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
        diff_file("call(old);\n", "call(new);\n"),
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
        diff_file("head\ntail\n", "head\nbody\ntail\n"),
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
        diff_file("head\nbody\ntail\n", "head\ntail\n"),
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
        diff_file("alpha beta\n", "alpha\nbeta\n"),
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
        diff_file("head\nold\nmiddle\nend\n", "head\nnew text\nmiddle\nlast\n"),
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

#[test]
fn short_matches_between_changes_are_merged() {
    assert_eq!(
        diff_file("send(old,next);", "send(new,last);"),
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
        diff_file("a, long", "b, replacement"),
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
        diff_file("aaaa...b,c", "xxxx...y,z"),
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

#[test]
fn edits_with_overlapping_context_are_grouped_into_one_hunk() {
    let diff = diff_file(
        "head\nold\nmiddle\nbridge\nspacer\nend\ntail\n",
        "head\nnew\nextra\nmiddle\nbridge\nspacer\nlast\ntail\n",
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
