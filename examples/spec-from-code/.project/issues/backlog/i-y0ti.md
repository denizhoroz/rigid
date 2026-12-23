---
id: i-y0ti
title: "A mistyped command shows a Python stack trace"
type: bug
labels: []
priority: low
area: null
feature: null
parent: null
blocked_by: []
author: "agent"
created_at: 2026-12-23T08:59:32Z
duplicate_of: null
---
## What happened

An unknown command, or a missing or extra value, ends in a Python stack trace. It does not say what was wrong or which commands exist.

## Expected

A mistyped command shows a one-line message with how `add` and `open` are used, and exits with code 1. See "Errors" in `spec/behavior/BEHAVIOR.md`.

- [ ] An unknown command shows the usage message and no stack trace: `python -m unittest -v -k unknown_command`
- [ ] No command, a missing value and an extra value show the same message: `python -m unittest -v -k wrong_number_of_values`
- [ ] None of these create or change `links.json`: `python -m unittest -v -k mistyped_command_saves_nothing`

## Steps to reproduce

1. Run `python shorty.py list x`.
2. Run `python shorty.py add`.

## Logs

```
KeyError: 'list'
ValueError: not enough values to unpack (expected 2, got 1)
```

## Out of scope

- New commands, such as one that lists the links.
- A longer help text or a `--help` option.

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
