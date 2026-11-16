mod render;

use std::{fs, io};

use diffle::{Options, Text, Whitespace};

fn main() {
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

    let before = read_file(before_path);
    let after = read_file(after_path);

    let before_text = Text::new(&before);
    let after_text = Text::new(&after);
    let diff = &diffle::diff_files(&[(&before_text, &after_text)], Options { whitespace }).files[0];

    let file_header = format_file_header(
        before_path,
        after_path,
        before.is_empty(),
        after.is_empty(),
        style,
    );
    let rendered = render::render(
        &before_text,
        &after_text,
        &diff,
        style,
        max_inline_alternations,
    );
    println!("{}", file_header);
    print!("{}", rendered);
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

fn read_file(path: &str) -> String {
    match fs::read_to_string(path) {
        Ok(content) => content,
        Err(err) => match err.kind() {
            io::ErrorKind::InvalidData => {
                eprintln!("binary file, skipped");
                std::process::exit(0);
            }
            io::ErrorKind::NotFound => "".to_owned(),
            _ => {
                eprintln!("{}", err);
                std::process::exit(1);
            }
        },
    }
}

fn format_file_header(
    before_path: &str,
    after_path: &str,
    before_empty: bool,
    after_empty: bool,
    style: Style,
) -> String {
    let (before, after) = if let Some(before) = before_path.strip_prefix("left/")
        && let Some(after) = after_path.strip_prefix("right/")
    {
        (before, after)
    } else {
        (before_path, after_path)
    };

    let path = if before == after {
        before
    } else if before_empty {
        after
    } else if after_empty {
        before
    } else {
        &format!("{after} ({before} => {after})")
    };

    let change = match (before_empty, after_empty) {
        (true, true) | (false, false) => "Modified",
        (true, false) => "Added",
        (false, true) => "Removed",
    };

    match style {
        Style::Color => format!("\x1b[38;5;3m{change} regular file {path}:\x1b[39m"),
        Style::Markup => format!("{change} regular file {path}"),
    }
}
