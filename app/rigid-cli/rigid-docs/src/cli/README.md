# Command-line tool

The `rig` command-line tool is used to create a workspace and to read and change the files in it. After you have [installed](../guide/installation.md) `rig`, you can run the `rig --help` command in your terminal to view the available commands.

The following sections provide in-depth information on the different commands available.

* [`rig init`](init.md) — Creates a workspace in the current folder.
* [`rig new`](new.md) — Creates a new folder with a workspace inside.
* [`rig skill`](skill.md) — Prints the skills that teach an agent how to work with `rig`.
* [`rig docs`](docs.md) — Prints this documentation in the terminal.
* [`rig map`](map.md) — Reads and changes the roadmap.
* [`rig issue`](issue.md) — Creates, lists, moves and changes issues.
* [`rig form`](form.md) — Asks the user for decisions with multiple-choice forms.
* [`rig note`](note.md) — Creates, lists, promotes and deletes notes.
* [`rig project`](project.md) — Tells whether `PROJECT.md` changed since it was last applied.

Every command and subcommand has `--help`:

```bash
rig issue new --help
```

Every command except `init`, `new`, `skill` and `docs` must be run inside a workspace; see [how commands find the workspace](../guide/workspace.md#how-commands-find-the-workspace). What commands print and how they exit is described in [Output and exit codes](output.md).
