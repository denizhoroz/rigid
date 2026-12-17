# Issue

An issue file starts with this frontmatter:

```markdown
---
id: i-0gh6
title: "Add login"
type: feature
labels: ["auth"]
priority: medium
area: null
feature: null
parent: null
blocked_by: []
author: "agent"
created_at: 2026-12-15T10:15:00Z
duplicate_of: null
---
```

| Field | Value |
|---|---|
| `type` | `task`, `bug` or `feature` |
| `priority` | `high`, `medium` or `low` |
| `area` | Optional: the spec area the issue touches |
| `feature` | Optional: the roadmap feature number, quoted, like `"1.2"` |
| `parent` | The parent issue's ID |
| `blocked_by` | Issue IDs and open forms |
| `author` | GitHub username, or `agent` |
| `duplicate_of` | Only set in `archived/` |

Issues pulled from GitHub also have `milestone`, `assignees`, `updated_at`, `closed_at` and `github` (the GitHub issue number). Local issues leave them out.

- Keep `blocked_by` and `labels` as one-line lists (`[a, b]`); `rig form delete` edits them in that form.

## Sections

The body sections depend on the type:

| Type | Sections |
|---|---|
| `feature` | Description, Acceptance criteria |
| `bug` | What happened, Expected, Steps to reproduce, Logs |
| `task` | Description, Done when |

Every type then has: Out of scope, Plan, Review, Comments. Review has a **Symptom / cause / fix** line for bugs, so solved bugs can be found by search.
