//! `rig init` (alias `rig here`): creates the `.project/` workspace in the current folder.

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

/// Files created empty, except `AGENTS.md`, which gets the rigid block. The rest gets
/// content later.
const FILES: &[&str] = &[
    "AGENTS.md",
    ".project/README.md",
    ".project/config.yaml",
    ".project/PROJECT.md",
    ".project/ROADMAP.md",
    ".project/SKILL.md",
    ".project/spec/design/DESIGN.md",
    ".project/spec/design/MODEL.md",
    ".project/spec/architecture/ARCHITECTURE.md",
    ".project/spec/architecture/CONVENTIONS.md",
    ".project/spec/architecture/MODEL.md",
    ".project/spec/behavior/BEHAVIOR.md",
    ".project/spec/behavior/MODEL.md",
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

/// Creates the workspace in `root`. Existing files are never touched.
pub fn create(root: &Path) -> io::Result<Created> {
    for dir in DIRS {
        fs::create_dir_all(root.join(dir))?;
    }

    let mut created = Created {
        files: 0,
        skipped: 0,
    };
    for file in FILES {
        // `create_new` fails on an existing file instead of overwriting it.
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(root.join(file))
        {
            Ok(mut opened) => {
                if *file == "AGENTS.md" {
                    opened.write_all(templater::agents().as_bytes())?;
                }
                created.files += 1;
            }
            Err(e) if e.kind() == ErrorKind::AlreadyExists => created.skipped += 1,
            Err(e) => return Err(e),
        }
    }
    Ok(created)
}
