# The skill command

The `skill` command prints the skills that teach an agent how to work with `rig`:

```bash
rig skill
```

With no topic, it prints the entry skill, `rigid`: how to work in a rigid workspace.

Skills are compiled into the binary, so they always match the installed version's commands, and updating `rig` updates them. Nothing is written into the project. The skill's text is printed without its frontmatter.

Skills point agents to [`rig docs`](docs.md) for the full rules of each command.

`skill` works in any folder, even before `rig init`. The rigid block that [`rig init`] writes into `AGENTS.md` or `CLAUDE.md` points agents to it: "Run `rig skill` at the start of every session and follow it."

#### Specify a topic

Pass a topic to print one skill. The `rigid-` prefix is optional:

```bash
rig skill rigid-issues
rig skill issues
```

An unknown topic fails with a hint to run `rig skill --list`.

#### `--list`

When you use the `--list` flag, `rig` prints every skill with what it is for:

```text
$ rig skill --list
rigid                Use when starting a session in a project that has a `.project/` workspace managed by the rig CLI, and whenever planning, building, reviewing or documenting work in it.
rigid-project        Use when `rig project status` says `never synced` or `changed since the last sync`, or when the user asks to plan the project from `.project/PROJECT.md`.
```

Each description is printed whole, on one line. Giving a topic together with `--list` is a usage error.

#### Available skills

| Skill | For |
|---|---|
| `rigid` | The entry skill: the order of work and the rules |
| `rigid-project` | Shaping the roadmap, issues and empty spec files from `PROJECT.md`, and applying its changes |
| `rigid-roadmap` | Planning phases, features and milestones, and keeping their status true |
| `rigid-issues` | Creating issues |
| `rigid-issues-manage` | Moving issues through the stages |
| `rigid-forms` | Asking the user for decisions |
| `rigid-notes` | Collecting research into `notes/resources/` |
| `rigid-spec-write` | Writing `spec/` from existing code |
| `rigid-spec-apply` | Bringing existing code in line with `spec/` |

[`rig init`]: init.md
