# The init command

The `init` command creates the [workspace] in the current folder. Inside a folder that is already part of a workspace, it creates a second, nested one; run it at the project root:

```bash
rig init
```

`rig here` is the same command.

#### Agent files

`init` puts the rigid block, which tells agents to run `rig skill`, into the agent files you choose:

| File | Read by |
|---|---|
| `AGENTS.md` | Codex, Cursor, Zed and most other agents |
| `CLAUDE.md` | Claude Code |

In a terminal, `init` asks first. Space selects a file, Enter confirms, Esc cancels and creates nothing. `AGENTS.md` starts selected, and so does `CLAUDE.md` if the folder already has one.

`--agent` skips the question:

```bash
rig init --agent agents claude   # both files
rig init --agent                 # no agent file
```

Without `--agent` and without a terminal, as when an agent or a script runs it, `init` writes `AGENTS.md` only. The chosen files are listed in `agent_files` in [`config.yaml`](../format/config.md).

The project name in `config.yaml` is the folder's name. When it is done, `init` prints what it created:

```text
Created .project/ (12 files, 0 skipped)
```

#### Existing workspaces

If the folder already has a `.project/`, `init` stops; nothing is changed. It also stops if `.project` is a file.

#### Existing files

`init` never overwrites a file. The one exception is the rigid block in each chosen agent file: the part between `<!-- rigid:start -->` and `<!-- rigid:end -->`. Nothing outside it is changed. For `AGENTS.md` (`CLAUDE.md` works the same):

| `AGENTS.md` before | What `rig init` does | Prints |
|---|---|---|
| Missing | Creates it with the block | counted in `files` |
| Without the block | Adds the block at the end | `Added the rigid block to AGENTS.md` |
| With an old block | Replaces the text between the markers | `Updated the rigid block in AGENTS.md` |
| With the same block | Nothing | counted in `skipped` |
| With only one marker | Nothing: it does not guess where the block ends | a warning on stderr, counted in `skipped` |

The file's line endings (`\n` or `\r\n`) are kept.

The file must be UTF-8 text and not read-only. If it cannot be read or written, `init` names it, creates no `.project/` and changes no other agent file. `>` in Windows PowerShell 5.1 writes UTF-16: save such a file as UTF-8, then run `init` again.

[workspace]: ../guide/workspace.md
