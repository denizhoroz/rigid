//! `rig init` (alias `rig here`): creates the `.project/` workspace in the current folder.
//! Stops if the folder already has one. Also puts the rigid block into `AGENTS.md`.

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
    ".project/notes/resources",
    ".project/notes/drafts",
    ".project/notes/permanent",
    ".project/notes/assets",
    ".project/forms",
];

/// The block `rig init` puts into `AGENTS.md`, between [`START`] and [`END`].
const AGENTS_BLOCK: &str = include_str!("../../templates/agents.md");
const START: &str = "<!-- rigid:start -->";
const END: &str = "<!-- rigid:end -->";

/// Every file under `.project/` that `rig init` creates, with its text: a template from
/// `templates/`, copied as it is, or empty for now. `config.yaml` and `ROADMAP.md` are
/// rendered instead. `AGENTS.md` is handled by [`write_agent_block`].
const FILES: &[(&str, &str)] = &[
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
    /// What it did to `AGENTS.md`.
    pub agents: AgentsMd,
}

/// What [`write_agent_block`] did to an agent file.
#[derive(Debug, PartialEq)]
pub enum AgentsMd {
    /// There was no file; it now holds only the block.
    Created,
    /// The file had no block; it was added at the end.
    Added,
    /// The block between the markers was replaced.
    Replaced,
    /// The file already had this block.
    Unchanged,
    /// The file has one marker without the other, so it was left alone.
    Broken,
}

/// Runs `rig init` in the current folder.
pub fn run() -> io::Result<()> {
    let created = create(&env::current_dir()?)?;
    println!(
        "Created .project/ ({} files, {} skipped)",
        created.files, created.skipped
    );
    match created.agents {
        AgentsMd::Added => println!("Added the rigid block to AGENTS.md"),
        AgentsMd::Replaced => println!("Updated the rigid block in AGENTS.md"),
        AgentsMd::Broken => eprintln!(
            "rig: warning: AGENTS.md has {START} or {END} without the other, so it was left \
             alone; fix the markers or add the block by hand"
        ),
        AgentsMd::Created | AgentsMd::Unchanged => {}
    }
    Ok(())
}

/// Creates the workspace in `root`. Stops if `root` already has a `.project/`. Existing files
/// are never overwritten; only the rigid block inside `AGENTS.md` is written.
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
        agents: AgentsMd::Unchanged,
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
    created.agents = write_agent_block(&root.join("AGENTS.md"))?;
    match created.agents {
        AgentsMd::Created => created.files += 1,
        AgentsMd::Unchanged | AgentsMd::Broken => created.skipped += 1,
        AgentsMd::Added | AgentsMd::Replaced => {}
    }
    Ok(created)
}

/// Puts the rigid block into the agent file at `path`: creates the file, adds the block at
/// the end, or replaces the old block between the markers. Text outside the block is kept.
pub fn write_agent_block(path: &Path) -> io::Result<AgentsMd> {
    let block = AGENTS_BLOCK.replace("\r\n", "\n");
    let block = block.trim_end();
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == ErrorKind::NotFound => {
            OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(path)?
                .write_all(format!("{block}\n").as_bytes())?;
            return Ok(AgentsMd::Created);
        }
        Err(e) => return Err(e),
    };
    let Some((updated, what)) = with_block(&text, block) else {
        return Ok(AgentsMd::Broken);
    };
    if updated == text {
        return Ok(AgentsMd::Unchanged);
    }
    fs::write(path, updated)?;
    Ok(what)
}

/// Returns `text` with `block` put in: in place of the old block, or at the end. The file's
/// line endings are kept. None if only one marker is found, or the end comes first.
fn with_block(text: &str, block: &str) -> Option<(String, AgentsMd)> {
    let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let block = block.replace('\n', newline);
    match (text.find(START), text.find(END)) {
        (Some(start), Some(end)) if start < end => {
            let end = end + END.len();
            let updated = format!("{}{block}{}", &text[..start], &text[end..]);
            Some((updated, AgentsMd::Replaced))
        }
        (None, None) => {
            let kept = text.trim_end();
            let updated = if kept.is_empty() {
                format!("{block}{newline}")
            } else {
                format!("{kept}{newline}{newline}{block}{newline}")
            };
            Some((updated, AgentsMd::Added))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BLOCK: &str = "<!-- rigid:start -->\nnew\n<!-- rigid:end -->";

    #[test]
    fn block_is_added_at_the_end() {
        let (text, what) = with_block("# Mine\n\nRules.\n\n", BLOCK).unwrap();
        assert_eq!(text, format!("# Mine\n\nRules.\n\n{BLOCK}\n"));
        assert_eq!(what, AgentsMd::Added);
        assert_eq!(with_block("", BLOCK).unwrap().0, format!("{BLOCK}\n"));
    }

    #[test]
    fn old_block_is_replaced_and_the_rest_kept() {
        let old = "top\n<!-- rigid:start -->\nold\nlines\n<!-- rigid:end -->\nbottom\n";
        let (text, what) = with_block(old, BLOCK).unwrap();
        assert_eq!(text, format!("top\n{BLOCK}\nbottom\n"));
        assert_eq!(what, AgentsMd::Replaced);
    }

    #[test]
    fn crlf_files_stay_crlf() {
        let (text, _) = with_block("# Mine\r\n", BLOCK).unwrap();
        assert_eq!(
            text,
            format!("# Mine\r\n\r\n{}\r\n", BLOCK.replace('\n', "\r\n"))
        );
    }

    #[test]
    fn one_marker_alone_is_left_alone() {
        for broken in [
            "<!-- rigid:start -->\nno end\n",
            "no start\n<!-- rigid:end -->\n",
            "<!-- rigid:end -->\n<!-- rigid:start -->\n",
        ] {
            assert!(with_block(broken, BLOCK).is_none(), "{broken:?}");
        }
    }
}
