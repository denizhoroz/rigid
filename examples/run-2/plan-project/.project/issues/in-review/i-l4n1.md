---
id: i-l4n1
title: "Mark a habit done for today"
type: feature
labels: []
priority: medium
area: null
feature: "1.1"
parent: null
blocked_by: []
author: "agent"
created_at: 2026-12-23T09:39:31Z
duplicate_of: null
---
## Description

The user can mark a habit done for today with `python -m habits done <name>`, the one thing they do every day. The streaks and the week view are worked out from these marks. The rules are under "Mark a habit done" in [BEHAVIOR](../../spec/behavior/BEHAVIOR.md): only today can be marked, and a mark cannot be undone.

## Acceptance criteria

- [x] Marking the existing habit `Read` prints a confirmation that contains `Read`: add it, then mark it.
- [x] The mark is saved with today's date: mark `Read`, open a new terminal, and find today's date for `Read` in the saved data.
- [x] Marking `Read` a second time on the same day says it is already done and saves no second mark: mark it twice and look at the saved data.
- [x] Marking a habit that does not exist prints an error that contains the name and saves nothing: mark `Nonsense`.

## Out of scope

- Showing the streak: i-0jw0.
- Showing the week: i-5a6x.

## Plan

- [x] Add tests to `test_habits.py`: marking saves today's date and keeps earlier ones, a second mark changes nothing, an unknown habit is an error.
- [x] Add the `done` command to `habits.py`.
- [x] Write the messages to `spec/behavior/BEHAVIOR.md`.

## Review

- **Changes:** `habits.py` has the `done` command. `test_habits.py` tests a first mark, a second mark on the same day and an unknown habit.
- **How to verify:** `python -m unittest`, then `python -m habits done "Read"` twice for a habit you added, and `python -m habits done "Nonsense"`.
- **Decisions / deviations:** A second mark on the same day is not an error: the exit code is 0.
- **Spec changes:** `behavior/BEHAVIOR.md`: what a second mark and an unknown name show.

## Comments

<!-- Discussion on this issue, oldest first: questions, review feedback, decisions. Comments pulled from GitHub go here too. -->

<!-- Each comment starts with: ### <author> · <time> -->

### agent · 2026-12-23T09:42:32Z

Built on i-lz11, which is not approved yet
