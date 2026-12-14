---
id: i-7k2m
title: Login crashes on empty password
type: bug                # task | bug | feature
labels: [auth]
priority: high           # high | medium | low
area: auth               # optional
feature: 2.1             # roadmap feature, optional
parent: null             # parent issue ID
blocked_by: []           # issue IDs and open forms
author: octocat          # GitHub username, or agent
created_at: 2026-12-02T14:30:00Z
duplicate_of: null       # only in archived/
# GitHub only, set by rigid pull; left out for local issues
milestone: null          # GitHub milestone
assignees: []            # GitHub usernames
updated_at: null         # GitHub's last change, used for sync
closed_at: null          # GitHub's close time
github: null             # GitHub issue number
---
## What happened

The page crashes when the login form is submitted with an empty password.

## Expected

The form shows "Password is required" and does not submit.

## Steps to reproduce

1. Open `/login`
2. Enter an email, leave the password empty
3. Click "Sign in"

## Logs

```
TypeError: Cannot read properties of undefined (reading 'length')
```

## Out of scope

## Plan

<!-- Written when the issue starts. Tick steps as they are done. Add notes indented under the step they belong to. -->

- [ ] Step 1
- [ ] Step 2

## Review

- **Changes:** files and what changed
- **How to verify:** steps or commands
- **Decisions / deviations:** anything that differs from the plan
- **Spec changes:** `spec/` files changed and why
- **Symptom / cause / fix:** so the issue can be found by search later

## Comments

<!-- Discussion on this issue, oldest first: questions, review feedback, decisions. Comments pulled from GitHub go here too. -->

<!-- ### octocat · 2026-12-02T15:00:00Z -->
