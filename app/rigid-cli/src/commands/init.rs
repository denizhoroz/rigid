//! `rig init` (alias `rig here`): creates the `.project/` workspace in the current folder.
//! Stops if the folder already has one. Also puts the rigid block into the chosen agent files.

use std::env;
use std::fs::{self, OpenOptions};
use std::io::{self, ErrorKind, IsTerminal, Write};
use std::path::Path;

use clap::ValueEnum;

use crate::cli::AgentFile;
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
    /// Agent files it left alone: the block was already there, or its markers are broken.
    pub skipped: usize,
    /// What it did to each chosen agent file.
    pub agents: Vec<(&'static str, AgentsMd)>,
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
pub fn run(agent: Option<Vec<AgentFile>>) -> io::Result<()> {
    let root = env::current_dir()?;
    if root.join(".project").exists() {
        // Checked before asking, so the user is not asked for nothing.
        return Err(already_there(&root));
    }
    let agents = choose(&root, agent)?;
    let created = create(&root, &agents)?;
    super::say(format_args!(
        "Created .project/ ({} files, {} skipped)",
        created.files, created.skipped
    ))?;
    report(&created)?;
    Ok(())
}

/// The error for a `root` that already has a `.project`.
fn already_there(root: &Path) -> io::Error {
    let root_name = root.display();
    let message = if root.join(".project").is_file() {
        format!("{root_name}: .project is a file, not a folder; move it away, then run it again")
    } else {
        format!("{root_name} already has a .project/; nothing changed")
    };
    io::Error::new(ErrorKind::AlreadyExists, message)
}

/// Prints what [`create`] did to each agent file, beyond creating it.
pub fn report(created: &Created) -> io::Result<()> {
    for (file, what) in &created.agents {
        match what {
            AgentsMd::Added => super::say(format_args!("Added the rigid block to {file}"))?,
            AgentsMd::Replaced => super::say(format_args!("Updated the rigid block in {file}"))?,
            AgentsMd::Broken => super::warn(format_args!(
                "rig: warning: {file} has {START} or {END} without the other, so it was left \
                 alone; fix the markers or add the block by hand"
            ))?,
            AgentsMd::Created | AgentsMd::Unchanged => {}
        }
    }
    Ok(())
}

/// The agent files for the workspace at `root`: the `--agent` list if given; else, in a
/// terminal, the ones the user picks; else `AGENTS.md`, so scripts and agents need no flag.
pub fn choose(root: &Path, agent: Option<Vec<AgentFile>>) -> io::Result<Vec<AgentFile>> {
    if let Some(files) = agent {
        let mut unique = Vec::new();
        for file in files {
            if !unique.contains(&file) {
                unique.push(file);
            }
        }
        return Ok(unique);
    }
    if !(io::stdin().is_terminal() && io::stderr().is_terminal()) {
        return Ok(vec![AgentFile::Agents]);
    }
    let all = AgentFile::value_variants();
    let items: Vec<String> = all
        .iter()
        .map(|f| {
            let help = f
                .to_possible_value()
                .and_then(|v| v.get_help().map(|h| h.to_string()));
            format!("{:<10} {}", f.file(), help.unwrap_or_default())
        })
        .collect();
    // AGENTS.md is the default; a file the project already has is too.
    let defaults: Vec<bool> = all
        .iter()
        .map(|f| *f == AgentFile::Agents || root.join(f.file()).is_file())
        .collect();
    let picked = dialoguer::MultiSelect::new()
        .with_prompt("Agent files for the rigid block (Space selects, Enter confirms, Esc cancels)")
        .items(&items)
        .defaults(&defaults)
        .interact_opt()
        .map_err(io::Error::other)?;
    match picked {
        Some(indexes) => Ok(indexes.into_iter().map(|i| all[i]).collect()),
        None => Err(io::Error::new(
            ErrorKind::Interrupted,
            "cancelled; nothing was created",
        )),
    }
}

/// Creates the workspace in `root`. Stops if `root` already has a `.project/`. Existing files
/// are never overwritten; only the rigid block inside each of `agents` is written.
pub fn create(root: &Path, agents: &[AgentFile]) -> io::Result<Created> {
    // `create_dir`, not `create_dir_all`: an existing `.project/` is an error, not reused.
    fs::create_dir(root.join(".project")).map_err(|e| match e.kind() {
        ErrorKind::AlreadyExists => already_there(root),
        _ => e,
    })?;
    let mut created = Created {
        files: 0,
        skipped: 0,
        agents: Vec::new(),
    };
    let agent_files: Vec<&str> = agents.iter().map(|f| f.file()).collect();
    // Before the rest, because these can be files the user already has: when one cannot be
    // read or written, `.project/` is still empty and goes away again, so init can be rerun.
    let failed = |file: &str, e: io::Error| {
        let _ = fs::remove_dir(root.join(".project"));
        io::Error::new(
            e.kind(),
            format!(
                "cannot add the rigid block to {file}: {e}; no .project/ was created. \
                 {file} must be UTF-8 text and not read-only"
            ),
        )
    };
    // All are checked before one is written, so a bad file leaves the others as they were.
    for &file in &agent_files {
        plan_agent_block(&root.join(file)).map_err(|e| failed(file, e))?;
    }
    for &file in &agent_files {
        let what = write_agent_block(&root.join(file)).map_err(|e| failed(file, e))?;
        match what {
            AgentsMd::Created => created.files += 1,
            AgentsMd::Unchanged | AgentsMd::Broken => created.skipped += 1,
            AgentsMd::Added | AgentsMd::Replaced => {}
        }
        created.agents.push((file, what));
    }
    for dir in DIRS {
        fs::create_dir_all(root.join(dir))?;
    }
    // The project is named after its folder.
    let name = root
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    for (file, text) in FILES {
        let text = match *file {
            ".project/config.yaml" => templater::config(&name, &agent_files)?,
            ".project/ROADMAP.md" => templater::roadmap()?,
            // A template saved or checked out on Windows may have `\r\n` line endings.
            _ => text.replace("\r\n", "\n"),
        };
        // `create_new` fails on an existing file instead of overwriting it.
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(root.join(file))?
            .write_all(text.as_bytes())?;
        created.files += 1;
    }
    Ok(created)
}

/// Puts the rigid block into the agent file at `path`: creates the file, adds the block at
/// the end, or replaces the old block between the markers. Text outside the block is kept.
pub fn write_agent_block(path: &Path) -> io::Result<AgentsMd> {
    let (what, updated) = plan_agent_block(path)?;
    if let Some(updated) = updated {
        fs::write(path, updated)?;
    }
    Ok(what)
}

/// What [`write_agent_block`] does to the file at `path`, and the new text if it changes. Fails
/// if the file cannot be read, or has to change and cannot be written.
fn plan_agent_block(path: &Path) -> io::Result<(AgentsMd, Option<String>)> {
    let block = AGENTS_BLOCK.replace("\r\n", "\n");
    let block = block.trim_end();
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == ErrorKind::NotFound => {
            return Ok((AgentsMd::Created, Some(format!("{block}\n"))));
        }
        Err(e) => return Err(e),
    };
    let Some((updated, what)) = with_block(&text, block) else {
        return Ok((AgentsMd::Broken, None));
    };
    if updated == text {
        return Ok((AgentsMd::Unchanged, None));
    }
    OpenOptions::new().write(true).open(path)?;
    Ok((what, Some(updated)))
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
