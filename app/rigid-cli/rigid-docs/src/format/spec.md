# Spec

`spec/` holds the project's rules: how it looks, how it is built and what it does. [`rig init`] creates the general files empty. No command writes, reads or checks them, so the layout on this page is a convention, not a requirement.

| Folder | General files | Holds |
|---|---|---|
| `design/` | `DESIGN.md`, `MODEL.md` | The visual rules; the design tokens and components |
| `architecture/` | `ARCHITECTURE.md`, `CONVENTIONS.md`, `MODEL.md` | The modules and tech stack; the coding rules and commands; the data structures |
| `behavior/` | `BEHAVIOR.md`, `MODEL.md` | What users can do and see; the things they deal with and their states |

Each folder also has `areas/`. `areas/<area>.md` holds only what differs from the general file for one product area, like `auth`. The same area name is used in all three folders and in the `area` field of [issues](issue.md).

## Layout

A spec file has no frontmatter. It has one `#` title, one `##` heading for each feature or topic, and one bullet for each rule:

```markdown
# Behavior

## Add a link

`shorty add <url>` saves the link and prints its code.

- The link must start with `http://` or `https://`. Anything else shows `Not a link` and saves nothing.
- Adding the same link again gives it another code. Both codes work.

## Open a code

- A code that was never given out shows `Unknown code`.
- A link works for 30 days, because old codes are given out again.
```

`CONVENTIONS.md` starts with the commands:

```markdown
# Conventions

## Commands

- Test: `python -m unittest`
- There is no build step and no linter.
```

A `MODEL.md` has one `##` heading for each thing it describes. A table suits its states or fields:

```markdown
# Behavior model

## Link

| State | Meaning | Moves on when |
|---|---|---|
| Active | `open` prints the link | 30 days have passed: it becomes expired |
| Expired | `open` shows `This link has expired` | Never |
```

## Rules

- Each rule holds and can be checked. Quote limits, messages and commands exactly.
- Leave out code, function names and file paths of the source: they change with every refactor.
- Leave out project history and issue, form or roadmap IDs, and link only to other `spec/` files. The files can then be copied to another project.
- Add `because ...` only when someone could otherwise undo the rule.
- Leave a file empty when there is nothing to say. An empty file sets no rules.

`rig skill spec-write` tells an agent how to write these files from existing code.

[`rig init`]: ../cli/init.md
