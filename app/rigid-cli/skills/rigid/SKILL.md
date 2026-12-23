---
name: rigid
description: Use when starting a session in a project that has a `.project/` workspace managed by the rig CLI, and whenever planning, building, reviewing or documenting work in it.
---

# Working in a rigid workspace

`.project/README.md` says what every file is for and when to read it. Read it first. This skill is the order of work.

## Start of a session

1. Read `.project/README.md`.
2. Read `.project/PROJECT.md`, then run `rig project status`. If it is not `in sync`, apply `PROJECT.md` first: `rig skill project`.
3. Run `rig form list`. Apply answered forms before you build anything: `rig skill forms`.
4. If the user asked for something, route it as below, report and stop. Otherwise, if an issue is in `issues/in-progress/`, continue it from its first unticked Plan step. If there is none, take the next issue from `issues/todo/`: `rig skill issues-manage`.

## Where a request goes

A prompt can hold several requests. Route each one on its own:

| The user brings | It becomes |
|---|---|
| Small fixes or changes, each fitting one issue | Issues you build now, without asking: `rig skill issues` |
| Work too big for one issue | Roadmap features, then issues in `backlog/`: `rig skill roadmap` |
| A broad request, or one with several open decisions | A form: `rig skill forms` |
| A link, file or pasted text to keep | A note: `rig skill notes` |
| An approval, or something wrong with an issue in review | `rig skill issues-manage` |

Ask in chat only when one narrow question is open and no issue has to wait for the answer. For anything more, create a form instead of listing questions in chat.

## Reporting

Say what changed, one line per change: `Updated spec/`, `i-a6f3 is in review`. Add only what the user must act on: a form that waits, a blocker, how to verify and approve, an issue built on one that is not approved yet. Do not explain how rig works or what happens next in the workflow unless the user asks.

## Rules

- Create, move and change issues, forms and the roadmap only through `rig`. The one exception is an issue's sections (Description, criteria, Plan, Review), which no command writes: edit those in the issue file.
- `PROJECT.md` is where the project starts. Only the user writes it. The roadmap, the issues and the empty `spec/` files take shape from it.
- `spec/` is the source of truth. If `PROJECT.md`, a note, form or issue conflicts with a rule in `spec/`, the rule wins until the user decides otherwise. Where `spec/` has no rule, `PROJECT.md` still counts.
- What the user decides in chat is decided: write it in `spec/`, and make no form for it. If `PROJECT.md` says something else, tell the user which line to change.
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
