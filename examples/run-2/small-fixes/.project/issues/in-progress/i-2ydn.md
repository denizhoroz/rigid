---
id: i-2ydn
title: "Remove an item from the cart"
type: feature
labels: []
priority: medium
area: null
feature: null
parent: null
blocked_by: []
author: "deniz"
created_at: 2026-12-23T08:57:15Z
duplicate_of: null
---
## Description

`python cart.py remove <name>` takes an item out of the cart, so a mistake can be undone.

## Acceptance criteria

- [ ] `remove <name>` deletes that item: `python -m unittest`
- [ ] Removing a name that is not in the cart prints `No item named <name>` and changes nothing: `python -m unittest`

## Out of scope

## Plan

- [x] Read `cart.py` and decide where the command goes: next to `add` in `main`
- [ ] Add `remove` to `main` in `cart.py`
- [ ] Add tests for both criteria in `test_cart.py`

## Review

<!-- Filled by the agent when the issue moves to in-review/: the files changed and how, the steps or commands to verify it, anything that differs from the plan, and the `spec/` files changed and why. -->

- **Changes:**
- **How to verify:**
- **Decisions / deviations:**
- **Spec changes:**

## Comments

<!-- Discussion on this issue, oldest first: questions, review feedback, decisions. Comments pulled from GitHub go here too. -->

<!-- Each comment starts with: ### <author> · <time> -->
