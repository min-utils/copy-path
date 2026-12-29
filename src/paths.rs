use std::collections::HashSet;
use std::path::{Component, Path, PathBuf};

use anyhow::{bail, Result};

const SHELL_UNSAFE_CHARS: &[char] = &[
    ' ', '\t', '\n', '\r', '"', '\'', '`', '$', '!', '&', ';', '|', '<', '>', '(', ')', '{', '}',
    '[', ']', '*', '?', '~', '#',
];

pub fn should_quote_path(path: &str) -> bool {
    path.chars()
        .any(|c| c.is_whitespace() || SHELL_UNSAFE_CHARS.contains(&c))
}

pub fn quote_path(path: &str) -> String {
    let mut escaped = String::with_capacity(path.len() + 2);
    escaped.push('"');
    for ch in path.chars() {
        if matches!(ch, '"' | '\\' | '$' | '`' | '!') {
            escaped.push('\\');
        }
        escaped.push(ch);
    }
    escaped.push('"');
    escaped
}

pub fn escape_shell_path(path: &str) -> String {
    let mut escaped = String::with_capacity(path.len());
    for ch in path.chars() {
        if ch.is_whitespace() || ch == '\\' || SHELL_UNSAFE_CHARS.contains(&ch) {
            if ch != '~' {
                escaped.push('\\');
            }
        }
        escaped.push(ch);
    }
    escaped
}

pub fn relative_path(base: &Path, target: &Path) -> PathBuf {
    let base_comps: Vec<Component<'_>> = base.components().collect();
    let target_comps: Vec<Component<'_>> = target.components().collect();

    let mut common = 0;
    while common < base_comps.len()
        && common < target_comps.len()
        && base_comps[common] == target_comps[common]
    {
        common += 1;
    }

    let mut result = PathBuf::new();
    for _ in common..base_comps.len() {
        result.push("..");
    }
    for comp in &target_comps[common..] {
        result.push(comp.as_os_str());
    }

    if result.as_os_str().is_empty() {
        PathBuf::from(".")
    } else {
        result
    }
}

pub fn format_home_relative_path(path: &Path, home: &Path) -> String {
    let rel = relative_path(home, path);
    let rel_str = rel.to_string_lossy();

    if rel_str.starts_with("..") || rel_str == "." {
        if rel_str == "." {
            return "~".to_string();
        }
        return path.to_string_lossy().into_owned();
    }

    format!("~/{}", escape_shell_path(&rel_str))
}

pub fn format_display_path(
    path: &Path,
    always_quote: bool,
    home_relative: bool,
    home_dir: Option<&Path>,
) -> String {
    if home_relative {
        if let Some(home) = home_dir {
            return format_home_relative_path(path, home);
        }
    }

    let raw = path.to_string_lossy();
    if always_quote || should_quote_path(&raw) {
        return quote_path(&raw);
    }

    raw.into_owned()
}

pub fn decode_separator_value(value: &str) -> Result<String> {
    let mut out = String::with_capacity(value.len());
    let mut chars = value.chars().peekable();

    while let Some(ch) = chars.next() {
        if ch == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('r') => out.push('\r'),
                Some('\\') => out.push('\\'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(ch);
        }
    }

    if out.is_empty() {
        bail!("--separator value cannot be empty");
    }

    Ok(out)
}

pub fn merge_unique_paths(sets: &[Vec<String>]) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut merged = Vec::new();

    for set in sets {
        for item in set {
            if seen.insert(item.clone()) {
                merged.push(item.clone());
            }
        }
    }

    merged
}

pub fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quote_and_escape() {
        assert!(!should_quote_path("/tmp/simple.txt"));
        assert!(should_quote_path("/tmp/my file.txt"));
        assert_eq!(quote_path("a\"b$c"), "\"a\\\"b\\$c\"");
        assert_eq!(escape_shell_path("a b(1)"), "a\\ b\\(1\\)");
    }

    #[test]
    fn home_relative_formatting() {
        let home = Path::new("/home/user");
        assert_eq!(
            format_home_relative_path(Path::new("/home/user/docs/my file.md"), home),
            "~/docs/my\\ file.md"
        );
        assert_eq!(
            format_home_relative_path(Path::new("/home/user"), home),
            "~"
        );
        assert_eq!(
            format_home_relative_path(Path::new("/etc/hosts"), home),
            "/etc/hosts"
        );
    }

    #[test]
    fn decode_separator() {
        assert_eq!(decode_separator_value("\\n").unwrap(), "\n");
        assert_eq!(decode_separator_value("\\t").unwrap(), "\t");
        assert_eq!(decode_separator_value("\\\\").unwrap(), "\\");
        assert_eq!(decode_separator_value(",").unwrap(), ",");
        assert!(decode_separator_value("").is_err());
    }

    #[test]
    fn merge_dedupes_preserving_order() {
        let merged = merge_unique_paths(&[
            vec!["a".into(), "b".into()],
            vec!["b".into(), "c".into(), "a".into()],
        ]);
        assert_eq!(merged, vec!["a", "b", "c"]);
    }
}
