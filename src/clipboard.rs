use anyhow::{Context, Result};
use arboard::Clipboard;

#[cfg(target_os = "linux")]
pub const DAEMON_ARG: &str = "--__clipboard-daemon";

#[cfg(target_os = "linux")]
pub fn serve_clipboard_from_stdin() -> Result<()> {
    use arboard::SetExtLinux;
    use std::io::Read;

    let mut text = String::new();
    std::io::stdin()
        .read_to_string(&mut text)
        .context("Failed to read clipboard payload from stdin")?;

    let mut clipboard = Clipboard::new().context("Failed to initialize clipboard")?;
    clipboard
        .set()
        .wait()
        .text(text)
        .context("Failed to serve clipboard")?;
    Ok(())
}

#[cfg(target_os = "linux")]
pub fn copy_to_clipboard(text: &str) -> Result<()> {
    use std::io::Write;
    use std::process::{Command, Stdio};
    use std::time::Duration;

    let exe = std::env::current_exe().context("Failed to resolve current executable")?;
    let mut child = Command::new(exe)
        .arg(DAEMON_ARG)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .context("Failed to spawn clipboard helper")?;

    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(text.as_bytes())
            .context("Failed to send text to clipboard helper")?;
    }

    // Give the helper a brief moment to claim clipboard ownership before returning.
    std::thread::sleep(Duration::from_millis(50));
    if let Some(status) = child.try_wait().context("Failed to check clipboard helper")? {
        if !status.success() {
            anyhow::bail!("Clipboard helper exited with status {status}");
        }
    }
    Ok(())
}

#[cfg(not(target_os = "linux"))]
pub fn copy_to_clipboard(text: &str) -> Result<()> {
    let mut clipboard = Clipboard::new().context("Failed to initialize clipboard")?;
    clipboard
        .set_text(text.to_owned())
        .context("Failed to write to clipboard")?;
    Ok(())
}
