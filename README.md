# cpath

A fast, pure-Rust CLI tool to copy file paths or file contents to the clipboard.

## Features

- Copy canonicalized file paths (with automatic shell-safe quoting for whitespace and special characters).
- Copy file contents instead of paths, with optional path headers (`only-name`, `fullpath`, `relative`, `none`).
- Select files directly via arguments, piped `stdin`, directory selectors (`--all`, `--type`, `--recursive`), or Git untracked files (`--git-untracked`).
- Respects `.gitignore` and standard ignore filters when using selector flags.
- Supports custom separators (`\n`, `\t`, `\r`, `\\`), `$HOME`-relative formatting (`~/...`), basename-only mode, random sampling, and dry-run preview.
- Generates shell completions for Bash, Zsh, Fish, PowerShell, and Elvish.
- Supports Wayland (`wayland-data-control`) and X11/cross-platform clipboards via `arboard`.

## Installation

Build from source with Cargo (Rust edition 2024):

```bash
cargo install --path .
```

Or build the release binary directly:

```bash
cargo build --release
# Binary is at target/release/cpath
```

## Usage

```text
cpath [OPTIONS] [FILES]... [COMMAND]
```

### Options

| Flag | Description | Default |
| --- | --- | --- |
| `--separator <SEPARATOR>` | Custom separator for paths; supports `\n`, `\t`, `\r`, `\\` | `" "` |
| `--content` | Copy file contents instead of paths | `false` |
| `--content-path-mode <MODE>` | Path header format for `--content`: `none`, `only-name`, `relative`, `fullpath` | `none` |
| `--dry-run` | Print output without writing to clipboard | `false` |
| `--git-untracked` | Include untracked files from the current Git repository | `false` |
| `--home-relative` | Render paths under `$HOME` as `~/...` (conflicts with `--content`, `--name-only`, `--quote`) | `false` |
| `--name-only` | Copy basename only (filename/directory name) | `false` |
| `--quote` | Always wrap paths in double quotes | `false` |
| `--recursive` | Search subdirectories for selector flags (`--all`, `--type`) | `false` |
| `--all` | Select all non-ignored files in the current directory scope | `false` |
| `-t, --type <GROUP>` | Select files matching a predefined extension group (repeatable) | — |
| `--random <N>` | Randomly select `N` files (`N >= 1`) | — |
| `-h, --help` | Print help | — |
| `-V, --version` | Print version | — |

### File Type Groups (`--type`)

- `images`: `jpg`, `jpeg`, `png`, `webp`, `gif`, `bmp`, `tiff`, `svg`
- `subtitles`: `srt`, `vtt`, `ass`, `ssa`, `sub`
- `text`: `txt`, `md`, `log`

### Commands

- `completions <SHELL>`: Generate shell completion scripts (`bash`, `zsh`, `fish`, `powershell`, `elvish`).

## Examples

Copy specific file paths separated by spaces:

```bash
cpath src/main.rs Cargo.toml
```

Copy paths separated by newlines:

```bash
cpath --separator '\n' src/main.rs src/cli.rs
```

Copy paths relative to `$HOME`:

```bash
cpath --home-relative Cargo.toml
```

Copy basenames only, always quoted:

```bash
cpath --name-only --quote src/main.rs src/cli.rs
```

Copy all non-ignored files recursively:

```bash
cpath --all --recursive
```

Copy all image and subtitle files in the current directory:

```bash
cpath -t images -t subtitles
```

Copy untracked Git files and preview without touching the clipboard:

```bash
cpath --git-untracked --dry-run
```

Copy file contents with relative path headers:

```bash
cpath --content --content-path-mode relative src/main.rs src/cli.rs
```

Read file paths from `stdin` (when no files or selectors are provided):

```bash
fd -e rs | cpath --separator '\n'
```

Randomly pick 3 text files recursively:

```bash
cpath -t text --recursive --random 3
```

## Shell Completions

```bash
# Bash
cpath completions bash > ~/.local/share/bash-completion/completions/cpath

# Zsh
cpath completions zsh > ~/.zfunc/_cpath

# Fish
cpath completions fish > ~/.config/fish/completions/cpath.fish
```
