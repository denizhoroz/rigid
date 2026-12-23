---
id: i-pwpd
title: "A new code can replace a saved link"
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

`add` picks a random code and does not check whether a link already has it. If it does, the new link silently replaces the old one, and the old code opens the wrong page. There are about 309 million codes, so this is very unlikely with one person's links. It was found by reading the code, and has not been seen in use.

## Expected

A new link always gets a code that no saved link has. See "Add a link" in `spec/behavior/BEHAVIOR.md`.

- [ ] When the random pick returns a code that is already saved, `add` prints a different code and both links open: `python -m unittest -v -k code_already_taken`

## Steps to reproduce

1. Make the random pick return the same code twice, for example with a fixed value in a test.
2. Add `https://one.example`, then `https://two.example`: both print the same code.
3. Open that code: it prints `https://two.example`. The first link is gone.

## Logs

None. The program shows no error.

## Out of scope

- Longer codes, or codes with other characters.
- Reusing the codes of expired links.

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
