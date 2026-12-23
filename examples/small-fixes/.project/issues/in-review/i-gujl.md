---
id: i-gujl
title: "Bulk discount starts at 11 items instead of 10"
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

An order of exactly 10 items is charged the full price. The 10% bulk discount is only applied from 11 items.

## Expected

An order of 10 items or more gets 10% off, and an order of 9 items does not: `python -m unittest`

## Steps to reproduce

1. Make sure there is no `cart.json` in the folder.
2. Run `python cart.py add pen 1 10`.
3. Run `python cart.py total`. It prints `10.00` instead of `9.00`.

## Logs

None: the total is wrong, but nothing fails.

## Out of scope

## Plan

- [x] Add a failing test for 9 and 10 items in `test_cart.py`
- [x] Start the discount at 10 items in `total` in `cart.py`
- [x] Add a failing test for the discount per item in `test_cart.py`
- [x] Apply the discount per item name in `total` in `cart.py`
- [x] Write the discount rule in `spec/behavior/BEHAVIOR.md`

## Review

<!-- Filled by the agent when the issue moves to in-review/: the files changed and how, the steps or commands to verify it, anything that differs from the plan, and the `spec/` files changed and why. Symptom / cause / fix lets the bug be found by search later. -->

- **Changes:** `cart.py`: `total` counts the quantity per item name and takes 10% off the items that reach 10. `test_cart.py`: tests for 9 and 10 of one item, for 5 pens and 5 books, and for pens added twice.
- **How to verify:** `python -m unittest`, or with no `cart.json` in the folder: `python cart.py add pen 1 5`, `python cart.py add book 1 5`, then `python cart.py total` prints `10.00`. After another `python cart.py add pen 1 5` it prints `14.00`.
- **Decisions / deviations:** Rejected once: the first fix counted all items in the cart together, as `Expected` says. The rejection replaces that rule: the discount now counts per item. Two choices the rejection does not spell out: only the item that reaches 10 is discounted, not the rest of the cart, and the same name added more than once counts together.
- **Spec changes:** `spec/behavior/BEHAVIOR.md`: the bulk discount rule, because it now differs from the sentence in `PROJECT.md`.
- **Symptom / cause / fix:** 10 of one item got no bulk discount, and after the first fix 5 pens and 5 books wrongly got it / the check was `> 10`, on the quantity of the whole cart / `>= 10`, on the quantity per item name.

## Comments

<!-- Discussion on this issue, oldest first: questions, review feedback, decisions. Comments pulled from GitHub go here too. -->

<!-- Each comment starts with: ### <author> · <time> -->

### rig · 2026-12-23T09:02:29Z

Rejected: The discount must count per item: 10 pens get 10% off, 5 pens and 5 books do not
