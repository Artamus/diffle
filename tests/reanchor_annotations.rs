use diffle::{Annotation, Options, Text, match_lines, reanchor_annotations};
use indoc::indoc;

mod line {
    use super::*;

    #[test]
    fn unchanged_text_preserves_annotation_lines_and_duplicates() {
        let before = Text::new("head\nbody\ntail\n");
        let after = Text::new("head\nbody\ntail\n");
        let annotations = vec![0, 1, 1, 2]
            .into_iter()
            .map(Annotation::Line)
            .collect::<Vec<Annotation>>();

        let line_diff = match_lines(&before, &after, Options::default());
        let after_annotations = reanchor_annotations(&before, &after, &annotations, &line_diff);

        assert_eq!(
            after_annotations,
            vec![
                Some(Annotation::Line(0)),
                Some(Annotation::Line(1)),
                Some(Annotation::Line(1)),
                Some(Annotation::Line(2)),
            ]
        );
    }

    #[test]
    fn inserted_lines_shift_annotations_at_the_insertion_point() {
        let before = Text::new("head\ntail\n");
        let after = Text::new("head\nbody\ntail\n");
        let annotations = vec![0, 1]
            .into_iter()
            .map(Annotation::Line)
            .collect::<Vec<Annotation>>();

        let line_diff = match_lines(&before, &after, Options::default());
        let after_annotations = reanchor_annotations(&before, &after, &annotations, &line_diff);

        assert_eq!(
            after_annotations,
            vec![Some(Annotation::Line(0)), Some(Annotation::Line(2))]
        );
    }

    #[test]
    fn deleted_lines_leave_annotations_unmapped_and_shift_following_ones() {
        let before = Text::new("head\nbody\ntail\n");
        let after = Text::new("head\ntail\n");
        let annotations = vec![0, 1, 2]
            .into_iter()
            .map(Annotation::Line)
            .collect::<Vec<Annotation>>();

        let line_diff = match_lines(&before, &after, Options::default());
        let after_annotations = reanchor_annotations(&before, &after, &annotations, &line_diff);

        assert_eq!(
            after_annotations,
            vec![Some(Annotation::Line(0)), None, Some(Annotation::Line(1))]
        );
    }

