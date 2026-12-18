use core::slice;
use indoc::indoc;

use diffle::{
    Annotation, FileAnnotation, Options, detect_moves, match_lines, reanchor_annotations_with_moves,
};

mod line {
    use diffle::FilePair;

    use super::*;

    #[test]
    fn annotations_follow_lines_moved_within_a_file() {
        let before = indoc! {"
            kept line 1
            kept line 2
            kept line 3
            kept line 4
            moved line 1
            moved line 2
            moved line 3
            kept line 5
            kept line 6
            kept line 7
            kept line 8
        "};
        let after = indoc! {"
            kept line 1
            kept line 2
            kept line 3
            kept line 4
            kept line 5
            kept line 6
            kept line 7
            kept line 8
            moved line 1
            moved line 2
            moved line 3
        "};
        let file = FilePair::new(before, after);
        let annotations = vec![Annotation::Line(5)];

        let line_diff = match_lines(&file, Options::default());
        let moves = detect_moves(
            std::slice::from_ref(&file),
            slice::from_ref(&line_diff),
            &[],
            Options::default(),
        );
        let after_annotations =
            reanchor_annotations_with_moves(&file, &annotations, &line_diff, &moves, 0);

        assert_eq!(
            after_annotations,
            vec![Some(FileAnnotation {
                file_idx: 0,
                annotation: Annotation::Line(9)
            })]
        );
    }

    #[test]
    fn annotations_follow_lines_moved_to_another_file() {
        let files = [
            FilePair::new(
                indoc! {"
                a kept line 1
                a kept line 2
                a kept line 3
                a kept line 4
                moved from a 1
                moved from a 2
                moved from a 3
            "},
                indoc! {"
                a kept line 1
                a kept line 2
                a kept line 3
                a kept line 4
            "},
            ),
            FilePair::new(
                indoc! {"
                b kept line 1
                b kept line 2

            "},
                indoc! {"
                b kept line 1
                b kept line 2
                moved from a 1
                moved from a 2
                moved from a 3
            "},
            ),
        ];
        let annotations = vec![Annotation::Line(5)];

        let line_diffs = [
            match_lines(&files[0], Options::default()),
            match_lines(&files[1], Options::default()),
        ];
        let moves = detect_moves(&files, &line_diffs, &[], Options::default());
        let after_annotations =
            reanchor_annotations_with_moves(&files[0], &annotations, &line_diffs[0], &moves, 0);

        assert_eq!(
            after_annotations,
            vec![Some(FileAnnotation {
                file_idx: 1,
                annotation: Annotation::Line(3)
            })]
        );
    }
}

mod line_range {

    use diffle::FilePair;

    use super::*;

    #[test]
    fn ranges_inside_moved_blocks_preserve_their_length_and_offset() {
        let before = indoc! {"
            kept line 1
            kept line 2
            kept line 3
            kept line 4
            moved line 1
            moved line 2
            moved line 3
            kept line 5
            kept line 6
            kept line 7
            kept line 8
        "};
        let after = indoc! {"
            kept line 1
            kept line 2
            kept line 3
            kept line 4
            kept line 5
            kept line 6
            kept line 7
            kept line 8
            moved line 1
            moved line 2
            moved line 3
        "};
        let file = FilePair::new(before, after);
        let annotations = vec![Annotation::LineRange((5..7).into())];

        let line_diff = match_lines(&file, Options::default());
        let moves = detect_moves(
            std::slice::from_ref(&file),
            slice::from_ref(&line_diff),
            &[],
            Options::default(),
        );
        let after_annotations =
            reanchor_annotations_with_moves(&file, &annotations, &line_diff, &moves, 0);

        assert_eq!(
            after_annotations,
            vec![Some(FileAnnotation {
                file_idx: 0,
                annotation: Annotation::LineRange((9..11).into())
            })]
        );
    }

    #[test]
    fn ranges_extending_beyond_moved_blocks_are_truncated_at_the_destination() {
        let file = FilePair::new(
            indoc! {"
            kept line 1
            kept line 2
            kept line 3
            kept line 4
            moved line 1
            moved line 2
            moved line 3
            kept line 5
            kept line 6
            kept line 7
            kept line 8
        "},
            indoc! {"
            kept line 1
            kept line 2
            kept line 3
            kept line 4
            kept line 5
            kept line 6
            kept line 7
            kept line 8
            moved line 1
            moved line 2
            moved line 3
        "},
        );
        let annotations = vec![Annotation::LineRange((6..8).into())];

        let line_diff = match_lines(&file, Options::default());
        let moves = detect_moves(
            std::slice::from_ref(&file),
            slice::from_ref(&line_diff),
            &[],
            Options::default(),
        );
        let after_annotations =
            reanchor_annotations_with_moves(&file, &annotations, &line_diff, &moves, 0);

        assert_eq!(
            after_annotations,
            vec![Some(FileAnnotation {
                file_idx: 0,
                annotation: Annotation::LineRange((10..11).into())
            })]
        );
    }

    #[test]
    fn ranges_starting_before_moved_blocks_stay_behind() {
        let file = FilePair::new(
            indoc! {"
                kept line 1
                kept line 2
                kept line 3
                kept line 4
                moved line 1
                moved line 2
                moved line 3
                kept line 5
                kept line 6
                kept line 7
                kept line 8
            "},
            indoc! {"
                kept line 1
                kept line 2
                kept line 3
                kept line 4
                replacement line
                kept line 5
                kept line 6
                kept line 7
                kept line 8
                moved line 1
                moved line 2
                moved line 3
            "},
        );
        let annotations = vec![Annotation::LineRange((3..5).into())];

        let line_diff = match_lines(&file, Options::default());
        let moves = detect_moves(
            std::slice::from_ref(&file),
            slice::from_ref(&line_diff),
            &[],
            Options::default(),
        );
        let after_annotations =
            reanchor_annotations_with_moves(&file, &annotations, &line_diff, &moves, 0);

        assert_eq!(
            after_annotations,
            vec![Some(FileAnnotation {
                file_idx: 0,
                annotation: Annotation::LineRange((3..4).into())
            })]
        );
    }
}

mod mixed {

    use diffle::FilePair;

    use super::*;

    #[test]
    fn reanchoring_with_an_empty_move_table_matches_regular_reanchoring() {
        let before = indoc! {"
            kept line 1
            kept line 2
            kept line 3
            kept line 4
            moved line 1
            moved line 2
            moved line 3
            kept line 5
            kept line 6
            kept line 7
            kept line 8
        "};
        let after = indoc! {"
            kept line 1
            kept line 2
            kept line 3
            kept line 4
            kept line 5
            kept line 6
            kept line 7
            kept line 8
            moved line 1
            moved line 2
            moved line 3
        "};
        let file = FilePair::new(before, after);
        let annotations = [
            Annotation::LineRange((3..6).into()),
            Annotation::Line(5),
            Annotation::Line(8),
        ];

        let line_diff = match_lines(&file, Options::default());
        let after_annotations =
            reanchor_annotations_with_moves(&file, &annotations, &line_diff, &[], 0);

        assert_eq!(
            after_annotations,
            vec![
                Some(FileAnnotation {
                    file_idx: 0,
                    annotation: Annotation::LineRange((3..4).into())
                }),
                None,
                Some(FileAnnotation {
                    file_idx: 0,
                    annotation: Annotation::Line(5)
                })
            ]
        );
    }

    #[test]
    fn overlapping_moved_and_unmoved_annotations_reanchor_independently_in_input_order() {
        let file = FilePair::new(
            indoc! {"
                kept line 1
                kept line 2
                kept line 3
                kept line 4
                moved line 1
                moved line 2
                moved line 3
                kept line 5
                kept line 6
                kept line 7
                kept line 8
            "},
            indoc! {"
                kept line 1
                kept line 2
                kept line 3
                kept line 4
                kept line 5
                kept line 6
                kept line 7
                kept line 8
                moved line 1
                moved line 2
                moved line 3
            "},
        );
        let annotations = [
            Annotation::LineRange((3..6).into()),
            Annotation::Line(5),
            Annotation::Line(8),
        ];

        let line_diff = match_lines(&file, Options::default());
        let moves = detect_moves(
            std::slice::from_ref(&file),
            slice::from_ref(&line_diff),
            &[],
            Options::default(),
        );
        let after_annotations =
            reanchor_annotations_with_moves(&file, &annotations, &line_diff, &moves, 0);

        assert_eq!(
            after_annotations,
            vec![
                Some(FileAnnotation {
                    file_idx: 0,
                    annotation: Annotation::LineRange((3..4).into())
                }),
                Some(FileAnnotation {
                    file_idx: 0,
                    annotation: Annotation::Line(9)
                }),
                Some(FileAnnotation {
                    file_idx: 0,
                    annotation: Annotation::Line(5)
                })
            ]
        );
    }
}
