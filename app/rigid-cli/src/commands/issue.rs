//! `rig issue ...`: creates, lists, changes and moves issues. An issue is one file,
//! `.project/issues/<status>/<id>.md`; the title lives only in its `title:` field.

use std::fs::{self, OpenOptions};
use std::hash::{BuildHasher, Hasher, RandomState};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};

use clap::ValueEnum;
use serde::Deserialize;

use crate::cli::{IssueCommand, IssueFields, IssueStatus};
use crate::{templater, workspace};

/// The frontmatter fields the issue commands read.
#[derive(Deserialize, Default)]
#[serde(default)]
struct Meta {
    title: Option<String>,
    #[serde(rename = "type")]
    kind: Option<String>,
    priority: Option<String>,
    labels: Vec<String>,
    blocked_by: Vec<String>,
}

/// Runs one `rig issue` subcommand.
pub fn run(command: IssueCommand) -> io::Result<()> {
    let project = workspace::find()?;
    match command {
        IssueCommand::New {
            title,
            kind,
            author,
            priority,
            fields,
        } => {
            one_line("title", &title)?;
            one_line("author", &author)?;
            let id = new_id(&project);
            let text = templater::issue(&id, &title, &name(kind), &name(priority), &author)?;
            let text = apply(&project, &id, text, &fields)?;
            let path = project.join("issues/backlog").join(format!("{id}.md"));
            fs::create_dir_all(path.parent().expect("the path has backlog/ as parent"))?;
            OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)?
                .write_all(text.as_bytes())?;
            println!("Created {id} in issues/backlog/");
        }
        IssueCommand::List {
            status,
            kind,
            label,
        } => list(&project, status, kind.map(name), label)?,
        IssueCommand::Set {
            id,
            title,
            priority,
            fields,
        } => {
            let path = editable(&project, &id)?;
            let mut text = fs::read_to_string(&path)?;
            if let Some(title) = &title {
                one_line("title", title)?;
                text = set_field(&text, "title", &templater::yaml(title.clone()))?;
            }
            if let Some(priority) = priority {
                text = set_field(&text, "priority", &name(priority))?;
            }
            let nothing = title.is_none()
                && priority.is_none()
                && fields.area.is_none()
                && fields.parent.is_none()
                && fields.blocked_by.is_none()
                && fields.label.is_none();
            if nothing {
                return Err(invalid("nothing to change; give at least one flag"));
            }
            fs::write(&path, apply(&project, &id, text, &fields)?)?;
            println!("Updated {id}");
        }
        IssueCommand::Move { id, status } => move_issue(&project, &id, status)?,
        IssueCommand::Archive {
            id,
            reason,
            duplicate_of,
        } => {
            one_line("reason", &reason)?;
            let path = editable(&project, &id)?;
            let mut text = fs::read_to_string(&path)?;
            if let Some(original) = &duplicate_of {
                if *original == id {
                    return Err(invalid("an issue cannot duplicate itself"));
                }
                find(&project, original)?;
                text = set_field(&text, "duplicate_of", original)?;
            }
            // shortcut: archive takes no --author, so the CLI signs the reason; add --author
            // if who archived matters.
            let text = with_comment(&text, "rig", &format!("Archived: {reason}"));
            fs::write(&path, text)?;
            relocate(&project, &id, &path, IssueStatus::Archived)?;
            println!("Archived {id}");
        }
        IssueCommand::Comment { id, text, author } => {
            one_line("author", &author)?;
            // A comment may span lines, but must say something.
            if text.trim().is_empty() {
                return Err(invalid("the comment must not be empty"));
            }
            let path = editable(&project, &id)?;
            let updated = with_comment(&fs::read_to_string(&path)?, &author, &text);
            fs::write(&path, updated)?;
            println!("Commented on {id}");
        }
    }
    Ok(())
}

/// Prints one line per issue: ID, status, type, priority and title.
fn list(
    project: &Path,
    status: Option<IssueStatus>,
    kind: Option<String>,
    label: Option<String>,
) -> io::Result<()> {
    let statuses = match status {
        Some(status) => vec![status],
        // Completed and archived issues are a record, not work: list them only when asked.
        None => IssueStatus::value_variants()[..4].to_vec(),
    };
    let mut rows = Vec::new();
    for status in statuses {
        for path in workspace::md_files(&project.join("issues").join(name(status)))? {
            let meta = fs::read_to_string(&path)
                .map_err(|e| format!("(cannot read: {e})"))
                .and_then(|text| {
                    workspace::frontmatter::<Meta>(&text)
                        .map_err(|e| format!("(bad frontmatter: {e})"))
                });
            let row = match meta {
                Ok(meta) => {
                    if kind.is_some() && meta.kind != kind
                        || label.as_ref().is_some_and(|l| !meta.labels.contains(l))
                    {
                        continue;
                    }
                    format!(
                        "{:<7}  {:<6}  {}",
                        meta.kind.unwrap_or_default(),
                        meta.priority.unwrap_or_default(),
                        meta.title.unwrap_or_default()
                    )
                }
                // A broken file is shown even when filtering, so it is not missed.
                Err(problem) => problem,
            };
            rows.push(format!(
                "{}  {:<11}  {row}",
                workspace::stem(&path),
                name(status)
            ));
        }
    }
    if rows.is_empty() {
        println!("No issues.");
    }
    for row in rows {
        println!("{}", row.trim_end());
    }
    Ok(())
}

