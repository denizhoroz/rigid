# Issue

An issue file starts with this frontmatter:

```markdown
---
id: i-0gh6
name: "Login"
title: "Add login"
type: feature
labels: ["auth"]
priority: medium
area: null
feature: null
parent: null
blocked_by: []
author: "agent"
created_at: 2026-12-15T10:15:00.250Z
duplicate_of: null
---
```

| Field | Value |
|---|---|
| `name` | Optional: a very short name for people, up to 30 characters |
| `title` | One line that says what the issue is |
| `type` | `task`, `bug` or `feature` |
| `priority` | `high`, `medium` or `low` |
| `area` | Optional: the spec area the issue touches |
| `feature` | Optional: the roadmap feature number, quoted, like `"1.2"` |
| `parent` | The parent issue's ID |
| `blocked_by` | Issue IDs and open forms |
| `author` | GitHub username, or `agent` |
| `duplicate_of` | Only set in `archived/` |

- The file name is the issue's ID. No command reads the `id:` line, so keep the two the same.
- An optional field with no value is `null`. If its line is missing, `rig issue set` adds it.
- `blocked_by` and `labels` are one-line lists (`[a, b]`). A list written by hand over several lines works too; it becomes one line when a command changes it.

## Sections

The body sections depend on the type:

| Type | Sections |
|---|---|
| `feature` | Description, Acceptance criteria |
| `bug` | What happened, Expected, Steps to reproduce, Logs |
| `task` | Description, Done when |

Every type then has: Out of scope, Plan, Review, Comments.

- **Plan:** written when the issue starts. One `- [ ]` line per step, ticked when it is done, with notes indented under their step.
- **Review:** filled when the issue moves to `in-review/`: the files changed and how, how to verify it, what differs from the plan, and the `spec/` files changed. Bugs also have a **Symptom / cause / fix** line, so solved bugs can be found by search.
- **Comments:** questions, review feedback and decisions, oldest first. [`rig issue comment`](../cli/issue.md#rig-issue-comment) adds one under `### <author> · <time>`.
