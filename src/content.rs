use std::path::{Path, PathBuf};

use crate::cli::ContentPathMode;
use crate::paths::relative_path;

pub struct ContentEntry {
    pub resolved_path: PathBuf,
    pub file_content: String,
}

pub fn build_content_blocks(
    entries: &[ContentEntry],
    path_mode: ContentPathMode,
    cwd: &Path,
) -> String {
    entries
        .iter()
        .map(|entry| match path_mode {
            ContentPathMode::None => entry.file_content.clone(),
            ContentPathMode::OnlyName => {
                let name = entry
                    .resolved_path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| entry.resolved_path.to_string_lossy().into_owned());
                format!("{name}\n\n{}", entry.file_content)
            }
            ContentPathMode::Relative => {
                let rel = relative_path(cwd, &entry.resolved_path);
                format!("{}\n\n{}", rel.to_string_lossy(), entry.file_content)
            }
            ContentPathMode::Fullpath => {
                format!(
                    "{}\n\n{}",
                    entry.resolved_path.to_string_lossy(),
                    entry.file_content
                )
            }
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_blocks_for_each_mode() {
        let entries = vec![ContentEntry {
            resolved_path: PathBuf::from("/work/src/main.rs"),
            file_content: "fn main() {}".to_string(),
        }];
        let cwd = Path::new("/work");

        assert_eq!(
            build_content_blocks(&entries, ContentPathMode::None, cwd),
            "fn main() {}"
        );
        assert_eq!(
            build_content_blocks(&entries, ContentPathMode::OnlyName, cwd),
            "main.rs\n\nfn main() {}"
        );
        assert_eq!(
            build_content_blocks(&entries, ContentPathMode::Relative, cwd),
            "src/main.rs\n\nfn main() {}"
        );
        assert_eq!(
            build_content_blocks(&entries, ContentPathMode::Fullpath, cwd),
            "/work/src/main.rs\n\nfn main() {}"
        );
    }
}
