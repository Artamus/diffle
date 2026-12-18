use std::{
    fs, io,
    path::{Path, PathBuf},
};

use diffle::{FilePair, Options, Whitespace};
use itertools::EitherOrBoth;

use crate::pair::pair;

mod pair;
mod render;

fn main() -> io::Result<()> {
    let mut whitespace = Whitespace::Exact;
    let mut style = Style::Color;
    let mut max_inline_alternations = 3;
    let mut paths = Vec::new();

    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "--ignore-layout" => whitespace = Whitespace::IgnoreLayout,
            "--markup" => style = Style::Markup,
            alternation if alternation.starts_with("--max-inline-alternations=") => {
                max_inline_alternations = max_alternations_of_arg(alternation);
            }
            flag if flag.starts_with("-") => usage(),
            _ => paths.push(arg),
        }
    }

    let [before_path, after_path] = paths.as_slice() else {
        usage()
    };
    let before_path = Path::new(before_path);
    let after_path = Path::new(after_path);

    let files = pair(before_path, after_path)?;

    let options = Options { whitespace };

    for pair in files {
        let (before, after) = match read_pair(before_path, after_path, &pair) {
            Ok(pair) => pair,
            Err(err) if err.kind() == io::ErrorKind::InvalidData => continue,
            Err(err) => return Err(err),
        };

        let file = FilePair::new(&before, &after);
        let line_diff = diffle::match_lines(&file, options);
        let file_diff = diffle::refine(&file, &line_diff);

        let file_header = format_file_header(&pair, style);
        let rendered = render::render(&file, &file_diff, style, max_inline_alternations);
        println!("{}", file_header);
        print!("{}", rendered);
    }

    Ok(())
}

fn usage() -> ! {
    eprintln!(
        "usage: show <before> <after> [--ignore-layout] [--markup] [--max-inline-alternations=3]"
    );
    std::process::exit(2)
}

fn max_alternations_of_arg(arg: &str) -> u32 {
    let alternation_arg = arg
        .strip_prefix("--max-inline-alternations=")
        .unwrap_or_else(|| usage());

    if alternation_arg == "-1" {
        u32::MAX
    } else {
        alternation_arg.parse().unwrap_or_else(|_| usage())
    }
}

#[derive(Clone, Copy)]
pub enum Style {
    Color,
    Markup,
}

fn read_pair(
    before_root: &Path,
    after_root: &Path,
    pair: &EitherOrBoth<PathBuf>,
) -> io::Result<(String, String)> {
    match pair {
        EitherOrBoth::Both(left, right) => Ok((
            fs::read_to_string(before_root.join(left))?,
            fs::read_to_string(after_root.join(right))?,
        )),
        EitherOrBoth::Left(left) => {
            Ok((fs::read_to_string(before_root.join(left))?, String::new()))
        }
        EitherOrBoth::Right(right) => {
            Ok((String::new(), fs::read_to_string(after_root.join(right))?))
        }
    }
}

fn format_file_header(pair: &EitherOrBoth<PathBuf>, style: Style) -> String {
    let (change, path) = match pair {
        EitherOrBoth::Both(path, _) => ("Modified", path),
        EitherOrBoth::Left(path) => ("Removed", path),
        EitherOrBoth::Right(path) => ("Added", path),
    };

    match style {
        Style::Color => format!(
            "\x1b[38;5;3m{change} regular file {}:\x1b[39m",
            path.display()
        ),
        Style::Markup => format!("{change} regular file {}", path.display()),
    }
}
