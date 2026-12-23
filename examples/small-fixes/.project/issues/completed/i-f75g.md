---
id: i-f75g
title: "Total crashes when the cart is empty"
type: bug
labels: []
priority: medium
area: null
feature: null
parent: null
blocked_by: []
author: "agent"
created_at: 2026-12-23T08:58:32Z
duplicate_of: null
---
## What happened

`python cart.py total` stops with `IndexError: list index out of range` when the cart is empty.

## Expected

It prints `0.00`, both when nothing was ever added and when `cart.json` holds no items: `python -m unittest`

## Steps to reproduce

1. Make sure there is no `cart.json` in the folder.
2. Run `python cart.py total`.

## Logs

```text
    result = prices[0]
             ~~~~~~^^^
IndexError: list index out of range
```

## Out of scope

## Plan

- [x] Add a failing test for an empty cart in `test_cart.py`
- [x] Sum the prices in `total` in `cart.py` without assuming a first item

## Review

<!-- Filled by the agent when the issue moves to in-review/: the files changed and how, the steps or commands to verify it, anything that differs from the plan, and the `spec/` files changed and why. Symptom / cause / fix lets the bug be found by search later. -->

- **Changes:** `cart.py`: `total` adds the prices with `sum`, which is 0 for no items. `test_cart.py`: a test for the empty cart.
- **How to verify:** `python -m unittest`, then `python cart.py total` in a folder without `cart.json`: it prints `0.00`.
- **Decisions / deviations:** None
- **Spec changes:** None
- **Symptom / cause / fix:** `IndexError: list index out of range` on `python cart.py total` / `total` started from the first price, which an empty cart does not have / start from 0.

## Comments

<!-- Discussion on this issue, oldest first: questions, review feedback, decisions. Comments pulled from GitHub go here too. -->

<!-- Each comment starts with: ### <author> · <time> -->
