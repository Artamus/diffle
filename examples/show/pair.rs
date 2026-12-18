use std::{
    fs, io,
    path::{Path, PathBuf},
};

use itertools::EitherOrBoth;

pub fn pair(before: &Path, after: &Path) -> io::Result<Vec<EitherOrBoth<PathBuf>>> {
    let files_before = files(before)?;
    let files_after = files(after)?;
    Ok(itertools::merge_join_by(files_before, files_after, Ord::cmp).collect())
}

fn files(root: &Path) -> io::Result<Vec<PathBuf>> {
    fn visit(root: &Path, dir: &Path) -> io::Result<Vec<PathBuf>> {
        let mut files: Vec<PathBuf> = Vec::new();
        let current_dir = fs::read_dir(dir)?;
        for entry in current_dir {
            let entry = entry?;
            let entry_type = entry.file_type()?;

            if entry_type.is_file() || (entry_type.is_symlink() && entry.path().is_file()) {
                let path = entry.path();
                let stripped = path.strip_prefix(root).expect("entry must be under root");
                files.push(stripped.to_path_buf());
            } else if entry_type.is_dir() {
                let entry_files = visit(root, &entry.path())?;
                files.extend(entry_files);
            }
        }

        Ok(files)
    }

    let mut files = visit(root, root)?;
    files.sort_unstable();
    Ok(files)
}
