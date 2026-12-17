# The init command

The `init` command creates the [workspace] in the current folder. Inside a folder that is already part of a workspace, it creates a second, nested one; run it at the project root:

```bash
rig init
```

`rig here` is the same command.

The project name in `config.yaml` is the folder's name. When it is done, `init` prints what it created:

```text
Created .project/ (12 files, 0 skipped)
```

#### Existing workspaces

If the folder already has a `.project/`, `init` stops; nothing is changed.

#### Existing files

`init` never overwrites a file. The one exception is the rigid block in `AGENTS.md`: the part between `<!-- rigid:start -->` and `<!-- rigid:end -->`. Nothing outside it is changed:

| `AGENTS.md` before | What `rig init` does | Prints |
|---|---|---|
| Missing | Creates it with the block | counted in `files` |
| Without the block | Adds the block at the end | `Added the rigid block to AGENTS.md` |
| With an old block | Replaces the text between the markers | `Updated the rigid block in AGENTS.md` |
| With the same block | Nothing | counted in `skipped` |
| With only one marker | Nothing: it does not guess where the block ends | a warning on stderr, counted in `skipped` |

The file's line endings (`\n` or `\r\n`) are kept.

[workspace]: ../guide/workspace.md
