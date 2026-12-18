use diffle::{Annotation, FilePair, Options, match_lines, reanchor_annotations};
use indoc::indoc;
use proptest::prelude::*;

mod line {
    use diffle::Annotation::Line;

    use super::*;

    #[test]
    fn unchanged_text_preserves_annotation_lines_and_duplicates() {
        let file = FilePair::new("head\nbody\ntail\n", "head\nbody\ntail\n");
        let annotations = vec![0, 1, 1, 2]
            .into_iter()
            .map(Annotation::Line)
            .collect::<Vec<Annotation>>();

        let line_diff = match_lines(&file, Options::default());
        let after_annotations = reanchor_annotations(&file, &annotations, &line_diff);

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
        let file = FilePair::new("head\ntail\n", "head\nbody\ntail\n");
        let annotations = vec![0, 1]
            .into_iter()
            .map(Annotation::Line)
            .collect::<Vec<Annotation>>();

        let line_diff = match_lines(&file, Options::default());
        let after_annotations = reanchor_annotations(&file, &annotations, &line_diff);

        assert_eq!(
            after_annotations,
            vec![Some(Annotation::Line(0)), Some(Annotation::Line(2))]
        );
    }

    #[test]
    fn deleted_lines_leave_annotations_unmapped_and_shift_following_ones() {
        let file = FilePair::new("head\nbody\ntail\n", "head\ntail\n");
        let annotations = vec![0, 1, 2]
            .into_iter()
            .map(Annotation::Line)
            .collect::<Vec<Annotation>>();

        let line_diff = match_lines(&file, Options::default());
        let after_annotations = reanchor_annotations(&file, &annotations, &line_diff);

        assert_eq!(
            after_annotations,
            vec![Some(Annotation::Line(0)), None, Some(Annotation::Line(1))]
        );
    }

