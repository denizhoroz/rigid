# The new command

The `new` command creates a folder and a workspace inside it:

```bash
rig new <name> [path]
```

It creates the folder `<name>` inside `[path]`, then the workspace inside it, the same way [`rig init`] does. It asks for the agent files, or takes `--agent`, as `init` does; the question comes before anything is created.

`<name>` is one folder name. `a/b`, `.` and `..` are refused; pass the parent as `[path]` instead. Names no platform can use are refused too: empty names, `: * ? " < > |`, a leading or trailing space, a trailing `.`, and names Windows reserves, like `con`.

#### Specify a directory

By default the folder is created in the current folder. Pass a path as the second argument to create it somewhere else. Missing parent folders in the path are created.

```bash
rig new my-app                # ./my-app
rig new my-app ~/code         # ~/code/my-app
```

Windows PowerShell 5.1 does not expand `~` here and would create a folder named `~`. Write `$HOME/code` there.

Put `<name>` and `[path]` before `--agent`, which takes every value that follows it.

#### Existing folders

If `<path>/<name>` already exists, `new` stops:

- For a folder without a workspace, it prints ``<path> already exists; run `rig init` inside it instead``.
- For a folder that already has one, it prints `<path> already exists and has a .project/`.
- For a file, it prints `<path> already exists as a file`.

[`rig init`]: init.md
