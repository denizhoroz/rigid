---
id: i-h20y
title: "Marking a habit that does not exist as done crashes with KeyError"
type: bug
labels: []
priority: medium
area: null
feature: null
parent: null
blocked_by: []
author: "agent"
created_at: 2026-12-23T08:59:21Z
duplicate_of: null
---
## What happened

`python habits.py done <name>` with a name that was never added prints a Python stack trace ending in `KeyError: '<name>'`.

## Expected

- [x] The command prints `No habit named <name>.` with no stack trace, and exits with code 1: run `python habits.py done nosuch` in a folder without `habits.json`, then `echo $?`.
- [x] No data changes: after the same command, `python habits.py list` prints nothing.
- [x] `done` on an existing habit still counts the day: run `python habits.py add read`, `python habits.py done read`, `python habits.py list`; the last prints `read: 1 days`.

## Steps to reproduce

1. Go to a folder without a `habits.json`.
2. Run `python habits.py done nosuch`.

## Logs

```text
Traceback (most recent call last):
  ...
KeyError: 'nosuch'
```

## Out of scope

- Running `add` or `done` without a name, which fails in its own way.
- Suggesting similar habit names, or creating the missing habit.

## Plan

- [x] `habits.py`: in `done`, exit with `No habit named <name>.` when the habit is missing, before anything is written.
- [x] `.project/spec/behavior/BEHAVIOR.md`: add the rule for `done` on an unknown habit.
- [x] Run the checks under Expected.

## Review

<!-- Filled by the agent when the issue moves to in-review/: the files changed and how, the steps or commands to verify it, anything that differs from the plan, and the `spec/` files changed and why. Symptom / cause / fix lets the bug be found by search later. -->

- **Changes:** `habits.py`: `done` stops with `No habit named <name>.` when the habit is missing, before anything is saved.
- **How to verify:** `python habits.py done nosuch` prints `No habit named nosuch.`; `echo $?` prints `1`. The other checks are under Expected.
- **Decisions / deviations:** The message goes to stderr. No automated test: the project has no test command yet, so the checks were run by hand.
- **Spec changes:** `spec/behavior/BEHAVIOR.md`: added the rule for `done` on an unknown habit, because this issue sets that behavior.
- **Symptom / cause / fix:** `KeyError: '<name>'` from `python habits.py done <name>`. `done` looked the habit up without checking that it exists. It now checks first and exits with the message.

## Comments

<!-- Discussion on this issue, oldest first: questions, review feedback, decisions. Comments pulled from GitHub go here too. -->

<!-- Each comment starts with: ### <author> · <time> -->
