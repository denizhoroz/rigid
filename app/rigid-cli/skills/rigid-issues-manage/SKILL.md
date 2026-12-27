---
name: rigid-issues-manage
description: Use when about to run `rig issue move`, `approve`, `reject` or `archive`, when starting or finishing work on an issue, or when the user reviews one.
---

# Moving issues through the stages

The folder an issue is in is its stage. Each stage has an owner: the user decides what gets built and whether it passed, and the agent builds it.

```text
backlog → todo → in-progress → in-review → completed
                      ↑             │
                      └── reject ───┘
any open stage → archived
```

| Stage | Who moves it out | How |
|---|---|---|
| `backlog/` | The user, or you when the user asks | `rig issue move <id> todo` |
| `todo/` | You, when you start it | `rig issue move <id> in-progress` |
| `in-progress/` | You, when it is built | `rig issue move <id> in-review` |
| `in-review/` | The user, or you when the user asks | `rig issue approve <id>` / `rig issue reject <id> --reason <text>` |
| Any open stage | The user, or you when the user asks | `rig issue archive <id> --reason <text>` |

Stages, frontmatter and comments change only through `rig`. No command writes `## Plan`, `## Review` or the ticks on criteria: edit those in the issue file directly.

`completed/` and `archived/` are a record: never change them. Once an issue has left `backlog/`, do not rewrite its Description or criteria: comment with `rig issue comment <id> <text> --author agent`. The one exception is a review in which the user changes what they want (step 5).

## 1. backlog → todo

Only when the user approves.

**Small fixes the user asked for directly** are approved already. Move each of their issues to `todo`, then take them through steps 2 to 4 one at a time, blockers first, without asking in between. Stop at `in-review/`: the user still reviews them.

If the user approves a whole roadmap feature, move all of its issues at once with `rig issue move --feature <n.m> todo`. Report any `Skipped <id>: <reason>` lines to the user.

## 2. todo → in-progress

Build one issue at a time. If one is already in `in-progress/`, continue it from its first unticked Plan step. Small fixes the user asks for directly go first: build them, then report and stop. Return to the older issue only when the user asks.

1. Pick the next issue from `rig issue list --status todo`. It shows each issue's feature and blockers, the oldest issue first:
   - Skip issues that are `blocked by` something still open, unless step 3 lets you start them.
   - Issues of the current roadmap phase (`rig map`) come first, then `high` priority before `medium` before `low`, then the oldest.
2. Read only that issue, including `## Comments`. No command prints an issue: open its file.
3. Clear blockers that are done. `--blocked-by` replaces the whole list, so give the ones that are left: `rig issue set <id> --blocked-by <remaining>`. If a blocker was archived, ask the user whether the issue still makes sense.
   - The user approved the issue together with its blocker: do not wait for the blocker's review. Once it is in `in-review/`, take it out of `blocked_by`, comment `Built on <blocker id>, which is not approved yet`.
4. `rig issue move <id> in-progress`. This fails while `blocked_by` is not empty.
5. Write `## Plan`: `- [ ]` steps, each small enough to check, naming the files it touches. Read only the spec files the steps touch. If the issue has an `area`, read only that area's file in `spec/*/areas/`.
6. If this is the first issue of its roadmap feature to start, set the feature, and its phase if needed, to `in-progress` (`rig skill roadmap`).

## 3. Working in in-progress

- One Plan step at a time: do it, see its check pass, tick it, then start the next. Tick in an edit of its own, never in the command that does the work and never several at once: a tick means the check passed, and a session that stops halfway is continued from the first unticked step. Write notes indented under the step they belong to.
- Work that the issue did not ask for becomes a new issue in `backlog/` (`rig skill issues`). Do not widen this one.
- A decision only the user can make: create a form (`rig skill forms`) and add it to this issue's `blocked_by`, keeping the blockers already there. Then stop and tell the user. Do not start another issue unless they say to, or it is another fix from the same request.
- A fact you need is not a reason to stop. Find it.

## 4. in-progress → in-review

Only when every Plan step is ticked and every acceptance criterion (or `Done when` line) passes:

1. Run each criterion's check. Tick it only after its check passes. If one fails, keep working.
2. Fill `## Review`. For a small fix one line each is enough, and nothing needs saying twice:
   - **Changes:** the files changed and how.
   - **How to verify:** the exact commands or steps the user can run.
   - **Decisions / deviations:** anything that differs from the Plan, and why.
   - **Spec changes:** each `spec/` file changed, and why. Write `None` if there were none: a fix that makes the code do what `spec/` or `PROJECT.md` already says changes no spec.
   - **Symptom / cause / fix:** bugs only. Quote the error exactly, so it can be found by search later.
3. `rig issue move <id> in-review`, then report only `<id> (<name>) is in review`. How to verify it is in `## Review`, for when the user asks.

## 5. in-review → completed or back

The user reviews. Approve or reject only when the user asks.

- **Approve:** `rig issue approve <id>`. Then:
  - It also clears this issue from every `blocked_by` and prints `Unblocked <file>` for each. Those issues may now start.
  - If every issue of its roadmap feature that is not archived is now completed, set the feature to `completed` (`rig skill roadmap`).
- **Reject:** `rig issue reject <id> --reason "<what is wrong, one line>"`. Then rework it:
  1. Read the `Rejected:` comment.
  2. If the user changed what they want, edit the criteria (`Expected` in a bug) to match. If it is a different problem, outside this issue's criteria, it becomes a new issue in `backlog/` (`rig skill issues`), or a comment on the issue that covers it. Tell the user, and fix here only what this issue's criteria cover.
  3. Add new Plan steps for the fix under the old ones. Don't delete the old steps.
  4. Untick every criterion (a bug has none). Run each check again, and tick it only when it passes.
  5. Update `## Review` for the new state, and add the rejection, the fix and any changed criteria under **Decisions / deviations**.
  6. If a comment says another issue was `Built on` this one, run that issue's checks again too.

## 6. Archive

Only when the user drops the issue:

```bash
rig issue archive <id> --reason "<won't fix | obsolete | duplicate: why>"
rig issue archive <id> --reason "duplicate" --duplicate-of <other-id>
```

Then tell the user which open issues listed it in `blocked_by`. Each of them needs a new blocker, or nothing at all, and the user decides which.
