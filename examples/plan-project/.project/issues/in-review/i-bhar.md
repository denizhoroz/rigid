---
id: i-bhar
title: "Add a habit"
type: feature
labels: []
priority: high
area: null
feature: "1.1"
parent: null
blocked_by: []
author: "agent"
created_at: 2026-12-23T09:00:16Z
duplicate_of: null
---
## Description

The user adds a habit with `habits add <name>`, and it is still there on the next run. Everything else in the tool works on these habits.

This is the first issue of the project, so it also sets up what the later ones need: the installed `habits` command, the JSON file in the home folder and the tests.

## Acceptance criteria

- [x] `habits add "Read"` prints a confirmation that contains the name: `python -m unittest -k add_confirms`
- [x] Habits are kept between runs, and a name can be used once: a second run of `habits add "Read"` says that "Read" already exists: `python -m unittest -k add_existing`
- [x] A name that is empty or only spaces is refused with a message and nothing is saved: `python -m unittest -k add_empty`
- [x] A data file that cannot be read gives a message with its path, and the file is left as it was: `python -m unittest -k unreadable_file`
- [x] The tool runs without any third-party package: install it in a new virtual environment with `pip install .`, run `habits add "Read"`, and see only `habits` and `pip` in `pip list`.

## Out of scope

- Marking a habit done: i-9u40.
- Showing habits, streaks or the week: i-di9d and i-t2b8.
- Removing a habit: i-hcn1.

## Plan

- [x] Write the tests of the first four criteria in `test_habits.py` and see them fail
- [x] `habits.py`: read and write the JSON file, and the `add` command
- [x] `pyproject.toml`: install `habits.py` as the `habits` command, without dependencies
- [x] Install in a new virtual environment and run `habits add "Read"` twice with a temporary home folder
- [x] Write the data format in `spec/architecture/MODEL.md`, the name rules in `spec/behavior/BEHAVIOR.md` and the install command in `spec/architecture/CONVENTIONS.md`

## Review

<!-- Filled by the agent when the issue moves to in-review/: the files changed and how, the steps or commands to verify it, anything that differs from the plan, and the `spec/` files changed and why. -->

- **Changes:** `habits.py` holds the tool with the `add` command. `test_habits.py` has its tests. `pyproject.toml` makes `pip install .` give the `habits` command. `.gitignore` leaves out what Python and pip generate.
- **How to verify:** run `python -m unittest` in the project folder. To try it: `pip install .`, `habits add "Read"`, and once more to see that "Read" already exists. This writes `.habits.json` in your home folder.
- **Decisions / deviations:**
  - "Read" and "read" are two habits. Spaces around a name are dropped.
  - `habits` without a command prints how to use it until the streaks and the week are built.
  - A name the output cannot show, such as Japanese sent to a file on Windows, prints as `?`. It is saved correctly.
  - `.gitignore` was not in the plan. The install and test commands leave files behind that do not belong in git.
- **Spec changes:** `architecture/MODEL.md`: the data file and its format. `architecture/CONVENTIONS.md`: the install command, and that tests stay away from the real data file. `behavior/BEHAVIOR.md`: rules for names and for commands that fail.

## Comments

<!-- Discussion on this issue, oldest first: questions, review feedback, decisions. Comments pulled from GitHub go here too. -->

<!-- Each comment starts with: ### <author> · <time> -->
