# For developers

This chapter is for people who want to work on `rig` itself. The crate is `app/rigid-cli` (package `rigid-cli`, binary `rig`).

## Building and testing

```bash
cargo build                 # debug build: target/debug/rig
cargo build --release       # small, optimized build: target/release/rig
cargo test                  # unit tests + integration tests in tests/cli.rs
cargo fmt --check           # formatting (rustfmt.toml)
cargo clippy --all-targets  # lints
```

## Layout

| Path | Holds |
|---|---|
| `src/main.rs` | Parses arguments, runs the command, prints errors, sets the exit code |
| `src/cli.rs` | All commands and flags (clap derive). Doc comments are the `--help` text |
| `src/commands/` | One file per command: `init`, `new`, `map`, `issue`, `form`, `note` |
| `src/workspace.rs` | Finding `.project/`, name and one-line text checks, frontmatter reading, file listing |
| `src/templater.rs` | Renders the templates (askama, compiled into the binary) |
| `src/skills.rs` | The list of skills compiled into the binary, read by `rig skill` |
| `templates/` | Text of every generated file |
| `skills/<name>/SKILL.md` | The skills, with `name` (same as the folder) and `description` frontmatter |
| `tests/cli.rs` | Runs the built `rig` in temporary folders |

Dependencies: `clap`, `serde`, `yaml_serde`, `askama`. All file work is synchronous `std::fs`.

## Adding a skill

1. Write `skills/<name>/SKILL.md` with `name: <name>` and a `description:` that says when to use it.
2. Add `("<name>", include_str!("../skills/<name>/SKILL.md"))` to `SKILLS` in `src/skills.rs`.
3. Rebuild. A test fails if a skill folder with a `SKILL.md` is missing from `SKILLS`, or if its `name` does not match the folder.

## Rules the code keeps

- Files are created with `create_new`, so existing files are never overwritten. Only the rigid block inside `AGENTS.md` is rewritten, between its markers.
- Changes rewrite only the lines they touch; hand-written text stays.
- Templates are normalized to `\n` line endings, so Windows checkouts produce the same files.
