---
name: rigid-issues
description: Use when about to run `rig issue new`, or when splitting a roadmap phase, feature or large request into issues.
---

# Creating issues

An issue is a prompt for a future session that knows nothing of this one. It says what to build and why, and how to check it is done. How to build it is written later, in `## Plan`, when the issue starts.

New issues go to `backlog/`, where the user approves them. A direct request for small fixes is that approval: create one issue per fix, then build them all as `rig skill issues-manage` step 1 describes. A fix is small when it fits one issue.

Everything else stays in `backlog/` until the user approves it: issues split from the roadmap or a large request, and problems you found yourself.

## 1. Read first

- `rig issue list` for the open issues. Then search only the `title:` and `name:` lines in `issues/completed/` and `issues/archived/`, with a pattern like `^(title|name):.*(<word>|<word>)`, and read only the issues that match. Search whole files only for an exact error text. Never list those two folders: they grow with every finished issue. If an open issue already covers the request, comment on it with `rig issue comment` instead of creating one. Completed and archived issues take no comments: tell the user which one covers the request, and if there is still work to do, create a new issue that names it.
- For a roadmap phase or feature, read its section in `ROADMAP.md`: `rig map` shows only names and status. Read only the spec files the work touches.
- Find the project's verify commands (test, lint, build) in `PROJECT.md`, `AGENTS.md`, `spec/architecture/CONVENTIONS.md` or the build file. Never invent one. If there are none yet but the stack has standard ones, like `cargo test`, write those into `spec/architecture/CONVENTIONS.md`. Otherwise end each criterion with a step the user can take. Such criteria stay as they are once the commands are known.

## 2. Choose the type

| Type | When | Sections you fill |
|---|---|---|
| `feature` | The user can do something new | Description, Acceptance criteria, Out of scope |
| `bug` | Something that worked, or should work, does not | What happened, Expected, Steps to reproduce, Logs, Out of scope |
| `task` | No change the user sees: setup, refactor, docs | Description, Done when, Out of scope |

## 3. Split the work

- One issue is one vertical slice: it works end to end and can be checked on its own. Never split by layer ("the database part", "the UI part").
- Each issue fits one fresh session. If it needs more than 5 criteria, split it.
- Work that makes later issues easier (a refactor, a setup step) is its own `task`, created first.
- A refactor too wide for one session: one issue adds the new way, the next ones move callers in batches, a last one removes the old way.
- A single request needs no splitting when it already fits these rules.

## 4. Settle what is unknown

- Facts you can find (code, spec, notes): find them. Do not ask.
- Decisions only the user can make: create a form with `rig form new <name> --context <text> --author agent` and put its name in the issue's `blocked_by`. Do not guess, and do not leave the decision out. Block only the issues the answer changes, so that at least one can start now.
- Never add scope the user did not ask for. A problem you notice on the way is not added scope: create its own issue in `backlog/` and name it in your report.
- Never drop a rule the user set.

## 5. Create, blockers first

Create issues in the order they depend on each other, so each blocker has an ID before it is referenced:

```bash
rig issue new "<title>" --name "<short name>" --type feature --author agent --priority medium --area <area> --blocked-by <id> <form>
```

- `--area`: the spec area the issue touches, if the spec has areas.
- `--feature <n.m>`: the roadmap feature the issue belongs to. A bug belongs to the feature it breaks, unless that feature is already `Completed`.
- `--parent <id>`: when splitting an existing issue, its slices name it as parent.
- `--blocked-by`: issues that must be completed first, and open forms. When a roadmap feature `Depends on` another, its issues are blocked by the issues of that feature they need.
- `--priority`: `high`, `medium` (default) or `low`.

Then fill the sections of each new file in `issues/backlog/`. No command writes them: edit the file, and replace each `<!-- -->` placeholder with the text. Leave `## Plan`, `## Review` and `## Comments` empty.

## 6. Write the issue

**Name:** always give one. 2 to 4 words, at most 30 characters, naming the thing: `Email login`, `Blank login page`. It is what the user sees and calls the issue by.

**Title:** imperative, under 80 characters: `Add login with email`. A bug title is the symptom, not a guessed cause: `Login page shows a blank screen after submit`.

**Description:** what the user can do once it is built, and why. For a roadmap feature, link it with `--feature <n.m>` so `rig issue move --feature` can move its issues together. Work outside every feature, like a chore found in review, gets no `--feature`.

**Acceptance criteria / Done when:** 2 to 5 lines, each `- [ ]`. A small fix can have one.

- Each one passes or fails on its own. Two people checking it must reach the same answer.
- Cover failure paths, not only the happy path.
- End each with how to check it: a verify command, or a step the user can take.
- No vague words: fast, clean, good, simple, works well.

| Bad | Good |
|---|---|
| `- [ ] Login works` | `- [ ] A registered user with the right password reaches the dashboard: cargo test login_ok` |
| `- [ ] Handle errors` | `- [ ] A wrong password shows "Wrong email or password" and no session is created: cargo test login_wrong_password` |
| `- [ ] Fast enough` | `- [ ] The issue list of 1000 issues prints in under 1 second: time rig issue list` |

**Bug sections:** `What happened` quotes the error exactly, so it can be found by search. `Steps to reproduce` starts from a clean state. `Expected` ends with the command that proves the fix.

**Out of scope:** what a reader might expect in this issue but belongs elsewhere. Name the issue that covers it, if one exists. Write `None` when there is nothing to name.

**Leave out** code file paths, function names and code: files move and get renamed, and the `## Plan` holds them. Links to `spec/` files are fine, and so are names the user types or sees: a command, a data file they open. `Steps to reproduce` may hold code when a bug cannot be shown without it.
