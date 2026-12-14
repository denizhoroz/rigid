//! `rig form ...`: creates, fills, lists and deletes decision forms in `.project/forms/`.

use std::fs::{self, OpenOptions};
use std::io::{self, ErrorKind};
use std::ops::Range;
use std::path::{Path, PathBuf};

use crate::cli::FormCommand;
use crate::{templater, workspace};

/// Runs one `rig form` subcommand.
pub fn run(command: FormCommand) -> io::Result<()> {
    let project = workspace::find()?;
    match command {
        FormCommand::New { name, context } => {
            create(&project, workspace::item_name(&name)?, &context)
        }
        FormCommand::List => list(&project),
        FormCommand::Delete { name } => delete(&project, workspace::item_name(&name)?),
        FormCommand::Add {
            name,
            question,
            choices,
            recommended,
        } => {
            let path = form_path(&project, &name)?;
            let text = fs::read_to_string(&path)?;
            let number = questions(&text).iter().map(|q| q.number).max().unwrap_or(0) + 1;
            let block = templater::form_question(number, &question, &choices, &recommended)?;
            fs::write(&path, format!("{}\n\n{block}", text.trim_end()))?;
            println!("Added question {number} to forms/{name}.md");
            Ok(())
        }
        FormCommand::Edit {
            name,
            number,
            question,
            choices,
            recommended,
        } => {
            let path = form_path(&project, &name)?;
            let text = fs::read_to_string(&path)?;
            let found = questions(&text).into_iter().find(|q| q.number == number);
            let Some(old) = found else {
                return Err(io::Error::new(
                    ErrorKind::NotFound,
                    format!("forms/{name}.md has no question {number}"),
                ));
            };
            let mut block = templater::form_question(number, &question, &choices, &recommended)?;
            if old.range.end < text.len() {
                block.push('\n');
            }
            let mut updated = text;
            updated.replace_range(old.range, &block);
            fs::write(&path, updated)?;
            println!("Replaced question {number} in forms/{name}.md; its answer is cleared");
            Ok(())
        }
    }
}

/// Creates `forms/<name>.md` from the form template, with no questions yet.
fn create(project: &Path, name: &str, context: &str) -> io::Result<()> {
    use std::io::Write;

    workspace::check_name_free(project, name)?;
    let text = templater::form(name, context)?;
    let path = project.join("forms").join(format!("{name}.md"));
    fs::create_dir_all(path.parent().expect("the path has forms/ as parent"))?;
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)?
        .write_all(text.as_bytes())?;
    println!("Created forms/{name}.md");
    Ok(())
}

/// Returns the path of an existing form.
fn form_path(project: &Path, name: &str) -> io::Result<PathBuf> {
    let name = workspace::item_name(name)?;
    let path = project.join("forms").join(format!("{name}.md"));
    if !path.is_file() {
        return Err(io::Error::new(
            ErrorKind::NotFound,
            format!("no form named {name} in forms/"),
        ));
    }
    Ok(path)
}

/// One `## <number>. <question>` section of a form.
struct Question {
    number: usize,
    /// Byte range from the heading up to the next `## ` heading or the end of the file.
    range: Range<usize>,
    /// The user wrote a letter after `Answer:` or their own text after `Other:`.
    answered: bool,
}

/// Finds the question sections of a form.
fn questions(text: &str) -> Vec<Question> {
    let mut headings: Vec<(usize, Option<usize>)> = Vec::new();
    let mut offset = 0;
    for line in text.split_inclusive('\n') {
        if let Some(heading) = line.strip_prefix("## ") {
            let number = heading.split_once(". ").and_then(|(n, _)| n.parse().ok());
            headings.push((offset, number));
        }
        offset += line.len();
    }

    let mut found = Vec::new();
    for (index, &(start, number)) in headings.iter().enumerate() {
        let Some(number) = number else { continue };
        let end = headings
            .get(index + 1)
            .map_or(text.len(), |&(next, _)| next);
        let answered = text[start..end].lines().any(|line| {
            let answer = line.strip_prefix("Answer:").map(str::trim);
            let other = line.split_once("Other:").map(|(_, rest)| rest.trim());
            answer.is_some_and(|a| !a.is_empty()) || other.is_some_and(|o| !o.is_empty())
        });
        found.push(Question {
            number,
            range: start..end,
            answered,
        });
    }
    found
}

