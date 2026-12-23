---
id: i-0rr9
title: "Links stop working after 3 days instead of 30"
type: bug
labels: []
priority: medium
area: null
feature: null
parent: null
blocked_by: []
author: "agent"
created_at: 2026-12-23T09:01:06Z
duplicate_of: null
---
## What happened

A link that was added more than 3 days ago shows `This link has expired`. The README promises 30 days.

## Expected

A link works for 30 days after it was added. See "Open a code" in `spec/behavior/BEHAVIOR.md`.

- [ ] A link added 29 days ago still opens: `python -m unittest -v -k opens_after_29_days`
- [ ] A link added 31 days ago shows `This link has expired`, and its count of openings does not change: `python -m unittest -v -k expired_after_31_days`

## Steps to reproduce

1. In an empty folder, run `python <path-to>/shorty.py add https://example.com` and note the code.
2. In `links.json`, lower the number after `"created"` by 345600, which is 4 days.
3. Run `python <path-to>/shorty.py open <code>`: it shows `This link has expired`.

## Logs

```
This link has expired
```

## Out of scope

- Removing expired links from `links.json`.
- A setting to change the 30 days.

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
