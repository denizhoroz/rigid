---
id: i-t2b8
title: "Show a week at a glance"
type: feature
labels: []
priority: medium
area: null
feature: "1.3"
parent: null
blocked_by: [i-9u40]
author: "agent"
created_at: 2026-12-23T09:00:22Z
duplicate_of: null
---
## Description

The user runs `habits` and sees the last 7 days of all habits in one view, to spot the days they missed. It is the same screen that shows the streaks, which i-di9d adds.

## Acceptance criteria

- [ ] `habits` shows every habit on its own line with seven days, and each day has a label: `python -m unittest -k week_one_line_per_habit`
- [ ] The seven days are the last 7, and the last one is today: `python -m unittest -k week_ends_today`
- [ ] A day that is done and a day that is not done show different characters: `python -m unittest -k week_done_and_not_done`
- [ ] With no habits yet, `habits` says so and shows how to add one: `python -m unittest -k no_habits`

## Out of scope

- Looking at earlier weeks, or a month: `PROJECT.md` does not ask for them.
- Counting streaks: i-di9d.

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
