//! The part of File-drop that is always there, and how the window talks to it.
//!
//! It holds the engine and listens on a socket in the user's own runtime folder, where no other user can reach it.
//! A window sends a line for each command. Every line that comes back starts with how many of that window's commands
//! were handled, and then has the whole state: once after each command, and again whenever something changed.

mod remote;
mod server;

pub use remote::Remote;
pub use server::{Server, claim};

use std::io::{Error, ErrorKind, Result};
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};

/// The folder for the socket.
pub fn place() -> Result<PathBuf> {
    match std::env::var_os("XDG_RUNTIME_DIR") {
        Some(dir) if !dir.is_empty() => Ok(PathBuf::from(dir).join("file-drop")),
        _ => Err(Error::new(ErrorKind::NotFound, "XDG_RUNTIME_DIR is not set, so there is no safe place to meet")),
    }
}

/// Starts the background program: the installed service, or else the program that lies next to this one.
/// It stays when this one ends.
pub fn start() -> Result<()> {
    let service = ["--user", "--quiet", "start", "file-drop.service"];
    let asked = Command::new("systemctl").args(service).stdin(Stdio::null()).stderr(Stdio::null()).status();
    if asked.is_ok_and(|done| done.success()) {
        return Ok(());
    }
    let program = std::env::current_exe()?.with_file_name("file-drop-background");
    let nothing = Stdio::null;
    // A group of its own: Ctrl+C in the window's terminal is not for it.
    Command::new(program).stdin(nothing()).stdout(nothing()).stderr(nothing()).process_group(0).spawn()?;
    Ok(())
}
