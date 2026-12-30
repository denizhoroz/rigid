//! `rig note ...`: lists, creates, promotes and deletes notes in `.project/notes/`.

use std::fs::{self, OpenOptions};
use std::io::{self, ErrorKind, Write};
use std::path::Path;

use serde::Deserialize;

use crate::cli::NoteCommand;
use crate::templater;
use crate::workspace::{self, NOTE_FOLDERS};

/// Runs one `rig note` subcommand in the workspace around the current folder.
pub fn run(command: NoteCommand) -> io::Result<()> {
    let project = workspace::find()?;
    match command {
        NoteCommand::List {
            resources,
            drafts,
            permanent,
        } => {
            let picked = [resources, drafts, permanent];
            let show_all = !picked.contains(&true);
            let folders: Vec<&str> = NOTE_FOLDERS
                .iter()
                .zip(picked)
                .filter(|&(_, on)| show_all || on)
                .map(|(folder, _)| *folder)
                .collect();
            list(&project, &folders)
        }
        NoteCommand::Promote { name } => promote(&project, workspace::item_name(&name)?),
        NoteCommand::Delete { name } => delete(&project, workspace::item_name(&name)?),
        NoteCommand::Resource { name } => {
            create(&project, workspace::item_name(&name)?, "resources")
        }
        NoteCommand::Draft { name } => create(&project, workspace::item_name(&name)?, "drafts"),
    }
}

/// The frontmatter fields that `rig note list` shows.
#[derive(Deserialize, Default)]
struct Meta {
    title: Option<String>,
    summary: Option<String>,
}

/// Prints one line per note: folder and name, then title and summary.
fn list(project: &Path, folders: &[&str]) -> io::Result<()> {
    let mut rows = Vec::new();
    for folder in folders {
        for path in workspace::md_files(&project.join("notes").join(folder))? {
            let name = format!("{folder}/{}", workspace::stem(&path));
            let text = match fs::read_to_string(&path) {
                Ok(text) => text,
                Err(e) => {
                    rows.push((name, format!("(cannot read: {e})")));
                    continue;
                }
            };
            let line = match workspace::frontmatter::<Meta>(&text) {
                Ok(meta) => match (meta.title, meta.summary) {
                    (Some(title), Some(summary)) => format!("{title} - {summary}"),
                    (Some(title), None) => title,
                    (None, Some(summary)) => summary,
                    (None, None) => "(no title or summary)".to_string(),
                },
                Err(e) => format!("(bad frontmatter: {e})"),
            };
            rows.push((name, line));
        }
    }
    if rows.is_empty() {
        super::say(format_args!("No notes."))?;
    }
    let mut out = io::stdout().lock();
    let width = rows.iter().map(|(name, _)| name.len()).max().unwrap_or(0);
    for (name, line) in rows {
        writeln!(out, "{name:<width$}  {line}")?;
    }
    Ok(())
}

/// Creates `notes/<folder>/<name>.md` from the note template.
fn create(project: &Path, name: &str, folder: &str) -> io::Result<()> {
    workspace::check_name_free(project, name)?;
    let text = templater::note(name, folder == "resources")?;
    let relative = format!("notes/{folder}/{name}.md");
    let path = project.join(&relative);
    fs::create_dir_all(
        path.parent()
            .expect("the path has a notes folder as parent"),
    )?;
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)?
        .write_all(text.as_bytes())?;
    super::say(format_args!("Created {relative}"))?;
    Ok(())
}

