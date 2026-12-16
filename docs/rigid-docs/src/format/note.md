# Note

A note file starts with this frontmatter:

```markdown
---
title: "Auth flow"
kind:   # research | reference | guide | note
summary:   # one sentence, shown by rig note list
author:   # GitHub username, or agent
created_at: 2026-12-15T10:15:00Z
# resources/ only
source:   # URL, file name, or "pasted"
retrieved_at:   # when the source was read; it may have changed since
---
```

The note folders are flat; `kind` is the category.

## Links

Link to notes and forms with `[[file-name]]`. [`rig note delete`] also finds `[[name|text]]` and `[[name#heading]]`.

[`rig note delete`]: ../cli/note.md#rig-note-delete
