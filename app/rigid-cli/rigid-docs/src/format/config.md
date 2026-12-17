# config.yaml

`.project/config.yaml` holds the workspace settings. [`rig init`] writes it like this:

```yaml
version: 0.0.1

project:
  name: "my-app"        # the folder name at init time

agent_files:            # the agent files chosen at init; [] for none
  - AGENTS.md
```

`project_synced:` is added by [`rig project sync`]: the hash of `PROJECT.md` when it was last applied. Leave it to the CLI.

Every command except `init` and `new` needs this file; a `.project/` without it is reported as broken (see [how commands find the workspace]).

[`rig init`]: ../cli/init.md
[`rig project sync`]: ../cli/project.md#rig-project-sync
[how commands find the workspace]: ../guide/workspace.md#how-commands-find-the-workspace
