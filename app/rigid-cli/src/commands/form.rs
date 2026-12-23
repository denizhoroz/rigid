//! `rig form ...`: creates, fills, edits, lists and deletes decision forms in `.project/forms/`.

use std::fs::{self, OpenOptions};
use std::io::{self, ErrorKind, Write};
use std::ops::Range;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde::de::IgnoredAny;

use super::issue;
use crate::cli::{FormCommand, YesNo};
use crate::workspace::invalid;
use crate::{templater, workspace};

/// Runs one `rig form` subcommand.
pub fn run(command: FormCommand) -> io::Result<()> {
    let project = workspace::find()?;
    match command {
        FormCommand::New {
            name,
            context,
            author,
        } => create(&project, workspace::item_name(&name)?, &context, &author),
        FormCommand::List => list(&project),
        FormCommand::Set { name, completed } => {
            let (name, path) = find(&project, &name)?;
            let value = if completed == YesNo::Yes { "yes" } else { "no" };
            let text = workspace::read(&path)?;
            workspace::required_frontmatter::<IgnoredAny>(&text).map_err(|e| {
                invalid(format!(
                    "forms/{name}.md has bad frontmatter: {e}; fix it by hand"
                ))
            })?;
            let updated = workspace::set_field(&text, "completed", value).or_else(|e| {
                // A form made before the field existed: add the line below the first `---`.
                let (start, rest) = text.split_once('\n').ok_or(e)?;
                let cr = &start[3..];
                Ok::<_, io::Error>(format!("{start}\ncompleted: {value}{cr}\n{rest}"))
            })?;
            fs::write(&path, updated)?;
            println!("Set completed: {value} in forms/{name}.md");
            Ok(())
        }
        FormCommand::Delete { name } => delete(&project, &name),
        FormCommand::Add {
            name,
            question,
            choices,
            recommended,
        } => {
            let (name, path) = find(&project, &name)?;
            let text = workspace::read(&path)?;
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
            discard_answer,
        } => {
            if question.is_none() && choices.is_none() && recommended.is_none() {
                return Err(invalid(
                    "nothing to change; give --question, --choices or --recommended",
                ));
            }
            if choices.is_some() && recommended.is_none() {
                return Err(invalid(
                    "--choices needs --recommended: the old letter may not fit the new choices",
                ));
            }
            let (name, path) = find(&project, &name)?;
            let text = workspace::read(&path)?;
            let found = settled(&text, &name, number, discard_answer, "editing it")?;
            let block = &text[found.range.clone()];
            // Parts not given are read from the question as it is.
            let old = parse_question(block);
            let not_rig_format = || {
                invalid(format!(
                    "question {number} is not in the format rig writes; give --question, \
                     --choices and --recommended to replace all of it, or edit it by hand"
                ))
            };
            let title = match &question {
                Some(question) => question.as_str(),
                None => old.as_ref().ok_or_else(not_rig_format)?.title,
            };
            let choices = match choices {
                Some(choices) => choices,
                None => {
                    let old = old.as_ref().ok_or_else(not_rig_format)?;
                    old.choices.iter().map(|c| c.to_string()).collect()
                }
            };
            let recommended = match recommended {
                Some(recommended) => recommended,
                None => old
                    .as_ref()
                    .ok_or_else(not_rig_format)?
                    .recommended
                    .to_string(),
            };
            let new_block = templater::form_question(number, title, &choices, &recommended)?;
            fs::write(&path, replace_section(&text, found.range, &new_block))?;
            println!("Updated question {number} in forms/{name}.md");
            if found.answered {
                println!("Cleared the answer to question {number}");
            }
            Ok(())
        }
        FormCommand::Remove {
            name,
            number,
            discard_answer,
        } => {
            let (name, path) = find(&project, &name)?;
            let text = workspace::read(&path)?;
            let found = settled(&text, &name, number, discard_answer, "removing it")?;
            fs::write(&path, replace_section(&text, found.range, ""))?;
            println!("Removed question {number} from forms/{name}.md");
            Ok(())
        }
    }
}