/// Moves an issue one step along the workflow in the README.
fn move_issue(project: &Path, id: &str, to: IssueStatus) -> io::Result<()> {
    use IssueStatus::*;
    let (from, path) = find(project, id)?;
    if to == Archived {
        return Err(invalid("use `rig issue archive` to archive an issue"));
    }
    let allowed = matches!(
        (from, to),
        (Backlog, Todo)
            | (Todo, InProgress)
            | (InProgress, InReview)
            | (InReview, Completed)
            | (InReview, InProgress)
    );
    if !allowed {
        return Err(invalid(&format!(
            "cannot move {id} from {} to {}; issues go backlog → todo → in-progress → \
             in-review → completed, or in-review → in-progress",
            name(from),
            name(to)
        )));
    }
    if to == InProgress {
        let meta: Meta = workspace::frontmatter(&fs::read_to_string(&path)?)
            .map_err(|e| invalid(&format!("{id} has bad frontmatter: {e}")))?;
        if !meta.blocked_by.is_empty() {
            return Err(invalid(&format!(
                "{id} is blocked by {}",
                meta.blocked_by.join(", ")
            )));
        }
    }
    relocate(project, id, &path, to)?;
    println!("Moved {id}: {} → {}", name(from), name(to));
    Ok(())
}

/// Moves the issue file at `path` into the `to` status folder.
fn relocate(project: &Path, id: &str, path: &Path, to: IssueStatus) -> io::Result<()> {
    let folder = project.join("issues").join(name(to));
    fs::create_dir_all(&folder)?;
    fs::rename(path, folder.join(format!("{id}.md")))
}

/// Writes the optional fields shared by `new` and `set` into the frontmatter.
fn apply(project: &Path, id: &str, mut text: String, fields: &IssueFields) -> io::Result<String> {
    if let Some(area) = &fields.area {
        one_line("area", area)?;
        text = set_field(&text, "area", &or_null(templater::yaml(area.clone())))?;
    }
    if let Some(parent) = &fields.parent {
        if !parent.is_empty() {
            if parent == id {
                return Err(invalid("an issue cannot be its own parent"));
            }
            find(project, parent)?;
        }
        text = set_field(&text, "parent", &or_null(parent.clone()))?;
    }
    if let Some(blockers) = &fields.blocked_by {
        let mut items = Vec::new();
        for blocker in blockers {
            if workspace::is_issue_id(blocker) {
                if blocker == id {
                    return Err(invalid("an issue cannot block itself"));
                }
                find(project, blocker)?;
                items.push(blocker.clone());
            } else {
                let form = workspace::item_name(blocker)?;
                if !project.join("forms").join(format!("{form}.md")).is_file() {
                    return Err(io::Error::new(
                        ErrorKind::NotFound,
                        format!("no issue or form named {blocker}"),
                    ));
                }
                items.push(templater::yaml(form.to_string()));
            }
        }
        text = set_field(&text, "blocked_by", &format!("[{}]", items.join(", ")))?;
    }
    if let Some(labels) = &fields.label {
        for label in labels {
            one_line("label", label)?;
        }
        let items: Vec<String> = labels.iter().map(|l| templater::yaml(l.clone())).collect();
        text = set_field(&text, "labels", &format!("[{}]", items.join(", ")))?;
    }
    Ok(text)
}

/// Finds an issue in any status folder.
fn find(project: &Path, id: &str) -> io::Result<(IssueStatus, PathBuf)> {
    if !workspace::is_issue_id(id) {
        return Err(invalid(&format!("{id:?} is not an issue ID like i-g3js")));
    }
    IssueStatus::value_variants()
        .iter()
        .map(|&status| {
            let path = project
                .join("issues")
                .join(name(status))
                .join(format!("{id}.md"));
            (status, path)
        })
        .find(|(_, path)| path.is_file())
        .ok_or_else(|| io::Error::new(ErrorKind::NotFound, format!("no issue {id}")))
}

