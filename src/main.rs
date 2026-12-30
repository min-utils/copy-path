mod cli;
mod clipboard;
mod collect;
mod content;
mod paths;

use std::fs;
use std::io;
use std::path::Path;
use std::process;

use anyhow::Result;
use clap::{CommandFactory, Parser};
use clap_complete::generate;

use cli::{Cli, Command};
use clipboard::copy_to_clipboard;
use collect::{
    apply_random_selection, collect_git_untracked_files, collect_selector_files,
    read_files_from_stdin,
};
use content::{build_content_blocks, ContentEntry};
use paths::{decode_separator_value, format_display_path, home_dir, merge_unique_paths};

fn run(cli: Cli) -> Result<()> {
    if let Some(Command::Completions { shell }) = cli.command {
        let mut cmd = Cli::command();
        let bin_name = cmd.get_name().to_string();
        generate(shell, &mut cmd, bin_name, &mut io::stdout());
        return Ok(());
    }

    let separator = decode_separator_value(&cli.separator)?;
    let cwd = std::env::current_dir()?;

    let selector_files = collect_selector_files(&cwd, cli.all, &cli.types, cli.recursive);

    let input_files = if cli.files.is_empty() && selector_files.is_empty() && !cli.git_untracked {
        read_files_from_stdin()
    } else {
        cli.files
    };

    let mut path_sets = vec![input_files, selector_files];
    if cli.git_untracked {
        path_sets.push(collect_git_untracked_files(&cwd));
    }

    let mut files = merge_unique_paths(&path_sets);
    if files.is_empty() {
        eprintln!("No input files provided. Run with --help for usage.");
        process::exit(1);
    }

    files = apply_random_selection(files, cli.random);

    let home = home_dir();
    let mut existing_paths = Vec::new();
    let mut content_entries = Vec::new();

    for file in files {
        let path = Path::new(&file);
        if !path.exists() {
            eprintln!("✗ Not found: {file}");
            continue;
        }

        let Ok(resolved) = fs::canonicalize(path) else {
            eprintln!("✗ Failed to resolve: {file}");
            continue;
        };

        if cli.content {
            match fs::read_to_string(&resolved) {
                Ok(file_content) => {
                    content_entries.push(ContentEntry {
                        resolved_path: resolved,
                        file_content,
                    });
                    if !cli.dry_run {
                        println!("✓ Read content: {file}");
                    }
                }
                Err(_) => {
                    eprintln!("✗ Failed to read: {file}");
                }
            }
            continue;
        }

        let rendered_target = if cli.name_only {
            resolved
                .file_name()
                .map_or(resolved.as_path(), Path::new)
        } else {
            resolved.as_path()
        };

        let display_path = format_display_path(
            rendered_target,
            cli.quote,
            cli.home_relative,
            home.as_deref(),
        );

        if !cli.dry_run {
            println!("✓ Found: {display_path}");
        }
        existing_paths.push(display_path);
    }

    if cli.content {
        if content_entries.is_empty() {
            eprintln!("No valid files read to copy content");
            process::exit(1);
        }

        let clipboard_content =
            build_content_blocks(&content_entries, cli.content_path_mode, &cwd);
        let summary = format!("Copied content of {} file(s) to clipboard", content_entries.len());
        return write_output(&clipboard_content, cli.dry_run, &summary);
    }

    if existing_paths.is_empty() {
        eprintln!("No existing files to copy to clipboard");
        process::exit(1);
    }

    let clipboard_content = existing_paths.join(&separator);
    let summary = format!("Copied {} path(s) to clipboard", existing_paths.len());
    write_output(&clipboard_content, cli.dry_run, &summary)
}

fn write_output(content: &str, dry_run: bool, summary: &str) -> Result<()> {
    if dry_run {
        println!("{content}");
        return Ok(());
    }

    copy_to_clipboard(content)?;
    println!("\n{summary}");
    Ok(())
}

fn main() {
    #[cfg(target_os = "linux")]
    if std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == clipboard::DAEMON_ARG)
    {
        if let Err(err) = clipboard::serve_clipboard_from_stdin() {
            eprintln!("{err:#}");
            process::exit(1);
        }
        return;
    }

    let cli = Cli::parse();
    if let Err(err) = run(cli) {
        eprintln!("{err:#}");
        process::exit(1);
    }
}
