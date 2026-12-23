---
id: i-ly3m
title: "Adding a link erases all saved links when links.json is damaged"
type: bug
labels: []
priority: high
area: null
feature: null
parent: null
blocked_by: []
author: "agent"
created_at: 2026-12-23T08:59:31Z
duplicate_of: null
---
## What happened

When `links.json` exists but cannot be read, for example because it was cut off halfway, the program treats it as if there were no links and shows no error. `open` says `Unknown code` for codes that were saved. The next `add` prints a new code and writes a file that holds only the new link. All earlier links are gone.

## Expected

Both commands stop and leave the file alone, so it can still be repaired. See "Where links are kept" in `spec/behavior/BEHAVIOR.md`.

- [x] With a damaged `links.json`, `add` shows a one-line message that `links.json` cannot be read, exits with code 1 and leaves the file unchanged: `python -m unittest -v -k add_with_damaged_file`
- [x] With the same file, `open` shows the same message instead of `Unknown code`: `python -m unittest -v -k open_with_damaged_file`
- [x] Without a `links.json`, `add` still creates it and the printed code opens: `python -m unittest -v -k add_without_file`

## Steps to reproduce

1. In an empty folder, run `python <path-to>/shorty.py add https://example.com` and note the code.
2. Replace the content of `links.json` with `{"abc`.
3. Run `python <path-to>/shorty.py open <code>`: it shows `Unknown code`.
4. Run `python <path-to>/shorty.py add https://new.example`: it prints a code.
5. Open `links.json`: only `https://new.example` is in it.

## Logs

None. The program shows no error, which is part of the problem.

## Out of scope

- Repairing a damaged file, or keeping backups of it.
- Two commands running at the same moment.

## Plan

- [x] Write the three tests named in the criteria in `test_shorty.py`, and see the two damaged-file tests fail
- [x] In `shorty.py`, treat only a missing `links.json` as "no links yet", and stop with a message on any other read problem
- [x] Write the exact message into `.project/spec/behavior/BEHAVIOR.md`, and the rule for tests into `.project/spec/architecture/CONVENTIONS.md`
- [x] Run all tests, then the steps to reproduce by hand

## Review

- **Changes:** `shorty.py`: only a missing `links.json` counts as "no links yet"; a file that is damaged, cannot be opened or holds no JSON object stops the command with a message. `test_shorty.py`: new, with one test for each criterion.
- **How to verify:** `python -m unittest -v` runs 3 tests, all pass. By hand: follow "Steps to reproduce". Steps 3 and 4 now show `Cannot read links.json. Repair it, or move it away to start with no links`, and `links.json` still holds `{"abc`.
- **Decisions / deviations:** None from the plan. A save that is interrupted can still leave a damaged file. This fix stops the next command from erasing it, but does not prevent the damage.
- **Spec changes:** `spec/behavior/BEHAVIOR.md`: the exact message, under "Where links are kept". `spec/architecture/CONVENTIONS.md`: each test runs in its own temporary folder.
- **Symptom / cause / fix:** Symptom: `Unknown code` for saved links, then all of them gone after the next `add`. Cause: every error while reading `links.json` was treated as an empty file, and `add` wrote that back. Fix: treat only a missing file as empty, and stop on everything else.

## Comments

<!-- Discussion on this issue, oldest first: questions, review feedback, decisions. Comments pulled from GitHub go here too. -->

<!-- Each comment starts with: ### <author> · <time> -->
