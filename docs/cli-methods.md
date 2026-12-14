# cli-methods

Note: [NI] tag means do not implement yet.

## Prefix

- `rig` or `rigid-cli` for the main cli tool. `rig` will be used from now on.

## Workspace creation

- `rig here` or `rig init` to initialize workspace in the present folder.
- `rig new <project-name> [path]` to create a project workspace with the specified name.
- [NI] `rig tidy <documentation>` can scribble on roadmap, status, issues or forms. This helps to fix and tidy scribbled documents to the structured format.
- [NI] `rig check` checks structural format errors on documents. `rig tidy` uses this to check errors.
- [NI] `rig issue list --type bug --label auth`
- [NI] `rig pull` for pulling issues

## Docs

- `rig doc list` lists docs with their title and summary. `--all`, `--drafts`, `--permanent` or `--resources` filter by folder.
- [NI] `rig doc import <url|file>` imports a resource into `docs/resources/`: fetches web pages, converts PDFs, copies files or takes pasted text. Adds the source and date.
- `rig doc promote <name>` moves a finished draft to `docs/permanent/`.
- `rig doc delete <name>` deletes a doc and lists the docs that link to it.
- [NI] `rig check` also reports duplicate doc names and `[[links]]` to docs that do not exist.

## Forms

- `rig form new <name> --context <text>` creates a form in `forms/`. Used by the agent only.
- `rig form add <name> <question-title> [choiceA] [choiceB] ... --recommended <letter>` the question is automatically added and formatted by the cli to the selected form.
- `rig form edit <name> <question-number> <new-question-title> [new-choiceA] [new-choiceB]`
- `rig form list` lists forms with their status: `waiting` (some `Answer:` empty) or `answered`.
- `rig form delete <name>` deletes an applied form and removes it from `blocked_by` in issues.
- Forms are disabled when AI is disabled in `config.yaml`.
