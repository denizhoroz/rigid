//! One module per `rig` command.

use std::io::{self, ErrorKind, Write};

/// Writes one line to stdout. A closed pipe is ignored so the command still finishes its work.
pub fn say(args: std::fmt::Arguments<'_>) -> io::Result<()> {
    match writeln!(io::stdout().lock(), "{args}") {
        Err(e) if e.kind() == ErrorKind::BrokenPipe => Ok(()),
        result => result,
    }
}

/// Writes one line to stderr, ignoring a closed pipe for the same reason.
pub fn warn(args: std::fmt::Arguments<'_>) -> io::Result<()> {
    match writeln!(io::stderr().lock(), "{args}") {
        Err(e) if e.kind() == ErrorKind::BrokenPipe => Ok(()),
        result => result,
    }
}

pub mod docs;
pub mod form;
pub mod init;
pub mod issue;
pub mod map;
pub mod new;
pub mod note;
pub mod project;
pub mod skill;
