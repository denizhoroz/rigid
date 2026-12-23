---
id: i-0jw0
title: "Show the current streak of each habit"
type: feature
labels: []
priority: medium
area: null
feature: "1.2"
parent: null
blocked_by: [i-l4n1]
author: "agent"
created_at: 2026-12-23T09:39:31Z
duplicate_of: null
---
## Description

The user can see the current streak of each habit with `python -m habits streak`, to know which ones they are keeping up. The rules are under "See streaks" in [BEHAVIOR](../../spec/behavior/BEHAVIOR.md).

## Acceptance criteria

- [ ] Every added habit appears once, with its current streak: add three habits and run `python -m habits streak`.
- [ ] A habit that was never marked shows a streak of 0: add one and run `python -m habits streak`.
- [ ] A habit done today and on the 2 days before shows 3, and a habit done today and 2 days ago but not yesterday shows 1: put these dates in the saved data and run `python -m habits streak`.
- [ ] A habit done yesterday and the day before, but not yet today, shows 2: put these dates in the saved data and run `python -m habits streak`.
- [ ] With no habits, it says that there are none yet: run `python -m habits streak` with no saved data.

## Out of scope

- The week view: i-5a6x.
- The longest streak so far, and other statistics: `PROJECT.md` asks for the current streak only.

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
