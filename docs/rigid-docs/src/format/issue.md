# Issue

An issue file starts with this frontmatter:

```markdown
---
id: i-0gh6
title: "Add login"
type: feature  # task | bug | feature
labels: ["auth"]
priority: medium  # high | medium | low
area: null               # optional
feature: null            # roadmap feature, optional
parent: null             # parent issue ID
blocked_by: []           # issue IDs and open forms
author: "agent"  # GitHub username, or agent
created_at: 2026-12-15T10:15:00Z
duplicate_of: null       # only in archived/
---
```

- Keep `blocked_by` and `labels` as one-line lists (`[a, b]`); `rig form delete` edits them in that form.
- `feature:` is in the template but no command sets it yet (see [Not available yet](../not-available-yet.md)).

## Sections

The body sections depend on the type:

| Type | Sections |
|---|---|
| `feature` | Description, Acceptance criteria |
| `bug` | What happened, Expected, Steps to reproduce, Logs |
| `task` | Description, Done when |

Every type then has: Out of scope, Plan, Review, Comments. Review has a **Symptom / cause / fix** line for bugs, so solved bugs can be found by search.
