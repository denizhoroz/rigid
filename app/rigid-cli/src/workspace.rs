//! Finds the workspace that commands work on, and the names and files inside it.

use std::env;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;

/// Note folders under `.project/notes/`, in listing order. `assets/` holds files, not notes.
pub const NOTE_FOLDERS: &[&str] = &["resources", "drafts", "permanent"];

/// Returns the `.project/` folder of the current folder or its nearest parent, the way git
/// finds `.git/`. Fails if there is none, or if it has no `config.yaml`.
pub fn find() -> io::Result<PathBuf> {
    let current_dir = env::current_dir()?;
    let project = current_dir
        .ancestors()
        .map(|dir| dir.join(".project"))
        .find(|project| project.is_dir())
        .ok_or_else(|| {
            io::Error::new(
                ErrorKind::NotFound,
                "no .project/ found here or in any parent folder; run `rig init` first",
            )
        })?;
    if !project.join("config.yaml").is_file() {
        return Err(io::Error::new(
            ErrorKind::NotFound,
            format!(
                "{} is broken: no config.yaml found; restore it, or write it by hand as \
                 `rig docs format/config` shows",
                project.display()
            ),
        ));
    }
    Ok(project)
}

/// Checks a note or form name. Accepts `<name>` or `<name>.md`, trims spaces, and returns
/// `<name>`. Rejects anything but a plain file name, so `../../ROADMAP` or `C:/x` can never
/// reach a file outside its folder, and `#`, `|`, `[` and `]`, which break `[[name]]` links.
pub fn item_name(name: &str) -> io::Result<&str> {
    let name = name.trim();
    let name = name.strip_suffix(".md").unwrap_or(name).trim_end();
    let problem = if name.starts_with('.') {
        Some("it starts with `.`".to_string())
    } else if name.contains(['#', '[', ']']) {
        Some("`#`, `[` and `]` break [[name]] links".to_string())
    } else {
        file_name_problem(name)
    };
    match problem {
        Some(problem) => Err(io::Error::new(
            ErrorKind::InvalidInput,
            format!(
                "invalid name {name:?}: {problem}; use a plain file name like <name> or <name>.md"
            ),
        )),
        None => Ok(name),
    }
}

/// Why `name` cannot be a file or folder name on every platform, or `None` if it can.
pub fn file_name_problem(name: &str) -> Option<String> {
    const RESERVED: &[&str] = &[
        "con", "prn", "aux", "nul", "com1", "com2", "com3", "com4", "com5", "com6", "com7", "com8",
        "com9", "lpt1", "lpt2", "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9",
    ];
    let stem = name
        .split('.')
        .next()
        .unwrap_or(name)
        .trim_end()
        .to_ascii_lowercase();
    if name.trim().is_empty() {
        Some("it is empty".into())
    } else if let Some(c) = name
        .chars()
        .find(|c| c.is_control() || r#"/\:*?"<>|"#.contains(*c))
    {
        Some(format!("it contains {c:?}"))
    } else if name != name.trim() || name.ends_with('.') {
        Some("it starts or ends with a space, or ends with `.`".into())
    } else if RESERVED.contains(&stem.as_str()) {
        Some(format!("{stem:?} is reserved on Windows"))
    } else {
        None
    }
}

/// Fails if a note or form already uses `name`: names are unique across `notes/` and `forms/`.
pub fn check_name_free(project: &Path, name: &str) -> io::Result<()> {
    let taken: Option<String> = NOTE_FOLDERS
        .iter()
        .map(|folder| format!("notes/{folder}/{name}.md"))
        .chain([format!("forms/{name}.md")])
        .find(|path| project.join(path).exists());
    match taken {
        Some(path) => Err(io::Error::new(
            ErrorKind::AlreadyExists,
            format!("{path} already exists; note and form names must be unique"),
        )),
        None => Ok(()),
    }
}

/// Checks that `text` is one line with something in it, and returns it trimmed. `what` names
/// the value in the error, like `question` or `author`.
pub fn one_line<'a>(what: &str, text: &'a str) -> io::Result<&'a str> {
    let text = text.trim();
    if text.is_empty() || text.contains(['\n', '\r']) {
        return Err(invalid(format!("the {what} must be one non-empty line")));
    }
    Ok(text)
}

/// The error for input a command refuses.
pub fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(ErrorKind::InvalidInput, message.into())
}

