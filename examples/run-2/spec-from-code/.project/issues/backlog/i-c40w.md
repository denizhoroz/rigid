---
id: i-c40w
title: "Adding a link can replace another saved link"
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

`add` picks 6 random letters and does not check whether a saved link already has that code. If it does, the new link replaces the old one with no warning, and the old code then opens the wrong address. With about 309 million possible codes this is rare, and it gets more likely as links pile up, because expired links stay saved.

## Expected

- [ ] When the random code is already taken, by an active or an expired link, `add` uses another code and both links stay in `links.json`: run the command in the steps below. It prints two different codes.

## Steps to reproduce

1. In an empty folder with a copy of `shorty.py`, run this command. It makes the program draw the same random letters twice:

   ```bash
   python -c "import random, shorty; random.seed(1); print(shorty.add('https://first.example')); random.seed(1); print(shorty.add('https://second.example'))"
   ```

2. It prints the same code twice.
3. Open `links.json`. `https://first.example` is gone.

## Logs

No error is shown.

## Out of scope

- Longer codes or other characters in codes.
- Removing expired links.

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
