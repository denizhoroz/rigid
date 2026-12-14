//! `rig doc ...`: lists, creates, promotes and deletes docs in `.project/docs/`.

use std::fs::{self, OpenOptions};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::cli::DocCommand;
use crate::templater;
use crate::workspace::{self, DOC_FOLDERS};

/// Runs one `rig doc` subcommand in the workspace around the current folder.
pub fn run(command: DocCommand) -> io::Result<()> {
    let project = workspace::find()?;
    match command {
        DocCommand::List {
            all,
            resources,
            drafts,
            permanent,
        } => {
            let picked = [resources, drafts, permanent];
            let show_all = all || !picked.contains(&true);
            let folders: Vec<&str> = DOC_FOLDERS
                .iter()
                .zip(picked)
                .filter(|&(_, on)| show_all || on)
                .map(|(folder, _)| *folder)
                .collect();
            list(&project, &folders)
        }
        DocCommand::Promote { name } => promote(&project, workspace::item_name(&name)?),
        DocCommand::Delete { name } => delete(&project, workspace::item_name(&name)?),
        DocCommand::Resource { name } => {
            create(&project, workspace::item_name(&name)?, "resources")
        }
        DocCommand::Draft { name } => create(&project, workspace::item_name(&name)?, "drafts"),
    }
}

/// The frontmatter fields that `rig doc list` shows.
#[derive(Deserialize, Default)]
struct Meta {
    title: Option<String>,
    summary: Option<String>,
}

/// Prints one line per doc: folder and name, then title and summary.
fn list(project: &Path, folders: &[&str]) -> io::Result<()> {
    let mut rows = Vec::new();
    for folder in folders {
        for path in workspace::md_files(&project.join("docs").join(folder))? {
            let name = format!("{folder}/{}", workspace::stem(&path));
            let text = match fs::read_to_string(&path) {
                Ok(text) => text,
                Err(e) => {
                    rows.push((name, format!("(cannot read: {e})")));
                    continue;
                }
            };
            let line = match read_meta(&text) {
                Ok(meta) => match (meta.title, meta.summary) {
                    (Some(title), Some(summary)) => format!("{title} - {summary}"),
                    (Some(title), None) => title,
                    (None, Some(summary)) => summary,
                    (None, None) => String::new(),
                },
                Err(e) => format!("(bad frontmatter: {e})"),
            };
            rows.push((name, line));
        }
    }
    if rows.is_empty() {
        println!("No docs.");
    }
    let width = rows.iter().map(|(name, _)| name.len()).max().unwrap_or(0);
    for (name, line) in rows {
        println!("{name:<width$}  {line}");
    }
    Ok(())
}

/// Reads the YAML frontmatter between the leading `---` lines. A file without frontmatter
/// gives empty fields.
fn read_meta(text: &str) -> Result<Meta, yaml_serde::Error> {
    let Some(rest) = text
        .strip_prefix("---\n")
        .or_else(|| text.strip_prefix("---\r\n"))
    else {
        return Ok(Meta::default());
    };
    let end = rest.find("\n---").map_or(0, |i| i + 1);
    yaml_serde::from_str(&rest[..end])
}

/// Creates `docs/<folder>/<name>.md` from the doc template.
fn create(project: &Path, name: &str, folder: &str) -> io::Result<()> {
    use std::io::Write;

    workspace::check_name_free(project, name)?;
    let text = templater::doc(name, folder == "resources")?;
    let relative = format!("docs/{folder}/{name}.md");
    let path = project.join(&relative);
    fs::create_dir_all(path.parent().expect("the path has a docs folder as parent"))?;
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)?
        .write_all(text.as_bytes())?;
    println!("Created {relative}");
    Ok(())
}

/// Moves `docs/drafts/<name>.md` to `docs/permanent/`, never over an existing file.
fn promote(project: &Path, name: &str) -> io::Result<()> {
    let docs = project.join("docs");
    let from = docs.join("drafts").join(format!("{name}.md"));
    let to = docs.join("permanent").join(format!("{name}.md"));
    if !from.is_file() {
        let message = if to.is_file() {
            format!("{name} is already in docs/permanent/")
        } else {
            format!("no draft named {name} in docs/drafts/")
        };
        return Err(io::Error::new(ErrorKind::NotFound, message));
    }
    // shortcut: exists-then-rename can race with another writer; fine for one person at a
    // terminal.
    if to.exists() {
        return Err(io::Error::new(
            ErrorKind::AlreadyExists,
            format!("docs/permanent/{name}.md already exists"),
        ));
    }
    fs::rename(&from, &to)?;
    println!("Promoted {name} to docs/permanent/");
    Ok(())
}

/// Deletes the doc, then prints every file under `.project/` that still links to it.
fn delete(project: &Path, name: &str) -> io::Result<()> {
    let found: Vec<PathBuf> = DOC_FOLDERS
        .iter()
        .map(|folder| project.join("docs").join(folder).join(format!("{name}.md")))
        .filter(|path| path.is_file())
        .collect();
    let path = match found.as_slice() {
        [] => {
            return Err(io::Error::new(
                ErrorKind::NotFound,
                format!("no doc named {name} in docs/"),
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
    fs::remove_file(path)?;
    println!("Deleted {}", workspace::relative_path(project, path));

    let mut linking = Vec::new();
    for file in workspace::md_files_deep(project)? {
        if fs::read_to_string(&file).is_ok_and(|text| links_to(&text, name)) {
            linking.push(workspace::relative_path(project, &file));
        }
    }
    if !linking.is_empty() {
        println!("These files still link to [[{name}]]:");
        for file in linking {
            println!("  {file}");
        }
    }
    Ok(())
}

/// Returns true if `text` has `[[name]]`, `[[name|label]]` or `[[name#heading]]`.
fn links_to(text: &str, name: &str) -> bool {
    let needle = format!("[[{name}");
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
        let meta = read_meta(text).unwrap();
        assert_eq!(meta.title.as_deref(), Some("Auth: options"));
        assert_eq!(meta.summary.as_deref(), Some("Short."));
    }

    #[test]
    fn meta_handles_crlf_and_missing_frontmatter() {
        let meta = read_meta("---\r\ntitle: T\r\n---\r\nbody").unwrap();
        assert_eq!(meta.title.as_deref(), Some("T"));
        assert_eq!(read_meta("# No frontmatter").unwrap().title, None);
    }
}
