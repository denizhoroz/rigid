//! `rig new <name> [path]`: creates a folder named `name` with the `.project/` workspace inside.

use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;

use super::init;
use crate::cli::AgentFile;
use crate::workspace;

/// Creates `path/name` (`path` defaults to the current folder) and its missing parents,
/// then the workspace inside it.
pub fn run(name: &str, path: Option<&Path>, agent: Option<Vec<AgentFile>>) -> io::Result<()> {
    // A name is one folder: no separators, no `.` or `..`, nothing a platform refuses.
    let problem = if name.contains(['/', '\\']) {
        Some("pass the parent folder as [path]".to_string())
    } else {
        workspace::file_name_problem(name)
    };
    if let Some(problem) = problem {
        return Err(io::Error::new(
            ErrorKind::InvalidInput,
            format!("{name:?} is not a valid project name: {problem}"),
        ));
    }
    let path = &path.unwrap_or(Path::new(".")).join(name);
    // Checked before asking, so the user is not asked for nothing.
    if path.exists() {
        return Err(already_there(path));
    }
    // Ask before creating anything, so a cancelled prompt leaves nothing behind.
    let agents = init::choose(path, agent)?;
    if let Some(parent) = path.parent() {
        if parent.exists() && !parent.is_dir() {
            return Err(io::Error::new(
                ErrorKind::InvalidInput,
                format!("{} is a file, not a folder", parent.display()),
            ));
        }
        fs::create_dir_all(parent).map_err(|e| {
            io::Error::new(e.kind(), format!("cannot create {}: {e}", parent.display()))
        })?;
    }
    // `create_dir`, not `create_dir_all`: an existing folder is an error, not reused.
    fs::create_dir(path).map_err(|e| match e.kind() {
        ErrorKind::AlreadyExists => already_there(path),
        _ => e,
    })?;
    let created = init::create(path, &agents)?;
    super::say(format_args!(
        "Created {} ({} files)",
        path.display(),
        created.files
    ))?;
    Ok(())
}

/// The error for a `path` that already exists. Suggests `rig init` only where it would work.
fn already_there(path: &Path) -> io::Error {
    let what = if path.is_file() {
        " as a file"
    } else if path.join(".project").exists() {
        " and has a .project/"
    } else {
        "; run `rig init` inside it instead"
    };
    let message = format!("{} already exists{what}", path.display());
    io::Error::new(ErrorKind::AlreadyExists, message)
}
