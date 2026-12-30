//! `rig docs [page]`: prints the pages of the rig documentation, compiled into the binary from
//! `rigid-docs/src/`, so they always match the installed version. Needs no workspace.

use std::fs;
use std::io::{self, ErrorKind, Write};
use std::path::Path;
use std::process::Command;

/// Every page: its name and its text. The name is the path under `rigid-docs/src/` without
/// `.md`; a folder's `README.md` is named after the folder, the top one `introduction`.
/// A test checks that every page is listed.
const PAGES: &[(&str, &str)] = &[
    (
        "introduction",
        include_str!("../../rigid-docs/src/README.md"),
    ),
    (
        "guide/installation",
        include_str!("../../rigid-docs/src/guide/installation.md"),
    ),
    (
        "guide/quick-start",
        include_str!("../../rigid-docs/src/guide/quick-start.md"),
    ),
    (
        "guide/workspace",
        include_str!("../../rigid-docs/src/guide/workspace.md"),
    ),
    ("cli", include_str!("../../rigid-docs/src/cli/README.md")),
    ("cli/init", include_str!("../../rigid-docs/src/cli/init.md")),
    ("cli/new", include_str!("../../rigid-docs/src/cli/new.md")),
    (
        "cli/skill",
        include_str!("../../rigid-docs/src/cli/skill.md"),
    ),
    ("cli/docs", include_str!("../../rigid-docs/src/cli/docs.md")),
    ("cli/map", include_str!("../../rigid-docs/src/cli/map.md")),
    (
        "cli/issue",
        include_str!("../../rigid-docs/src/cli/issue.md"),
    ),
    ("cli/form", include_str!("../../rigid-docs/src/cli/form.md")),
    ("cli/note", include_str!("../../rigid-docs/src/cli/note.md")),
    (
        "cli/project",
        include_str!("../../rigid-docs/src/cli/project.md"),
    ),
    (
        "cli/output",
        include_str!("../../rigid-docs/src/cli/output.md"),
    ),
    (
        "format",
        include_str!("../../rigid-docs/src/format/README.md"),
    ),
    (
        "format/config",
        include_str!("../../rigid-docs/src/format/config.md"),
    ),
    (
        "format/spec",
        include_str!("../../rigid-docs/src/format/spec.md"),
    ),
    (
        "format/issue",
        include_str!("../../rigid-docs/src/format/issue.md"),
    ),
    (
        "format/note",
        include_str!("../../rigid-docs/src/format/note.md"),
    ),
    (
        "format/form",
        include_str!("../../rigid-docs/src/format/form.md"),
    ),
    (
        "format/roadmap",
        include_str!("../../rigid-docs/src/format/roadmap.md"),
    ),
    (
        "format/names",
        include_str!("../../rigid-docs/src/format/names.md"),
    ),
    (
        "not-available-yet",
        include_str!("../../rigid-docs/src/not-available-yet.md"),
    ),
    (
        "for_developers",
        include_str!("../../rigid-docs/src/for_developers/README.md"),
    ),
];

/// The built HTML book, `rigid-docs/book/`: each file's path in the book and its bytes.
/// `build.rs` lists the files.
const BOOK: &[(&str, &[u8])] = include!(concat!(env!("OUT_DIR"), "/book_files.rs"));

/// Prints one page, or with no page the list of pages with their titles. With `book`, opens
/// the HTML book in the browser instead.
pub fn run(page: Option<&str>, book: bool) -> io::Result<()> {
    if book {
        return open_book();
    }
    let Some(page) = page else {
        let width = PAGES.iter().map(|(name, _)| name.len()).max().unwrap_or(0);
        let mut out = io::stdout().lock();
        for &(name, text) in PAGES {
            writeln!(out, "{name:<width$}  {}", title(text))?;
        }
        return Ok(());
    };
    // The version badge is HTML, which only the book can show.
    let text = find(page)?
        .replace("\r\n", "\n")
        .split("\n\n")
        .filter(|block| !block.starts_with("<style") && !block.starts_with("<div"))
        .collect::<Vec<_>>()
        .join("\n\n");
    let mut out = io::stdout().lock();
    write!(out, "{text}")?;
    if !text.ends_with('\n') {
        writeln!(out)?;
    }
    Ok(())
}

/// Writes the book into a temporary folder named after this version, then opens its
/// `index.html` in the default browser. Rewritten on each run, so it is never out of date.
fn open_book() -> io::Result<()> {
    if BOOK.is_empty() {
        return Err(io::Error::new(
            ErrorKind::NotFound,
            "this rig was built without the HTML book; run `mdbook build rigid-docs`, then build rig",
        ));
    }
    let dir = create_book_dir()?;
    write_book(&dir)?;
    let index = dir.join("index.html");
    let opened = if cfg!(windows) {
        Command::new("cmd")
            .arg("/C")
            .arg("start")
            .arg("")
            .arg(&index)
            .status()
    } else if cfg!(target_os = "macos") {
        Command::new("open").arg(&index).status()
    } else {
        Command::new("xdg-open").arg(&index).status()
    };
    match opened {
        Ok(status) if status.success() => super::say(format_args!("Opened {}", index.display()))?,
        // No browser to open: the book is still written, so print where it is.
        _ => super::say(format_args!(
            "Could not open a browser; open {} yourself",
            index.display()
        ))?,
    }
    Ok(())
}

