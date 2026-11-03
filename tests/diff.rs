use std::range::Range;

use diffle::{Edit, FileDiff, diff_file};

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
