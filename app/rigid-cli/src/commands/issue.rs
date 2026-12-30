//! `rig issue ...`: creates, lists, changes and moves issues. An issue is one file,
//! `.project/issues/<status>/<id>.md`; the title lives only in its `title:` field.

use std::collections::HashSet;
use std::fs::{self, OpenOptions};
use std::hash::{BuildHasher, Hasher, RandomState};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};

use clap::ValueEnum;
use serde::Deserialize;

use crate::cli::{IssueCommand, IssueFields, IssueStatus};
use crate::workspace::{invalid, one_line, set_field};
use crate::{templater, workspace};

/// The statuses of issues that are still work; completed and archived ones are a record.
pub(super) const OPEN: &[IssueStatus] = &[
    IssueStatus::Backlog,
    IssueStatus::Todo,
    IssueStatus::InProgress,
    IssueStatus::InReview,
];

/// The most characters an issue's `name:` may have, so it stays a name and not a second title.
const MAX_NAME: usize = 30;

/// The frontmatter fields the issue commands read.
#[derive(Deserialize, Default)]
#[serde(default)]
struct Meta {
    name: Option<String>,
    title: Option<String>,
    #[serde(rename = "type")]
    kind: Option<String>,
    priority: Option<String>,
    labels: Vec<String>,
    blocked_by: Vec<String>,
    feature: Option<String>,
    parent: Option<String>,
    created_at: Option<String>,
}

/// Reads an issue's frontmatter, failing with the problem when it is missing or broken.
fn read_meta(id: &str, path: &Path) -> io::Result<Meta> {
    parse_meta(&workspace::read(path)?)
        .map_err(|e| invalid(format!("{id} has bad frontmatter: {e}")))
}

fn parse_meta(text: &str) -> Result<Meta, String> {
    let meta: Meta = workspace::required_frontmatter(text)?;
    bad_value(&meta).map_or(Ok(meta), Err)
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
            let title = one_line("title", &title)?;
            let author = one_line("author", &author)?;
            let id = new_id(&project);
            let text = templater::issue(&id, title, &name(kind), &name(priority), author)?;
            let text = apply(&project, &id, text, &fields)?;
            let path = project.join("issues/backlog").join(format!("{id}.md"));
            fs::create_dir_all(path.parent().expect("the path has backlog/ as parent"))?;
            OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)?
                .write_all(text.as_bytes())?;
            super::say(format_args!("Created {id} in issues/backlog/"))?;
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
            let mut text = workspace::read(&path)?;
            if let Some(title) = &title {
                let title = one_line("title", title)?;
                text = set_field(&text, "title", &templater::yaml(title.to_string()))?;
            }
            if let Some(priority) = priority {
                text = set_field(&text, "priority", &name(priority))?;
            }
            let nothing = title.is_none()
                && priority.is_none()
                && fields.name.is_none()
                && fields.area.is_none()
                && fields.parent.is_none()
                && fields.feature.is_none()
                && fields.blocked_by.is_none()
                && fields.label.is_none();
            if nothing {
                return Err(invalid("nothing to change; give at least one flag"));
            }
            fs::write(&path, apply(&project, &id, text, &fields)?)?;
            super::say(format_args!("Updated {id}"))?;
        }
        IssueCommand::Move {
            status: IssueStatus::Completed,
            ..
        } => {
            return Err(invalid(
                "only `rig issue approve` moves an issue to completed, after review",
            ));
        }
        IssueCommand::Move {
            id,
            status,
            feature,
        } => match feature {
            Some(feature) => move_feature(&project, feature, status)?,
            None => {
                let id = id.expect("clap requires an ID or --feature");
                move_issue(&project, &id, status)?;
            }
        },
        IssueCommand::Approve { id } => {
            let path = in_review(&project, &id)?;
            super::form::unblock(&project, &id)?;
            relocate(&project, &id, &path, IssueStatus::Completed)?;
            super::say(format_args!("Approved {id}: in-review → completed"))?;
        }
        IssueCommand::Reject { id, reason } => {
            let reason = one_line("reason", &reason)?;
            let path = in_review(&project, &id)?;
            // shortcut: reject takes no --author, so the CLI signs the reason, as archive does.
            let text = with_comment(
                &workspace::read(&path)?,
                "rig",
                &format!("Rejected: {reason}"),
            );
            fs::write(&path, text)?;
            relocate(&project, &id, &path, IssueStatus::InProgress)?;
            super::say(format_args!("Rejected {id}: in-review → in-progress"))?;
        }
        IssueCommand::Archive {
            id,
            reason,
            duplicate_of,
        } => {
            let reason = one_line("reason", &reason)?;
            let path = editable(&project, &id)?;
            let mut text = workspace::read(&path)?;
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
            super::say(format_args!("Archived {id}"))?;
        }
        IssueCommand::Comment { id, text, author } => {
            let author = one_line("author", &author)?;
            // A comment may span lines, but must say something.
            if text.trim().is_empty() {
                return Err(invalid("the comment must not be empty"));
            }
            let path = editable(&project, &id)?;
            let updated = with_comment(&workspace::read(&path)?, author, &text);
            fs::write(&path, updated)?;
            super::say(format_args!("Commented on {id}"))?;
        }
    }
    Ok(())
}

