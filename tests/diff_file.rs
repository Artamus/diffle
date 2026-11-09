mod markup;
use diffle::{ByteRange, Edit, FileDiff, LineRange, Options, Token, Whitespace, diff_file};

const OPTIONS_IGNORE_LAYOUT: diffle::Options = Options {
    whitespace: Whitespace::IgnoreLayout,
};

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