    #[test]
    fn annotations_follow_matching_content_within_replacements() {
        let before = indoc! {"
            head
            send_request(url, timeout);
            record_latency(elapsed);
            tail
        "};
        let after = indoc! {"
            head
                log_request(url);
                send_request(url, retry_timeout);
                record_latency(elapsed);
            tail
        "};
        let file = FilePair::new(before, after);
        let annotations = vec![1, 2]
            .into_iter()
            .map(Annotation::Line)
            .collect::<Vec<Annotation>>();

        let line_diff = match_lines(&file, Options::default());
        let after_annotations = reanchor_annotations(&file, &annotations, &line_diff);

        assert_eq!(
            after_annotations,
            vec![Some(Annotation::Line(2)), Some(Annotation::Line(3))]
        );
    }

    #[test]
    fn unrelated_replacements_leave_annotations_unmapped() {
        let before = indoc! {"
            head
            func TestEditorlessCommentAttributedToRepo(t *testing.T)
            old_b
            tail
        "};
        let after = indoc! {"
            head
            func TestCreatedNotificationUsesEventTime(t *testing.T)
            tail
        "};
        let file = FilePair::new(before, after);
        let annotations = vec![0, 1, 2, 3]
            .into_iter()
            .map(Annotation::Line)
            .collect::<Vec<Annotation>>();

        let line_diff = match_lines(&file, Options::default());
        let after_annotations = reanchor_annotations(&file, &annotations, &line_diff);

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
        let before = indoc! {"
            head
            send_request(url, timeout);
            tail
        "};
        let after = indoc! {"
            head
            send_request(url, read_timeout);
            send_request(url, write_timeout);
            tail
        "};
        let file = FilePair::new(before, after);
        let annotations = vec![Annotation::Line(1)];

        let line_diff = match_lines(&file, Options::default());
        let after_annotations = reanchor_annotations(&file, &annotations, &line_diff);

        assert_eq!(after_annotations, vec![None,]);
    }

    proptest! {
        #[test]
        fn unchanged_text_preserves_all_annotations(text in "[a-zA-Z0-9 \t\n]{0,200}") {
            let file = FilePair::new(&text, &text);
            let line_diff = match_lines(&file, Options::default());

            let annotations: Vec<_> = (0..file.before.line_count()).map(Annotation::Line).collect();
            let reanchored_annotations = reanchor_annotations(&file, &annotations, &line_diff);

            let expected: Vec<_> = annotations.into_iter().map(Some).collect();
            prop_assert_eq!(reanchored_annotations, expected);
        }

        #[test]
        fn reanchoring_together_matches_reanchoring_individually(before in "[a-c \n]{0,200}", after in "[a-c \n]{0,200}") {
            let file = FilePair::new(&before, &after);
            let line_diff = match_lines(&file, Options::default());

            let annotations: Vec<_> = (0..file.before.line_count()).map(Annotation::Line).collect();
            let reanchored_annotations = reanchor_annotations(&file, &annotations, &line_diff);
            let individually_reanchored_annotations: Vec<_> = annotations.into_iter().flat_map(|annotation| {
                reanchor_annotations(&file, &[annotation], &line_diff)
            }).collect();

            prop_assert_eq!(reanchored_annotations, individually_reanchored_annotations);
        }

        #[test]
        fn reanchored_annotations_are_within_bounds(before in "[a-c \n]{0,200}", after in "[a-c \n]{0,200}") {
            let file = FilePair::new(&before, &after);
            let line_diff = match_lines(&file, Options::default());

            let annotations: Vec<_> = (0..file.before.line_count()).map(Annotation::Line).collect();
            let reanchored_annotations = reanchor_annotations(&file, &annotations, &line_diff);
            for reanchored_annotation in reanchored_annotations.into_iter().flatten() {
                let Line(line) = reanchored_annotation else {
                    unreachable!("reanchoring a line annotation should preserve its kind");
                };
                prop_assert!(line < file.after.line_count());
            }
        }
    }
}

mod line_range {
    use diffle::Annotation::LineRange;

    use super::*;

    #[test]
    fn unchanged_text_preserves_annotation_ranges() {
        let unchanged = "head\nbody\ntail\n";
        let unchanged_file = FilePair::new(unchanged, unchanged);
        let annotations = vec![Annotation::LineRange((0..2).into())];

        let line_diff = match_lines(&unchanged_file, Options::default());
        let after_annotations = reanchor_annotations(&unchanged_file, &annotations, &line_diff);

        assert_eq!(
            after_annotations,
            vec![Some(Annotation::LineRange((0..2).into())),]
        );
    }

    #[test]
    fn inserted_lines_inside_annotation_expand_its_range() {
        let file = FilePair::new("head\nbody 1\ntail\n", "head\nbody 1\nbody 2\ntail\n");
        let annotations = vec![Annotation::LineRange((1..3).into())];

        let line_diff = match_lines(&file, Options::default());
        let after_annotations = reanchor_annotations(&file, &annotations, &line_diff);

        assert_eq!(
            after_annotations,
            vec![Some(Annotation::LineRange((1..4).into()))]
        );
    }

    #[test]
    fn ranges_recover_boundaries_from_surviving_lines_in_replacements() {
        let before = indoc! {"
            head
            {
            send_request(url, timeout);
            record_latency(elapsed);
            }
            tail
        "};
        let after = indoc! {"
            head
            with_retry(|| {
                log_request(url);
                send_request(url, retry_timeout);
                record_latency(elapsed);
            });
            tail
        "};
        let file = FilePair::new(before, after);
        let annotations = vec![Annotation::LineRange((1..5).into())];

        let line_diff = match_lines(&file, Options::default());
        let after_annotations = reanchor_annotations(&file, &annotations, &line_diff);

        assert_eq!(
            after_annotations,
            vec![Some(Annotation::LineRange((3..5).into()))]
        );
    }

    #[test]
    fn deleted_lines_shrink_annotation_ranges() {
        let before = indoc! {"
            head
            to be removed 1
            body 1
            body 2
            to be removed 2
            tail
        "};
        let after = indoc! {"
            head
            body 1
            body 2
            tail
        "};
        let file = FilePair::new(before, after);
        let annotations = vec![Annotation::LineRange((1..5).into())];

        let line_diff = match_lines(&file, Options::default());
        let after_annotations = reanchor_annotations(&file, &annotations, &line_diff);

        assert_eq!(
            after_annotations,
            vec![Some(Annotation::LineRange((1..3).into()))]
        );
    }

    #[test]
    fn deleting_all_annotated_lines_leaves_the_range_unmapped() {
        let file = FilePair::new("head\nbody 1\nbody 2\ntail\n", "head\ntail\n");
        let annotations = vec![Annotation::LineRange((1..3).into())];

        let line_diff = match_lines(&file, Options::default());
        let after_annotations = reanchor_annotations(&file, &annotations, &line_diff);

        assert_eq!(after_annotations, vec![None]);
    }

    #[test]
    fn ranges_covering_only_short_replaced_lines_are_left_unmapped() {
        let file = FilePair::new(
            "head\nold_a\nold_b\nold_c\ntail\n",
            "head\nnew_a\nnew_b\ntail\n",
        );
        let annotations = vec![Annotation::LineRange((2..4).into())];

        let line_diff = match_lines(&file, Options::default());
        let after_annotations = reanchor_annotations(&file, &annotations, &line_diff);

        assert_eq!(after_annotations, vec![None]);
    }

    fn all_line_ranges(line_count: u32) -> Vec<Annotation> {
        (0..line_count)
            .flat_map(|start| {
                (start + 1..=line_count).map(move |end| Annotation::LineRange((start..end).into()))
            })
            .collect()
    }

    proptest! {
        #[test]
        fn unchanged_text_preserves_all_annotations(text in "[a-c \n]{0,80}") {
            let file = FilePair::new(&text, &text);
            let line_diff = match_lines(&file, Options::default());

            let annotations = all_line_ranges(file.before.line_count());
            let reanchored_annotations = reanchor_annotations(&file, &annotations, &line_diff);

            let expected: Vec<_> = annotations.into_iter().map(Some).collect();
            prop_assert_eq!(reanchored_annotations, expected);
        }

        #[test]
        fn reanchoring_together_matches_reanchoring_individually(before in "[a-c \n]{0,80}", after in "[a-c \n]{0,80}") {
            let file = FilePair::new(&before, &after);
            let line_diff = match_lines(&file, Options::default());

            let annotations = all_line_ranges(file.before.line_count());
            let reanchored_annotations = reanchor_annotations(&file, &annotations, &line_diff);
            let individually_reanchored_annotations: Vec<_> = annotations.into_iter().flat_map(|annotation| {
                reanchor_annotations(&file, &[annotation], &line_diff)
            }).collect();

            prop_assert_eq!(reanchored_annotations, individually_reanchored_annotations);
        }

        #[test]
        fn reanchored_annotations_are_within_bounds(before in "[a-c \n]{0,80}", after in "[a-c \n]{0,80}") {
            let file = FilePair::new(&before, &after);
            let line_diff = match_lines(&file, Options::default());

            let annotations = all_line_ranges(file.before.line_count());
            let reanchored_annotations = reanchor_annotations(&file, &annotations, &line_diff);
            for reanchored_annotation in reanchored_annotations.into_iter().flatten() {
                let LineRange(range) = reanchored_annotation else {
                    unreachable!("reanchoring a line-range annotation should preserve its kind");
                };
                prop_assert!(range.start < range.end);
                prop_assert!(range.end <= file.after.line_count());
            }
        }
    }
}

mod mixed {
    use std::iter::once;

    use super::*;

    #[test]
    fn overlapping_line_and_range_annotations_reanchor_independently() {
        let before = indoc! {"
            head
            removed
            A
            B
            tail
        "};
        let after = indoc! {"
            head
            A
            B
            tail
        "};
        let file = FilePair::new(before, after);
        let annotations = vec![Annotation::LineRange((1..4).into()), Annotation::Line(1)];

        let line_diff = match_lines(&file, Options::default());
        let after_annotations = reanchor_annotations(&file, &annotations, &line_diff);

        assert_eq!(
            after_annotations,
            vec![Some(Annotation::LineRange((1..3).into())), None]
        );
    }

    fn all_mixed_annotations(line_count: u32) -> Vec<Annotation> {
        (0..line_count)
            .flat_map(|start| {
                let line_annotation = Annotation::Line(start);
                let line_range_annotations = (start + 1..=line_count)
                    .map(move |end| Annotation::LineRange((start..end).into()));
                once(line_annotation).chain(line_range_annotations)
            })
            .collect()
    }

    proptest! {
        #[test]
        fn reanchoring_together_matches_reanchoring_individually(before in "[a-c \n]{0,80}", after in "[a-c \n]{0,80}") {
            let file = FilePair::new(&before, &after);
            let line_diff = match_lines(&file, Options::default());
            let annotations = all_mixed_annotations(file.before.line_count());

            let reanchored_annotations = reanchor_annotations(&file, &annotations, &line_diff);
            let individually_reanchored_annotations: Vec<_> = annotations.into_iter().flat_map(|annotation| {
                reanchor_annotations(&file, &[annotation], &line_diff)
            }).collect();

            prop_assert_eq!(reanchored_annotations, individually_reanchored_annotations);
        }
    }
}