/// Prints one line per issue: ID, status, type, priority, `name: title`, and then its roadmap feature
/// and blockers. The oldest issue of each status comes first.
fn list(
    project: &Path,
    status: Option<IssueStatus>,
    kind: Option<String>,
    label: Option<String>,
) -> io::Result<()> {
    let statuses = match status {
        Some(status) => vec![status],
        // Completed and archived issues are listed only when asked.
        None => OPEN.to_vec(),
    };
    let mut rows = Vec::new();
    for status in statuses {
        let mut found = Vec::new();
        for path in workspace::md_files(&project.join("issues").join(name(status)))? {
            let meta = fs::read_to_string(&path)
                .map_err(|e| format!("(cannot read: {e})"))
                .and_then(|text| parse_meta(&text).map_err(|e| format!("(bad frontmatter: {e})")));
            let (created_at, row) = match meta {
                Ok(meta) => {
                    if kind.is_some() && meta.kind != kind
                        || label.as_ref().is_some_and(|l| !meta.labels.contains(l))
                    {
                        continue;
                    }
                    let short = meta.name.map(|n| format!("{n}: ")).unwrap_or_default();
                    let mut row = format!(
                        "{:<7}  {:<6}  {short}{}",
                        meta.kind.unwrap_or_default(),
                        meta.priority.unwrap_or_default(),
                        meta.title.as_deref().unwrap_or("(no title)")
                    );
                    let mut notes = Vec::new();
                    if let Some(feature) = meta.feature {
                        notes.push(format!("feature {feature}"));
                    }
                    if !meta.blocked_by.is_empty() {
                        notes.push(format!("blocked by {}", meta.blocked_by.join(", ")));
                    }
                    if !notes.is_empty() {
                        row += &format!("  [{}]", notes.join("; "));
                    }
                    (meta.created_at, row)
                }
                // A broken file is shown even when filtering, so it is not missed.
                Err(problem) => (None, problem),
            };
            let row = format!("{}  {:<11}  {row}", workspace::stem(&path), name(status));
            found.push((created_at, row));
        }
        // The times are all UTC in one format, so they sort as text.
        found.sort();
        rows.extend(found.into_iter().map(|(_, row)| row));
    }
    if rows.is_empty() {
        super::say(format_args!("No issues."))?;
    }
    let mut out = io::stdout().lock();
    for row in rows {
        writeln!(out, "{}", row.trim_end())?;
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
        (Backlog, Todo) | (Todo, InProgress) | (InProgress, InReview)
    );
    if !allowed {
        return Err(invalid(format!(
            "cannot move {id} from {} to {}; issues go backlog → todo → in-progress → \
             in-review, then `rig issue approve` or `rig issue reject`",
            name(from),
            name(to)
        )));
    }
    let meta = read_meta(id, &path)?;
    if to == InProgress && !meta.blocked_by.is_empty() {
        let mut finished = false;
        let blockers: Vec<String> = meta
            .blocked_by
            .iter()
            .map(|blocker| match find(project, blocker) {
                Ok((status @ (Completed | Archived), _)) => {
                    finished = true;
                    format!("{blocker} ({})", name(status))
                }
                _ => blocker.clone(),
            })
            .collect();
        let hint = if finished {
            format!("; clear finished blockers with `rig issue set {id} --blocked-by <the rest>`")
        } else {
            String::new()
        };
        return Err(invalid(format!(
            "{id} is blocked by {}{hint}",
            blockers.join(", ")
        )));
    }
    relocate(project, id, &path, to)?;
    super::say(format_args!("Moved {id}: {} → {}", name(from), name(to)))?;
    Ok(())
}

