---
id: i-di9d
title: "Show the current streak of every habit"
type: feature
labels: []
priority: medium
area: null
feature: "1.2"
parent: null
blocked_by: [i-9u40]
author: "agent"
created_at: 2026-12-23T09:00:22Z
duplicate_of: null
---
## Description

The user runs `habits` and sees the current streak of every habit, to know which ones they are keeping up. The rules for counting are under Streaks in [BEHAVIOR.md](../../spec/behavior/BEHAVIOR.md). The same screen also shows the week, which i-t2b8 adds.

## Acceptance criteria

- [ ] `habits` lists every habit with its streak, also one that was never done: 1 for "Read" marked today, 0 for "Run" never marked: `python -m unittest -k streak_lists_every_habit`
- [ ] A habit done today and on the two days before shows 3: `python -m unittest -k streak_counts_days_in_a_row`
- [ ] A habit done on the last two days but not yet today shows 2: `python -m unittest -k streak_today_open`
- [ ] A habit last done two days ago shows 0, and 1 after it is marked today: `python -m unittest -k streak_missed_day`
- [ ] With no habits yet, `habits` says so and shows how to add one: `python -m unittest -k no_habits`

## Out of scope

- Longest streak and other statistics: `PROJECT.md` does not ask for them.
- The week view: i-t2b8.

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
