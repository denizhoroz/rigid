# Form

A form file looks like this:

```markdown
---
title: "Login method"
author: "agent"
created_at: 2026-12-15T10:15:00Z
---
> Decision form. ...

## Context

<context>

## 1. <question>

- [ ] **A.** <choice>
- [ ] **B.** <choice> [R]
- [ ] **C.** Other:
```

Questions are `## <number>. <question>` headings; other `##` headings such as `## Context` are not questions.

How forms are created, answered and applied is described in [the form command](../cli/form.md).
