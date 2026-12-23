# config.yaml

`.project/config.yaml` holds the workspace settings. [`rig init`] writes it like this:

```yaml
version: 0.0.1

project:
  name: "my-app"

agent_files:
  - AGENTS.md
```

- `name:` is the folder's name at the time of `init`.
- `agent_files:` lists the agent files chosen at `init`; `[]` for none.

`project_synced:` is added by [`rig project sync`]: the hash of `PROJECT.md` when it was last applied. Leave it to the CLI.

Every command except `init`, `new`, `skill` and `docs` needs this file; a `.project/` without it is reported as broken (see [how commands find the workspace]). Only `rig project` reads what is in it, and reports invalid YAML; the other commands only check that the file is there.

[`rig init`]: ../cli/init.md
[`rig project sync`]: ../cli/project.md#rig-project-sync
[how commands find the workspace]: ../guide/workspace.md#how-commands-find-the-workspace
