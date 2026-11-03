use std::range::Range;

use imara_diff::{Diff, InternedInput};

#[derive(PartialEq, Debug)]
pub struct FileDiff {
    pub edits: Vec<Edit>,
}

#[derive(PartialEq, Debug)]
pub struct Edit {
    pub before: Range<u32>,
    pub after: Range<u32>,
}

pub fn diff_file(before: &str, after: &str) -> FileDiff {
    let input = InternedInput::new(before, after);

    let mut diff = Diff::compute(imara_diff::Algorithm::Histogram, &input);
    diff.postprocess_lines(&input);

    let edits = diff
        .hunks()
        .into_iter()
        .map(|hunk| Edit {
            before: hunk.before.into(),
            after: hunk.after.into(),
        })
        .collect();
    FileDiff { edits }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let before = r#"fn foo() -> Bar {
            let mut foo = 2;
            foo *= 50;
            println!("hello world")
        }
        "#;

        let after = r#"// lorem ipsum
        fn foo() -> Bar {
            let mut foo = 2;
            foo *= 50;
            println!("hello world");
            println!("{foo}");
        }
        // foo
        "#;

        assert_eq!(
            diff_file(before, after),
            FileDiff {
                edits: vec![
                    Edit {
                        before: Range::from(0..1),
                        after: Range::from(0..2),
                    },
                    Edit {
                        before: Range::from(3..4),
                        after: Range::from(4..6)
                    },
                    Edit {
                        before: Range::from(5..5),
                        after: Range::from(7..8),
                    }
                ]
            }
        );
    }
}