/// Finds an issue that may still change: completed and archived issues are a record.
fn editable(project: &Path, id: &str) -> io::Result<PathBuf> {
    match find(project, id)? {
        (status @ (IssueStatus::Completed | IssueStatus::Archived), _) => Err(invalid(&format!(
            "{id} is {}; completed and archived issues are not changed",
            name(status)
        ))),
        (_, path) => Ok(path),
    }
}

/// Picks a random ID that no issue uses yet.
fn new_id(project: &Path) -> String {
    loop {
        // Each RandomState has fresh random keys, so an empty hash is a random number.
        let mut n = RandomState::new().build_hasher().finish();
        let id: String = (0..4)
            .map(|_| {
                let c = char::from_digit((n % 36) as u32, 36).expect("n % 36 is a base-36 digit");
                n /= 36;
                c
            })
            .collect();
        let id = format!("i-{id}");
        if find(project, &id).is_err() {
            return id;
        }
    }
}

/// Replaces the value of `key:` in the frontmatter, and keeps the line's comment and the
/// rest of the file byte for byte.
fn set_field(text: &str, key: &str, value: &str) -> io::Result<String> {
    let mut updated = String::with_capacity(text.len() + value.len());
    let mut found = false;
    let mut in_frontmatter = false;
    for (index, line) in text.split_inclusive('\n').enumerate() {
        if line.trim_end() == "---" {
            in_frontmatter = index == 0;
        }
        let rest = line
            .strip_prefix(key)
            .and_then(|rest| rest.strip_prefix(':'))
            .filter(|_| in_frontmatter && !found);
        match rest {
            Some(rest) => {
                found = true;
                updated.push_str(&format!("{key}: {value}{}", after_value(rest)));
            }
            None => updated.push_str(line),
        }
    }
    if !found {
        return Err(invalid(&format!("the issue has no `{key}:` field")));
    }
    Ok(updated)
}

/// Returns what follows a YAML value on its line: spaces, the `# comment`, the line ending.
fn after_value(rest: &str) -> &str {
    let body = rest.trim_start();
    let end = match body.as_bytes().first() {
        Some(b'"') => {
            let mut escaped = false;
            body.char_indices()
                .skip(1)
                .find(|&(_, c)| {
                    let closing = c == '"' && !escaped;
                    escaped = c == '\\' && !escaped;
                    closing
                })
                .map_or(body.len(), |(i, _)| i + 1)
        }
        Some(b'[') => body.find(']').map_or(body.len(), |i| i + 1),
        // A plain value ends where its comment starts.
        _ => {
            let comment = body.find(" #").unwrap_or(body.len());
            body[..comment].trim_end().len()
        }
    };
    &body[end..]
}

/// Appends a comment, `### <author> · <time>` and the text, after the last section.
fn with_comment(text: &str, author: &str, comment: &str) -> String {
    format!(
        "{}\n\n### {author} · {}\n\n{}\n",
        text.trim_end(),
        templater::now_utc(),
        comment.trim()
    )
}

/// The command-line name of a value, which is also its frontmatter text or folder name.
fn name(value: impl ValueEnum) -> String {
    value
        .to_possible_value()
        .expect("no variant is skipped")
        .get_name()
        .to_string()
}

fn or_null(value: String) -> String {
    if value.is_empty() {
        "null".into()
    } else {
        value
    }
}

fn one_line(what: &str, value: &str) -> io::Result<()> {
    if value.trim().is_empty() && what != "area" || value.contains(['\n', '\r']) {
        return Err(invalid(&format!("the {what} must be one non-empty line")));
    }
    Ok(())
}

fn invalid(message: &str) -> io::Error {
    io::Error::new(ErrorKind::InvalidInput, message)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_field_keeps_comments_and_body() {
        let text = "---\ntitle: \"A # b\"  # note\narea: null               # optional\n\
                    blocked_by: [i-aaaa]  # ids\n---\narea: body\n";
        let text = set_field(text, "title", "\"New\"").unwrap();
        let text = set_field(&text, "area", "\"auth\"").unwrap();
        let text = set_field(&text, "blocked_by", "[]").unwrap();
        assert_eq!(
            text,
            "---\ntitle: \"New\"  # note\narea: \"auth\"               # optional\n\
             blocked_by: []  # ids\n---\narea: body\n"
        );
        assert!(set_field(&text, "missing", "x").is_err());
    }

    #[test]
    fn after_value_handles_escaped_quotes_and_crlf() {
        assert_eq!(after_value(" \"a \\\" # b\" # c\r\n"), " # c\r\n");
        assert_eq!(after_value(" plain\r\n"), "\r\n");
    }
}