/// Finds question `number`. An answered question is refused unless `discard_answer` is set,
/// so the user's answer is never lost or left on a question they did not answer.
/// `doing` names the change for the error, like `editing it`.
fn settled(
    text: &str,
    name: &str,
    number: usize,
    discard_answer: bool,
    doing: &str,
) -> io::Result<Question> {
    let found = questions(text)
        .into_iter()
        .find(|q| q.number == number)
        .ok_or_else(|| {
            io::Error::new(
                ErrorKind::NotFound,
                format!("forms/{name}.md has no question {number}"),
            )
        })?;
    if found.answered && !discard_answer {
        return Err(invalid(format!(
            "question {number} is answered; {doing} would drop the user's answer. \
             Add --discard-answer to do it anyway"
        )));
    }
    Ok(found)
}

/// A question block as `rig form add` writes it.
struct Parsed<'a> {
    title: &'a str,
    /// Choice texts, without `Other:` and without the `[R]` mark.
    choices: Vec<&'a str>,
    recommended: char,
}

/// Reads a question block: `## N. title`, then `- [ ] **A.** text` lines, the recommended
/// one ending in ` [R]`, and `Other:` last. None if the block is not in that format.
fn parse_question(block: &str) -> Option<Parsed<'_>> {
    let mut lines = block.lines();
    let title = lines
        .next()?
        .strip_prefix("## ")?
        .split_once(". ")?
        .1
        .trim();
    let mut choices = Vec::new();
    let mut recommended = None;
    for line in lines.filter(|line| line.starts_with("- [")) {
        // `- [ ] ` or `- [x] `, then `**A.** text`.
        let rest = line.get(5..)?.trim_start().strip_prefix("**")?;
        let (letter, text) = rest.split_once(".** ")?;
        let mut letters = letter.chars();
        let letter = letters.next().filter(|_| letters.next().is_none())?;
        let text = match text.strip_suffix(" [R]") {
            Some(text) => {
                recommended = Some(letter);
                text
            }
            None => text,
        };
        choices.push(text.trim());
    }
    choices.pop().filter(|last| last.starts_with("Other:"))?;
    Some(Parsed {
        title,
        choices,
        recommended: recommended?,
    })
}

/// Replaces the section at `range` with `block`, or drops it when `block` is empty, keeping
/// one blank line between sections.
fn replace_section(text: &str, range: Range<usize>, block: &str) -> String {
    let before = text[..range.start].trim_end();
    let after = text[range.end..].trim_start();
    let mut updated = String::from(before);
    if !block.is_empty() {
        updated.push_str("\n\n");
        updated.push_str(block.trim_end());
    }
    if after.is_empty() {
        updated.push('\n');
    } else {
        updated.push_str("\n\n");
        updated.push_str(after);
    }
    updated
}

/// Creates `forms/<name>.md` from the form template, with no questions yet.
fn create(project: &Path, name: &str, context: &str, author: &str) -> io::Result<()> {
    if workspace::is_issue_id(name) {
        return Err(io::Error::new(
            ErrorKind::InvalidInput,
            format!("{name} looks like an issue ID; pick another form name"),
        ));
    }
    let author = workspace::one_line("author", author)?;
    // Questions are `## N. ...` headings, so a heading in the context would add a fake one.
    let context = context.trim();
    if context.is_empty()
        || context
            .lines()
            .any(|line| line.trim_start().starts_with('#'))
    {
        return Err(io::Error::new(
            ErrorKind::InvalidInput,
            "the context must not be empty, and no line of it may start with #",
        ));
    }
    workspace::check_name_free(project, name)?;
    let text = templater::form(name, context, author)?;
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

/// Finds an existing form, and returns its name on disk and its path.
fn find(project: &Path, name: &str) -> io::Result<(String, PathBuf)> {
    let name = workspace::item_name(name)?;
    let path = workspace::find_md(&project.join("forms"), name)?.ok_or_else(|| {
        io::Error::new(
            ErrorKind::NotFound,
            format!("no form named {name} in forms/"),
        )
    })?;
    Ok((workspace::stem(&path), path))
}

/// One `## <number>. <question>` section of a form.
struct Question {
    number: usize,
    /// Where the section is in the file: its heading up to the next heading.
    range: Range<usize>,
    /// The user ticked a box, or wrote their own text after `Other:` or below it.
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
        let section = &text[start..end];
        let ticked = section
            .lines()
            .any(|line| line.starts_with("- [x]") || line.starts_with("- [X]"));
        // `Other:` is the last choice, so a choice whose text says "Other:" does not count.
        let other = section
            .rsplit_once("Other:")
            .is_some_and(|(_, answer)| !answer.trim().is_empty());
        let answered = ticked || other;
        found.push(Question {
            number,
            range: start..end,
            answered,
        });
    }
    found
}

