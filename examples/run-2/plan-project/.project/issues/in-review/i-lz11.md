---
id: i-lz11
title: "Add a habit"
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

The user can add a habit by name with `python -m habits add <name>`, so that there is something to mark done and track. The habit is saved in one JSON file in the home folder and is still there the next time the program runs. The rules are under "Add a habit" in [BEHAVIOR](../../spec/behavior/BEHAVIOR.md).

## Acceptance criteria

- [x] Adding `Read` prints a confirmation that contains `Read`: add it.
- [x] The habit is still saved after the program ends: add `Read`, open a new terminal, and find `Read` in the saved data.
- [x] A missing or blank name prints an error and saves nothing: add with no name, then with `"  "`, and see that the saved data did not change.
- [x] Saved data that cannot be read prints an error and is left as it is: put random text in the saved data, add `Read`, and see that the text is still there.
- [x] Adding a name that is already used prints an error that contains the name and saves nothing: add `Read` twice and look at the saved data.

## Out of scope

- Marking a habit done: i-l4n1.
- Renaming and deleting habits: `PROJECT.md` does not ask for it.

## Plan

- [x] Add tests to `test_habits.py`, with the data file in a temporary folder: add, still there on the next run, missing or blank name, name already used, unreadable data.
- [x] Add reading and saving the data file, and the `add` command, to `habits.py`.
- [x] Write the error cases to `spec/behavior/BEHAVIOR.md`, the file to `spec/architecture/ARCHITECTURE.md` and its structure to `spec/architecture/MODEL.md`.

## Review

- **Changes:** `habits.py` has the `add` command and reads and saves the data file. `test_habits.py` tests adding, blank and used names, and unreadable data, in a temporary folder.
- **How to verify:** `python -m unittest`, then `python -m habits add "Read"` twice and `python -m habits add "  "`. This writes to your real `.habits.json` in your home folder.
- **Decisions / deviations:** The file is called `.habits.json`. Capital letters count: `Read` and `read` are two habits. Spaces around a name are ignored.
- **Spec changes:** `behavior/BEHAVIOR.md`: the errors for used and blank names and for unreadable data. `architecture/ARCHITECTURE.md`: the file's name and how it is saved. `architecture/MODEL.md`: the structure of the file.

## Comments

<!-- Discussion on this issue, oldest first: questions, review feedback, decisions. Comments pulled from GitHub go here too. -->

<!-- Each comment starts with: ### <author> · <time> -->

### agent · 2026-12-23T09:41:52Z

Built on i-5yxk, which is not approved yet
