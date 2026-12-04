use diffle::{Annotation, Options, Text, match_lines, reanchor_annotations};

mod line {
    use super::*;

    #[test]
    fn unchanged_text_preserves_annotation_lines_and_duplicates() {
        let before = Text::new("head\nbody\ntail\n");
        let after = Text::new("head\nbody\ntail\n");
        let annotations = vec![0, 1, 1, 2]
            .into_iter()
            .map(|l| Annotation::Line(l))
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
            .map(|l| Annotation::Line(l))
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
            .map(|l| Annotation::Line(l))
            .collect::<Vec<Annotation>>();

        let line_diff = match_lines(&before, &after, Options::default());
        let after_annotations = reanchor_annotations(&before, &after, &annotations, &line_diff);

        assert_eq!(
            after_annotations,
            vec![Some(Annotation::Line(0)), None, Some(Annotation::Line(1))]
        );
    }

    #[test]
    fn shrinking_replacements_map_annotations_by_offset_and_leave_surplus_unmapped() {
        let before = Text::new("head\nold_a\nold_b\ntail\n");
        let after = Text::new("head\nnew\ntail\n");
        let annotations = vec![0, 1, 2, 3]
            .into_iter()
            .map(|l| Annotation::Line(l))
            .collect::<Vec<Annotation>>();

        let line_diff = match_lines(&before, &after, Options::default());
        let after_annotations = reanchor_annotations(&before, &after, &annotations, &line_diff);

        assert_eq!(
            after_annotations,
            vec![
                Some(Annotation::Line(0)),
                Some(Annotation::Line(1)),
                None,
                Some(Annotation::Line(2))
            ]
        );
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
    fn deleted_lines_shrink_annotation_ranges() {
        let before = Text::new("head\nbody 1\nbody 2\ntail\n");
        let after = Text::new("head\nbody 1\ntail\n");
        let annotations = vec![Annotation::LineRange((1..3).into())];

        let line_diff = match_lines(&before, &after, Options::default());
        let after_annotations = reanchor_annotations(&before, &after, &annotations, &line_diff);

        assert_eq!(
            after_annotations,
            vec![Some(Annotation::LineRange((1..2).into()))]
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
    fn shorter_replacements_truncate_annotation_ranges() {
        let before = Text::new("head\nold_a\nold_b\nold_c\ntail\n");
        let after = Text::new("head\nnew_a\nnew_b\ntail\n");
        let annotations = vec![Annotation::LineRange((2..4).into())];

        let line_diff = match_lines(&before, &after, Options::default());
        let after_annotations = reanchor_annotations(&before, &after, &annotations, &line_diff);

        assert_eq!(
            after_annotations,
            vec![Some(Annotation::LineRange((2..3).into()))]
        );
    }
}
mod mixed {
    use super::*;

    #[test]
    fn overlapping_line_and_range_annotations_reanchor_independently() {
        let before = Text::new("head\nA\nremoved\nB\ntail\n");
        let after = Text::new("head\nA\nB\ntail\n");
        let annotations = vec![Annotation::LineRange((1..4).into()), Annotation::Line(1)];

        let line_diff = match_lines(&before, &after, Options::default());
        let after_annotations = reanchor_annotations(&before, &after, &annotations, &line_diff);

        assert_eq!(
            after_annotations,
            vec![
                Some(Annotation::LineRange((1..3).into())),
                Some(Annotation::Line(1))
            ]
        );
    }
}
