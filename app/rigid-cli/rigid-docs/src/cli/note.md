# The note command

Notes are reference material in `.project/notes/`. They are not authoritative: `spec/` wins on conflict.

| Folder | Holds |
|---|---|
| `resources/` | Research with its source and date. Never edited; replaced by a newer version |
| `drafts/` | Documents still being written |
| `permanent/` | Finished documents |
| `assets/` | Images and files that notes embed. Not listed by `rig note` |

* [`rig note list`](#rig-note-list) — Lists notes with title and summary.
* [`rig note draft <name>`](#rig-note-draft--resource) — Creates a draft in `notes/drafts/`.
* [`rig note resource <name>`](#rig-note-draft--resource) — Creates a resource in `notes/resources/`.
* [`rig note promote <name>`](#rig-note-promote) — Moves a draft to `notes/permanent/`.
* [`rig note delete <name>`](#rig-note-delete) — Deletes a note and lists files that link to it.

## rig note list

The `list` subcommand lists notes:

```text
$ rig note list
drafts/auth-flow  Auth flow - How login works today.
```

It shows `<folder>/<name>`, then `title - summary` from the frontmatter. A note with neither shows `(no title or summary)`; one with broken frontmatter shows the problem.

#### `--resources`, `--drafts`, `--permanent`

Lists only the notes in that folder. Without flags, `list` shows all three folders; the flags can be combined.

## rig note draft / resource

The `draft` and `resource` subcommands create a note:

```bash
rig note draft auth-flow          # notes/drafts/auth-flow.md
rig note resource oauth-rfc-6749   # notes/resources/oauth-rfc-6749.md
```

The title comes from the name: `auth-flow` becomes `Auth flow`. Resources get `kind: research` and the `source` and `retrieved_at` fields to fill in.

## rig note promote

The `promote` subcommand moves a finished draft to `notes/permanent/`:

```bash
rig note promote auth-flow
# Promoted auth-flow to notes/permanent/
```

It fails if there is no such draft, if `notes/permanent/` already has a note with that name, or if the draft's frontmatter does not parse (an unquoted `:` in a value is the usual cause).

## rig note delete

The `delete` subcommand deletes a note:

```bash
rig note delete auth-flow
# Deleted notes/permanent/auth-flow.md
# These files still link to [[auth-flow]]:
#   issues/todo/i-0gh6.md
```

It searches all three folders. After deleting, it lists every `.md` file in `.project/` that still links to the note (`[[name]]`, `[[name|text]]` or `[[name#heading]]`, in any letter case), so the links can be fixed. A file it cannot read is skipped with a warning. If the name exists in more than one folder, it refuses; delete one by hand.

The format of a note file is described in [Note](../format/note.md).
