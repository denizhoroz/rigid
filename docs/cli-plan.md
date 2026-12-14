# Plan: first version of the `rig` CLI (`rig init` / `rig here`)

## Context

`app/rigid-cli/` is a fresh Rust crate (edition 2024, "Hello, world", no dependencies; toolchain rustc/cargo 1.98.1). The `.project/` design is now settled enough in `template/example-project/` to scaffold it. The first version only creates the workspace: `rig init` (alias `rig here`) in the current folder. Other commands in `cli-methods.md` come later.

Goals: very small binary, very fast file writes.

## Decisions

- **No tokio.** Every operation is a few dozen small local files. Sync `std::fs` is faster than async for this (no runtime start, no thread pool) and adds nothing to the binary. If `rig pull` later needs HTTP, use a blocking client or shell out to `gh`.
- **Dependencies: only `clap`.** No `serde`, no YAML crate, no `anyhow`: `init` only creates folders and empty files, it reads and parses nothing.
  - **`serde` comes with the first command that reads data:** reading `config.yaml`, parsing issue/doc frontmatter, `--json` output, or `rig pull` (GitHub JSON). Then add `serde` (derive) + `serde_json`, and a YAML crate. `serde_yaml` is archived (unmaintained), so pick a maintained successor after checking its current state at that time.
  - `clap` with `default-features = false`, features `std, derive, help, usage, error-context, suggestions` (drops color and other extras to keep size down).
  - No progress UI yet: `init` finishes in milliseconds. Add `indicatif` with the first long command (import, pull); it already hides itself when its output is not a terminal.
- **Folders and empty files only.** No file content yet; templates come later. Folder and file lists are hardcoded in `commands/init.rs`, because empty folders are not tracked by git and would not exist in a fresh clone.
- **Never overwrite.** Files are opened with `OpenOptions::create_new(true)`: an existing file returns `AlreadyExists` and is skipped. One syscall per file, no exists-then-write race. Running `rig init` twice is safe, and an existing `AGENTS.md` is left alone.
- Binary name `rig` (`[[bin]] name = "rig"`), package stays `rigid-cli`.

## Files

`app/rigid-cli/Cargo.toml`
- `[[bin]] name = "rig", path = "src/main.rs"`
- deps: `clap` (as above)
- `[profile.release]`: `opt-level = 3`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, `strip = true`

`src/main.rs`: parse with clap, dispatch, print errors to stderr, exit code 0 on success, 1 on error.

`src/cli.rs`: clap derive.
```rust
#[derive(Parser)] #[command(name = "rig", version, about)]
struct Cli { #[command(subcommand)] command: Command }
#[derive(Subcommand)]
enum Command {
    /// Create the .project/ workspace in the current folder
    #[command(visible_alias = "here")]
    Init,
}
```

`src/commands/init.rs` (one file per command in `src/commands/`, listed in `src/commands/mod.rs`)
- `DIRS`: every folder under `.project/` (spec/design/areas, spec/architecture/areas, spec/behavior/areas, issues/{backlog,todo,in-progress,in-review,completed,archived}, docs/{resources,drafts,permanent,assets}, forms).
- `FILES`: `AGENTS.md`, and under `.project/`: README.md, config.yaml, PROJECT.md, ROADMAP.md, SKILL.md, spec/design/{DESIGN,MODEL}.md, spec/architecture/{ARCHITECTURE,CONVENTIONS,MODEL}.md, spec/behavior/{BEHAVIOR,MODEL}.md.
1. Target = current directory.
2. `create_dir_all` for each entry in `DIRS`.
3. For each entry in `FILES`: create it empty with `create_new`; count created / skipped.
4. Print one summary line: `Created .project/ (N files, M skipped)`.

## Verification

1. `cargo build --release` in `app/rigid-cli`, check the size of `target/release/rig.exe`.
2. `cargo test`: integration tests run the built `rig` binary in a fresh temp folder (unique name): the tree exists and files are empty; a second run (`rig here`) skips all and keeps an edited file; an existing `AGENTS.md` is not touched.
3. Manual: in an empty temp folder run `rig init` → check the tree. Run again → everything skipped.
4. `rig --help` and `rig init --help` show the commands; unknown command gives a suggestion and exit code 2 (clap default).
