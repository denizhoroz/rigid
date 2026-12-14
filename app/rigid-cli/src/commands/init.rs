//! `rig init` (alias `rig here`): creates the `.project/` workspace in the current folder.
//! Stops if the folder already has one.

use std::env;
use std::fs::{self, OpenOptions};
use std::io::{self, ErrorKind, Write};
use std::path::Path;

use crate::templater;

/// Every folder under `.project/`. Hardcoded, because git does not keep empty folders.
const DIRS: &[&str] = &[
    ".project/spec/design/areas",
    ".project/spec/architecture/areas",
    ".project/spec/behavior/areas",
    ".project/issues/backlog",
    ".project/issues/todo",
    ".project/issues/in-progress",
    ".project/issues/in-review",
    ".project/issues/completed",
    ".project/issues/archived",
    ".project/docs/resources",
    ".project/docs/drafts",
    ".project/docs/permanent",
    ".project/docs/assets",
    ".project/forms",
];

/// Every file `rig init` creates, with its text: a template from `templates/`, copied as it
/// is, or empty for now. `config.yaml` and `ROADMAP.md` are rendered instead.
const FILES: &[(&str, &str)] = &[
    ("AGENTS.md", include_str!("../../templates/agents.md")),
    (
        ".project/README.md",
        include_str!("../../templates/README.md"),
    ),
    (".project/config.yaml", ""), // rendered by `templater::config()`
    (
        ".project/PROJECT.md",
        include_str!("../../templates/project.md"),
    ),
    (".project/ROADMAP.md", ""), // merged from parts by `templater::roadmap()`
    (
        ".project/SKILL.md",
        include_str!("../../templates/SKILL.md"),
    ),
    (".project/spec/design/DESIGN.md", ""),
    (".project/spec/design/MODEL.md", ""),
    (".project/spec/architecture/ARCHITECTURE.md", ""),
    (".project/spec/architecture/CONVENTIONS.md", ""),
    (".project/spec/architecture/MODEL.md", ""),
    (".project/spec/behavior/BEHAVIOR.md", ""),
    (".project/spec/behavior/MODEL.md", ""),
];

/// What [`create`] did.
pub struct Created {
    /// Files it created.
    pub files: usize,
    /// Files it left alone because they already existed.
    pub skipped: usize,
}

/// Runs `rig init` in the current folder.
pub fn run() -> io::Result<()> {
    let created = create(&env::current_dir()?)?;
    println!(
        "Created .project/ ({} files, {} skipped)",
        created.files, created.skipped
    );
    Ok(())
}

/// Creates the workspace in `root`. Stops if `root` already has a `.project/`. Existing files
/// such as `AGENTS.md` are never touched.
pub fn create(root: &Path) -> io::Result<Created> {
    // `create_dir`, not `create_dir_all`: an existing `.project/` is an error, not reused.
    fs::create_dir(root.join(".project")).map_err(|e| match e.kind() {
        ErrorKind::AlreadyExists => io::Error::new(
            e.kind(),
            format!(
                "{} already has a .project/; nothing changed",
                root.display()
            ),
        ),
        _ => e,
    })?;
    for dir in DIRS {
        fs::create_dir_all(root.join(dir))?;
    }

    let mut created = Created {
        files: 0,
        skipped: 0,
    };
    // The project is named after its folder.
    let name = root
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    for (file, text) in FILES {
        let text = match *file {
            ".project/config.yaml" => templater::config(&name)?,
            ".project/ROADMAP.md" => templater::roadmap()?,
            // A template saved or checked out on Windows may have `\r\n` line endings.
            _ => text.replace("\r\n", "\n"),
        };
        // `create_new` fails on an existing file instead of overwriting it.
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(root.join(file))
        {
            Ok(mut opened) => {
                opened.write_all(text.as_bytes())?;
                created.files += 1;
            }
            Err(e) if e.kind() == ErrorKind::AlreadyExists => created.skipped += 1,
            Err(e) => return Err(e),
        }
    }
    Ok(created)
}
