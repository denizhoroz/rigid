---
id: i-te8g
title: "Total crashes when the cart is empty"
type: bug
labels: []
priority: medium
area: null
feature: null
parent: null
blocked_by: []
author: "agent"
created_at: 2026-12-23T09:37:31Z
duplicate_of: null
---
## What happened

`python cart.py total` crashes with `IndexError: list index out of range` when the cart is empty.

## Expected

`python cart.py total` prints `0.00` when the cart is empty: `python -m unittest`

## Steps to reproduce

1. Delete `cart.json` if it exists, so the cart is empty.
2. Run `python cart.py total`.

## Logs

```text
    result = prices[0]
             ~~~~~~^^^
IndexError: list index out of range
```

## Out of scope

The bulk discount threshold: i-s1my.

## Plan

- [x] Add a failing test for an empty cart in `test_cart.py`
- [x] Make `total` in `cart.py` handle an empty list

## Review

<!-- Filled by the agent when the issue moves to in-review/: the files changed and how, the steps or commands to verify it, anything that differs from the plan, and the `spec/` files changed and why. Symptom / cause / fix lets the bug be found by search later. -->

- **Changes:** `cart.py`: `total` adds the prices with `sum`, which gives 0 for an empty cart. `test_cart.py`: a test for an empty cart.
- **How to verify:** `python -m unittest`, or `python cart.py total` with no `cart.json`: it prints `0.00`.
- **Decisions / deviations:** None
- **Spec changes:** None
- **Symptom / cause / fix:** `IndexError: list index out of range` on `python cart.py total` / `total` started from the first price, which an empty cart does not have / start from 0 with `sum`.

## Comments

<!-- Discussion on this issue, oldest first: questions, review feedback, decisions. Comments pulled from GitHub go here too. -->

<!-- Each comment starts with: ### <author> · <time> -->