/// Prints every form with its status: `waiting`, `answered`, or `empty` (no questions).
fn list(project: &Path) -> io::Result<()> {
    let mut rows = Vec::new();
    for path in workspace::md_files(&project.join("forms"))? {
        let found = questions(&fs::read_to_string(&path)?);
        let answered = found.iter().filter(|q| q.answered).count();
        let status = match (found.len(), answered) {
            (0, _) => "empty".to_string(),
            (total, done) if done == total => "answered".to_string(),
            (total, done) => format!("waiting ({done}/{total} answered)"),
        };
        rows.push((workspace::stem(&path), status));
    }
    if rows.is_empty() {
        println!("No forms.");
    }
    let width = rows.iter().map(|(name, _)| name.len()).max().unwrap_or(0);
    for (name, status) in rows {
        println!("{name:<width$}  {status}");
    }
    Ok(())
}

/// Deletes the form, then removes it from `blocked_by` in every issue.
fn delete(project: &Path, name: &str) -> io::Result<()> {
    fs::remove_file(form_path(project, name)?)?;
    println!("Deleted forms/{name}.md");
    for issue in workspace::md_files_deep(&project.join("issues"))? {
        let Ok(text) = fs::read_to_string(&issue) else {
            continue;
        };
        if let Some(updated) = remove_blocker(&text, name) {
            fs::write(&issue, updated)?;
            println!("Unblocked {}", workspace::relative_path(project, &issue));
        }
    }
    Ok(())
}

/// Removes `name` from the `blocked_by: [...]` line of the frontmatter, and keeps the rest of
/// the file byte for byte. Returns `None` if nothing changed.
// shortcut: handles the one-line `[a, b]` list of plain IDs and names that the issue template
// uses, not a YAML block list (`- a` lines) or `[[links]]`; upgrade when issues are written by
// hand that way.
fn remove_blocker(text: &str, name: &str) -> Option<String> {
    let mut updated = String::with_capacity(text.len());
    let mut changed = false;
    let mut in_frontmatter = false;
    for (index, line) in text.split_inclusive('\n').enumerate() {
        // Frontmatter is the block between a `---` first line and the next `---`.
        if line.trim_end() == "---" {
            in_frontmatter = index == 0;
        }
        let list = line
            .strip_prefix("blocked_by:")
            .filter(|_| in_frontmatter)
            .and_then(|rest| rest.split_once('['))
            .and_then(|(_, rest)| rest.split_once(']'));
        let Some((items, tail)) = list else {
            updated.push_str(line);
            continue;
        };
        let all: Vec<&str> = items
            .split(',')
            .map(str::trim)
            .filter(|i| !i.is_empty())
            .collect();
        let kept: Vec<&str> = all
            .iter()
            .copied()
            .filter(|item| item.trim_matches(['"', '\'']) != name)
            .collect();
        if kept.len() == all.len() {
            updated.push_str(line);
            continue;
        }
        changed = true;
        updated.push_str(&format!("blocked_by: [{}]{tail}", kept.join(", ")));
    }
    changed.then_some(updated)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn questions_report_numbers_ranges_and_answers() {
        let text = "## Context\n\nx\n\n## 1. A?\n\nAnswer: B\n\n## 2. B?\n\n- **C.** Other: \
                    mine\n\nAnswer:\n\n## 3. C?\n\nAnswer:\n";
        let found = questions(text);
        let summary: Vec<(usize, bool)> = found.iter().map(|q| (q.number, q.answered)).collect();
        assert_eq!(summary, [(1, true), (2, true), (3, false)]);
        assert!(
            text[found[2].range.clone()].starts_with("## 3. C?"),
            "range starts at heading"
        );
        assert_eq!(
            found[2].range.end,
            text.len(),
            "the last question runs to the end"
        );
    }

    #[test]
    fn remove_blocker_edits_only_the_frontmatter_list() {
        let issue = "---\nid: i-1\nblocked_by: [i-2, auth, \"auth\"]  # ids and forms\n---\n\
                     blocked_by: [auth]\n";
        let updated = remove_blocker(issue, "auth").unwrap();
        assert_eq!(
            updated,
            "---\nid: i-1\nblocked_by: [i-2]  # ids and forms\n---\nblocked_by: [auth]\n"
        );
        assert_eq!(
            remove_blocker(&updated, "auth"),
            None,
            "nothing left to remove"
        );
    }
}
