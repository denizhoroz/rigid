---
id: {{ id }}
name: null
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

## Review

- **Changes:**
- **How to verify:**
- **Decisions / deviations:**
- **Spec changes:**
{%- if kind == "bug" %}
- **Symptom / cause / fix:**
{%- endif %}

## Comments
