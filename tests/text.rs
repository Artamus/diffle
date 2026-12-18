use diffle::Text;
use proptest::prelude::*;

#[test]
fn crlf_lines_count_once_each() {
    let text = Text::new("head\r\nwork();\r\n");

    assert_eq!(text.line_count(), 2);
}

#[test]
fn unterminated_last_line_counts_as_a_line() {
    let text = Text::new("head\nwork();");

    assert_eq!(text.line_count(), 2);
}

#[test]
fn final_newline_does_not_add_a_line() {
    let text = Text::new("head\n");

    assert_eq!(text.line_count(), 1);
}

#[test]
fn empty_text_has_no_lines() {
    let text = Text::new("");

    assert_eq!(text.line_count(), 0);
}

#[test]
fn lines_keep_their_terminators() {
    let text = Text::new("head\r\nwork();");

    assert_eq!(text.line(0), "head\r\n");
    assert_eq!(text.line(1), "work();");
}

proptest! {
    // Compare with the stdlib as an independent reference for lines.
    #[test]
    fn lines_match_split_inclusive(input in "(?s).*") {
        let text = Text::new(&input);
        let expected: Vec<&str> = input.split_inclusive('\n').collect();

        let actual: Vec<&str> = (0..text.line_count()).map(|i| text.line(i)).collect();

        prop_assert_eq!(actual, expected);
    }
}
