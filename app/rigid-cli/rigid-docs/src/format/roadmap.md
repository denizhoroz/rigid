# ROADMAP.md

A new `.project/ROADMAP.md` has only a legend and the `# Status` and `# Phases` headings. After a few [`rig map`](../cli/map.md) commands it looks like this:

```markdown
# Status

**Current Phase:** Phase 1

# Phases

## Milestones

- [ ] MVP

## Phase 1: Core

One line on what the phase is.

**Status:** Planned

**Goal:** Usable CLI

**Depends on:** None

**End milestones:** MVP

### Features

#### Feature 1.1: Login

One line on what the feature is.

**Status:** Planned

**Depends on:** None

**Milestone:** MVP

**Issues:** None
```

You can edit names, goals and descriptions freely. Keep:

- the heading formats `# Phases`, `## Milestones`, `## Phase N: name`, `### Features`, `#### Feature N.M: name`;
- the `**Field:** value` lines, each starting at the beginning of its line;
- the `- [ ] name` milestone lines.

Do not put example headings in a code block: `rig map` reads every line that starts like a phase or feature heading.

`Status` is written by the CLI; do not edit it. `Issues` is not filled in yet and stays `None` (see [Not available yet](../not-available-yet.md)).

How the roadmap is changed from the command line is described in [the map command](../cli/map.md).
