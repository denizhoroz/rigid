# Plan: lower the token overhead

Status: both changes are built. The agent tests at the end have not been run again yet.

Measured on 2026-12-23 with the four agent tests in `examples/run-2/`. Token counts are estimates: 3.5 to 4 characters per token, each text counted once.

## Where the tokens go

| What | Tokens | When |
|---|---|---|
| `.project/README.md` | 2,500-2,900 | Every session |
| `rig skill` (entry skill) | 900-1,100 | Every session |
| Rigid block in `AGENTS.md` | about 100 | Every session |
| One topic skill | 900-1,900 | When its topic comes up |
| One empty issue | 250-320 | When it is created |
| One finished issue | 660-750 on average | When it is built or reviewed |

Over a whole task, skills, docs and README were 11-17% of the agent's tokens. The issues it created were 1-3%.

## Change 1: read the README only when needed

The README is about 70% of the session-start cost, and the skills repeat most of it. Agents get the few rules they need from `rig skill` instead. The README stays in every workspace, for people and for looking things up.

These rules are only in the README today, so they move into the entry skill first:

- What each `spec/` folder is for.
- `CONVENTIONS.md` is read before the first code edit or test command.
- When an agent may change `spec/`.
- Notes are read only when an issue links to them, drafts only when the user asks.
- `issues/completed/` is searched when an error comes up.
- `config.yaml` is never edited by hand.

### Steps

- [x] `skills/rigid/SKILL.md`: replace the first paragraph with:

  ```markdown
  This skill is the order of work. `.project/README.md` lists every file: open it only when you do not know what a file is for.
  ```

- [x] `skills/rigid/SKILL.md`: remove step 1 (`Read .project/README.md`) from `Start of a session`.
- [x] `skills/rigid/SKILL.md`: add this section after `Start of a session`:

  ```markdown
  ## What to read

  - `spec/behavior/` says what the project does, `spec/architecture/` how it is built, `spec/design/` how it looks. Read only the files the task touches, and `spec/architecture/CONVENTIONS.md` before the first code edit or test command.
  - Change `spec/` only to write down what the user decided, as part of an issue, or to draft an empty file from `PROJECT.md` or the code.
  - Read a note only when your issue links to it, and a draft only when the user asks.
  - When you hit an error, search `issues/completed/` for it: solved bugs stay there.
  ```

- [x] `skills/rigid/SKILL.md`: add `config.yaml` to the rule that names the files an agent never edits.
- [x] `skills/rigid-spec-write/SKILL.md`: point the portability rule to `rig docs format/spec` instead of the README.
- [x] `templates/README.md`: change "Always, at the start of every session" to "When you do not know what a file is for", and drop "Make sure to read this file carefully".
- [x] `rigid-docs/src/guide/workspace.md`: check that it still describes the README correctly. Rebuild the book.
- [x] Trim about 300 characters from the entry skill. With the text above it grows from 3,735 to about 4,290 characters. Some tools cut output at about 4,000, and the agent then loads the skill again in pieces.

Existing workspaces get this change with the next `rig` version, because the skill comes from the binary. Their old README still says to read it every session, but the entry skill no longer does.

## Change 2: remove hints from the issue template

About 60% of an empty issue is hint comments (`<!-- ... -->`), 155-200 tokens. The hints under Plan, Review and Comments are the larger part (about 125-160 tokens). No step tells the agent to remove them, so parts of them stay in every finished issue.

`rig skill issues-manage` already says what goes into Plan and Review, and `rig issue comment` writes the comment heading.

### Steps

- [x] `templates/issue.md`: remove the hints under `## Plan`, `## Review` and `## Comments`. Keep the headings and the Review lines (`**Changes:**` and so on).
- [x] Keep the short hints in the sections that are filled at the start (Description, criteria, What happened, Expected, Logs). They help people who write an issue by hand.
- [x] `rigid-docs/src/format/issue.md`: say what goes into Plan, Review and Comments, if it does not yet.
- [x] Run `cargo test`. Issues that already exist stay as they are.

## Saving, measured on the built version

| Change | Saves | How often |
|---|---|---|
| 1. README | 2,450-2,800 tokens: session start drops from 3,550-4,050 to 1,100-1,250 | Every session |
| 2. Issue hints | 130-165 tokens: an empty issue is half as long | Every new issue |

Per task, change 1 removes 16-28% of the rigid texts an agent reads: most for small fixes, least for big requests. Change 2 needs about 17 new issues to save as much as change 1 does in one session.

## Not planned

- **Shorter Review sections.** Review is the largest part of a finished issue (about 36%), but it is what the user checks and what later bug searches find.
- **Fewer acceptance criteria.** They decide whether an issue is done.
- **Fewer form questions.** Forms are meant to ask a lot.

## How to check the result

- [ ] Run the four agent tests again with the same requests.
- [ ] Compare the size of what is read at session start, and the total tokens per task.
- [ ] Check that agents still follow the six moved rules, above all reading `CONVENTIONS.md` before testing.