/// Prints every form with its status: `waiting`, `answered`, or `empty` (no questions).
/// An answered form says whether the agent will ask more: `complete` or `more questions coming`.
fn list(project: &Path) -> io::Result<()> {
    let mut rows = Vec::new();
    for path in workspace::md_files(&project.join("forms"))? {
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(e) => {
                rows.push((workspace::stem(&path), format!("(cannot read: {e})")));
                continue;
            }
        };
        let found = questions(&text);
        let answered = found.iter().filter(|q| q.answered).count();
        let status = match (found.len(), answered) {
            (0, _) => "empty".to_string(),
            (total, done) if done == total => match completed(&text) {
                Ok(true) => "answered, complete".to_string(),
                Ok(false) => "answered, more questions coming".to_string(),
                Err(problem) => format!("answered ({problem})"),
            },
            (total, done) => format!("waiting ({done}/{total} answered)"),
        };
        rows.push((workspace::stem(&path), status));
    }
    if rows.is_empty() {
        println!("No forms.");
    }
    let mut out = io::stdout().lock();
    let width = rows.iter().map(|(name, _)| name.len()).max().unwrap_or(0);
    for (name, status) in rows {
        writeln!(out, "{name:<width$}  {status}")?;
    }
    Ok(())
}

/// Reads `completed:`. A form without it, made before the field existed, is not completed.
fn completed(text: &str) -> Result<bool, String> {
    #[derive(Deserialize, Default)]
    #[serde(default)]
    struct Meta {
        completed: Option<String>,
    }
    let meta: Meta =
        workspace::required_frontmatter(text).map_err(|e| format!("bad frontmatter: {e}"))?;
    match meta.completed.as_deref() {
        None | Some("no") => Ok(false),
        Some("yes") => Ok(true),
        Some(other) => Err(format!("completed must be yes or no, not {other:?}")),
    }
}

/// Deletes the form, then removes it from `blocked_by` in every open issue.
fn delete(project: &Path, name: &str) -> io::Result<()> {
    let (name, path) = find(project, name)?;
    fs::remove_file(path)?;
    println!("Deleted forms/{name}.md");
    unblock(project, &name)
}

/// Removes `name`, a form or an issue ID, from `blocked_by` in every open issue. Completed and
/// archived issues are a record, so they stay as they are.
pub(super) fn unblock(project: &Path, name: &str) -> io::Result<()> {
    for &status in issue::OPEN {
        for path in workspace::md_files(&project.join("issues").join(issue::name(status)))? {
            let relative = workspace::relative_path(project, &path);
            let updated = fs::read_to_string(&path)
                .map_err(|e| e.to_string())
                .and_then(|text| remove_blocker(&text, name));
            match updated {
                Ok(Some(updated)) => {
                    fs::write(&path, updated)?;
                    println!("Unblocked {relative}");
                }
                Ok(None) => {}
                Err(e) => {
                    eprintln!("rig: warning: skipped {relative}, so {name} may still block it: {e}")
                }
            }
        }
    }
    Ok(())
}

