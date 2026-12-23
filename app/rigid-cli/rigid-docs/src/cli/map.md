# The map command

The `map` command reads and changes `.project/ROADMAP.md`:

```bash
rig map
```

`rig roadmap` is the same command. Each change rewrites only the lines it touches, so text written by hand stays. A file that mixes Windows and Unix line endings gets one kind.

* [`rig map`](#rig-map) — Prints the overview.
* [`rig map current <phase>`](#rig-map-current) — Sets `**Current Phase:**`.
* [`rig map milestone add <name>`](#rig-map-milestone-add) — Adds a milestone.
* [`rig map phase add <name>`](#rig-map-phase-add--set) — Adds a phase.
* [`rig map phase set <number>`](#rig-map-phase-add--set) — Changes a phase.
* [`rig map feature add <phase> <name>`](#rig-map-feature-add--set) — Adds a feature to a phase.
* [`rig map feature set <number>`](#rig-map-feature-add--set) — Changes a feature.

## Concepts

- **Phase:** a stage of work, done in order. Numbered `1`, `2`, `3`...
- **Feature:** a piece of work inside a phase, later split into issues. Numbered `<phase>.<n>`, like `2.1`.
- **Milestone:** a result the user can check. Reached when all its features are `Completed`.
- **Status:** `Planned`, `In Progress` or `Completed`. On the command line: `planned`, `in-progress`, `completed`.

The CLI gives the numbers: one more than the highest number in use. Numbers never change, so `Depends on` references stay valid.

## rig map

With no subcommand, `map` prints an overview of the roadmap:

```text
$ rig map
Current Phase: Phase 1
Milestones:
  [ ] MVP
Phase 1: Core (Planned)
  1.1 Login (Planned)
  1.2 Signup (Planned)
```

A new `ROADMAP.md` has only the `# Status` and `# Phases` headings, so `rig map` prints `Map empty.` until there is a milestone or a phase. The first `rig map current` adds the `**Current Phase:**` line under `# Status`, and the first `rig map milestone add` adds `## Milestones` at the top of `# Phases`.

## rig map current

The `current` subcommand sets the current phase:

```bash
rig map current 2
```

The phase must exist.

## rig map milestone add

The `milestone add` subcommand adds a milestone:

```bash
rig map milestone add "MVP"
```

Milestone names are one line, not empty, and unique. Spaces around them are trimmed, so `" MVP"` is the same milestone as `"MVP"`. `None` is refused, in any letter case: it means no milestone.

## rig map phase add / set

The `phase add` subcommand adds a phase, and `phase set` changes one:

```bash
rig map phase add <name> [--description <text>] [--goal <text>] [--depends <phase>] [--end-milestones <name>...]
rig map phase set <number> [--name <text>] [--description <text>] [--goal <text>] [--status <status>] [--depends <phase>] [--end-milestones <name>...]
```

#### `--name`

The phase name. `set` only; `add` takes the name as an argument.

#### `<number>`

Write a phase as `2` or `Phase 2`, and a feature as `1.2` or `Feature 1.2`, here and in every other `rig map` command.

#### `--description`

One line on what the phase is.

#### `--goal`

One line on what the phase must achieve.

Without `--description` or `--goal`, `add` writes the placeholders `Phase description` and `Phase goal`. Replace them later with `set`.

#### `--status`

`planned`, `in-progress` or `completed`. `set` only; new phases start as `Planned`.

#### `--depends`

The number of the phase this one waits for.

#### `--end-milestones`

The milestones reached at the end of this phase. Takes every value that follows it, so put the phase name first.

## rig map feature add / set

The `feature add` subcommand adds a feature to a phase, and `feature set` changes one:

```bash
rig map feature add <phase> <name> [--description <text>] [--depends <n.m>] [--milestone <name>]
rig map feature set <n.m> [--name <text>] [--description <text>] [--status <status>] [--depends <n.m>] [--milestone <name>]
```

#### `--name`

The feature name. `set` only.

#### `--description`

One line on what the feature is. Without it, `add` writes the placeholder `Feature description`.

#### `--status`

`planned`, `in-progress` or `completed`. `set` only; new features start as `Planned`.

#### `--depends`

The feature this one waits for, like `1.2`.

#### `--milestone`

The milestone this feature counts toward.

## Rules

- `set` changes only the fields it is given, and needs at least one flag.
- Referenced phases, features and milestones must exist. Milestone names given to `--end-milestones` and `--milestone` are trimmed before they are looked up.
- Names, descriptions and goals are one line, not empty, and do not start with `#` or `**<field>:**` (that would make a fake heading or field). Spaces around them are trimmed.
- A phase or feature cannot depend on itself, or on one that already waits for it, directly or through a chain:

  ```text
  $ rig map phase set 1 --depends 3
  rig: Phase 1 cannot depend on Phase 3: Phase 3 already waits for Phase 1
  ```

  Only `set` can make a loop; `add` creates a phase or feature that nothing waits for yet. Loops written into `ROADMAP.md` by hand are not reported, but they do not hang the check.
- `--description` replaces all the text between the heading and the `**Status:**` line.
- `--depends`, `--milestone` and `--end-milestones` cannot be cleared from the command line once set. Change them back to `None` in `ROADMAP.md` by hand.
- The status of a phase does not follow its features. Set it yourself: `rig map phase set <number> --status completed`.
- After every change, milestones are ticked or unticked: ticked when all their features are `Completed`, unticked when one is not. A milestone with no features is left as it is. A newly reached milestone is printed: `Milestone reached: MVP`. Unticking prints nothing.

The format of `ROADMAP.md` is described in [ROADMAP.md](../format/roadmap.md).
