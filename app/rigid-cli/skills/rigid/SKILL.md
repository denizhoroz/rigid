---
name: rigid
description: Use when starting a session in a project that has a `.project/` workspace managed by the rig CLI, and whenever planning, building, reviewing or documenting work in it.
---

# Working in a rigid workspace

`.project/README.md` says what every file is for and when to read it. Read it first. This skill is the order of work.

## Start of a session

1. Read `.project/README.md`.
2. Read `.project/PROJECT.md`, then run `rig project status`. If it is not `in sync`, apply `PROJECT.md` first: `rig skill project`.
3. Run `rig form list`. Handle answered forms before anything else: `rig skill forms`.
4. If an issue is in `issues/in-progress/`, continue it from its first unticked Plan step. Otherwise take the next issue from `issues/todo/`: `rig skill issues-manage`.

## Rules

- Create, move and change issues, forms and the roadmap only through `rig`. The one exception is an issue's sections (Description, criteria, Plan, Review), which no command writes: edit those in the issue file.
- `PROJECT.md` is where the project starts. Only the user writes it. The roadmap, the issues and the empty `spec/` files take shape from it.
- `spec/` is the source of truth. If `PROJECT.md`, a note, form or issue conflicts with a non-empty `spec/` file, `spec/` wins until the user decides otherwise in a form.
- Never edit `.project/README.md` or `PROJECT.md`. Tell the user what to change in `PROJECT.md` instead.
- When a decision only the user can make blocks you, ask in a form (`rig skill forms`) and add it to the issue's `blocked_by`.
- Link to issues by ID (`i-a6f3`), to notes and forms with `[[file-name]]`, never by path.
- When a `rig` command fails or a rule is unclear, read its page with `rig docs <page>`: `rig docs cli/issue` for a command, `rig docs format/issue` for a file's format. `rig docs` lists the pages. Never guess.

## Skills

Load a skill with `rig skill <topic>` before the work it covers:

| Topic | Load when |
|---|---|
| `project` | `rig project status` is not `in sync` |
| `roadmap` | Planning phases, features and milestones, or changing their status |
| `issues` | Before `rig issue new` |
| `issues-manage` | Starting, finishing, moving or reviewing an issue |
| `forms` | A decision only the user can make, or `rig form list` shows answers |
| `notes` | Keeping a web page, PDF, file or pasted text as research |
| `spec-write` | Writing `spec/` from existing code |
| `spec-apply` | Bringing existing code in line with `spec/` |

Every command has `--help`, and `rig docs cli/<command>` has all its flags and rules.