/// Removes `name` from `blocked_by` in the frontmatter, and keeps the rest of the file byte for
/// byte. Returns `None` if nothing changed, and an error if the frontmatter is broken.
fn remove_blocker(text: &str, name: &str) -> Result<Option<String>, String> {
    #[derive(Deserialize, Default)]
    #[serde(default)]
    struct Meta {
        blocked_by: Vec<String>,
    }
    let blockers = workspace::required_frontmatter::<Meta>(text)?.blocked_by;
    if !blockers.iter().any(|blocker| blocker == name) {
        return Ok(None);
    }
    let kept: Vec<String> = blockers
        .into_iter()
        .filter(|blocker| blocker != name)
        .map(issue::blocker)
        .collect();
    workspace::set_field(text, "blocked_by", &format!("[{}]", kept.join(", ")))
        .map(Some)
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn questions_report_numbers_and_answers() {
        let text = "## Context\n\n- [x] not a question\n\n## 1. A?\n\n- [ ] **A.** a\n\
                    - [X] **B.** b\n- [ ] **C.** Other:\n\n## 2. B?\n\n- [ ] **A.** a\n\
                    - [ ] **B.** Other: mine\n\n## 3. C?\n\n- [ ] **A.** Other: not mine\n\
                    - [ ] **B.** b\n- [ ] **C.** Other:\n";
        let found = questions(text);
        let summary: Vec<(usize, bool)> = found.iter().map(|q| (q.number, q.answered)).collect();
        assert_eq!(summary, [(1, true), (2, true), (3, false)]);
    }

    #[test]
    fn parse_question_reads_what_form_add_writes() {
        let block = templater::form_question(
            3,
            "Which login?",
            &["Email".into(), "GitHub. Or not".into()],
            "B",
        )
        .unwrap();
        let parsed = parse_question(&block).unwrap();
        assert_eq!(parsed.title, "Which login?");
        assert_eq!(parsed.choices, ["Email", "GitHub. Or not"]);
        assert_eq!(parsed.recommended, 'B');
        // Ticks and Other text do not matter.
        let answered = block.replace("- [ ] **A.**", "- [x] **A.**");
        assert!(parse_question(&answered).is_some());
        for broken in [
            "## 1. Q\n\n- [ ] **A.** a [R]\n",                  // no Other:
            "## 1. Q\n\n- [ ] **A.** a\n- [ ] **B.** Other:\n", // no [R]
            "## 1. Q\n\n- [ ] a [R]\n- [ ] **B.** Other:\n",    // no letter
        ] {
            assert!(parse_question(broken).is_none(), "{broken:?}");
        }
    }

    #[test]
    fn replace_section_keeps_one_blank_line_between_sections() {
        let text = "intro\n\n## 1. A\n\nx\n\n## 2. B\n\ny\n\n## 3. C\n\nz\n";
        let found = questions(text);
        assert_eq!(
            replace_section(text, found[1].range.clone(), ""),
            "intro\n\n## 1. A\n\nx\n\n## 3. C\n\nz\n"
        );
        assert_eq!(
            replace_section(text, found[2].range.clone(), ""),
            "intro\n\n## 1. A\n\nx\n\n## 2. B\n\ny\n"
        );
        assert_eq!(
            replace_section(text, found[0].range.clone(), "## 1. New\n\nq\n"),
            "intro\n\n## 1. New\n\nq\n\n## 2. B\n\ny\n\n## 3. C\n\nz\n"
        );
    }

    #[test]
    fn remove_blocker_edits_only_the_frontmatter_list() {
        let issue = "---\nid: i-aaaa\nblocked_by: [i-bbbb, auth, \"auth\"]  # ids and forms\n---\n\
                     blocked_by: [auth]\n";
        let updated = remove_blocker(issue, "auth").unwrap().unwrap();
        assert_eq!(
            updated,
            "---\nid: i-aaaa\nblocked_by: [i-bbbb]  # ids and forms\n---\nblocked_by: [auth]\n"
        );
        assert_eq!(
            remove_blocker(&updated, "auth"),
            Ok(None),
            "nothing left to remove"
        );
        let comma = "---\nblocked_by: [\"a, b\", \"c, d\"]\n---\n";
        assert_eq!(
            remove_blocker(comma, "a, b"),
            Ok(Some("---\nblocked_by: [\"c, d\"]\n---\n".into()))
        );
        assert!(remove_blocker("---\nblocked_by: [\n---\n", "a").is_err());
    }
}
