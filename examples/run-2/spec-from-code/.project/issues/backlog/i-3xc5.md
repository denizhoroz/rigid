---
id: i-3xc5
title: "Wrong arguments show a Python traceback"
type: bug
labels: []
priority: low
area: null
feature: null
parent: null
blocked_by: []
author: "agent"
created_at: 2026-12-23T09:38:21Z
duplicate_of: null
---
## What happened

Running the program with no command, an unknown command, or too few or too many arguments ends with a Python traceback instead of a message. `--help` does the same. Nothing is saved or damaged.

## Expected

- [ ] Each command in the steps below shows how to use `add` and `open`, with no traceback, and leaves `links.json` as it was: run them one by one.

## Steps to reproduce

1. `python shorty.py`
2. `python shorty.py add`
3. `python shorty.py add https://a.example https://b.example`
4. `python shorty.py list x`

## Logs

The last line of each traceback, in the order of the steps:

```
ValueError: not enough values to unpack (expected 2, got 0)
ValueError: not enough values to unpack (expected 2, got 1)
ValueError: too many values to unpack (expected 2, got 3)
KeyError: 'list'
```

## Out of scope

- New commands, such as one that lists the saved links.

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
