---
id: i-5yxk
title: "Set up the habits command-line program"
type: task
labels: []
priority: medium
area: null
feature: "1.1"
parent: null
blocked_by: []
author: "agent"
created_at: 2026-12-23T09:39:30Z
duplicate_of: null
---
## Description

Create the program the other issues build on: a Python command-line program called `habits` that starts, explains how to use it, and rejects commands it does not know. It has no habit commands yet. It follows [ARCHITECTURE](../../spec/architecture/ARCHITECTURE.md): Python, standard library only.

## Done when

- [x] `python -m habits` in the project folder prints the program's name and how to use it: run it.
- [x] `python -m habits nonsense` prints an error that contains `nonsense` and ends with an exit code other than 0: run it, then print the exit code.
- [x] It runs with nothing installed but Python: create a new virtual environment, install nothing, run `python -m habits`.

## Out of scope

- Adding a habit: i-lz11.
- Installing it so that `habits` works from any folder: `PROJECT.md` does not ask for it yet.

## Plan

- [x] Write `test_habits.py`: no command prints the help, an unknown command is an error.
- [x] Write `habits.py`: the program with its help and no commands yet.
- [x] Add how the program is started to `spec/behavior/BEHAVIOR.md`, and the run command to `spec/architecture/CONVENTIONS.md`.

## Review

- **Changes:** `habits.py` is the program: it prints its help and rejects unknown commands. `test_habits.py` tests both.
- **How to verify:** `python -m unittest`, then `python -m habits` and `python -m habits nonsense` in the project folder.
- **Decisions / deviations:** None.
- **Spec changes:** `behavior/BEHAVIOR.md`: how the program is started and what an unknown command does. `architecture/CONVENTIONS.md`: the run command.

## Comments

<!-- Discussion on this issue, oldest first: questions, review feedback, decisions. Comments pulled from GitHub go here too. -->

<!-- Each comment starts with: ### <author> · <time> -->
