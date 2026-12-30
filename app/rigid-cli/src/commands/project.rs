//! `rig project ...`: tracks whether `PROJECT.md` changed since an agent last applied it.
//! The hash of the applied text is kept in `config.yaml` as `project_synced:`.

use std::fs;
use std::io;

use serde::Deserialize;

use crate::cli::ProjectCommand;
use crate::workspace;

const KEY: &str = "project_synced";

/// Runs one `rig project` subcommand in the workspace around the current folder.
pub fn run(command: ProjectCommand) -> io::Result<()> {
    let project = workspace::find()?;
    let text = workspace::read(&project.join("PROJECT.md")).map_err(|e| match e.kind() {
        io::ErrorKind::NotFound => io::Error::new(
            e.kind(),
            "no PROJECT.md in .project/; create it and describe the project there",
        ),
        _ => e,
    })?;
    let hash = hash(&text);
    let config_path = project.join("config.yaml");
    let config = workspace::read(&config_path)?;
    // Both commands check the file first, so `sync` never writes into a broken config.
    let synced = yaml_serde::from_str::<Config>(&config)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, format!("config.yaml: {e}")))?
        .project_synced;
    match command {
        ProjectCommand::Status => {
            super::say(format_args!(
                "PROJECT.md: {}",
                match synced {
                    None => "never synced",
                    Some(old) if old == hash => "in sync",
                    Some(_) => "changed since the last sync",
                }
            ))?;
        }
        ProjectCommand::Sync => {
            fs::write(&config_path, set_synced(&config, &hash))?;
            super::say(format_args!("Synced PROJECT.md"))?;
        }
    }
    Ok(())
}

#[derive(Deserialize, Default)]
struct Config {
    project_synced: Option<String>,
}

/// FNV-1a over the text with `\r\n` read as `\n`, so a git line-ending change is not a
/// change. Stable across builds, unlike `DefaultHasher`.
fn hash(text: &str) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in text.replace("\r\n", "\n").bytes() {
        h = (h ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
    }
    format!("{h:016x}")
}

/// Replaces the top-level `project_synced:` line, or appends one; every other line stays.
fn set_synced(config: &str, hash: &str) -> String {
    let line = format!("{KEY}: \"{hash}\"");
    let mut found = false;
    let mut updated: String = config
        .split_inclusive('\n')
        .map(
            |old| match old.strip_prefix(KEY).filter(|rest| rest.starts_with(':')) {
                Some(_) if !found => {
                    found = true;
                    let ending = if old.ends_with("\r\n") {
                        "\r\n"
                    } else if old.ends_with('\n') {
                        "\n"
                    } else {
                        ""
                    };
                    format!("{line}{ending}")
                }
                _ => old.to_string(),
            },
        )
        .collect();
    if !found {
        if !updated.is_empty() && !updated.ends_with('\n') {
            updated.push('\n');
        }
        updated.push_str(&line);
        updated.push('\n');
    }
    updated
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_ignores_line_endings_and_sees_edits() {
        assert_eq!(hash("a\r\nb\r\n"), hash("a\nb\n"));
        assert_ne!(hash("a\nb\n"), hash("a\nc\n"));
        // The FNV-1a offset basis: the hash of empty input, so the constants stay right.
        assert_eq!(hash(""), "cbf29ce484222325");
    }

    #[test]
    fn set_synced_replaces_or_appends_and_keeps_the_rest() {
        let config = "version: 0.0.1\nproject:\n  name: \"x\"\n";
        let added = set_synced(config, "00ff");
        assert_eq!(added, format!("{config}project_synced: \"00ff\"\n"));
        let replaced = set_synced(&added, "abcd");
        assert_eq!(replaced, format!("{config}project_synced: \"abcd\"\n"));
        assert_eq!(set_synced("a: 1", "01"), "a: 1\nproject_synced: \"01\"\n");
    }
}