    #[test]
    fn annotations_follow_matching_content_within_replacements() {
        let before = Text::new(indoc! {"
            head
            send_request(url, timeout);
            record_latency(elapsed);
            tail
        "});
        let after = Text::new(indoc! {"
            head
                log_request(url);
                send_request(url, retry_timeout);
                record_latency(elapsed);
            tail
        "});
        let annotations = vec![1, 2]
            .into_iter()
            .map(Annotation::Line)
            .collect::<Vec<Annotation>>();

        let line_diff = match_lines(&before, &after, Options::default());
        let after_annotations = reanchor_annotations(&before, &after, &annotations, &line_diff);

        assert_eq!(
            after_annotations,
            vec![Some(Annotation::Line(2)), Some(Annotation::Line(3))]
        );
    }

    #[test]
    fn unrelated_replacements_leave_annotations_unmapped() {
        let before = Text::new(indoc! {"
            head
            func TestEditorlessCommentAttributedToRepo(t *testing.T)
            old_b
            tail
        "});
        let after = Text::new(indoc! {"
            head
            func TestCreatedNotificationUsesEventTime(t *testing.T)
            tail
        "});
        let annotations = vec![0, 1, 2, 3]
            .into_iter()
            .map(Annotation::Line)
            .collect::<Vec<Annotation>>();

        let line_diff = match_lines(&before, &after, Options::default());
        let after_annotations = reanchor_annotations(&before, &after, &annotations, &line_diff);

        assert_eq!(
            after_annotations,
            vec![
                Some(Annotation::Line(0)),
                None,
                None,
                Some(Annotation::Line(2))
            ]
        );
    }

    #[test]
    fn ambiguous_replacements_leave_annotations_unmapped() {
        let before = Text::new(indoc! {"
            head
            send_request(url, timeout);
            tail
        "});
        let after = Text::new(indoc! {"
            head
            send_request(url, read_timeout);
            send_request(url, write_timeout);
            tail
        "});
        let annotations = vec![Annotation::Line(1)];

        let line_diff = match_lines(&before, &after, Options::default());
        let after_annotations = reanchor_annotations(&before, &after, &annotations, &line_diff);

        assert_eq!(after_annotations, vec![None,]);
    }
}

mod line_range {
    use super::*;

    #[test]
    fn unchanged_text_preserves_annotation_ranges() {
        let unchanged = Text::new("head\nbody\ntail\n");
        let annotations = vec![Annotation::LineRange((0..2).into())];

        let line_diff = match_lines(&unchanged, &unchanged, Options::default());
        let after_annotations =
            reanchor_annotations(&unchanged, &unchanged, &annotations, &line_diff);

        assert_eq!(
            after_annotations,
            vec![Some(Annotation::LineRange((0..2).into())),]
        );
    }

    #[test]
    fn inserted_lines_inside_annotation_expand_its_range() {
        let before = Text::new("head\nbody 1\ntail\n");
        let after = Text::new("head\nbody 1\nbody 2\ntail\n");
        let annotations = vec![Annotation::LineRange((1..3).into())];

        let line_diff = match_lines(&before, &after, Options::default());
        let after_annotations = reanchor_annotations(&before, &after, &annotations, &line_diff);

        assert_eq!(
            after_annotations,
            vec![Some(Annotation::LineRange((1..4).into()))]
        );
    }

    #[test]
    fn ranges_recover_boundaries_from_surviving_lines_in_replacements() {
        let before = Text::new(indoc! {"
            head
            {
            send_request(url, timeout);
            record_latency(elapsed);
            }
            tail
        "});
        let after = Text::new(indoc! {"
            head
            with_retry(|| {
                log_request(url);
                send_request(url, retry_timeout);
                record_latency(elapsed);
            });
            tail
        "});
        let annotations = vec![Annotation::LineRange((1..5).into())];

        let line_diff = match_lines(&before, &after, Options::default());
        let after_annotations = reanchor_annotations(&before, &after, &annotations, &line_diff);

        assert_eq!(
            after_annotations,
            vec![Some(Annotation::LineRange((3..5).into()))]
        );
    }

    #[test]
    fn deleted_lines_shrink_annotation_ranges() {
        let before = Text::new(indoc! {"
            head
            to be removed 1
            body 1
            body 2
            to be removed 2
            tail
        "});
        let after = Text::new(indoc! {"
            head
            body 1
            body 2
            tail
        "});
        let annotations = vec![Annotation::LineRange((1..5).into())];

        let line_diff = match_lines(&before, &after, Options::default());
        let after_annotations = reanchor_annotations(&before, &after, &annotations, &line_diff);

        assert_eq!(
            after_annotations,
            vec![Some(Annotation::LineRange((1..3).into()))]
        );
    }

    #[test]
    fn deleting_all_annotated_lines_leaves_the_range_unmapped() {
        let before = Text::new("head\nbody 1\nbody 2\ntail\n");
        let after = Text::new("head\ntail\n");
        let annotations = vec![Annotation::LineRange((1..3).into())];

        let line_diff = match_lines(&before, &after, Options::default());
        let after_annotations = reanchor_annotations(&before, &after, &annotations, &line_diff);

        assert_eq!(after_annotations, vec![None]);
    }

    #[test]
    fn ranges_covering_only_short_replaced_lines_are_left_unmapped() {
        let before = Text::new("head\nold_a\nold_b\nold_c\ntail\n");
        let after = Text::new("head\nnew_a\nnew_b\ntail\n");
        let annotations = vec![Annotation::LineRange((2..4).into())];

        let line_diff = match_lines(&before, &after, Options::default());
        let after_annotations = reanchor_annotations(&before, &after, &annotations, &line_diff);

        assert_eq!(after_annotations, vec![None]);
    }
}
mod mixed {
    use super::*;

    #[test]
    fn overlapping_line_and_range_annotations_reanchor_independently() {
        let before = Text::new(indoc! {"
            head
            removed
            A
            B
            tail
        "});
        let after = Text::new(indoc! {"
            head
            A
            B
            tail
        "});
        let annotations = vec![Annotation::LineRange((1..4).into()), Annotation::Line(1)];

        let line_diff = match_lines(&before, &after, Options::default());
        let after_annotations = reanchor_annotations(&before, &after, &annotations, &line_diff);

        assert_eq!(
            after_annotations,
            vec![Some(Annotation::LineRange((1..3).into())), None]
        );
    }
}
