---
id: i-5a6x
title: "Show a week at a glance"
type: feature
labels: []
priority: medium
area: null
feature: "1.3"
parent: null
blocked_by: [i-l4n1]
author: "agent"
created_at: 2026-12-23T09:39:31Z
duplicate_of: null
---
## Description

The user can see a week at a glance with `python -m habits week`: which habits were done on which of the last 7 days. The rules are under "See the week" in [BEHAVIOR](../../spec/behavior/BEHAVIOR.md).

## Acceptance criteria

- [ ] Every added habit appears once, with 7 days next to it, the last of them today: add three habits and run `python -m habits week`.
- [ ] Each of the 7 days is labelled, so that the user can tell which day it is: run `python -m habits week`.
- [ ] A day the habit was done looks different from a day it was not, and both match the saved marks: put a mark on two of the 7 days in the saved data and run `python -m habits week`.
- [ ] With no habits, it says that there are none yet: run `python -m habits week` with no saved data.

## Out of scope

- Streaks: i-0jw0.
- Looking at earlier weeks or a month: `PROJECT.md` asks for one week.

## Plan

<!-- Written when the issue starts. Tick steps as they are done. Add notes indented under the step they belong to. -->

## Review

<!-- Filled by the agent when the issue moves to in-review/: the files changed and how, the steps or commands to verify it, anything that differs from the plan, and the `spec/` files changed and why. -->

- **Changes:**
- **How to verify:**
- **Decisions / deviations:**
- **Spec changes:**

## Comments

<!-- Discussion on this issue, oldest first: questions, review feedback, decisions. Comments pulled from GitHub go here too. -->

<!-- Each comment starts with: ### <author> · <time> -->