/// True for an issue ID: `i-` and 4 characters from `a-z0-9`, like `i-g3js`.
pub fn is_issue_id(name: &str) -> bool {
    name.strip_prefix("i-").is_some_and(|rest| {
        rest.len() == 4
            && rest
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
    })
}

/// Reads the YAML frontmatter between the leading `---` lines. A file without frontmatter
/// gives the default; one whose `---` is never closed is an error, and so is one with a byte
/// order mark, which hides the first `---`.
pub fn frontmatter<T: DeserializeOwned + Default>(text: &str) -> Result<T, String> {
    if text.starts_with('\u{feff}') {
        return Err("the file starts with a byte order mark; save it as UTF-8 without BOM".into());
    }
    let Some(rest) = text
        .strip_prefix("---\n")
        .or_else(|| text.strip_prefix("---\r\n"))
    else {
        return Ok(T::default());
    };
    let end = if rest.starts_with("---") {
        0
    } else {
        rest.find("\n---")
            .map(|i| i + 1)
            .ok_or("the frontmatter has no closing `---` line")?
    };
    // With the first `---`, so the line numbers in errors are the ones in the file.
    let end = text.len() - rest.len() + end;
    yaml_serde::from_str(&text[..end]).map_err(|e| e.to_string())
}

/// Like [`frontmatter`], for issues and forms: `rig` never writes one without frontmatter, so a
/// file that does not start with it is broken.
pub fn required_frontmatter<T: DeserializeOwned + Default>(text: &str) -> Result<T, String> {
    let meta = frontmatter(text)?;
    if text.lines().next() != Some("---") {
        return Err("the file does not start with `---` frontmatter".into());
    }
    Ok(meta)
}

/// Reads a file, and names it in the error.
pub fn read(path: &Path) -> io::Result<String> {
    fs::read_to_string(path).map_err(|e| {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        io::Error::new(e.kind(), format!("cannot read {name}: {e}"))
    })
}