/// Creates a fresh, unique folder for this run, so another local user cannot plant links in it.
fn create_book_dir() -> io::Result<std::path::PathBuf> {
    use std::hash::{BuildHasher, Hasher, RandomState};
    loop {
        // RandomState has fresh random keys in each process, so the suffix is unpredictable.
        let n = RandomState::new().build_hasher().finish();
        let dir =
            std::env::temp_dir().join(format!("rigid-docs-{}-{n:016x}", env!("CARGO_PKG_VERSION")));
        match fs::create_dir(&dir) {
            Ok(()) => return Ok(dir),
            Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
}

/// Writes every file of the book under `dir`.
fn write_book(dir: &Path) -> io::Result<()> {
    for &(path, bytes) in BOOK {
        let file = dir.join(path);
        fs::create_dir_all(file.parent().expect("a book file is inside dir"))?;
        fs::write(file, bytes)?;
    }
    Ok(())
}

/// The text of the first `# ` heading.
fn title(text: &str) -> &str {
    text.lines()
        .find_map(|line| line.strip_prefix("# "))
        .unwrap_or("")
        .trim()
}

/// Finds a page by its full name, or by its last part when only one page has it:
/// `workspace` finds `guide/workspace`, but `form` matches both `cli/form` and `format/form`.
/// Links work as the pages write them: `../cli/issue.md#rig-issue-new`, `format/index.html`.
fn find(page: &str) -> io::Result<&'static str> {
    let page = page.split('#').next().unwrap_or(page).trim();
    let page = page.trim_start_matches("../").trim_end_matches(".md");
    let page = page
        .trim_end_matches("/README")
        .trim_end_matches("/index.html");
    if let Some(&(_, text)) = PAGES.iter().find(|(name, _)| *name == page) {
        return Ok(text);
    }
    let matches: Vec<&(&str, &str)> = PAGES
        .iter()
        .filter(|(name, _)| name.rsplit('/').next() == Some(page))
        .collect();
    match matches[..] {
        [&(_, text)] => Ok(text),
        [] => Err(io::Error::new(
            ErrorKind::NotFound,
            format!("no docs page named {page:?}; run `rig docs` to list them"),
        )),
        _ => {
            let names: Vec<&str> = matches.iter().map(|(name, _)| *name).collect();
            Err(io::Error::new(
                ErrorKind::InvalidInput,
                format!("{page:?} matches {}; give the full name", names.join(", ")),
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::Path;

    /// Names every page file under `dir` the way `PAGES` does.
    fn names_on_disk(dir: &Path, prefix: &str, out: &mut Vec<String>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let file = path.file_name().unwrap().to_string_lossy().into_owned();
            if path.is_dir() {
                names_on_disk(&path, &format!("{prefix}{file}/"), out);
            } else if file == "README.md" {
                let folder = prefix.trim_end_matches('/');
                out.push(if folder.is_empty() {
                    "introduction".into()
                } else {
                    folder.into()
                });
            } else if let Some(stem) = file.strip_suffix(".md")
                && stem != "SUMMARY"
            {
                out.push(format!("{prefix}{stem}"));
            }
        }
    }

    #[test]
    fn every_page_is_compiled_in() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("rigid-docs/src");
        let mut on_disk = Vec::new();
        names_on_disk(&dir, "", &mut on_disk);
        on_disk.sort();
        let mut listed: Vec<String> = PAGES.iter().map(|(name, _)| name.to_string()).collect();
        listed.sort();
        assert_eq!(on_disk, listed, "list every rigid-docs/src page in PAGES");
        for &(name, text) in PAGES {
            assert!(!title(text).is_empty(), "{name} needs a # title");
        }
    }

    #[test]
    fn the_book_is_compiled_in_and_written_out_whole() {
        let dir = std::env::temp_dir().join(format!("rig-book-test-{}", std::process::id()));
        write_book(&dir).unwrap();
        assert!(
            dir.join("index.html").is_file(),
            "the book has an index.html"
        );
        for &(path, bytes) in BOOK {
            assert_eq!(fs::read(dir.join(path)).unwrap(), bytes, "{path}");
        }
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn each_book_dir_is_fresh() {
        let first = create_book_dir().unwrap();
        let second = create_book_dir().unwrap();
        assert_ne!(first, second);
        assert!(first.is_dir() && second.is_dir());
        fs::remove_dir_all(first).unwrap();
        fs::remove_dir_all(second).unwrap();
    }

    #[test]
    fn find_takes_the_full_name_or_a_unique_last_part() {
        assert!(find("cli/form").unwrap().starts_with("# The form command"));
        assert!(find("format/issue.md").is_ok());
        assert!(find("workspace").unwrap().starts_with("# The workspace"));
        let both = find("form").unwrap_err().to_string();
        assert!(both.contains("cli/form, format/form"), "{both}");
        assert!(find("nope").is_err());
        // Links as the pages write them.
        for link in ["../cli/init.md", "../cli/issue.md#rig-issue-new"] {
            assert!(find(link).is_ok(), "{link}");
        }
        for link in ["for_developers/index.html", "../format/README.md"] {
            assert!(find(link).is_ok(), "{link}");
        }
    }
}