/// Moves every open issue whose `feature:` is `feature` one step to `to`. An issue that
/// cannot make the step is skipped with its reason; fails only if none moved.
fn move_feature(project: &Path, feature: (usize, usize), to: IssueStatus) -> io::Result<()> {
    let value = format!("{}.{}", feature.0, feature.1);
    super::map::check_feature(project, feature)?;
    let (mut moved, mut matched) = (0, 0);
    // Issues already in `to` stay.
    for &from in OPEN.iter().filter(|&&from| from != to) {
        for path in workspace::md_files(&project.join("issues").join(name(from)))? {
            let id = workspace::stem(&path);
            let meta = match read_meta(&id, &path) {
                Ok(meta) => meta,
                // Its feature cannot be read, so it is named in case it is one of these.
                Err(e) => {
                    super::say(format_args!("Skipped {id}: {e}"))?;
                    continue;
                }
            };
            if meta.feature.as_deref() != Some(value.as_str()) {
                continue;
            }
            matched += 1;
            match move_issue(project, &id, to) {
                Ok(()) => moved += 1,
                Err(e) => super::say(format_args!("Skipped {id}: {e}"))?,
            }
        }
    }
    if matched == 0 {
        return Err(invalid(format!(
            "Feature {value} has no open issue outside {}",
            name(to)
        )));
    }
    if moved == 0 {
        return Err(invalid(format!(
            "no issue of Feature {value} moved to {}",
            name(to)
        )));
    }
    Ok(())
}

/// Finds an issue that waits for review: only those can be approved or rejected.
fn in_review(project: &Path, id: &str) -> io::Result<PathBuf> {
    match find(project, id)? {
        (IssueStatus::InReview, path) => read_meta(id, &path).map(|_| path),
        (status, _) => Err(invalid(format!(
            "{id} is {}; only in-review issues can be approved or rejected",
            name(status)
        ))),
    }
}

/// Moves the issue file at `path` into the `to` status folder.
fn relocate(project: &Path, id: &str, path: &Path, to: IssueStatus) -> io::Result<()> {
    let folder = project.join("issues").join(name(to));
    fs::create_dir_all(&folder)?;
    fs::rename(path, folder.join(format!("{id}.md")))
}

/// Writes the optional fields shared by `new` and `set` into the frontmatter.
fn apply(project: &Path, id: &str, mut text: String, fields: &IssueFields) -> io::Result<String> {
    if let Some(short) = &fields.name {
        let short = short.trim();
        if !short.is_empty() {
            one_line("name", short)?;
        }
        if short.chars().count() > MAX_NAME {
            return Err(invalid(format!(
                "the name must have at most {MAX_NAME} characters; the title holds the rest"
            )));
        }
        text = set_field(&text, "name", &or_null(templater::yaml(short.to_string())))?;
    }
    if let Some(area) = &fields.area {
        let area = area.trim();
        if !area.is_empty() {
            one_line("area", area)?;
        }
        text = set_field(&text, "area", &or_null(templater::yaml(area.to_string())))?;
    }
    if let Some(parent) = &fields.parent {
        if !parent.is_empty() {
            if parent == id {
                return Err(invalid("an issue cannot be its own parent"));
            }
            find(project, parent)?;
            if reaches(project, parent, id, |meta| {
                meta.parent.into_iter().collect()
            }) {
                return Err(invalid(format!(
                    "{id} cannot have parent {parent}: {id} is already above {parent}"
                )));
            }
        }
        text = set_field(&text, "parent", &or_null(parent.clone()))?;
    }
    if let Some(feature) = &fields.feature {
        let value = if feature.is_empty() {
            "null".to_string()
        } else {
            let number = crate::cli::feature_number(feature).map_err(invalid)?;
            super::map::check_feature(project, number)?;
            // Quoted: a bare 1.10 is the YAML number 1.1.
            templater::yaml(format!("{}.{}", number.0, number.1))
        };
        text = set_field(&text, "feature", &value)?;
    }
    if let Some(blockers) = &fields.blocked_by {
        let mut items = Vec::new();
        for blocker in blockers {
            if workspace::is_issue_id(blocker) {
                if blocker == id {
                    return Err(invalid("an issue cannot block itself"));
                }
                if let (status @ (IssueStatus::Completed | IssueStatus::Archived), _) =
                    find(project, blocker)?
                {
                    return Err(invalid(format!(
                        "{blocker} is {}, so it cannot block {id}; leave it out",
                        name(status)
                    )));
                }
                if reaches(project, blocker, id, |meta| meta.blocked_by) {
                    return Err(invalid(format!(
                        "{id} cannot be blocked by {blocker}: {blocker} already waits for {id}"
                    )));
                }
                items.push(self::blocker(blocker.clone()));
            } else {
                let form = workspace::item_name(blocker)?;
                let path = workspace::find_md(&project.join("forms"), form)?.ok_or_else(|| {
                    io::Error::new(
                        ErrorKind::NotFound,
                        format!("no issue or form named {blocker}"),
                    )
                })?;
                items.push(self::blocker(workspace::stem(&path)));
            }
        }
        dedupe(&mut items);
        text = set_field(&text, "blocked_by", &format!("[{}]", items.join(", ")))?;
    }
    if let Some(labels) = &fields.label {
        for label in labels {
            one_line("label", label)?;
        }
        let mut items: Vec<String> = labels
            .iter()
            .map(|l| templater::yaml(l.trim().to_string()))
            .collect();
        dedupe(&mut items);
        text = set_field(&text, "labels", &format!("[{}]", items.join(", ")))?;
    }
    Ok(text)
}

