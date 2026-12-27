---
name: rigid
description: Use when starting a session in a project that has a `.project/` workspace managed by the rig CLI, and whenever planning, building, reviewing or documenting work in it.
---

# Working in a rigid workspace

`.project/README.md` lists every file: open it only when you do not know what a file is for.

## Start of a session

1. Read `.project/PROJECT.md`, then run `rig project status`. If it is not `in sync`, apply `PROJECT.md` first: `rig skill project`.
2. Run `rig form list`. Apply answered forms before you build anything: `rig skill forms`.
3. If the user asked for something, route it, report and stop. Otherwise, if an issue is in `issues/in-progress/`, continue it from its first unticked Plan step. If there is none, take the next issue from `issues/todo/`: `rig skill issues-manage`.

## What to read

- `spec/behavior/` says what the project does, `spec/architecture/` how it is built, `spec/design/` how it looks. Read only the files the task touches, and `spec/architecture/CONVENTIONS.md` before the first code edit or test command.
- Change `spec/` only to write down what the user decided, as part of an issue, or to draft an empty file from `PROJECT.md` or the code.
- Read notes only when your issue links to them, drafts only when the user asks.
- When you hit an error, search `issues/completed/` for it.

## Where a request goes

Route each request in a prompt on its own:

| The user brings | It becomes |
|---|---|
| Small fixes or changes, each fitting one issue | Issues you build now, without asking: `rig skill issues` |
| Work too big for one issue | Roadmap features, then issues in `backlog/`: `rig skill roadmap` |
| A broad request, or one with several open decisions | A form: `rig skill forms` |
| Research, asked for or implied ("look into", "compare") | Always notes: sources in `notes/resources/`, a summary in `notes/drafts/`: `rig skill notes` |
| A link, file or pasted text to keep | A note: `rig skill notes` |
| An approval, or something wrong with an issue in review | `rig skill issues-manage` |

Ask nothing in chat. Decide small choices yourself and record them in the issue's **Decisions / deviations**. What only the user can decide goes in a form.

## Reporting

Say only what changed, one line per change: `Updated spec/`, `i-a6f3 (Email login) is in review`. Add only a blocker, a check that failed, a form that waits, and what a skill's `When done` names.

The user knows rig. Never write "Before you approve", "Do you approve?" or "One small choice is still open". Say how to verify, how to approve or what comes next only when asked.

## Rules

- Create, move and change issues, forms and the roadmap only through `rig`. Only an issue's sections (Description, criteria, Plan, Review) are edited in its file.
- The roadmap, the issues and the empty `spec/` files take shape from `PROJECT.md`. Only the user writes it: tell them which line to change.
- `spec/` is the source of truth. If `PROJECT.md`, a note, form or issue conflicts with a rule in `spec/`, the rule wins until the user decides otherwise. Where `spec/` has no rule, `PROJECT.md` still counts.
- What the user decides in chat is decided: write it in `spec/`, and make no form for it, even if `PROJECT.md` says something else.
- Never edit `.project/README.md` or `config.yaml`.
- When a form blocks an issue, add it to the issue's `blocked_by`.
- Link to issues by ID (`i-a6f3`), to notes and forms with `[[file-name]]`, never by path.
- When a `rig` command fails or a rule is unclear, never guess: read `rig docs cli/<command>`, or `rig docs format/<file>` for a file's format. `rig docs` lists the pages.

## Skills

Load a skill with `rig skill <topic>` before the work it covers:

| Topic | Load when |
|---|---|
| `project` | Status is not `in sync` |
| `roadmap` | Planning or changing phases, features and milestones |
| `issues` | Before `rig issue new` |
| `issues-manage` | Starting, finishing, moving or reviewing an issue |
| `forms` | Asking the user, or applying answers |
| `notes` | Research, or keeping a source |
| `spec-write` | Writing `spec/` from existing code |
| `spec-apply` | Bringing existing code in line with `spec/` |
