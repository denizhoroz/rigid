---
name: rigid
description: Work in a project that has a .project/ workspace managed by the rig CLI. Use at the start of every session in such a project, and whenever you plan, build, review or document work in it.
---

# Working in a rigid workspace

`.project/README.md` says what every file is for and when to read it. Read it first. This skill is the order of work.

## Start of a session

1. Read `.project/README.md`.
2. Read `.project/PROJECT.md`.
3. Run `rig form list`. Apply answered forms before anything else, then delete them with `rig form delete <name>`.
4. If an issue is in `issues/in-progress/`, continue it from its first unticked Plan step. Otherwise take the next issue from `issues/todo/`.

## Working on an issue

- Read only the issue you are working on, including its `## Comments`.
- Read only the spec files the task touches. If the issue has an `area`, read only that area's file in `spec/*/areas/`.
- Write the Plan when you start. Tick steps as they are done.
- When it is built, move it to `in-review/` and fill the Review section.
- Never move issues out of `backlog/` or `in-review/`. Only the user does that.

## Rules

- Create, move and edit issues, forms and the roadmap only through `rig`.
- `spec/` is the source of truth. If a doc, form or issue conflicts with it, `spec/` wins.
- Never edit `.project/README.md` or `PROJECT.md`. Tell the user what to change in `PROJECT.md` instead.
- When a decision only the user can make blocks you, create a form with `rig form new <name> --context <text> --author agent` and add it to the issue's `blocked_by`.
- Link to issues by ID (`i-a6f3`), to docs and forms with `[[file-name]]`, never by path.

## Commands

| Command | Use |
|---|---|
| `rig map` | Roadmap overview: current phase, milestones, phases and features with status |
| `rig map phase add <name>` / `rig map feature add <phase> <name>` | Add a phase or feature; the CLI picks the number |
| `rig map phase set <n>` / `rig map feature set <n.m>` | Change name, description, status and other fields |
| `rig form list` | List forms: `waiting` or `answered` |
| `rig form new <name> --context <text> --author agent` | Create a decision form |
| `rig form delete <name>` | Delete an applied form |
| `rig issue list` | List issues, `--status`, `--type` and `--label` filter |
| `rig issue new <title> --type task\|bug\|feature --author agent` | Create an issue in `backlog/`; the CLI picks the ID |
| `rig issue move <id> <status>` | Move an issue one step: `todo`, `in-progress`, `in-review` |
| `rig issue set <id>` | Change title, priority, area, parent, `--blocked-by` or labels |
| `rig issue comment <id> <text> --author agent` | Add a comment |
| `rig issue archive <id> --reason <text>` | Drop an issue |
| `rig doc list` | List docs with title and summary |
| `rig doc import <url\|file>` | Import research into `docs/resources/` |
| `rig check` | Check documents for format errors |
