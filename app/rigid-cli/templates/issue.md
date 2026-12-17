---
id: {{ id }}
title: {{ title|yaml }}
type: {{ kind }}
labels: []
priority: {{ priority }}
area: null
feature: null
parent: null
blocked_by: []
author: {{ author|yaml }}
created_at: {{ created_at }}
duplicate_of: null
{%- if github %}
milestone: null
assignees: []
updated_at: null
closed_at: null
github: null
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

<!-- One `- [ ]` line per condition that must hold when this is done. -->
{%- else %}
## Description

<!-- What needs to be done, and why. -->

## Done when

<!-- One `- [ ]` line per condition that must hold when this is done. -->
{%- endif %}

## Out of scope

## Plan

<!-- Written when the issue starts. Tick steps as they are done. Add notes indented under the step they belong to. -->

## Review

<!-- Filled by the agent when the issue moves to in-review/: the files changed and how, the steps or commands to verify it, anything that differs from the plan, and the `spec/` files changed and why.{% if kind == "bug" %} Symptom / cause / fix lets the bug be found by search later.{% endif %} -->

- **Changes:**
- **How to verify:**
- **Decisions / deviations:**
- **Spec changes:**
{%- if kind == "bug" %}
- **Symptom / cause / fix:**
{%- endif %}

## Comments

<!-- Discussion on this issue, oldest first: questions, review feedback, decisions. Comments pulled from GitHub go here too. -->

<!-- Each comment starts with: ### <author> · <time> -->
