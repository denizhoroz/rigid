# cli-methods

Note: [NI] tag means do not implement yet.

## Prefix

- `rig` or `rigid-cli` for the main cli tool. `rig` will be used from now on.

## Workspace creation

- `rig here` or `rig init` to initialize workspace in the present folder.
- `rig new <project-name> [path]` to create a project workspace with the specified name.
- Both stop and warn if the `.project/` or the project folder already exists.
- Every other command looks for `.project/` in the current folder or its nearest parent, then for its `config.yaml`. No `.project/`: it says so. No `config.yaml`: it says `.project/` is broken.
- [NI] `rig restore` repairs a broken `.project/`, such as a missing `config.yaml`.
- [NI] `rig tidy <documentation>` can scribble on roadmap, status, issues or forms. This helps to fix and tidy scribbled documents to the structured format.
- [NI] `rig check` checks structural format errors on documents. `rig tidy` uses this to check errors.

## Issues

- Issue file: `issues/<status>/i-g3js.md`. The CLI picks the random ID.
- `rig issue new <title> --type task|bug|feature --author <username/agent> [--priority] [--area] [--feature] [--parent] [--blocked-by] [--label]` creates an issue in `backlog/`.
- `rig issue list [--status] [--type] [--label]` lists ID, status and title.
- `rig issue set <id> [--title] [--priority] [--area] [--feature] [--parent] [--blocked-by] [--label]` changes fields.
- `rig issue move <id> <status>` moves an issue. Only moves in the README diagram.
- `rig issue archive <id> --reason <text> [--duplicate-of <id>]` archives an issue.
- `rig issue comment <id> <text> --author <username/agent>` adds a comment.
- `--feature` adds the ID to that feature's `Issues` line in `ROADMAP.md`.
- [NI] `rig pull` for pulling issues

## Roadmap

- `rig map` or `rig roadmap` changes `ROADMAP.md`. With no subcommand it prints an overview: current phase, milestones, phases and features with their status.
- `rig map current <phase-number>` sets `**Current Phase:**`.
- `rig map milestone add <milestone-name>` adds a milestone.
- `rig map phase add <phase-name> [--description <text>] [--goal <text>] [--depends <phase-number>] [--end-milestones <milestone-name>...]` adds a phase with the next free number.
- `rig map phase set <phase-number> [--name <text>] [--description <text>] [--goal <text>] [--status planned|in-progress|completed] [--depends <phase-number>] [--end-milestones <milestone-name>...]` changes a phase.
- `rig map feature add <phase-number> <feature-name> [--description <text>] [--depends <feature-number>] [--milestone <milestone-name>]` adds a feature with the next free number in that phase.
- `rig map feature set <feature-number> [--name <text>] [--description <text>] [--status planned|in-progress|completed] [--depends <feature-number>] [--milestone <milestone-name>]` changes a feature.
- Feature numbers are written as `1.1`, `2.1`: phase number, then feature number in that phase.
- Numbers are given by the CLI and never change, so `Depends on` and issue `feature:` fields stay valid.
- New phases and features start as `Planned`. `set` changes only the fields it is given; text written by hand stays.
- Referenced phases, features and milestones must exist. Names, descriptions and goals are one line.
- A milestone is ticked when all its features are `Completed`, and unticked when one is not. A milestone with no features is left as it is.
- `Issues` of a feature is written by the issue commands later; it stays `None` until then.

## Docs

- `rig doc list` lists docs with their title and summary. `--drafts`, `--permanent` or `--resources` filter by folder; no flag lists all.
- `rig doc draft <name>` creates a draft in `docs/drafts/` from the doc template.
- `rig doc resource <name>` creates a resource in `docs/resources/` from the doc template, with `source` and `retrieved_at` fields to fill in.
- [NI] `rig doc import <url|file>` imports a resource into `docs/resources/`: fetches web pages, converts PDFs, copies files or takes pasted text. Adds the source and date.
- `rig doc promote <name>` moves a finished draft to `docs/permanent/`.
- `rig doc delete <name>` deletes a doc and lists the docs that link to it.
- [NI] `rig check` also reports duplicate doc names and `[[links]]` to docs that do not exist.

## Forms

- `rig form new <name> --context <text> --author <username/agent>` creates a form in `forms/`. Used by the agent only. Names like `i-xxxx` are refused.
- `rig form add <name> <question-title> [choiceA] [choiceB] ... --recommended <letter>` the question is automatically added and formatted by the cli to the selected form.
- [NI] `rig form edit <name> <question-number> <new-question-title> [new-choiceA] [new-choiceB]` // this could be changed to string title-id later
- `rig form list` lists forms with their status: `waiting` (some question has no ticked box and no text after `Other:`) or `answered`.
- `rig form delete <name>` deletes an applied form and removes it from `blocked_by` in issues.
