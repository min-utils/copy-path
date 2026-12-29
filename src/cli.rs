use clap::{Parser, Subcommand, ValueEnum};
use clap_complete::Shell;

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum ContentPathMode {
    OnlyName,
    Fullpath,
    Relative,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, ValueEnum)]
pub enum FileGroup {
    Images,
    Subtitles,
    Text,
}

impl FileGroup {
    pub const fn extensions(self) -> &'static [&'static str] {
        match self {
            Self::Subtitles => &["srt", "vtt", "ass", "ssa", "sub"],
            Self::Images => &["jpg", "jpeg", "png", "webp", "gif", "bmp", "tiff", "svg"],
            Self::Text => &["txt", "md", "log"],
        }
    }
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Generate shell completion scripts
    Completions {
        /// Target shell
        shell: Shell,
    },
}

#[derive(Debug, Parser)]
#[allow(clippy::struct_excessive_bools)]
#[command(
    name = "copy-path",
    version,
    about = "Copy file paths or file contents to clipboard (pure Rust)"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>,

    /// Custom separator for paths; supports \n, \t, \r, \\
    #[arg(long, default_value = " ")]
    pub separator: String,

    /// Copy file contents instead of paths
    #[arg(long)]
    pub content: bool,

    /// Path header format for --content
    #[arg(long, value_enum, default_value_t = ContentPathMode::None)]
    pub content_path_mode: ContentPathMode,

    /// Show output that would be copied without writing to clipboard
    #[arg(long)]
    pub dry_run: bool,

    /// Include untracked files from the current git repository
    #[arg(long)]
    pub git_untracked: bool,

    /// Render paths under $HOME as ~/...
    #[arg(long, conflicts_with_all = ["content", "name_only", "quote"])]
    pub home_relative: bool,

    /// Copy basename only (filename/directory name only)
    #[arg(long)]
    pub name_only: bool,

    /// Always wrap paths in double quotes
    #[arg(long)]
    pub quote: bool,

    /// Search subdirectories for selector flags (--all, --type)
    #[arg(long)]
    pub recursive: bool,

    /// Select all non-ignored files in the current directory scope
    #[arg(long)]
    pub all: bool,

    /// Select files matching a predefined extension group
    #[arg(short = 't', long = "type", value_enum)]
    pub types: Vec<FileGroup>,

    /// Randomly select N files to copy
    #[arg(long, value_parser = clap::value_parser!(u64).range(1..))]
    pub random: Option<u64>,

    /// Files or paths to copy
    pub files: Vec<String>,
}
