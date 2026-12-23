---
id: i-0bfn
title: "Links stop working after 3 days instead of 30"
type: bug
labels: []
priority: medium
area: null
feature: null
parent: null
blocked_by: []
author: "agent"
created_at: 2026-12-23T09:39:31Z
duplicate_of: null
---
## What happened

A link stops working 3 days after it was added. `open` then shows `This link has expired`. The README and the spec both say 30 days.

## Expected

- [ ] A link added 29 days ago still opens, and one added 31 days ago shows `This link has expired`, each covered by a test: `python -m unittest -v`.

## Steps to reproduce

1. In an empty folder with a copy of `shorty.py`, run `python shorty.py add https://a.example`.
2. Open `links.json` and lower the number after `created` by 864000. The link is now 10 days old.
3. Run `python shorty.py open <code>` with the code from step 1. It shows `This link has expired` instead of the link.

## Logs

```
This link has expired
```

## Out of scope

- Links already saved need no change: those 3 to 30 days old work again by themselves, because the age is worked out on each open.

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