/// A `blocked_by` item as YAML: an issue ID as it is, a form name quoted.
pub(super) fn blocker(name: String) -> String {
    if workspace::is_issue_id(&name) {
        name
    } else {
        templater::yaml(name)
    }
}

/// Finds an issue in any status folder. An ID in two folders, which a git merge can leave, is
/// an error: moving one copy could overwrite the other.
fn find(project: &Path, id: &str) -> io::Result<(IssueStatus, PathBuf)> {
    if !workspace::is_issue_id(id) {
        return Err(invalid(format!("{id:?} is not an issue ID like i-g3js")));
    }
    let mut found: Vec<(IssueStatus, PathBuf)> = IssueStatus::value_variants()
        .iter()
        .map(|&status| {
            let path = project
                .join("issues")
                .join(name(status))
                .join(format!("{id}.md"));
            (status, path)
        })
        .filter(|(_, path)| path.is_file())
        .collect();
    match found.len() {
        0 => Err(io::Error::new(
            ErrorKind::NotFound,
            format!("no issue {id}"),
        )),
        1 => Ok(found.remove(0)),
        _ => {
            let folders: Vec<String> = found.iter().map(|&(status, _)| name(status)).collect();
            Err(invalid(format!(
                "{id} is in more than one folder: {}; delete the wrong copy by hand",
                folders.join(", ")
            )))
        }
    }
}

/// Finds an issue that may still change: completed and archived issues are a record.
fn editable(project: &Path, id: &str) -> io::Result<PathBuf> {
    match find(project, id)? {
        (status @ (IssueStatus::Completed | IssueStatus::Archived), _) => Err(invalid(format!(
            "{id} is {}; completed and archived issues are not changed",
            name(status)
        ))),
        (_, path) => read_meta(id, &path).map(|_| path),
    }
}

/// True if following `next` from issue `from` reaches issue `target`. Issues that cannot be
/// read, and loops already in the files, end the walk instead of hanging it.
fn reaches(project: &Path, from: &str, target: &str, next: fn(Meta) -> Vec<String>) -> bool {
    let mut seen = HashSet::new();
    let mut todo = vec![from.to_string()];
    while let Some(id) = todo.pop() {
        if id == target {
            return true;
        }
        if !workspace::is_issue_id(&id) || !seen.insert(id.clone()) {
            continue;
        }
        if let Ok((_, path)) = find(project, &id)
            && let Ok(meta) = read_meta(&id, &path)
        {
            todo.extend(next(meta));
        }
    }
    false
}

/// The problem with a `type` or `priority` value no command would write, if any.
fn bad_value(meta: &Meta) -> Option<String> {
    let check = |field: &str, value: &Option<String>, allowed: &[&str]| {
        let problem = match value.as_deref() {
            Some(v) if allowed.contains(&v) => return None,
            Some(v) => format!("{v} is not"),
            None => "is missing; give".into(),
        };
        Some(format!("{field}: {problem} one of {}", allowed.join(", ")))
    };
    check("type", &meta.kind, &["task", "bug", "feature"])
        .or_else(|| check("priority", &meta.priority, &["high", "medium", "low"]))
}

/// Removes repeated items and keeps the first of each, in order.
fn dedupe(items: &mut Vec<String>) {
    let mut seen = HashSet::new();
    items.retain(|item| seen.insert(item.clone()));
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
        if matches!(find(project, &id), Err(e) if e.kind() == ErrorKind::NotFound) {
            return id;
        }
    }
}

/// Appends a comment, `### <author> · <time>` and the text, at the end of the file, where
/// `## Comments` is the last section. The heading is added if the file has none.
// shortcut: a section written by hand below `## Comments` gets the comment instead. A `## ` line
// can also be part of an older comment, so inserting above it could cut that comment in two.
fn with_comment(text: &str, author: &str, comment: &str) -> String {
    let heading = if text.lines().any(|line| line.trim_end() == "## Comments") {
        ""
    } else {
        "\n\n## Comments"
    };
    let added = format!(
        "{heading}\n\n### {author} · {}\n\n{}\n",
        templater::now_utc(),
        comment.trim().replace("\r\n", "\n")
    );
    // Keep the file's line endings: a CRLF file gets a CRLF comment.
    let added = if text.contains("\r\n") {
        added.replace('\n', "\r\n")
    } else {
        added
    };
    format!("{}{added}", text.trim_end())
}

/// The command-line name of a value, which is also its frontmatter text or folder name.
pub(super) fn name(value: impl ValueEnum) -> String {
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
