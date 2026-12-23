---
id: i-hcn1
title: "Remove a habit"
type: feature
labels: []
priority: medium
area: null
feature: "1.5"
parent: null
blocked_by: [i-9u40]
author: "agent"
created_at: 2026-12-23T09:02:12Z
duplicate_of: null
---
## Description

The user removes a habit with `habits remove <name>`, for example one that was mistyped or given up. Its history goes with it, and this cannot be undone.

## Acceptance criteria

- [ ] `habits remove "Read"` removes the habit with all its marks and prints a confirmation with the name; other habits stay: `python -m unittest -k remove_habit`
- [ ] Adding "Read" again after removing it starts without any marks: `python -m unittest -k remove_then_add`
- [ ] `habits remove "Raed"`, a habit that does not exist, gives a message with that name and leaves the data file as it was: `python -m unittest -k remove_unknown`

## Out of scope

- A question to confirm before removing.
- Hiding a habit and keeping its history.

## Plan

<!-- Written when the issue starts. Tick steps as they are done. Add notes indented under the step they belong to. -->

## Review

<!-- Filled by the agent when the issue moves to in-review/: the files changed and how, the steps or commands to verify it, anything that differs from the plan, and the `spec/` files changed and why. -->

- **Changes:**
- **How to verify:**
- **Decisions / deviations:**
- **Spec changes:**

## Comments

<!-- Discussion on this issue, oldest first: questions, review feedback, decisions. Comments pulled from GitHub go here too. -->

<!-- Each comment starts with: ### <author> · <time> -->
