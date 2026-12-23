---
id: i-s1my
title: "Bulk discount is not applied at exactly 10 items"
type: bug
labels: []
priority: medium
area: null
feature: null
parent: null
blocked_by: []
author: "agent"
created_at: 2026-12-23T09:37:32Z
duplicate_of: null
---
## What happened

An order of exactly 10 items gets no bulk discount. The 10% off only starts at 11 items.

## Expected

The discount counts per item: 10 or more of the same item get 10% off, and 9 do not. 5 pens and 5 books get no discount: `python -m unittest`

## Steps to reproduce

1. Delete `cart.json` if it exists, so the cart is empty.
2. Run `python cart.py add pen 1 10`.
3. Run `python cart.py total`. It prints `10.00` instead of `9.00`.

## Logs

None: the total is wrong, but no error is shown.

## Out of scope

The crash on an empty cart: i-te8g.

## Plan

- [x] Add a failing test for 9 and 10 items in `test_cart.py`
- [x] Start the discount at 10 items in `total` in `cart.py`
- [x] Add failing tests to `test_cart.py`: 5 pens and 5 books, 10 pens and 1 book, 5 pens added twice
- [x] Count the quantity per item name in `total` in `cart.py`, and discount only the items that reach 10
- [x] Write the discount rule in `spec/behavior/BEHAVIOR.md`

## Review

<!-- Filled by the agent when the issue moves to in-review/: the files changed and how, the steps or commands to verify it, anything that differs from the plan, and the `spec/` files changed and why. Symptom / cause / fix lets the bug be found by search later. -->

- **Changes:** `cart.py`: `total` counts the quantity per item name and takes 10% off each item that reaches 10. `test_cart.py`: tests for 9 and 10 items, different items, and one item added twice.
- **How to verify:** `python -m unittest`, or with no `cart.json`: `python cart.py add pen 1 5`, `python cart.py add book 2 5`, `python cart.py total` prints `15.00`. Then `python cart.py add pen 1 5` and `python cart.py total` prints `19.00`: only the pens are discounted.
- **Decisions / deviations:** Rejected once: the discount counted the whole order, and must count per item. `Expected` now says so, and `total` was changed to match. Only the item that reaches 10 is discounted, and the same name added twice counts as one item.
- **Spec changes:** `spec/behavior/BEHAVIOR.md`: the bulk discount rule, because it now differs from `PROJECT.md`, which counts the whole order.
- **Symptom / cause / fix:** no discount at exactly 10 items / the check was `> 10`, on the whole order / changed to `>= 10`, per item.

## Comments

<!-- Discussion on this issue, oldest first: questions, review feedback, decisions. Comments pulled from GitHub go here too. -->

<!-- Each comment starts with: ### <author> · <time> -->

### rig · 2026-12-23T09:38:37Z

Rejected: The discount must count per item: 10 pens get 10% off, 5 pens and 5 books do not
