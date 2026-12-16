---
name: rigid
description: Work in a project that has a .project/ workspace managed by the rig CLI. Use at the start of every session in such a project, and whenever you plan, build, review or document work in it.
---

# Working in a rigid workspace

`.project/README.md` says what every file is for and when to read it. Read it first. This skill is the order of work.

## Start of a session

1. Read `.project/README.md`.
2. Read `.project/PROJECT.md`.
3. Run `rig form list`. Handle answered forms before anything else: if the answers open new questions, start the next round (see below); otherwise apply them and delete the form with `rig form delete <name>`.
4. If an issue is in `issues/in-progress/`, continue it from its first unticked Plan step. Otherwise take the next issue from `issues/todo/`.

## Working on an issue

- Read only the issue you are working on, including its `## Comments`.
- Read only the spec files the task touches. If the issue has an `area`, read only that area's file in `spec/*/areas/`.
- Write the Plan when you start. Tick steps as they are done.
- When it is built, move it to `in-review/` and fill the Review section.
- Never move issues out of `backlog/` or `in-review/`. Only the user does that.

## Rules

- Create, move and edit issues, forms and the roadmap only through `rig`.
- `spec/` is the source of truth. If a note, form or issue conflicts with it, `spec/` wins.
- Never edit `.project/README.md` or `PROJECT.md`. Tell the user what to change in `PROJECT.md` instead.
- When a decision only the user can make blocks you, create a form with `rig form new <name> --context <text> --author agent` and add it to the issue's `blocked_by`.
- Link to issues by ID (`i-a6f3`), to notes and forms with `[[file-name]]`, never by path.

## Asking the user with forms

- One form per topic. Each round, add every question whose answer does not depend on another open question, each with a recommended choice.
- After the user answers, look at what is left: reword questions that changed with `rig form edit`, drop ones that no longer apply with `rig form remove`, and add the next round with `rig form add`.
- Never edit or remove an answered question unless the user asks to reopen it; only then use `--discard-answer`.
- Done when no question is left to ask. Apply the answers, then delete the form.

## Commands

| Command | Use |
|---|---|
| `rig skill <topic>` / `rig skill --list` | Read the skill for one area / list them |
| `rig map` | Roadmap overview: current phase, milestones, phases and features with status |
| `rig map phase add <name>` / `rig map feature add <phase> <name>` | Add a phase or feature; the CLI picks the number |
| `rig map phase set <n>` / `rig map feature set <n.m>` | Change name, description, status and other fields |
| `rig form list` | List forms: `waiting` or `answered` |
| `rig form new <name> --context <text> --author agent` | Create a decision form |
| `rig form add <name> <question> <choice>... --recommended <letter>` | Add a question |
| `rig form edit <name> <n> [--question] [--choices --recommended]` | Change an unanswered question |
| `rig form remove <name> <n>` | Drop a question that no longer applies |
| `rig form delete <name>` | Delete an applied form |
| `rig issue list` | List issues, `--status`, `--type` and `--label` filter |
| `rig issue new <title> --type task\|bug\|feature --author agent` | Create an issue in `backlog/`; the CLI picks the ID |
| `rig issue move <id> <status>` | Move an issue one step: `todo`, `in-progress`, `in-review` |
| `rig issue set <id>` | Change title, priority, area, parent, `--blocked-by` or labels |
| `rig issue comment <id> <text> --author agent` | Add a comment |
| `rig issue archive <id> --reason <text>` | Drop an issue |
| `rig note list` | List notes with title and summary |
| `rig note import <url\|file>` | Import research into `notes/resources/` |
| `rig check` | Check documents for format errors |
