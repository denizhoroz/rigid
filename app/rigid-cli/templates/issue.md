---
id: {{ id }}
title: {{ title|yaml }}
type: {{ kind }}  # task | bug | feature
labels: []
priority: {{ priority }}  # high | medium | low
area: null               # optional
feature: null            # roadmap feature, optional
parent: null             # parent issue ID
blocked_by: []           # issue IDs and open forms
author: {{ author|yaml }}  # GitHub username, or agent
created_at: {{ created_at }}
duplicate_of: null       # only in archived/
{%- if github %}
# GitHub only, set by rig pull; left out for local issues
milestone: null          # GitHub milestone
assignees: []            # GitHub usernames
updated_at: null         # GitHub's last change, used for sync
closed_at: null          # GitHub's close time
github: null             # GitHub issue number
{%- endif %}
---
{%- if kind == "bug" %}
## What happened

<!-- What the user saw. -->

## Expected

<!-- What should have happened instead. -->

## Steps to reproduce

1. 

## Logs

<!-- Error messages or stack traces, in a code block. -->
{%- elif kind == "feature" %}
## Description

<!-- What the user can do once this is built, and why. -->

## Acceptance criteria

- [ ]  #1 
{%- else %}
## Description

<!-- What needs to be done, and why. -->

## Done when

- [ ]  #1 
{%- endif %}

## Out of scope

## Plan

<!-- Written when the issue starts. Tick steps as they are done. Add notes indented under the step they belong to. -->

## Review

<!-- Filled by the agent when the issue moves to in-review/. -->

- **Changes:** files and what changed
- **How to verify:** steps or commands
- **Decisions / deviations:** anything that differs from the plan
- **Spec changes:** `spec/` files changed and why
{%- if kind == "bug" %}
- **Symptom / cause / fix:** so the issue can be found by search later
{%- endif %}

## Comments

<!-- Discussion on this issue, oldest first: questions, review feedback, decisions. Comments pulled from GitHub go here too. -->

<!-- Each comment starts with: ### <author> · <time> -->
