# The issue command

Issues are units of work, one file each: `.project/issues/<status>/<id>.md`. The folder is the status. The `issue` command is the only way issues are created, moved and changed:

* [`rig issue new <title> --type <type> --author <who>`](#rig-issue-new) — Creates an issue in `backlog/`.
* [`rig issue list`](#rig-issue-list) — Lists issues.
* [`rig issue set <id>`](#rig-issue-set) — Changes fields.
* [`rig issue move <id> <status>`](#rig-issue-move) — Moves an issue one step along the workflow.
* [`rig issue approve <id>`](#rig-issue-approve--reject) — Approves a reviewed issue.
* [`rig issue reject <id> --reason <text>`](#rig-issue-approve--reject) — Sends a reviewed issue back.
* [`rig issue archive <id> --reason <text>`](#rig-issue-archive) — Drops an issue.
* [`rig issue comment <id> <text> --author <who>`](#rig-issue-comment) — Adds a comment.

## Workflow

```text
backlog → todo → in-progress → in-review → completed

in-review → completed     (rig issue approve)
in-review → in-progress   (review failed: rig issue reject)

any open state → archived  (rig issue archive)
```

- `rig issue move` allows only the steps from `backlog` to `in-review`. Other moves fail and print the allowed path. Only `rig issue approve` and `rig issue reject` end a review.
- Moving to `in-progress` fails while `blocked_by` is not empty. The error marks blockers that are already completed or archived, and says how to clear them.
- A form in `blocked_by` is removed when the form is deleted. An issue in `blocked_by` is removed when `rig issue approve` completes it. An archived one stays; take it out with `rig issue set <id> --blocked-by <the rest>`, naming every blocker that still counts, because the flag replaces the whole list.
- No command moves an issue back from `todo` to `backlog`. Leave it in `todo/`, or archive it.
- `completed` and `archived` issues are a record: `set`, `comment` and `archive` refuse to change them, and deleting a form or approving a blocker leaves them as they are.
- An ID found in two status folders, which a git merge can leave, is refused by every command that uses it. Delete the wrong copy by hand.
- By convention issues leave `backlog/` and `in-review/` only when the user moves them or asks the agent to. Asking the agent for a small fix counts: it creates the issue and builds it up to `in-review/` (see `rig skill issues-manage`). The CLI does not check who runs it.

## rig issue new

The `new` subcommand creates an issue in `backlog/`. The CLI picks the ID and prints it:

```bash
rig issue new "Add login" --name "Login" --type feature --author agent --priority high --label auth ui
# Created i-0gh6 in issues/backlog/
```

Put the title first: `--label` and `--blocked-by` take every value that follows them.

#### `--name`

A very short name, 2 to 4 words and up to 30 characters, so people recognize the issue at a glance. `rig issue list` shows it before the title.

#### `--type`

Required. `task`, `bug` or `feature`; it decides the sections of the issue (see [the issue format](../format/issue.md)).

#### `--author`

Required. A GitHub username, or `agent`.

#### `--priority`

`high`, `medium` or `low`. Defaults to `medium`.

#### `--area`

The product area, like `auth`. If `spec/*/areas/` has a file for the area, use its name. The CLI does not check it.

#### `--parent`

The parent issue ID. It must exist.

#### `--feature`

The roadmap feature the issue belongs to, like `1.2`. It must exist in `ROADMAP.md`. [`rig issue move --feature`](#rig-issue-move) moves all its issues at once.

#### `--blocked-by`

The issue IDs and form names that block this issue. Each must exist, and a completed or archived issue is refused: it has nothing left to wait for.

#### `--label`

One or more labels.

## rig issue list

The `list` subcommand lists issues:

```text
$ rig issue list
i-0gh6  backlog      feature  medium  Login: Add login
i-a6f3  backlog      feature  medium  Signup: Add signup  [feature 1.2; blocked by i-0gh6]
```

The columns are ID, status, type, priority, and the name and title as `<name>: <title>`. An issue with no name shows only its title. The roadmap feature and the blockers follow in brackets, if there are any. Within a status, the oldest issue comes first.

A file that cannot be read or has broken frontmatter is always listed, with the problem, even when `--type` or `--label` is given; `--status` still picks the folder. So is any other `.md` file in a status folder, like a `README.md`. Broken means no frontmatter, invalid YAML, a `---` that is never closed, a byte order mark (BOM) at the start of the file, or a `type` or `priority` that is missing or that no command would write. A command that is given such an issue refuses it.

#### `--status`

Lists only issues with this status. With no `--status`, `list` shows `backlog`, `todo`, `in-progress` and `in-review`. Use `--status completed` or `--status archived` to see the record.

#### `--type`

Lists only issues of this type.

#### `--label`

Lists only issues with this label. Takes one label.

## rig issue set

The `set` subcommand changes the fields of an issue:

```bash
rig issue set i-0gh6 --priority high --label auth backend
rig issue set i-0gh6 --blocked-by login-method i-a6f3
rig issue set i-0gh6 --label          # clears the labels
rig issue set i-0gh6 --area=          # clears the area
```

It takes `--title`, `--priority`, and the same `--name`, `--area`, `--parent`, `--feature`, `--blocked-by` and `--label` flags as [`new`](#rig-issue-new). At least one flag is needed.

- List flags (`--blocked-by`, `--label`) replace the whole list. Given with no values, they clear it.
- `--name=`, `--area=`, `--parent=` and `--feature=`, with nothing after the `=`, clear the field.
- An issue cannot be its own parent or block itself, and no loop is allowed: `B` cannot get `A` as parent when `A` already has `B` above it, and `B` cannot be blocked by `A` when `A` already waits for `B`.
- Repeated labels and blockers are written once.
- Only the changed frontmatter values are rewritten; `# comments` on those lines and the body stay. When a list written as `- item` lines is replaced, comments on the item lines go with it.

## rig issue move

The `move` subcommand moves an issue one step along the [workflow](#workflow):

```bash
rig issue move i-0gh6 todo
# Moved i-0gh6: backlog → todo
```

The statuses are `backlog`, `todo`, `in-progress` and `in-review`; `completed` is refused, use [`rig issue approve`](#rig-issue-approve--reject). Use [`rig issue archive`](#rig-issue-archive) for `archived`.

#### `--feature`

Instead of an ID, moves every issue of a roadmap feature one step:

```bash
rig issue move --feature 1.2 todo
# Moved i-0gh6: backlog → todo
# Moved i-a6f3: backlog → todo
```

- Issues already in the target status stay, and `completed` and `archived` issues are never moved.
- An issue that cannot make the step, such as a blocked one, is skipped with its reason: `Skipped <id>: <reason>`. So is every issue with broken frontmatter, because its feature cannot be read.
- Issues in `in-review` are always skipped, so a feature move never undoes a review. Use [`rig issue reject`](#rig-issue-approve--reject).
- It fails when the feature does not exist, when it has no open issue outside the target status, or when no issue moved.

## rig issue approve / reject

After review, `approve` moves an issue to `completed/` and `reject` sends it back to `in-progress/`:

```bash
rig issue approve i-0gh6
# Approved i-0gh6: in-review → completed
rig issue reject i-0gh6 --reason "Login fails with an empty password."
# Rejected i-0gh6: in-review → in-progress
```

Both work only on issues in `in-review/`. `approve` also removes the issue from `blocked_by` in every open issue and prints `Unblocked <file>` for each. `reject` adds the comment `Rejected: <reason>`, signed `rig`; the reason is one line, not empty.

## rig issue archive

The `archive` subcommand drops an issue:

```bash
rig issue archive i-0gh6 --reason "duplicate" --duplicate-of i-a6f3
```

It moves the issue to `archived/` and adds the comment `Archived: <reason>`, signed `rig`.

#### `--reason`

Required. Why the issue is dropped: usually won't fix, duplicate or obsolete. One line, not empty.

#### `--duplicate-of`

The issue this one duplicates. It must be another existing issue; it is written to `duplicate_of:`.

## rig issue comment

The `comment` subcommand adds a comment to an issue:

```bash
rig issue comment i-0gh6 "Use the GitHub flow from the form." --author agent
```

The comment is appended to the end of the file, under `## Comments`. Keep that section the last one; if the file has none, it is added:

```markdown
### agent · 2026-12-15T10:15:00Z

Use the GitHub flow from the form.
```

The text may span several lines, but must not be empty. Spaces around it are trimmed.

#### `--author`

Required. Who writes the comment. One line, not empty.
