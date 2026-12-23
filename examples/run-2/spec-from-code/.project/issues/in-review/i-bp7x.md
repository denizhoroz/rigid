---
id: i-bp7x
title: "Adding a link erases all saved links when links.json is damaged"
type: bug
labels: []
priority: high
area: null
feature: null
parent: null
blocked_by: []
author: "agent"
created_at: 2026-12-23T09:38:21Z
duplicate_of: null
---
## What happened

When `links.json` exists but cannot be read as saved links, for example because a write was cut off, the program acts as if there were no links. `open` shows `Unknown code` for every code. The next `add` prints a code as usual and replaces the whole file with only the new link, so every earlier link is lost with no warning.

## Expected

- [x] With a damaged `links.json`, `add` and `open` both show a one-line error that names the file, exit with code 1 and leave the file unchanged: follow the steps below, then compare the file with its damaged version.
- [x] With no `links.json`, `add` still creates it and `open` still shows `Unknown code`: delete the file and run both commands.

## Steps to reproduce

1. In an empty folder with a copy of `shorty.py`, run `python shorty.py add https://a.example`.
2. Open `links.json` in an editor, delete the last character and save.
3. Run `python shorty.py open <code>` with the code from step 1. It shows `Unknown code`.
4. Run `python shorty.py add https://b.example`. It prints a code.
5. Open `links.json`. Only `https://b.example` is left.

## Logs

No error is shown. That is the problem.

## Out of scope

- Repairing a damaged file or keeping backups of it.
- Preventing a write from being cut off.

## Plan

- [x] Add `test_shorty.py`: `add` and `open` with a damaged file, and with no file. The damaged-file tests fail.
- [x] `shorty.py`: only a missing `links.json` counts as no links. Any other read failure ends with a one-line error.
- [x] Quote the new error message in `spec/behavior/BEHAVIOR.md`.

## Review

<!-- Filled by the agent when the issue moves to in-review/: the files changed and how, the steps or commands to verify it, anything that differs from the plan, and the `spec/` files changed and why. Symptom / cause / fix lets the bug be found by search later. -->

- **Changes:** `shorty.py`: only a missing `links.json` counts as no links; any other read failure stops the command with an error. `test_shorty.py` is new, with 3 tests.
- **How to verify:** `python -m unittest -v`, or follow the steps to reproduce: steps 3 and 4 now show the error, and `links.json` stays as you saved it.
- **Decisions / deviations:** A file with valid JSON that is not a list of links, such as `[]`, counts as damaged. The fields of each saved link are not checked.
- **Spec changes:** `spec/behavior/BEHAVIOR.md`: quotes the new error message.
- **Symptom / cause / fix:** `open` showed `Unknown code` for every code and `add` erased the saved links / every read error was treated as an empty file / the command now shows `Cannot read links.json. It was left unchanged: repair it or move it away, then try again`.

## Comments

<!-- Discussion on this issue, oldest first: questions, review feedback, decisions. Comments pulled from GitHub go here too. -->

<!-- Each comment starts with: ### <author> · <time> -->
