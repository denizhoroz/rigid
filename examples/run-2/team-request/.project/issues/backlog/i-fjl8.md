---
id: i-fjl8
title: "Missing name crashes `add` and `done`, and unknown commands are ignored"
type: bug
labels: []
priority: low
area: null
feature: "1.1"
parent: null
blocked_by: []
author: "agent"
created_at: 2026-12-23T09:37:52Z
duplicate_of: null
---
## What happened

`add` and `done` without a habit name crash with a stack trace ending in `IndexError: list index out of range`. A mistyped command, like `dnoe read`, prints nothing and exits with code 0, so the user believes the habit was marked.

## Expected

Each of these three prints the usage line (`python habits.py add <name> | done <name> | list`), exits with a non-zero code and leaves the saved habits as they were.

Check, in an empty folder: `python <path to habits.py> add; echo $?`, the same with `done`, and the same with `dnoe read`.

## Steps to reproduce

1. In an empty folder, run `python <path to habits.py> done`.
2. Run `python <path to habits.py> add`.
3. Run `python <path to habits.py> dnoe read; echo $?`.

## Logs

```
    habits[rest[0]].append(datetime.date.today().isoformat())
           ~~~~^^^
IndexError: list index out of range
```

## Out of scope

- `done` with the name of a habit that does not exist: i-xwhm.

## Plan

<!-- Written when the issue starts. Tick steps as they are done. Add notes indented under the step they belong to. -->

## Review

<!-- Filled by the agent when the issue moves to in-review/: the files changed and how, the steps or commands to verify it, anything that differs from the plan, and the `spec/` files changed and why. Symptom / cause / fix lets the bug be found by search later. -->

- **Changes:**
- **How to verify:**
- **Decisions / deviations:**
- **Spec changes:**
- **Symptom / cause / fix:**

## Comments

<!-- Discussion on this issue, oldest first: questions, review feedback, decisions. Comments pulled from GitHub go here too. -->

<!-- Each comment starts with: ### <author> · <time> -->