/// Moves `notes/drafts/<name>.md` to `notes/permanent/`, never over an existing file.
fn promote(project: &Path, name: &str) -> io::Result<()> {
    let notes = project.join("notes");
    let permanent = notes.join("permanent");
    let Some(from) = workspace::find_md(&notes.join("drafts"), name)? else {
        let message = if permanent.join(format!("{name}.md")).is_file() {
            format!("{name} is already in notes/permanent/")
        } else {
            format!("no draft named {name} in notes/drafts/")
        };
        return Err(io::Error::new(ErrorKind::NotFound, message));
    };
    let name = workspace::stem(&from);
    let to = permanent.join(format!("{name}.md"));
    workspace::frontmatter::<Meta>(&workspace::read(&from)?).map_err(|e| {
        io::Error::new(
            ErrorKind::InvalidData,
            format!("notes/drafts/{name}.md has bad frontmatter: {e}; fix it before promoting"),
        )
    })?;
    // shortcut: exists-then-rename can race with another writer; fine for one person at a
    // terminal.
    if to.exists() {
        return Err(io::Error::new(
            ErrorKind::AlreadyExists,
            format!("notes/permanent/{name}.md already exists"),
        ));
    }
    // Git does not keep empty folders, so a fresh clone may not have it.
    fs::create_dir_all(permanent)?;
    fs::rename(&from, &to)?;
    super::say(format_args!("Promoted {name} to notes/permanent/"))?;
    Ok(())
}

/// Deletes the note, then prints every file under `.project/` that still links to it.
fn delete(project: &Path, name: &str) -> io::Result<()> {
    let mut found = Vec::new();
    for folder in NOTE_FOLDERS {
        found.extend(workspace::find_md(
            &project.join("notes").join(folder),
            name,
        )?);
    }
    let path = match found.as_slice() {
        [] => {
            return Err(io::Error::new(
                ErrorKind::NotFound,
                format!("no note named {name} in notes/"),
            ));
        }
        [one] => one,
        many => {
            let paths: Vec<String> = many
                .iter()
                .map(|path| workspace::relative_path(project, path))
                .collect();
            return Err(io::Error::other(format!(
                "{name} exists more than once, delete one by hand: {}",
                paths.join(", ")
            )));
        }
    };
    let name = workspace::stem(path);
    fs::remove_file(path)?;
    super::say(format_args!(
        "Deleted {}",
        workspace::relative_path(project, path)
    ))?;

    let mut linking = Vec::new();
    for file in workspace::md_files_deep(project)? {
        let relative = workspace::relative_path(project, &file);
        match fs::read_to_string(&file) {
            Ok(text) if links_to(&text, &name) => linking.push(relative),
            Ok(_) => {}
            Err(e) => super::warn(format_args!(
                "rig: warning: skipped {relative}, so it may still link to [[{name}]]: {e}"
            ))?,
        }
    }
    if !linking.is_empty() {
        super::say(format_args!("These files still link to [[{name}]]:"))?;
        for file in linking {
            super::say(format_args!("  {file}"))?;
        }
    }
    Ok(())
}

/// Returns true if `text` has `[[name]]`, `[[name|label]]` or `[[name#heading]]`, in any letter
/// case: on Windows and macOS those links find the note too.
fn links_to(text: &str, name: &str) -> bool {
    let text = text.to_lowercase();
    let needle = format!("[[{}", name.to_lowercase());
    text.match_indices(&needle).any(|(start, _)| {
        matches!(
            text[start + needle.len()..].chars().next(),
            Some(']' | '|' | '#')
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_match_only_whole_names() {
        for linked in ["see [[auth]].", "see [[auth|login]]", "see [[auth#flow]]"] {
            assert!(links_to(linked, "auth"), "{linked:?} links to auth");
        }
        for unlinked in ["see [[auth-flow]]", "see [auth]"] {
            assert!(
                !links_to(unlinked, "auth"),
                "{unlinked:?} does not link to auth"
            );
        }
    }

    #[test]
    fn meta_reads_quoted_values_and_ignores_comments() {
        let text = "---\ntitle: \"Auth: options\"\nsummary: Short.  # one sentence\n\
                    kind: research\n---\n# Body\n";
        let meta = workspace::frontmatter::<Meta>(text).unwrap();
        assert_eq!(meta.title.as_deref(), Some("Auth: options"));
        assert_eq!(meta.summary.as_deref(), Some("Short."));
    }

    #[test]
    fn meta_handles_crlf_and_missing_frontmatter() {
        let meta = workspace::frontmatter::<Meta>("---\r\ntitle: T\r\n---\r\nbody").unwrap();
        assert_eq!(meta.title.as_deref(), Some("T"));
        assert_eq!(
            workspace::frontmatter::<Meta>("# No frontmatter")
                .unwrap()
                .title,
            None
        );
    }
}
