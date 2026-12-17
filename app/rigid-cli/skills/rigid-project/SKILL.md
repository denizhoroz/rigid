---
name: rigid-project
description: Use when `rig project status` says `never synced` or `changed since the last sync`, or when the user asks to plan the project from `.project/PROJECT.md`.
---

# Applying PROJECT.md

`PROJECT.md` is where the project starts. It is the user's prompt for the whole project: what it is, who it is for, its goals and scope. Everything else takes shape from it: the roadmap, the issues, and the `spec/` files that are still empty.

- A non-empty `spec/` file wins over `PROJECT.md`. When the two disagree, ask the user with a form. Until the form is answered, `spec/` stays as it is.
- The user can change `PROJECT.md` at any time. `rig project` tells you when it has changed.

## 1. Check the status

At the start of every session, after reading `PROJECT.md`:

```bash
rig project status
```

| Status | Do |
|---|---|
| `in sync` | Nothing. Go on with the session. |
| `never synced` | First shaping (step 2). |
| `changed since the last sync` | Apply the change (step 3). |

If `PROJECT.md` holds only the template note, or too little to plan from, tell the user to fill it and stop. Do not plan from a guess.

## 2. First shaping

1. Read `PROJECT.md` in full, and every non-empty `spec/` file.
2. List what only the user can decide and `PROJECT.md` does not say: scope, order, what counts as done. Ask about it in a form (`rig skill forms`). Plan the parts that do not depend on the answers.
3. Draft each empty spec file that `PROJECT.md` has something to say about: what it does goes in `spec/behavior/`, how it looks in `spec/design/`, how it is built in `spec/architecture/`. Write only what `PROJECT.md` states, as rules, with no IDs and no history. Leave a file empty when `PROJECT.md` says nothing about it.
4. Build the roadmap: milestones, phases and features (`rig skill roadmap`).
5. Create issues in `backlog/` for the features of the current phase (`rig skill issues`). Later phases get their issues when they become current.
6. Sync (step 4).

## 3. Apply a change

`rig project status` only says that the file changed, not what changed. To find out:

- If the project uses git: `git diff -- .project/PROJECT.md` for changes that are not committed, and `git log -p -- .project/PROJECT.md` for committed ones.
- Otherwise read `PROJECT.md` in full and compare it with `rig map`, `rig issue list` and `spec/`.

Then handle each change on its own:

| Change in PROJECT.md | Do |
|---|---|
| New goal or scope | Add milestones, phases or features (`rig skill roadmap`), and issues in `backlog/` if they belong to the current phase (`rig skill issues`). |
| Reworded or changed goal or scope | Update the roadmap's names, descriptions and goals with `rig map ... set`. Update the matching issues in `backlog/`. Comment on matching issues that are past `backlog/` with `rig issue comment`. |
| Removed or reduced goal or scope | A form that lists every affected phase, feature and issue, one question for each: keep, change or drop it. Change or archive nothing until the user answers. Then archive the issues of what was dropped (`rig issue archive`); a phase or feature with no issues needs only the next step. `rig map` cannot remove a feature or rename a milestone, so tell the user the exact `ROADMAP.md` lines to delete or rename. |
| Disagrees with a non-empty `spec/` file | A form question: keep the spec, or change it to match `PROJECT.md`. `spec/` wins until the user answers. Leave the roadmap and issues on that topic as they are until then. |
| Says something about an empty `spec/` file | Draft that file, as in step 2. |
| Unclear, or open to more than one reading | A form question. Do not guess. |

Put every question one change raises in one form, one question each.

## 4. Sync

Once the roadmap, issues and spec drafts are updated, and every open question is in a form:

```bash
rig project sync
```

Forms that are still open do not block the sync. They carry the open questions, and their answers are applied like any other form.

Then tell the user, one line per change: what changed in `PROJECT.md`, and what you did about it (roadmap, issues, spec, or the form that asks about it).

## Do not

- Run `rig project sync` before every change has been applied or put in a form.
- Change a non-empty `spec/` file because `PROJECT.md` says otherwise. Ask first.
- Archive issues or remove roadmap parts that the user took out of `PROJECT.md` before the user answers the form.
- Plan anything `PROJECT.md` does not ask for.
