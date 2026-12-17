# The project command

`PROJECT.md` is where a project starts. The user writes it, and the roadmap, the issues and the empty `spec/` files take shape from it. The `project` command tells an agent whether `PROJECT.md` changed since it was last applied:

* [`rig project status`](#rig-project-status) — Says whether `PROJECT.md` is in sync.
* [`rig project sync`](#rig-project-sync) — Marks the current `PROJECT.md` as applied.

## rig project status

The `status` subcommand prints one of three lines:

```text
$ rig project status
PROJECT.md: changed since the last sync
```

| Line | Meaning |
|---|---|
| `PROJECT.md: never synced` | No sync yet: the whole file is new to the roadmap and issues. |
| `PROJECT.md: in sync` | The file is the same as at the last sync. |
| `PROJECT.md: changed since the last sync` | The user changed it. It says that it changed, not what changed. |

Both subcommands fail, and write nothing, when `PROJECT.md` is missing or `config.yaml` is not valid YAML.

Line endings are not a change, so a git checkout that turns `\n` into `\r\n` keeps it in sync.

## rig project sync

The `sync` subcommand records the current `PROJECT.md` as applied:

```bash
rig project sync
# Synced PROJECT.md
```

It writes a hash of the file to `project_synced:` in [`config.yaml`](../format/config.md). Agents run it after the roadmap, issues and forms have been updated from `PROJECT.md`.
