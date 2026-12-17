//! Skills compiled into the binary: how agents work with `rig`. They live in
//! `skills/<name>/SKILL.md`, so they always match the commands of this build.

use std::io::{self, ErrorKind};

use serde::Deserialize;

use crate::workspace;

/// Every skill: its folder name and its `SKILL.md`. The first is the entry skill that
/// `rig skill` prints with no topic. A skill folder with a `SKILL.md` must be listed here;
/// a test checks it.
pub const SKILLS: &[(&str, &str)] = &[
    ("rigid", include_str!("../skills/rigid/SKILL.md")),
    (
        "rigid-project",
        include_str!("../skills/rigid-project/SKILL.md"),
    ),
    (
        "rigid-roadmap",
        include_str!("../skills/rigid-roadmap/SKILL.md"),
    ),
    (
        "rigid-issues",
        include_str!("../skills/rigid-issues/SKILL.md"),
    ),
    (
        "rigid-issues-manage",
        include_str!("../skills/rigid-issues-manage/SKILL.md"),
    ),
    (
        "rigid-forms",
        include_str!("../skills/rigid-forms/SKILL.md"),
    ),
    (
        "rigid-notes",
        include_str!("../skills/rigid-notes/SKILL.md"),
    ),
    (
        "rigid-spec-write",
        include_str!("../skills/rigid-spec-write/SKILL.md"),
    ),
    (
        "rigid-spec-apply",
        include_str!("../skills/rigid-spec-apply/SKILL.md"),
    ),
];

/// The frontmatter every skill starts with.
#[derive(Deserialize, Default)]
#[serde(default)]
pub struct Meta {
    pub name: String,
    pub description: String,
}

/// A skill's name, description and text below the frontmatter.
pub struct Skill {
    pub name: &'static str,
    pub description: String,
    pub body: &'static str,
}

/// Reads a skill. The texts are fixed at build time and checked by tests, so a bad one is a
/// bug in this build, not in the user's files.
fn read(name: &'static str, text: &'static str) -> Skill {
    let meta: Meta = workspace::frontmatter(text).expect("skills have valid frontmatter");
    Skill {
        name,
        description: meta.description,
        body: body(text),
    }
}

/// The text after the frontmatter, without the blank lines that start it.
fn body(text: &str) -> &str {
    let rest = text
        .strip_prefix("---\n")
        .or_else(|| text.strip_prefix("---\r\n"));
    let Some(rest) = rest else { return text };
    match rest.find("\n---") {
        Some(end) => {
            let after = &rest[end + 4..];
            after.trim_start_matches(['\r', '\n'])
        }
        None => text,
    }
}

/// Every skill, entry skill first.
pub fn all() -> Vec<Skill> {
    SKILLS
        .iter()
        .map(|&(name, text)| read(name, text))
        .collect()
}

/// The entry skill, `rigid`.
pub fn entry() -> Skill {
    let (name, text) = SKILLS[0];
    read(name, text)
}

/// Finds a skill by folder name, or by the name without `rigid-`: `issues` finds
/// `rigid-issues`.
pub fn find(topic: &str) -> io::Result<Skill> {
    let topic = topic.trim();
    SKILLS
        .iter()
        .find(|(name, _)| *name == topic || name.strip_prefix("rigid-") == Some(topic))
        .map(|&(name, text)| read(name, text))
        .ok_or_else(|| {
            io::Error::new(
                ErrorKind::NotFound,
                format!("no skill named {topic:?}; run `rig skill --list` to see them"),
            )
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::Path;

    #[test]
    fn every_skill_folder_is_compiled_in_and_well_formed() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("skills");
        let mut on_disk: Vec<String> = fs::read_dir(&dir)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.join("SKILL.md").is_file())
            .map(|path| path.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        on_disk.sort();
        let mut listed: Vec<String> = SKILLS.iter().map(|(name, _)| name.to_string()).collect();
        listed.sort();
        assert_eq!(on_disk, listed, "list every skills/*/SKILL.md in SKILLS");

        assert_eq!(SKILLS[0].0, "rigid", "the entry skill comes first");
        for &(name, text) in SKILLS {
            let meta: Meta = workspace::frontmatter(text).unwrap();
            assert_eq!(meta.name, name, "the name field matches the folder");
            assert!(
                !meta.description.trim().is_empty(),
                "{name} needs a description"
            );
            assert!(
                !body(text).starts_with("---"),
                "{name}: frontmatter is not closed"
            );
        }
    }

    #[test]
    fn body_drops_the_frontmatter() {
        assert_eq!(body("---\nname: x\n---\n\n# Title\n"), "# Title\n");
        assert_eq!(body("---\r\nname: x\r\n---\r\n# T\r\n"), "# T\r\n");
        assert_eq!(body("# No frontmatter\n"), "# No frontmatter\n");
    }

    #[test]
    fn find_accepts_the_name_without_the_prefix() {
        assert_eq!(find("rigid").unwrap().name, "rigid");
        assert!(find("nope").is_err());
    }
}
