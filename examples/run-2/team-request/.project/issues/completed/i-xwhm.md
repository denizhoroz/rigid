---
id: i-xwhm
title: "`done` on an unknown habit crashes with a KeyError"
type: bug
labels: []
priority: medium
area: null
feature: "1.1"
parent: null
blocked_by: []
author: "agent"
created_at: 2026-12-23T09:37:52Z
duplicate_of: null
---
## What happened

Marking a habit done that was never added crashes with a stack trace ending in `KeyError: 'run'`.

## Expected

The command prints `No habit named <name>.`, where `<name>` is the name the user typed, and fails with a non-zero exit code. No habit is created and the saved habits stay as they were.

Check, in an empty folder: `python <path to habits.py> done run; echo $?` prints `No habit named run.` and `1`.

## Steps to reproduce

1. In an empty folder, run `python <path to habits.py> add read`.
2. Run `python <path to habits.py> done run`.

## Logs

```
    habits[rest[0]].append(datetime.date.today().isoformat())
    ~~~~~~^^^^^^^^^
KeyError: 'run'
```

## Out of scope

- `add` or `done` with no name at all, and unknown commands: i-fjl8.

## Plan

- [x] `habits.py`: in `done`, stop with `No habit named <name>.` when the name is not a known habit, before anything is saved
- [x] `.project/spec/behavior/BEHAVIOR.md`: add the rule
- [x] Run the check in Expected, plus `add` and `done` on a known habit, in an empty folder

## Review

<!-- Filled by the agent when the issue moves to in-review/: the files changed and how, the steps or commands to verify it, anything that differs from the plan, and the `spec/` files changed and why. Symptom / cause / fix lets the bug be found by search later. -->

- **Changes:** `habits.py`: `done` stops with the message when the habit is unknown, before saving.
- **How to verify:** in an empty folder, run `python <path to habits.py> done run; echo $?`. It prints `No habit named run.` and `1`, and creates no `habits.json`. After `add read`, `done read` still works.
- **Decisions / deviations:** the message goes to stderr with exit code 1. No automated test: the project has no tests yet.
- **Spec changes:** `spec/behavior/BEHAVIOR.md`: new rule for `done` with an unknown name, because the user set the message.
- **Symptom / cause / fix:** `KeyError: 'run'` on `done run` / the name was looked up without checking that the habit exists / check first and exit with `No habit named <name>.`

## Comments

<!-- Discussion on this issue, oldest first: questions, review feedback, decisions. Comments pulled from GitHub go here too. -->

<!-- Each comment starts with: ### <author> · <time> -->