/// Returns the `.md` files directly in `dir`, sorted. A missing folder has none.
pub fn md_files(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e),
    };
    let mut files = Vec::new();
    for entry in entries {
        let path = entry?.path();
        if path.is_file() && path.extension().is_some_and(|extension| extension == "md") {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}

/// Finds `<name>.md` in `dir`, with its name as it is on disk: Windows and macOS also find
/// `login.md` as `LOGIN.md`, but `blocked_by` and `[[name]]` links need the real name.
pub fn find_md(dir: &Path, name: &str) -> io::Result<Option<PathBuf>> {
    let path = dir.join(format!("{name}.md"));
    if !path.is_file() {
        return Ok(None);
    }
    let files = md_files(dir)?;
    let same = |file: &&PathBuf| stem(file).to_lowercase() == name.to_lowercase();
    // The exact name first: a disk that tells cases apart can have both.
    if files.contains(&path) {
        return Ok(Some(path));
    }
    Ok(Some(files.iter().find(same).cloned().unwrap_or(path)))
}

/// Returns the `.md` files in `dir` and all its subfolders, sorted. A missing folder has none.
pub fn md_files_deep(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let mut files = md_files(dir)?;
    if dir.is_dir() {
        for entry in fs::read_dir(dir)? {
            let path = entry?.path();
            if path.is_dir() {
                files.extend(md_files_deep(&path)?);
            }
        }
    }
    files.sort();
    Ok(files)
}

/// Returns `path` relative to `.project/`, with `/` on every platform.
pub fn relative_path(project: &Path, path: &Path) -> String {
    path.strip_prefix(project)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

/// Returns the file name of `path` without `.md`.
pub fn stem(path: &Path) -> String {
    path.file_stem()
        .expect("md_files returns only files named *.md")
        .to_string_lossy()
        .into_owned()
}

/// Replaces the value of `key:` in the frontmatter, and keeps the line's comment and the
/// rest of the file byte for byte. A value that spans lines, like a `- a` list, becomes one line.
/// A field that is not there yet is added below the first `---`.
pub fn set_field(text: &str, key: &str, value: &str) -> io::Result<String> {
    let mut updated = String::with_capacity(text.len() + value.len());
    let mut found = false;
    let mut in_frontmatter = false;
    let mut in_old_value = false;
    let mut pending_blank = String::new();
    for (index, line) in text.split_inclusive('\n').enumerate() {
        if line.trim_end() == "---" {
            in_frontmatter = index == 0;
        }
        if in_old_value {
            if line.trim().is_empty() {
                pending_blank.push_str(line);
                continue;
            }
            let comment = line.trim_start().starts_with('#');
            let continues = line.starts_with([' ', '\t', ']']) || line.starts_with("- ");
            if comment || continues {
                if comment {
                    updated.push_str(&pending_blank);
                    pending_blank.clear();
                    updated.push_str(line);
                } else {
                    pending_blank.clear();
                }
                continue;
            }
            updated.push_str(&pending_blank);
            pending_blank.clear();
            in_old_value = false;
        }
        let rest = line
            .strip_prefix(key)
            .and_then(|rest| rest.strip_prefix(':'))
            .filter(|_| in_frontmatter && !found);
        match rest {
            Some(rest) => {
                found = true;
                in_old_value = true;
                updated.push_str(&format!("{key}: {value}{}", after_value(rest)));
            }
            None => updated.push_str(line),
        }
    }
    updated.push_str(&pending_blank);
    if !found {
        let newline = if text.starts_with("---\r\n") {
            "\r\n"
        } else {
            "\n"
        };
        let rest = text
            .strip_prefix(&format!("---{newline}"))
            .ok_or_else(|| invalid("the file does not start with `---` frontmatter"))?;
        return Ok(format!("---{newline}{key}: {value}{newline}{rest}"));
    }
    Ok(updated)
}

/// Returns what follows a YAML value on its line: spaces, the `# comment`, the line ending.
fn after_value(rest: &str) -> &str {
    // A ` #` inside quotes is part of the value: the text before it is not valid YAML.
    let value = rest
        .match_indices(" #")
        .map(|(comment, _)| &rest[..comment])
        .find(|value| yaml_serde::from_str::<yaml_serde::Value>(value).is_ok())
        .unwrap_or(rest);
    &rest[value.trim_end().len()..]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_must_be_plain_file_names() {
        assert_eq!(item_name("auth-flow.md").unwrap(), "auth-flow");
        for bad in [
            "",
            ".md",
            "../../ROADMAP",
            "a/b",
            "a\\b",
            "C:/x",
            "C:x",
            ".hidden",
        ] {
            assert!(item_name(bad).is_err(), "{bad:?} must be rejected");
        }
    }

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
        assert_eq!(
            set_field("---\r\na: 1\r\n---\r\n", "missing", "x").unwrap(),
            "---\r\nmissing: x\r\na: 1\r\n---\r\n"
        );
        assert!(set_field("a: 1\n", "a", "x").is_err());
    }

    #[test]
    fn after_value_handles_escaped_quotes_and_crlf() {
        assert_eq!(after_value(" \"a \\\" # b\" # c\r\n"), " # c\r\n");
        assert_eq!(after_value(" plain\r\n"), "\r\n");
        assert_eq!(after_value(" [\"a]b\", \"c # d\"]  # e\n"), "  # e\n");
        assert_eq!(after_value(" 'it''s # 1' # c\n"), " # c\n");
        assert_eq!(after_value("   # empty\n"), "   # empty\n");
        assert_eq!(after_value("\n"), "\n");
    }

    #[test]
    fn set_field_replaces_a_value_that_spans_lines() {
        for old in [
            "\n  - a\n  - b\n",
            "\n- a\n- b\n",
            " [a,\n  b]\n",
            "\n  - a\n\n  - b\n",
        ] {
            let text = format!("---\nlabels:{old}area: null\n---\n- body\n");
            assert_eq!(
                set_field(&text, "labels", "[x]").unwrap(),
                "---\nlabels: [x]\narea: null\n---\n- body\n",
                "{old:?}"
            );
        }
        let commented = "---\nlabels:\n  - a\n# note\n  - b\narea: null\n---\n";
        assert_eq!(
            set_field(commented, "labels", "[x]").unwrap(),
            "---\nlabels: [x]\n# note\narea: null\n---\n"
        );
        let spaced = "---\ntitle: old\n\narea: null\n---\n";
        assert_eq!(
            set_field(spaced, "title", "\"new\"").unwrap(),
            "---\ntitle: \"new\"\n\narea: null\n---\n"
        );
    }
}
