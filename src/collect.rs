use std::collections::HashSet;
use std::io::{self, IsTerminal, Read};
use std::path::Path;

use ignore::WalkBuilder;
use rand::seq::SliceRandom;

use crate::cli::FileGroup;

pub fn read_files_from_stdin() -> Vec<String> {
    if io::stdin().is_terminal() {
        return Vec::new();
    }

    let mut buffer = String::new();
    if io::stdin().read_to_string(&mut buffer).is_err() {
        return Vec::new();
    }

    buffer
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(ToOwned::to_owned)
        .collect()
}

pub fn collect_selector_files(
    dir: &Path,
    select_all: bool,
    types: &[FileGroup],
    recursive: bool,
) -> Vec<String> {
    if !select_all && types.is_empty() {
        return Vec::new();
    }

    let extensions: HashSet<&str> = if select_all {
        HashSet::new()
    } else {
        types
            .iter()
            .flat_map(|group| group.extensions().iter().copied())
            .collect()
    };

    let mut builder = WalkBuilder::new(dir);
    builder.hidden(true).git_ignore(true).standard_filters(true);
    if !recursive {
        builder.max_depth(Some(1));
    }

    let mut results = Vec::new();
    for entry in builder.build().flatten() {
        let Some(file_type) = entry.file_type() else {
            continue;
        };
        if !file_type.is_file() {
            continue;
        }

        let path = entry.path();
        if !select_all {
            let matches_ext = path
                .extension()
                .and_then(|ext| ext.to_str())
                .map(|ext| extensions.contains(ext.to_ascii_lowercase().as_str()))
                .unwrap_or(false);
            if !matches_ext {
                continue;
            }
        }

        let display = path.strip_prefix(dir).unwrap_or(path);
        results.push(display.to_string_lossy().into_owned());
    }

    results.sort();
    results
}

pub fn collect_git_untracked_files(dir: &Path) -> Vec<String> {
    let Ok(repo) = gix::discover(dir) else {
        return Vec::new();
    };

    let Ok(platform) = repo.status(gix::progress::Discard) else {
        return Vec::new();
    };

    let Ok(iter) = platform
        .untracked_files(gix::status::UntrackedFiles::Files)
        .into_index_worktree_iter(Vec::<gix::bstr::BString>::new())
    else {
        return Vec::new();
    };

    let workdir = repo.workdir().map(Path::to_path_buf);

    let mut files = Vec::new();
    for item in iter.flatten() {
        if let gix::status::index_worktree::Item::DirectoryContents { entry, .. } = item {
            if entry.status == gix::dir::entry::Status::Untracked {
                let rel = entry.rela_path.to_string();
                let resolved = match &workdir {
                    Some(root) => root.join(&rel).to_string_lossy().into_owned(),
                    None => rel,
                };
                files.push(resolved);
            }
        }
    }

    files.sort();
    files
}

pub fn apply_random_selection(mut files: Vec<String>, random_count: Option<u64>) -> Vec<String> {
    let Some(count) = random_count else {
        return files;
    };

    files.shuffle(&mut rand::rng());
    files.truncate(count as usize);
    files
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn random_selection_limits_count() {
        let items: Vec<String> = (0..10).map(|i| format!("file{i}.txt")).collect();
        let selected = apply_random_selection(items, Some(3));
        assert_eq!(selected.len(), 3);
    }

    #[test]
    fn random_selection_none_preserves_order() {
        let items = vec!["a".to_string(), "b".to_string(), "c".to_string()];
        let selected = apply_random_selection(items.clone(), None);
        assert_eq!(selected, items);
    }
}
