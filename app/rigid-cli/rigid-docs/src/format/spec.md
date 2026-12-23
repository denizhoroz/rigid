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

## Book a room

The user picks a room, a day and a time, and gets a confirmation by email.

- A booking lasts 15 minutes to 4 hours. Anything else shows `Choose 15 minutes to 4 hours` and books nothing.
- Two bookings of one room can touch, but not overlap.

## Cancel a booking

- Only the person who booked the room can cancel.
- A booking that has started cannot be cancelled, because the invoice is sent at the start.
```

`CONVENTIONS.md` starts with the commands:

```markdown
# Conventions

## Commands

- Test: `npm test`
- Lint: `npm run lint`
- There is no build step.
```

A `MODEL.md` has one `##` heading for each thing it describes. A table suits its states or fields:

```markdown
# Behavior model

## Booking

| State | Meaning | Moves on when |
|---|---|---|
| Booked | The room is reserved | The start time comes: it becomes started. The person cancels: it becomes cancelled |
| Started | The room is in use, and the invoice is sent | Never |
| Cancelled | The room is free again | Never |
```

## Rules

- Each rule holds and can be checked. Quote limits, messages and commands exactly.
- Leave out code, function names and file paths of the source: they change with every refactor.
- Leave out project history and issue, form or roadmap IDs, and link only to other `spec/` files. The files can then be copied to another project.
- Add `because ...` only when someone could otherwise undo the rule.
- Leave a file empty when there is nothing to say. An empty file sets no rules.

`rig skill spec-write` tells an agent how to write these files from existing code.

[`rig init`]: ../cli/init.md
